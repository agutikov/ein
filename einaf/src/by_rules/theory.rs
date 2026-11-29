//! **The rules' step 1 completed by a theory written after it**: the step-1
//! program as the pass wrote it, byte for byte, and after it the files of a
//! theory written once by hand over the names the rules write, which state
//! no sentence and ask nothing; the whole program solved by the bounded call,
//! its answer query's classes read off, or a dead root's core.
//!
//! **What a theory brings** is counted by its sections: a comment line
//! `;; ──── Word: …` opens one, its word the category (`Kinds`, `Count`,
//! `Row`, `Names`, `Coreference`, `Verbs`, `Descriptions`, `Theory`), and
//! every form after it, to the next, is counted under it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::sexpr;
use crate::kernel::{self, Bounds, Part, Question, Source};

/// **A file of a theory**: the name the summary gives it, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub text: String,
}

/// **The whole program**: the step-1 program as it stands, then each file,
/// a comment line naming it before it.
pub fn whole(step1: &str, files: &[File]) -> String {
    let mut out = step1.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    for f in files {
        out.push_str(&format!("\n\n;; ════ the theory: {} ════\n\n", f.name));
        out.push_str(f.text.trim_end());
        out.push('\n');
    }
    out
}

/// The section a comment line opens: `;; ──── Kinds: …` is `kinds`.
fn section(line: &str) -> Option<String> {
    let rest = line.trim_start().strip_prefix(";;")?.trim_start();
    let rest = rest.strip_prefix('─')?.trim_start_matches('─').trim_start();
    let (word, _) = rest.split_once(':')?;
    (!word.is_empty() && word.chars().all(|c| c.is_ascii_alphabetic()))
        .then(|| word.to_ascii_lowercase())
}

/// **What a file of a theory brings**, its forms counted by section; a form
/// before the first section is `none`'s.
pub fn brings(text: &str) -> Result<BTreeMap<String, usize>, String> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    let mut current = "none".to_string();
    let mut chunk = String::new();
    let mut flush = |name: &str, chunk: &mut String| -> Result<(), String> {
        let n = sexpr::read_all(chunk)?.len();
        if n > 0 {
            *out.entry(name.to_string()).or_default() += n;
        }
        chunk.clear();
        Ok(())
    };
    for line in text.lines() {
        if let Some(s) = section(line) {
            flush(&current, &mut chunk)?;
            current = s;
            continue;
        }
        chunk.push_str(line);
        chunk.push('\n');
    }
    flush(&current, &mut chunk)?;
    Ok(out)
}

/// **What a theory may not hold**: a form that quotes a sentence
/// (`:source`), or a query. A theory written after step 1 states no
/// sentence of the text and asks nothing; the step-1 program does both.
pub fn offences(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for f in sexpr::read_all(text)? {
        let quotes = f
            .items()
            .is_some_and(|items| items.iter().any(|x| x.atom() == Some(":source")));
        if quotes || f.head() == Some("query") {
            out.push(f.to_string().chars().take(80).collect());
        }
    }
    Ok(out)
}

/// **One class of the answer query**: its rows, each filled into the
/// query's `:goal-text`, and how many states give it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
    pub rows: Vec<BTreeMap<String, String>>,
    pub lines: Vec<String>,
    pub states: usize,
}

/// **The whole program, solved**: the theory's files and what they bring;
/// the bounded call's description of R, its outcome over all of R, its
/// states and saturations, the answer query's classes, and a dead root's
/// core, each fact with its `:source`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Completed {
    pub files: Vec<String>,
    /// The forms the theory adds after the step-1 program.
    pub forms: usize,
    /// Its forms by section, summed over its files.
    pub brings: BTreeMap<String, usize>,
    /// The kernel's refusal, where it refused the whole program.
    pub refused: Option<String>,
    /// The static check flagged it: no answer is claimed of it.
    pub flagged: bool,
    /// The outcome over all of R, under a description.
    pub outcome: String,
    pub states: Option<u64>,
    pub saturations: Option<u64>,
    /// The answer query's classes.
    pub classes: Vec<Class>,
    /// A dead root's core: each fact and its `:source`.
    pub core: Vec<(String, Option<String>)>,
    /// The kernel's fault, where it had one.
    pub fault: Option<String>,
}

