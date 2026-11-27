//! **The readings of *certified***, `readings.jsonl`: a derived file of a
//! record, a line an episode. What *Ein certifies a unique model* means on R
//! is open, and the user's to decide on these tables, so no metric fixes it:
//! each episode's final program is asked the three questions that are its
//! readings, and each is kept.
//!
//! | reading | the question | certified where |
//! |---|---|---|
//! | `single` | `--single`, over all of R | the outcome is *one* (`Solution`) |
//! | `maximal` | `--maximal --single`, over the maximal line | the outcome is *one* (`Solution`) |
//! | `described` | a bare solve, R described | the outcome is *one*: `k_s = 1` and the run exhausted |
//!
//! **A question the episode asked is not asked again**: its object is read
//! from `kernel.jsonl`; the others are asked of the recorded program through
//! the bounded call, under the bounds the episode's questions were asked
//! under, and their objects are kept in the line. A reading whose run did not
//! decide is *not decided*, and a flagged program is certified under none.
//! **The readings of one program are held to each other**: where two of them
//! decided over one part of R they agree, as the kernel promises its commands
//! agree; a disagreement is written in the line, a wrong answer of the
//! kernel's.
//!
//! Beside them, **the shape** the user decides on (the family and the gold
//! class from the plan; from root, the size of H, whether root owes and the
//! writer of H, all taken by the episode), **the answer query's classes**
//! under the description, and **the gold claim's verdict**: the instance's
//! claim put to the program and checked by the kernel, *held*, *refuted*, or
//! *not comparable* where the program does not name what the claim names.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::kernel::{self, Bounds, Feedback, Outcome, Part, Question, Source};
use crate::metrics::Evaluator;
use crate::record::read::KernelLine;
use crate::record::{READINGS, Record, identity};

/// A line of `readings.jsonl`.
pub const SCHEMA: &str = "einaf-reading/1";

/// **The three readings**, by name, with the question each asks and the
/// part of R it counts.
pub const THREE: [(&str, Question, Part); 3] = [
    ("single", Question::Single(Part::All), Part::All),
    ("maximal", Question::Single(Part::Maximal), Part::Maximal),
    ("described", Question::Describe, Part::All),
];

/// **One episode's readings.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReadingLine {
    pub schema: String,
    pub instance: String,
    pub seed: u32,
    pub episode: String,
    /// The final program, by its path in the record; `null` where the
    /// episode wrote none, and then every reading is `null`.
    pub program: Option<String>,
    /// The EinAf, and so the kernel, that took the readings.
    pub taken_by: Evaluator,
    pub single: Option<Reading>,
    pub maximal: Option<Reading>,
    pub described: Option<Reading>,
    /// The program is not monotone under one of the three: certified under
    /// none.
    pub flagged: bool,
    pub shape: Shape,
    /// The answer query's classes under the description.
    pub classes: Option<Classes>,
    pub claim: ClaimVerdict,
    /// Each disagreement of two readings that decided over one part of R.
    pub disagree: Vec<String>,
    /// The objects of the questions asked here of the program, in the order
    /// asked: the readings the record did not hold.
    pub asked: Vec<Feedback>,
    /// The object of the gold claim's question, of the program with the
    /// claim after it; `null` where none was asked.
    pub claim_object: Option<Feedback>,
}

/// **One reading of a program.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    /// The question, as `ein solve`'s flags.
    pub question: String,
    /// `record`, the episode's own object; `readings`, asked here.
    pub from: String,
    /// The outcome over the part the reading counts.
    pub outcome: Option<Outcome>,
    /// `--single`'s word, where the question is one.
    pub word: Option<String>,
    /// A description's counts of R, and of its maximal line.
    pub k_s: Option<u64>,
    pub k_c: Option<u64>,
    pub maximal_states: Option<u64>,
    pub exhausted: Option<bool>,
    /// **The class the reading's outcome says**: `one`, `ambiguous`,
    /// `unsatisfiable` or `incomplete`; `null` where it decided nothing.
    pub class: Option<String>,
    /// The outcome is one of the four the kernel's answer decides.
    pub decided: bool,
    /// **Certified under this reading**: the outcome is *one*.
    pub certified: bool,
    pub saturations: Option<u64>,
    pub facts: Option<u64>,
}

