//! **The index of the experiments**, `einaf/experiments/README.md`: a line an
//! experiment, added when it is registered, in order, so that adding the line
//! is what allocates the id. An id is never reused: the next is one past the
//! highest the index or the folder holds. A line's last cell is the
//! experiment's status, which `einaf run` moves: `registered`, `recording`,
//! `recorded at` its commit, or `abandoned` and why; an abandoned line stays.

use std::path::Path;

use super::plan::Plan;
use super::{README, number_of};

/// The index's head, written where there is no index yet.
pub const HEAD: &str = "\
# EinAf's experiments

**An experiment is registered before it runs.** `einaf register PLAN.json` gives it the next id, writes its plan
(`exp-NNNN/plan.json`) and its pre-registration (`exp-NNNN/README.md`: what the record is evidence for and the reading
each outcome has), and adds its line below; those are committed. `einaf run exp-NNNN` writes the record under
`exp-NNNN/out/`, which git ignores: a run's record is written again by running its plan again, and is kept on the host
that ran it. `einaf evaluate` writes the record's metrics, and `einaf report` a table from records alone. The layout and
the commands are [the experiment record](../../docs/einaf/10-record.md).

## Index

| id | registered | title | arm | split | instances | status |
|---|---|---|---|---|---|---|
";

/// **The next free number** under `experiments`: one past the highest id
/// its index lists or its folder holds, 1 where there is none.
pub fn next_number(experiments: &Path) -> Result<u32, String> {
    let mut highest = 0;
    if let Ok(text) = std::fs::read_to_string(experiments.join(README)) {
        for line in text.lines() {
            if let Some(id) = row_id(line)
                && let Some(n) = number_of(id)
            {
                highest = highest.max(n);
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(experiments) {
        for e in entries.flatten() {
            if let Some(n) = e.file_name().to_str().and_then(number_of) {
                highest = highest.max(n);
            }
        }
    }
    Ok(highest + 1)
}

/// The id a line of the index is about.
fn row_id(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("| [")?;
    let end = rest.find(']')?;
    Some(&rest[..end])
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// **Add an experiment's line**, its status `registered`; the index is made
/// where there is none.
pub fn add(experiments: &Path, id: &str, plan: &Plan, date: &str) -> Result<(), String> {
    let path = experiments.join(README);
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| HEAD.to_string());
    if !text.ends_with('\n') {
        text.push('\n');
    }
    let arm = match &plan.variant {
        Some(v) => format!("{} ({})", plan.arm, cell(v)),
        None => plan.arm.clone(),
    };
    text.push_str(&format!(
        "| [{id}]({id}/README.md) | {date} | {} | {arm} | {} | {} | registered |\n",
        cell(&plan.title),
        cell(&plan.benchmark.split),
        plan.instances.len()
    ));
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// **Set an experiment's status**, its line's last cell.
pub fn set_status(experiments: &Path, id: &str, status: &str) -> Result<(), String> {
    let path = experiments.join(README);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut found = false;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if row_id(line) != Some(id) {
                return line.to_string();
            }
            found = true;
            let body = line.trim_end().trim_end_matches('|');
            match body.rfind(" | ") {
                Some(i) => format!("{} | {} |", &body[..i], cell(status)),
                None => line.to_string(),
            }
        })
        .collect();
    if !found {
        return Err(format!("{id} has no line in {}", path.display()));
    }
    std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| format!("{}: {e}", path.display()))
}