/// **Complete the step-1 program by a theory and solve it**, under
/// `bounds`: the whole program, and what the bounded call's description says
/// of it.
pub fn complete(
    step1: &str,
    files: &[File],
    bounds: Bounds,
) -> Result<(String, Completed), String> {
    let whole = whole(step1, files);
    let mut c = Completed {
        files: files.iter().map(|f| f.name.clone()).collect(),
        ..Completed::default()
    };
    for f in files {
        c.forms += sexpr::read_all(&f.text)
            .map_err(|e| format!("{}: {e}", f.name))?
            .len();
        for (k, n) in brings(&f.text).map_err(|e| format!("{}: {e}", f.name))? {
            *c.brings.entry(k).or_default() += n;
        }
    }
    let fb = kernel::call(
        Source::Text {
            text: &whole,
            name: "whole.ein",
            base_dir: None,
        },
        &[Question::Describe],
        bounds,
    )
    .pop()
    .expect("one question, one object");
    c.fault = fb.fault.as_ref().map(|f| f.message.clone());
    c.flagged = fb.flagged.is_some();
    let all = fb.outcome.iter().flatten().find(|r| r.part == Part::All);
    c.outcome = all
        .map(|r| r.outcome.word().to_string())
        .unwrap_or_else(|| "none".to_string());
    if all.is_some_and(|r| r.outcome == kernel::Outcome::Invalid) {
        c.refused = fb.diagnostics.first().map(|d| d.message.clone());
    }
    c.states = fb.readings.as_ref().and_then(|r| r.k_s);
    c.saturations = fb.work.saturations;
    if let Some(q) = fb.queries.iter().flatten().find(|q| q.goal_text.is_some()) {
        c.classes = q
            .classes
            .iter()
            .map(|k| Class {
                rows: k.rows.clone(),
                lines: k.lines.clone(),
                states: k.states.len(),
            })
            .collect();
    }
    if let Some(core) = &fb.core {
        c.core = core
            .facts
            .iter()
            .cloned()
            .zip(core.sources.iter().cloned())
            .collect();
    }
    Ok((whole, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theorys_forms_are_counted_by_section() {
        let text = ";;; a header\n\n;; ──── Kinds: what each is ────\n\n(is-a a b) (is-a c d)\n\
                    ;; a comment\n(type b t)\n\n;; ──── Theory: the library ────\n\
                    (import std.algebra :symbols (symmetric))\n(symmetric r)\n";
        let b = brings(text).unwrap();
        assert_eq!(
            b.into_iter().collect::<Vec<_>>(),
            [("kinds".to_string(), 3), ("theory".to_string(), 2)]
        );
        assert_eq!(
            section(";; ──── Row: the order ────").as_deref(),
            Some("row")
        );
        assert_eq!(section(";; a comment: with a colon"), None);
    }

    #[test]
    fn a_theory_quotes_no_sentence_and_asks_nothing() {
        let text = "(is-a a b)\n(p a :source \"A sentence.\")\n(query :goal (p ?x))\n";
        assert_eq!(offences(text).unwrap().len(), 2);
        assert!(offences("(is-a a b)\n").unwrap().is_empty());
    }

    #[test]
    fn the_whole_program_is_the_step_1_program_then_the_theory() {
        let files = [File {
            name: "t.ein".to_string(),
            text: "(q a)\n".to_string(),
        }];
        let w = whole("(p a :source \"A.\")\n", &files);
        assert!(w.starts_with("(p a :source \"A.\")\n"));
        assert!(w.ends_with("(q a)\n"));
    }
}