/// **The shape of an instance and its program.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    pub family: Option<String>,
    /// The gold class.
    pub class: Option<String>,
    /// How many candidates H holds at root: the size of the universe.
    pub candidates: Option<usize>,
    /// Root owes an obligation.
    pub owes: Option<bool>,
    /// The writer of H, as `ein show hyps` names it.
    pub writer: Option<String>,
}

/// The answer query's classes, as the description found them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Classes {
    /// The query's `:goal-text`.
    pub goal_text: Option<String>,
    /// The rows of each class.
    pub rows: Vec<usize>,
    /// Over a complete set, not a lower bound.
    pub exact: bool,
}

/// **The gold claim's verdict.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimVerdict {
    /// `held`, `refuted`, `not-comparable`, `not-decided`, or `not-taken`
    /// where there is no claim or no program to put it to.
    pub verdict: String,
    pub why: String,
}

fn claim(verdict: &str, why: impl Into<String>) -> ClaimVerdict {
    ClaimVerdict {
        verdict: verdict.to_string(),
        why: why.into(),
    }
}

/// The class an outcome says.
pub fn class_of(o: Outcome) -> Option<&'static str> {
    match o {
        Outcome::One => Some("one"),
        Outcome::Several => Some("ambiguous"),
        Outcome::Inconsistent => Some("unsatisfiable"),
        Outcome::Incomplete => Some("incomplete"),
        _ => None,
    }
}

fn reading_of(f: &Feedback, part: Part, from: &str) -> Reading {
    let outcome = f.outcome_over(part).map(|r| r.outcome);
    let r = f.readings.as_ref();
    Reading {
        question: f.asked.question.clone(),
        from: from.to_string(),
        outcome,
        word: r
            .and_then(|r| r.word.as_ref())
            .filter(|w| w.part == part)
            .map(|w| w.word.clone()),
        k_s: r.and_then(|r| r.k_s),
        k_c: r.and_then(|r| r.k_c),
        maximal_states: r.and_then(|r| r.maximal),
        exhausted: r.and_then(|r| r.exhausted),
        class: outcome.and_then(class_of).map(str::to_string),
        decided: outcome.is_some_and(Outcome::is_answer),
        certified: outcome == Some(Outcome::One),
        saturations: f.work.saturations,
        facts: f.work.facts,
    }
}

/// Whether a kernel line's object answers `question`.
fn answers(k: &KernelLine, question: Question) -> bool {
    let a = &k.feedback.asked;
    match question {
        Question::Single(p) => a.ask == "single" && a.which == p,
        Question::Describe => a.ask == "describe" && a.which == Part::All,
        _ => false,
    }
}

/// The bounds an object was asked under.
fn bounds_of(f: &Feedback) -> Bounds {
    Bounds {
        budget: f.asked.budget,
        limit: f.asked.limit,
        max_steps: f.asked.max_steps,
        clock: f.asked.clock_us.map(Duration::from_micros),
    }
}

