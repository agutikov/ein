//! **`einaf report`**: a table of metrics over one record or more, a column
//! a record, read from each record's `metrics.json` and `config.json` and
//! nothing else, so that a number that cannot be traced to a record is in no
//! table: there is no way to hand it one.
//!
//! **Every table names its records** in a footer: each id with the digest of
//! its `config.json` and its commit. A dirty record, or records of more than
//! one commit, are refused unless the caller allows it, and then the caption
//! says so; **a record taken on battery has no wall clock in a table**: its
//! cell is a dash, and the caption says why. The same records give the same
//! table, byte for byte. A share that is a macro-average over families reads
//! `n/d (macro x)`: `n/d` the record's counts, `x` the families' mean.

use std::path::PathBuf;

use crate::metrics::{Metric, Metrics};

use super::{METRICS, Record};

/// What a table is asked to be.
#[derive(Clone, Debug, Default)]
pub struct ReportOptions {
    /// The table's heading; `Metrics` where none is given.
    pub title: Option<String>,
    /// Put a dirty record, or records of more than one commit, in one table,
    /// the caption saying so.
    pub allow_mixed: bool,
    /// A row for each part a metric is counted by: each family's share, and
    /// a conditional probability's in each value of the shape.
    pub by: bool,
    /// After the table, each record's episodes, a row each: the answer, the
    /// class the rule says, each verdict, the class each reading says.
    pub episodes: bool,
}