/// **Take every episode's readings** of a record, asking the kernel what the
/// record does not hold. Local imports are found from the record's module
/// directory, as the run found them.
pub fn take(record: &Record) -> Result<Vec<ReadingLine>, String> {
    let build = identity::build();
    let taken_by = Evaluator {
        dirty: build.commit.is_none() || !build.dirty.is_empty(),
        commit: build.commit,
    };
    let base_dir: Option<PathBuf> = record
        .config
        .formalization
        .module_dir
        .as_ref()
        .map(PathBuf::from);
    let mut known_names: Option<BTreeSet<String>> = None;
    let mut out = Vec::new();
    for a in &record.answers {
        let instance = record.instance(&a.instance);
        let root = record
            .episodes
            .iter()
            .find(|e| e.episode == a.episode)
            .and_then(|e| e.root());
        let shape = Shape {
            family: instance.and_then(|i| i.family.clone()),
            class: instance.and_then(|i| i.gold.class.clone()),
            candidates: root.map(|r| r.candidates),
            owes: root.map(|r| !r.owed.is_empty()),
            writer: root.and_then(|r| r.writer.clone()),
        };
        let lines: Vec<&KernelLine> = record
            .kernel
            .iter()
            .filter(|k| k.episode == a.episode && (k.step == "complete" || k.step == "answer"))
            .collect();
        let path = lines.iter().find_map(|k| k.program.clone());
        let mut line = ReadingLine {
            schema: SCHEMA.to_string(),
            instance: a.instance.clone(),
            seed: a.seed,
            episode: a.episode.clone(),
            program: path.clone(),
            taken_by: taken_by.clone(),
            single: None,
            maximal: None,
            described: None,
            flagged: false,
            shape,
            classes: None,
            claim: claim("not-taken", "the episode wrote no complete program"),
            disagree: Vec::new(),
            asked: Vec::new(),
            claim_object: None,
        };
        let (Some(path), Some(first)) = (path, lines.first()) else {
            out.push(line);
            continue;
        };
        let text = std::fs::read_to_string(record.dir.join(&path))
            .map_err(|e| format!("{}: {e}", record.dir.join(&path).display()))?;
        let bounds = bounds_of(&first.feedback);
        let name = format!("{}.ein", a.instance);
        let source = Source::Text {
            text: &text,
            name: &name,
            base_dir: base_dir.as_deref(),
        };
        let missing: Vec<Question> = THREE
            .iter()
            .map(|&(_, q, _)| q)
            .filter(|&q| !lines.iter().any(|k| answers(k, q)))
            .collect();
        let mut asked = if missing.is_empty() {
            Vec::new()
        } else {
            kernel::call(source, &missing, bounds)
        };
        for f in &mut asked {
            f.kernel.commit = taken_by.commit.clone();
        }
        let object = |q: Question| -> Option<(&Feedback, &str)> {
            lines
                .iter()
                .find(|k| answers(k, q))
                .map(|k| (&k.feedback, "record"))
                .or_else(|| {
                    missing
                        .iter()
                        .position(|&m| m == q)
                        .and_then(|i| asked.get(i))
                        .map(|f| (f, "readings"))
                })
        };
        let mut read = [None, None, None];
        for (i, &(_, q, part)) in THREE.iter().enumerate() {
            read[i] = object(q).map(|(f, from)| reading_of(f, part, from));
        }
        let described = object(Question::Describe).map(|(f, _)| f);
        let [single, maximal, desc] = read;
        line.flagged = [&single, &maximal, &desc]
            .iter()
            .any(|r| r.as_ref().and_then(|r| r.outcome) == Some(Outcome::Flagged));
        // Held to each other: over all of R, --single and the description;
        // over the maximal line, --maximal --single and the description.
        let desc_max = described
            .and_then(|f| f.outcome_over(Part::Maximal))
            .map(|r| r.outcome);
        let mut check = |what: &str, x: Option<Outcome>, y: Option<Outcome>| {
            if let (Some(x), Some(y)) = (x, y)
                && x.is_answer()
                && y.is_answer()
                && x != y
            {
                line.disagree.push(format!(
                    "{what}: {} under the one question and {} under the description",
                    x.word(),
                    y.word()
                ));
            }
        };
        check(
            "over all of R",
            single.as_ref().and_then(|r| r.outcome),
            desc.as_ref().and_then(|r| r.outcome),
        );
        check(
            "over the maximal line",
            maximal.as_ref().and_then(|r| r.outcome),
            desc_max,
        );
        line.classes = described
            .and_then(crate::answer::answer_query)
            .map(|q| Classes {
                goal_text: q.goal_text.clone(),
                rows: q.classes.iter().map(|c| c.rows.len()).collect(),
                exact: q.exact,
            });
        line.single = single;
        line.maximal = maximal;
        line.described = desc;

        // The gold claim, put to the program.
        line.claim = match instance.and_then(|i| i.gold.claim.as_deref()) {
            None => claim("not-taken", "the instance carries no gold claim"),
            Some(c) => {
                let known = known_names.get_or_insert_with(|| library_names(base_dir.as_deref()));
                let (verdict, f) = put_claim(
                    &text,
                    c,
                    &name,
                    base_dir.as_deref(),
                    bounds,
                    line.single.as_ref().and_then(|r| r.outcome),
                    known,
                );
                line.claim_object = f.map(|mut f| {
                    f.kernel.commit = taken_by.commit.clone();
                    f
                });
                verdict
            }
        };
        line.asked = asked;
        out.push(line);
    }
    Ok(out)
}

/// Every name a module of the library, or of the record's module
/// directory, writes: a name of the claim's that none of them nor the
/// program writes is one the program lacks.
fn library_names(module_dir: Option<&Path>) -> BTreeSet<String> {
    let mut texts: Vec<String> = kernel::library().into_iter().map(|(_, t)| t).collect();
    if let Some(dir) = module_dir
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            if f.extension().is_some_and(|x| x == "ein")
                && let Ok(t) = std::fs::read_to_string(&f)
            {
                texts.push(t);
            }
        }
    }
    texts
        .iter()
        .filter_map(|t| kernel::vocabulary(t, "module").ok())
        .flat_map(|v| v.names)
        .collect()
}

/// **The gold claim put to a program**: the claim's form after the
/// program's, described under the episode's bounds, and its `:expect` read.
fn put_claim(
    program: &str,
    claim_text: &str,
    name: &str,
    base_dir: Option<&Path>,
    bounds: Bounds,
    program_alone: Option<Outcome>,
    known: &BTreeSet<String>,
) -> (ClaimVerdict, Option<Feedback>) {
    match program_alone {
        Some(Outcome::Invalid) => return (claim("not-taken", "the program is refused"), None),
        Some(Outcome::Flagged) => {
            return (
                claim(
                    "not-taken",
                    "the program is not monotone: nothing is claimed of it",
                ),
                None,
            );
        }
        _ => {}
    }
    if kernel::parse(claim_text, "claim").forms.is_none() {
        return (claim("not-taken", "the gold claim does not parse"), None);
    }
    let wants = claim_names(claim_text);
    let both = format!("{}\n{}\n", program.trim_end(), claim_text.trim());
    let f = kernel::call(
        Source::Text {
            text: &both,
            name,
            base_dir,
        },
        &[Question::Describe],
        bounds,
    )
    .remove(0);
    let outcome = f.outcome_over(Part::All).map(|r| r.outcome);
    let verdict = match outcome {
        None => claim("not-decided", "the kernel faulted"),
        Some(Outcome::Invalid) => claim(
            "not-comparable",
            format!(
                "the program and the claim are refused together: {}",
                f.diagnostics
                    .iter()
                    .find(|d| d.severity == "error")
                    .map_or("no finding", |d| d.message.lines().next().unwrap_or(""))
            ),
        ),
        Some(Outcome::NotDecided) => claim("not-decided", "the description did not decide"),
        Some(_) => {
            let checked = f
                .queries
                .iter()
                .flatten()
                .rev()
                .find_map(|q| q.expect.as_ref())
                .and_then(|e| e.outcome.clone());
            match checked.as_deref() {
                Some("held") => claim("held", "the kernel holds the claim"),
                Some("failed") => {
                    let mine = kernel::vocabulary(program, name)
                        .map(|v| v.names)
                        .unwrap_or_default();
                    let lacking: Vec<&String> = wants
                        .iter()
                        .filter(|n| !mine.contains(*n) && !known.contains(*n))
                        .collect();
                    if lacking.is_empty() {
                        claim("refuted", "the kernel refutes the claim")
                    } else {
                        claim(
                            "not-comparable",
                            format!(
                                "the program does not name {}",
                                lacking
                                    .iter()
                                    .map(|s| s.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                        )
                    }
                }
                _ => claim("not-decided", "the kernel did not check the claim"),
            }
        }
    };
    (verdict, Some(f))
}

/// The forms' own words, which name nothing of a program's.
const CLAIM_WORDS: [&str; 10] = [
    "query", "model", "and", "or", "not", "false", "region", "owing", "eq", "neq",
];

/// **The names a claim writes**: every word of its text that is no keyword,
/// no variable, no string and none of the forms' own words.
pub fn claim_names(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_string = false;
    for piece in text.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
        if in_string {
            in_string = !piece.ends_with('"');
            continue;
        }
        if piece.starts_with('"') {
            in_string = !(piece.len() > 1 && piece.ends_with('"'));
            continue;
        }
        if piece.is_empty()
            || piece.starts_with(':')
            || piece.starts_with('?')
            || CLAIM_WORDS.contains(&piece)
        {
            continue;
        }
        out.insert(piece.to_string());
    }
    out
}

/// **Write a record's readings**, `readings.jsonl`, a line an episode.
pub fn write(record: &Record) -> Result<PathBuf, String> {
    let lines = take(record)?;
    let mut text = String::new();
    for l in &lines {
        text.push_str(&serde_json::to_string(l).expect("a reading is JSON"));
        text.push('\n');
    }
    let path = record.dir.join(READINGS);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_claims_names_are_its_words_but_the_forms() {
        let names = super::claim_names(
            "(query :goal (sits ?who First) :expect (or (model (sits Ann First)) (model (sits \"a b\" Bob))))",
        );
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(names, ["Ann", "Bob", "First", "sits"]);
    }
}