/// **The table of `dirs`' records**, as markdown.
pub fn report(dirs: &[PathBuf], opts: &ReportOptions) -> Result<String, String> {
    if dirs.is_empty() {
        return Err("a table is of one record or more".to_string());
    }
    let mut columns: Vec<(Record, Metrics)> = Vec::new();
    for dir in dirs {
        let record = Record::open(dir)?;
        let path = record.dir.join(METRICS);
        let text = std::fs::read_to_string(&path).map_err(|_| {
            format!(
                "the record {} has no {METRICS}: einaf evaluate writes it",
                record.dir.display()
            )
        })?;
        let metrics: Metrics =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if metrics.config_sha256 != record.config_sha256 {
            return Err(format!(
                "{}'s {METRICS} was evaluated from another config.json: evaluate it again",
                record.config.id
            ));
        }
        columns.push((record, metrics));
    }

    let mut caption: Vec<String> = Vec::new();
    let dirty: Vec<&Record> = columns
        .iter()
        .map(|(r, _)| r)
        .filter(|r| r.config.repository.dirty)
        .collect();
    let mut commits: Vec<String> = columns.iter().map(|(r, _)| commit_of(r)).collect();
    commits.sort();
    commits.dedup();
    if !dirty.is_empty() {
        let ids: Vec<&str> = dirty.iter().map(|r| r.config.id.as_str()).collect();
        let why = format!(
            "{} {} not the code of {} commit ({})",
            ids.join(", "),
            if ids.len() == 1 { "is" } else { "are" },
            if ids.len() == 1 { "its" } else { "their" },
            dirty
                .iter()
                .flat_map(|r| r.config.repository.why.iter().cloned())
                .collect::<Vec<_>>()
                .join("; ")
        );
        if !opts.allow_mixed {
            return Err(format!(
                "{why}: --allow-mixed puts it in the table and says so"
            ));
        }
        caption.push(format!("**Dirty**: {why}."));
    }
    if commits.len() > 1 {
        let why = format!(
            "the records are of {} commits: {}",
            commits.len(),
            commits.join(", ")
        );
        if !opts.allow_mixed {
            return Err(format!(
                "{why}: --allow-mixed puts them in one table and says so"
            ));
        }
        caption.push(format!("**Mixed**: {why}."));
    }
    let battery: Vec<&str> = columns
        .iter()
        .filter(|(r, _)| r.machine.on_battery())
        .map(|(r, _)| r.config.id.as_str())
        .collect();
    if !battery.is_empty() {
        caption.push(format!(
            "**On battery**: {} ran on battery, and no wall clock of {} is shown.",
            battery.join(", "),
            if battery.len() == 1 { "it" } else { "them" }
        ));
    }

    // The rows: every metric's name, in the order the records list them.
    let mut names: Vec<(String, String)> = Vec::new();
    for (_, m) in &columns {
        for metric in &m.metrics {
            if !names.iter().any(|(n, _)| n == &metric.name) {
                names.push((metric.name.clone(), metric.layer.clone()));
            }
        }
    }
    let mut s = format!("# {}\n\n", opts.title.as_deref().unwrap_or("Metrics"));
    for c in &caption {
        s.push_str(c);
        s.push_str("\n\n");
    }
    s.push_str("| metric | layer |");
    for (r, _) in &columns {
        s.push_str(&format!(" {} |", r.config.id));
    }
    s.push_str("\n|---|---|");
    for _ in &columns {
        s.push_str("---:|");
    }
    s.push('\n');
    for (name, layer) in &names {
        s.push_str(&format!("| {name} | {layer} |"));
        for (r, m) in &columns {
            let cell = match m.get(name) {
                None => "—".to_string(),
                Some(metric) if metric.wall && r.machine.on_battery() => "—".to_string(),
                Some(metric) => cell(metric),
            };
            s.push_str(&format!(" {cell} |"));
        }
        s.push('\n');
        if opts.by {
            let mut keys: Vec<&String> = columns
                .iter()
                .filter_map(|(_, m)| m.get(name))
                .flat_map(|x| x.by.keys())
                .collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                s.push_str(&format!("| {name} [{k}] | {layer} |"));
                for (_, m) in &columns {
                    let c = m
                        .get(name)
                        .and_then(|x| x.by.get(k))
                        .map_or("—".to_string(), |c| match &c.value {
                            Some(v) => format!("{}/{} ({v})", c.numerator, c.denominator),
                            None => format!("{}/{}", c.numerator, c.denominator),
                        });
                    s.push_str(&format!(" {c} |"));
                }
                s.push('\n');
            }
        }
    }
    s.push_str("\nRecords: ");
    let footer: Vec<String> = columns
        .iter()
        .map(|(r, _)| {
            format!(
                "`{}` (config `{}`, commit `{}`{}, arm {}, split {} `{}`)",
                r.config.id,
                r.config_sha256,
                commit_of(r),
                if r.config.repository.dirty {
                    ", dirty"
                } else {
                    ""
                },
                r.config.arm,
                r.config.benchmark.split,
                r.config.benchmark.split_digest
            )
        })
        .collect();
    s.push_str(&footer.join("; "));
    s.push_str(". Written by `einaf report` from the records alone.\n");
    if opts.episodes {
        for (r, m) in &columns {
            s.push_str(&format!(
                "\n## {}: each episode\n\n| episode | family | class | --single | answer | the rule says | stated/1 | stand-in | single | maximal | described | certified | claim |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
                r.config.id
            ));
            for e in &m.episodes {
                let o = |x: &Option<String>| x.clone().unwrap_or_else(|| "—".to_string());
                s.push_str(&format!(
                    "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                    e.episode,
                    e.family,
                    o(&e.class),
                    o(&e.outcome),
                    e.answer.replace('\n', " / ").replace('|', "\\|"),
                    o(&e.said),
                    o(&e.verdict),
                    o(&e.stand_in),
                    o(&e.single),
                    o(&e.maximal),
                    o(&e.described),
                    if e.certified.is_empty() {
                        "none".to_string()
                    } else {
                        e.certified.join(", ")
                    },
                    o(&e.claim),
                ));
            }
        }
    }
    Ok(s)
}

fn commit_of(r: &Record) -> String {
    r.config
        .repository
        .commit
        .clone()
        .unwrap_or_else(|| "none".to_string())
}

/// A metric's cell: a count; a share as `n/d (x)`; seconds; or `n/a`.
fn cell(m: &Metric) -> String {
    if m.na.is_some() {
        return "n/a".to_string();
    }
    match (&m.value, m.numerator, m.denominator) {
        (Some(v), Some(n), Some(d)) if m.average.is_some() => format!("{n}/{d} (macro {v})"),
        (Some(v), Some(n), Some(d)) => format!("{n}/{d} ({v})"),
        (Some(v), _, _) if m.wall => format!("{v} s"),
        (Some(v), _, _) => v.to_string(),
        (None, _, _) => "n/a".to_string(),
    }
}
