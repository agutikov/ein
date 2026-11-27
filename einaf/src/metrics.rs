//! **The metrics of a record**, `einaf-metrics/1`: each a function of the
//! record's files and of nothing else ([`evaluate`]), so that two
//! evaluations of one record are the same bytes, and a number that cannot be
//! traced to a record is in no table.
//!
//! **Every metric is defined once**, in [`DEFINITIONS`], by its name, its
//! layer and what it counts, and is present in every evaluation in that
//! order: a count of nothing is 0, and a metric that cannot be taken on a
//! record is `n/a` with the reason, never 0. A metric carries its value, its
//! numerator and its denominator where it is a share of something.
//!
//! **The layers** are the research plan's four and two of the record's own:
//! `census`, what the record holds; **`h1`**, the final task: the answer read
//! for what it states ([`stated`], the rule `stated/1`), exact match and
//! containment beside it, detection of the two classes with no single
//! answer, the gold claim, and the outcomes by the gold class; **`h2`**,
//! formalization: parse, load, acceptance, and the seven outcomes, the
//! flagged in a column of its own; **`h4`**, the system: calls, tokens, the
//! walls, the kernel's work, the kernel's own cost by replay, and the cost of
//! an answer right; **`certified`**, each reading of *certified* and both
//! conditional probabilities under each ([`crate::readings`]); and
//! `stand-in`, the stand-in reader's verdicts, kept beside the rule that
//! replaces it. H3 and faithfulness are the stage's second part.
//!
//! **A share of `h1`, `h2` and `certified` is per family, and its aggregate a
//! macro-average over families** (`average: "macro"`): the value is the mean
//! of the families' shares, and the numerator and the denominator stay the
//! counts over the record, so that the claim is about families and not about
//! the largest one. The families' shares are the metric's `by`, keyed
//! `family=NAME`; a conditional probability is also keyed by each field of
//! the shape (`class=`, `writer=`, `owes=`, `universe=`).
//!
//! **Each episode's scores** are kept beside the metrics (`episodes`): the
//! answer's case, the rule's verdict and the stand-in's, the class the rule
//! says and each reading's, which is what a table of a development set is
//! read from.

pub mod stated;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::answer::Case;
use crate::kernel::{Feedback, Part};
use crate::model::Stop;
use crate::readings::ReadingLine;
use crate::record::Record;
use crate::record::identity;

/// The schema of `metrics.json`.
pub const SCHEMA: &str = "einaf-metrics/1";

/// **A metric's definition.**
#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: &'static str,
    /// `census`, `h1`, `h2`, `h4`, `certified`, `stand-in`.
    pub layer: &'static str,
    /// What it counts, in a sentence.
    pub what: &'static str,
    /// Whether it is a wall clock: a table shows none taken on battery.
    pub wall: bool,
}

const fn def(name: &'static str, layer: &'static str, what: &'static str) -> Definition {
    Definition {
        name,
        layer,
        what,
        wall: false,
    }
}

const fn wall(name: &'static str, layer: &'static str, what: &'static str) -> Definition {
    Definition {
        name,
        layer,
        what,
        wall: true,
    }
}

/// The three readings of *certified*, by name ([`crate::readings::THREE`]).
pub const READINGS: [&str; 3] = ["single", "maximal", "described"];

/// The three gold classes.
pub const CLASSES: [&str; 3] = ["one", "ambiguous", "unsatisfiable"];

/// **Every metric, in the order an evaluation and a table list them.**
pub const DEFINITIONS: &[Definition] = &[
    // The record.
    def(
        "episodes",
        "census",
        "episodes recorded, an instance under a seed",
    ),
    def("instances", "census", "the instances of the split"),
    def(
        "gold.answers",
        "census",
        "instances whose plan gives a gold the rule reads: values, claims, or a class with a fixed text",
    ),
    def(
        "programs.complete",
        "census",
        "episodes that assembled a complete program, of the episodes",
    ),
    def(
        "answer.lines",
        "census",
        "answers that are the program's lines, of the episodes",
    ),
    def(
        "answer.several",
        "census",
        "answers that are the undetermined text, two classes or more",
    ),
    def(
        "answer.no-row",
        "census",
        "answers that are the undetermined text, a class with no row",
    ),
    def(
        "answer.inconsistent",
        "census",
        "answers that are the contradiction's text",
    ),
    def(
        "answer.incomplete",
        "census",
        "episodes with no answer: the program is incomplete",
    ),
    def(
        "answer.not-decided",
        "census",
        "episodes with no answer: not decided",
    ),
    def(
        "answer.flagged",
        "census",
        "episodes with no answer: the program is not monotone",
    ),
    def(
        "answer.invalid",
        "census",
        "episodes with no answer: the program was refused, or none written",
    ),
    def(
        "answer.no-query",
        "census",
        "episodes with no answer: no answer query",
    ),
    def(
        "answer.given",
        "census",
        "episodes whose printed text is an answer",
    ),
    def(
        "record.dirty",
        "census",
        "1 where the record is not the code of its commit",
    ),
    def(
        "record.replayed",
        "census",
        "1 where the calls were answered by recorded calls",
    ),
    def(
        "record.on-battery",
        "census",
        "1 where the run was on battery",
    ),
    // H1, the final task.
    def(
        "h1.accuracy",
        "h1",
        "THE SCORE: answers right by stated/1, each gold value stated in its place and no other there, of the episodes with a gold",
    ),
    def("h1.wrong", "h1", "answers wrong by stated/1"),
    def(
        "h1.no-answer",
        "h1",
        "episodes whose printed text is no answer, counted apart",
    ),
    def(
        "h1.accuracy.incomplete-unsatisfiable",
        "h1",
        "the score under the rule's other value: an incomplete program's answer read as the unsatisfiable text",
    ),
    def(
        "h1.exact-match",
        "h1",
        "answers whose tokens are the gold sentence's, of the episodes with a gold sentence",
    ),
    def(
        "h1.containment",
        "h1",
        "answers of one line holding the gold sentence as a run of whole tokens and no other name of the domain, of the episodes with a gold sentence",
    ),
    def(
        "h1.accuracy.one",
        "h1",
        "the score on the instances whose gold class is one",
    ),
    def(
        "h1.ambiguity.precision",
        "h1",
        "answers that are the undetermined text whose gold class is ambiguous, of those answers",
    ),
    def(
        "h1.ambiguity.recall",
        "h1",
        "the same, of the episodes whose gold class is ambiguous",
    ),
    def(
        "h1.contradiction.precision",
        "h1",
        "answers that are the contradiction's text whose gold class is unsatisfiable, of those answers",
    ),
    def(
        "h1.contradiction.recall",
        "h1",
        "the same, of the episodes whose gold class is unsatisfiable",
    ),
    def(
        "h1.right-for-its-reason",
        "h1",
        "answers right with nothing of the contract's check on the answer's path: a slot, filled when the check says what that path is",
    ),
    def(
        "h1.claim.held",
        "h1",
        "final programs the gold claim holds of, the kernel checking it, of the episodes whose instance carries one",
    ),
    def(
        "h1.claim.refuted",
        "h1",
        "final programs the gold claim is refuted of",
    ),
    def(
        "h1.claim.not-comparable",
        "h1",
        "final programs that do not name what the gold claim names: neither held nor refuted",
    ),
    def(
        "h1.claim.not-decided",
        "h1",
        "final programs the gold claim could not be checked of: refused, flagged, a question not decided",
    ),
    def(
        "h1.claim-rule.held-right",
        "h1",
        "the claim held and the answer right: the two instruments agree",
    ),
    def(
        "h1.claim-rule.held-wrong",
        "h1",
        "the claim held and the answer not right: a disagreement, read by hand",
    ),
    def(
        "h1.claim-rule.refuted-right",
        "h1",
        "the claim refuted and the answer right: a disagreement, read by hand",
    ),
    def(
        "h1.claim-rule.refuted-wrong",
        "h1",
        "the claim refuted and the answer not right",
    ),
    def(
        "h1.outcome.one.invalid",
        "h1",
        "final programs refused, of the episodes whose gold class is one",
    ),
    def(
        "h1.outcome.one.flagged",
        "h1",
        "final programs flagged, of the class one",
    ),
    def(
        "h1.outcome.one.not-decided",
        "h1",
        "final programs not decided, of the class one",
    ),
    def(
        "h1.outcome.one.inconsistent",
        "h1",
        "final programs inconsistent, of the class one",
    ),
    def(
        "h1.outcome.one.incomplete",
        "h1",
        "final programs incomplete, of the class one",
    ),
    def(
        "h1.outcome.one.several",
        "h1",
        "final programs with several states, of the class one",
    ),
    def(
        "h1.outcome.one.one",
        "h1",
        "final programs with one state, of the class one",
    ),
    def(
        "h1.outcome.one.no-program",
        "h1",
        "episodes with no final program, of the class one",
    ),
    def(
        "h1.outcome.ambiguous.invalid",
        "h1",
        "final programs refused, of the episodes whose gold class is ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.flagged",
        "h1",
        "final programs flagged, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.not-decided",
        "h1",
        "final programs not decided, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.inconsistent",
        "h1",
        "final programs inconsistent, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.incomplete",
        "h1",
        "final programs incomplete, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.several",
        "h1",
        "final programs with several states, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.one",
        "h1",
        "final programs with one state, of the class ambiguous",
    ),
    def(
        "h1.outcome.ambiguous.no-program",
        "h1",
        "episodes with no final program, of the class ambiguous",
    ),
    def(
        "h1.outcome.unsatisfiable.invalid",
        "h1",
        "final programs refused, of the episodes whose gold class is unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.flagged",
        "h1",
        "final programs flagged, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.not-decided",
        "h1",
        "final programs not decided, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.inconsistent",
        "h1",
        "final programs inconsistent, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.incomplete",
        "h1",
        "final programs incomplete, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.several",
        "h1",
        "final programs with several states, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.one",
        "h1",
        "final programs with one state, of the class unsatisfiable",
    ),
    def(
        "h1.outcome.unsatisfiable.no-program",
        "h1",
        "episodes with no final program, of the class unsatisfiable",
    ),
    def(
        "h1.single.ambiguity.precision",
        "h1",
        "--single's word says ambiguous (Ambiguity) and the gold class is ambiguous, of the words that say it",
    ),
    def(
        "h1.single.ambiguity.recall",
        "h1",
        "the same, of the episodes whose gold class is ambiguous",
    ),
    def(
        "h1.single.contradiction.precision",
        "h1",
        "--single's word says unsatisfiable (Contradiction) and the gold class is unsatisfiable, of the words that say it",
    ),
    def(
        "h1.single.contradiction.recall",
        "h1",
        "the same, of the episodes whose gold class is unsatisfiable",
    ),
    def(
        "h1.single.differs",
        "h1",
        "episodes where the class --single's word says is not the class the answer rule says",
    ),
    def(
        "h1.maximal.ambiguity.precision",
        "h1",
        "--maximal --single's word says ambiguous and the gold class is ambiguous, of the words that say it",
    ),
    def(
        "h1.maximal.ambiguity.recall",
        "h1",
        "the same, of the episodes whose gold class is ambiguous",
    ),
    def(
        "h1.maximal.contradiction.precision",
        "h1",
        "--maximal --single's word says unsatisfiable and the gold class is unsatisfiable, of the words that say it",
    ),
    def(
        "h1.maximal.contradiction.recall",
        "h1",
        "the same, of the episodes whose gold class is unsatisfiable",
    ),
    def(
        "h1.maximal.differs",
        "h1",
        "episodes where the class the maximal line's word says is not the class the answer rule says",
    ),
    def(
        "h1.described.ambiguity.precision",
        "h1",
        "the description's k_s of two or more and the gold class ambiguous, of the descriptions that count so",
    ),
    def(
        "h1.described.ambiguity.recall",
        "h1",
        "the same, of the episodes whose gold class is ambiguous",
    ),
    def(
        "h1.described.contradiction.precision",
        "h1",
        "the description's empty R, every node dead, and the gold class unsatisfiable, of the descriptions that say so",
    ),
    def(
        "h1.described.contradiction.recall",
        "h1",
        "the same, of the episodes whose gold class is unsatisfiable",
    ),
    def(
        "h1.described.differs",
        "h1",
        "episodes where the class the description says is not the class the answer rule says",
    ),
    // H2, formalization.
    def(
        "h2.parse",
        "h2",
        "episodes whose final program is not refused at the parse, of the episodes: one with no program is not",
    ),
    def(
        "h2.load",
        "h2",
        "episodes whose final program is refused neither at the parse nor at the load",
    ),
    def(
        "h2.acceptance",
        "h2",
        "episodes whose final program is inconsistent, incomplete, several or one under --single: loaded, not flagged, decided",
    ),
    def(
        "outcome.invalid",
        "h2",
        "complete programs refused, under --single over all of R, of the episodes",
    ),
    def(
        "outcome.flagged",
        "h2",
        "complete programs the static check flags, under --single: THE FLAGGED COLUMN",
    ),
    def(
        "outcome.not-decided",
        "h2",
        "complete programs a bound stopped, under --single",
    ),
    def(
        "outcome.inconsistent",
        "h2",
        "complete programs whose R is empty and every node dead, under --single",
    ),
    def(
        "outcome.incomplete",
        "h2",
        "complete programs whose R is empty and a node owes, under --single",
    ),
    def(
        "outcome.several",
        "h2",
        "complete programs with two states or more, under --single",
    ),
    def(
        "outcome.one",
        "h2",
        "complete programs with one state, under --single",
    ),
    def(
        "outcome.no-program",
        "h2",
        "episodes with no complete program",
    ),
    // H4, the system.
    def("calls", "h4", "calls of the model"),
    def(
        "calls.failed",
        "h4",
        "calls that came back a failure, of the calls",
    ),
    def(
        "tokens.prompt",
        "h4",
        "the prompts' tokens, summed over the calls that came back",
    ),
    def(
        "tokens.generated",
        "h4",
        "the generated tokens, the thinking's included, summed",
    ),
    def("tokens.thinking", "h4", "the thinking's tokens, summed"),
    def(
        "stop.end-of-turn",
        "h4",
        "generations the model ended, of the calls that came back",
    ),
    def(
        "stop.max-tokens",
        "h4",
        "generations the budget of a call ended",
    ),
    def(
        "stop.context-full",
        "h4",
        "generations a full context ended",
    ),
    def("stop.loop", "h4", "generations the stop on a loop ended"),
    wall(
        "wall.model",
        "h4",
        "seconds the model took, its prompts' evaluation and its generation, summed",
    ),
    wall(
        "wall.kernel.load",
        "h4",
        "seconds EinAf's clock took around the kernel's loads during the run, one a call",
    ),
    wall(
        "wall.kernel.ask",
        "h4",
        "seconds EinAf's clock took around the kernel's questions during the run",
    ),
    def(
        "kernel.questions",
        "h4",
        "questions asked of the kernel during the run",
    ),
    def(
        "kernel.faults",
        "h4",
        "questions at which the kernel faulted",
    ),
    def(
        "kernel.saturations",
        "h4",
        "saturations, summed over the questions that report them",
    ),
    def(
        "kernel.facts",
        "h4",
        "facts beyond root, summed over the questions that report them",
    ),
    def(
        "kernel.layers",
        "h4",
        "route 1's completed layers, summed over the questions that report them",
    ),
    def(
        "kernel.replay.questions",
        "h4",
        "questions replayed in a process that holds no model, the run's and the readings'",
    ),
    wall(
        "kernel.replay.load",
        "h4",
        "seconds of the replay's loads, summed",
    ),
    wall(
        "kernel.replay.ask",
        "h4",
        "seconds of the replay's questions, summed",
    ),
    def(
        "kernel.replay.peak-kib",
        "h4",
        "the largest peak resident memory of a replay's process, in KiB",
    ),
    def(
        "cost.tokens-per-right",
        "h4",
        "generated tokens over the answers right by stated/1",
    ),
    def(
        "cost.calls-per-right",
        "h4",
        "calls of the model over the answers right",
    ),
    def(
        "cost.saturations-per-right",
        "h4",
        "the kernel's saturations over the answers right; never added to the tokens",
    ),
    // Certified, under each reading.
    def(
        "certified.single",
        "certified",
        "final programs certified under --single over all of R: Solution",
    ),
    def(
        "certified.single.not-decided",
        "certified",
        "final programs a bound stopped before --single decided",
    ),
    def(
        "certified.single.p-correct",
        "certified",
        "P(answer right | certified under --single)",
    ),
    def(
        "certified.single.p-faithful",
        "certified",
        "P(program faithful | certified under --single)",
    ),
    def(
        "certified.maximal",
        "certified",
        "final programs certified under --maximal --single: Solution over the maximal line",
    ),
    def(
        "certified.maximal.not-decided",
        "certified",
        "final programs a bound stopped before --maximal --single decided",
    ),
    def(
        "certified.maximal.p-correct",
        "certified",
        "P(answer right | certified under --maximal --single)",
    ),
    def(
        "certified.maximal.p-faithful",
        "certified",
        "P(program faithful | certified under --maximal --single)",
    ),
    def(
        "certified.described",
        "certified",
        "final programs certified under a description: k_s = 1 and the run exhausted",
    ),
    def(
        "certified.described.not-decided",
        "certified",
        "final programs a bound stopped before the description decided",
    ),
    def(
        "certified.described.p-correct",
        "certified",
        "P(answer right | certified under a description)",
    ),
    def(
        "certified.described.p-faithful",
        "certified",
        "P(program faithful | certified under a description)",
    ),
    def(
        "certified.flagged",
        "certified",
        "final programs not monotone: certified under no reading, in neither numerator",
    ),
    def(
        "certified.disagree",
        "certified",
        "final programs two of whose readings decided over one part of R and disagree: a wrong answer of the kernel's",
    ),
    // The stand-in reader, beside the rule.
    def(
        "stand-in.right",
        "stand-in",
        "answers the stand-in reader reads right, of the episodes with a gold answer",
    ),
    def(
        "stand-in.wrong",
        "stand-in",
        "answers the stand-in reader reads wrong",
    ),
    def(
        "stand-in.no-answer",
        "stand-in",
        "episodes whose printed text is no answer",
    ),
    def(
        "stand-in.agrees",
        "stand-in",
        "episodes the stand-in and stated/1 give one verdict, of the episodes both read",
    ),
];

/// **`metrics.json`**.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Metrics {
    /// [`SCHEMA`].
    pub schema: String,
    /// The record's id and its `config.json`'s digest.
    pub record: String,
    pub config_sha256: String,
    /// The build of EinAf that evaluated it: a derived file names its own
    /// commit.
    pub evaluated_by: Evaluator,
    /// The rule each reading of a record was taken under, by its name.
    pub rules: BTreeMap<String, String>,
    pub metrics: Vec<Metric>,
    /// Each episode's scores, in the record's order.
    #[serde(default)]
    pub episodes: Vec<EpisodeScore>,
}

/// Which EinAf evaluated a record, or took a derived file of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evaluator {
    pub commit: Option<String>,
    pub dirty: bool,
}

/// **One metric of one record.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub layer: String,
    /// The value: a count, a share, a ratio, or seconds; `null` where it is
    /// `n/a`.
    pub value: Option<serde_json::Value>,
    /// What was counted, and over what, where it is a share: the counts over
    /// the record, also where the value is a macro-average.
    pub numerator: Option<u64>,
    pub denominator: Option<u64>,
    /// Why it cannot be taken on this record; `null` where it is taken.
    pub na: Option<String>,
    /// A wall clock.
    #[serde(default)]
    pub wall: bool,
    /// `macro` where the value is the mean of the families' shares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average: Option<String>,
    /// The share in each family, and for a conditional probability in each
    /// value of each field of the shape: `family=word`, `writer=blind`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by: BTreeMap<String, Cell>,
}

/// A share in one part of a record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub value: Option<serde_json::Value>,
    pub numerator: u64,
    pub denominator: u64,
}

/// **One episode's scores.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpisodeScore {
    pub episode: String,
    pub instance: String,
    /// The plan's family, `none` where it names none.
    pub family: String,
    /// The gold class.
    pub class: Option<String>,
    /// The complete program's outcome under `--single` over all of R;
    /// `null` where there is none.
    pub outcome: Option<String>,
    pub parsed: bool,
    pub loaded: bool,
    /// The answer's case, and the text scored.
    pub case: String,
    pub answer: String,
    /// The class the answer rule says: `one` (the program's lines),
    /// `ambiguous`, `unsatisfiable`; `null` where the text is no answer.
    pub said: Option<String>,
    /// stated/1's verdict, why, and how the values were found; `null`
    /// where the instance has no gold the rule reads.
    pub verdict: Option<String>,
    pub why: Option<String>,
    pub read: Option<String>,
    /// stated/1's verdict where an incomplete program's answer is the
    /// unsatisfiable text.
    pub verdict_incomplete_unsatisfiable: Option<String>,
    /// The stand-in's verdict, where the plan gives a gold short answer.
    pub stand_in: Option<String>,
    pub exact: Option<bool>,
    pub contains: Option<bool>,
    /// The class each reading says, or `not-decided`, `flagged`,
    /// `invalid`; `null` where no readings were taken.
    pub single: Option<String>,
    pub maximal: Option<String>,
    pub described: Option<String>,
    /// The readings it is certified under.
    pub certified: Vec<String>,
    /// The gold claim's verdict.
    pub claim: Option<String>,
    /// The shape's keys, as the conditional probabilities are keyed.
    pub shape: Vec<String>,
}

impl Metrics {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("metrics are JSON") + "\n"
    }

    /// The metric of a name.
    pub fn get(&self, name: &str) -> Option<&Metric> {
        self.metrics.iter().find(|m| m.name == name)
    }
}

/// A share counted by part: the record's counts, each family's, and each
/// shape's.
#[derive(Clone, Default)]
struct Grouped {
    n: u64,
    d: u64,
    families: BTreeMap<String, (u64, u64)>,
    shapes: BTreeMap<String, (u64, u64)>,
}

/// What a definition's metric came to on a record.
#[derive(Clone)]
enum Value {
    Count(u64),
    /// A share or a ratio over the record, with no part.
    Share(u64, u64),
    /// A share by family, its value the families' macro-average.
    Grouped(Grouped),
    Seconds(f64),
    NotApplicable(String),
}

/// **Evaluate a record**: every metric of [`DEFINITIONS`], from the record's
/// files alone.
pub fn evaluate(record: &Record) -> Metrics {
    let scores = score(record);
    let values = values(record, &scores);
    let metrics = DEFINITIONS
        .iter()
        .map(|d| {
            let v = values
                .get(d.name)
                .cloned()
                .unwrap_or_else(|| Value::NotApplicable("not computed".to_string()));
            metric(d, v)
        })
        .collect();
    let build = identity::build();
    Metrics {
        schema: SCHEMA.to_string(),
        record: record.config.id.clone(),
        config_sha256: record.config_sha256.clone(),
        evaluated_by: Evaluator {
            dirty: build.commit.is_none() || !build.dirty.is_empty(),
            commit: build.commit,
        },
        rules: BTreeMap::from([
            (
                "answer".to_string(),
                format!(
                    "{}: each gold value stated in its place and no other there; a program's values read off its rows, a free text's by recognition (einaf::metrics::stated)",
                    stated::RULE
                ),
            ),
            (
                "answer-rule".to_string(),
                "the table of einaf::answer::read: one class with a row over a complete set is the program's lines; two classes, or one with no row, the undetermined text; inconsistent the contradiction's text; incomplete, not decided, flagged, invalid no answer; a class with several rows its lines, a line a row".to_string(),
            ),
            (
                "aggregate".to_string(),
                "a share of h1, h2 and certified is the macro-average of its families' shares; numerator and denominator are the record's counts".to_string(),
            ),
            (
                "certified".to_string(),
                "each reading reported, none selected: single, --single's Solution; maximal, --maximal --single's Solution; described, k_s = 1 and the run exhausted; a flagged program under none".to_string(),
            ),
            (
                "stand-in".to_string(),
                "einaf::answer::score against the plan's gold short answer, kept beside the rule".to_string(),
            ),
        ]),
        metrics,
        episodes: scores.into_iter().map(|s| s.public).collect(),
    }
}

fn metric(d: &Definition, v: Value) -> Metric {
    let mut m = Metric {
        name: d.name.to_string(),
        layer: d.layer.to_string(),
        value: None,
        numerator: None,
        denominator: None,
        na: None,
        wall: d.wall,
        average: None,
        by: BTreeMap::new(),
    };
    match v {
        Value::Count(n) => {
            m.value = Some(n.into());
            m.numerator = Some(n);
        }
        Value::Share(n, d) => {
            m.numerator = Some(n);
            m.denominator = Some(d);
            if d == 0 {
                m.na = Some("nothing to count it over".to_string());
            } else {
                m.value = Some(serde_json::json!(round(n as f64 / d as f64)));
            }
        }
        Value::Grouped(g) => {
            m.numerator = Some(g.n);
            m.denominator = Some(g.d);
            m.average = Some("macro".to_string());
            let shares: Vec<f64> = g
                .families
                .values()
                .filter(|(_, d)| *d > 0)
                .map(|&(n, d)| n as f64 / d as f64)
                .collect();
            if shares.is_empty() {
                m.na = Some("nothing to count it over".to_string());
            } else {
                m.value = Some(serde_json::json!(round(
                    shares.iter().sum::<f64>() / shares.len() as f64
                )));
            }
            let cell = |(n, d): (u64, u64)| Cell {
                value: (d > 0).then(|| serde_json::json!(round(n as f64 / d as f64))),
                numerator: n,
                denominator: d,
            };
            for (k, &nd) in &g.families {
                m.by.insert(format!("family={k}"), cell(nd));
            }
            for (k, &nd) in &g.shapes {
                m.by.insert(k.clone(), cell(nd));
            }
        }
        Value::Seconds(s) => m.value = Some(serde_json::json!(round(s))),
        Value::NotApplicable(why) => m.na = Some(why),
    }
    m
}

/// Four decimals: what a share and a time are written to, so that one
/// record's evaluation is one text.
fn round(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

/// An episode's scores, with what the metrics read beside the public part.
struct Scored {
    public: EpisodeScore,
    /// Whether the instance has a gold the rule reads, and a gold sentence.
    gold: bool,
    sentence: bool,
    right: bool,
    right_incomplete: bool,
    no_answer: bool,
    /// The instance carries a gold claim.
    claim_given: bool,
    reading: Option<ReadingLine>,
}

/// The kinds of a refusal at the parse.
const PARSE_KINDS: [&str; 3] = ["parse", "not-ascii", "nesting-limit"];

/// The universe's size as a shape's value: none hypothesised, up to the
/// cube's default limit, past it.
fn universe(n: usize) -> &'static str {
    match n {
        0 => "0",
        1..=16 => "1-16",
        _ => "17+",
    }
}

/// **Each episode scored**, from its answer, its instance's gold, its
/// complete program's object under `--single` and its readings.
fn score(r: &Record) -> Vec<Scored> {
    let single: BTreeMap<&str, &Feedback> = r
        .kernel
        .iter()
        .filter(|k| k.step == "complete" && k.feedback.asked.ask == "single")
        .filter(|k| k.feedback.asked.which == Part::All)
        .map(|k| (k.episode.as_str(), &k.feedback))
        .collect();
    r.answers
        .iter()
        .map(|a| {
            let inst = r.instance(&a.instance);
            let gold = inst.and_then(|i| stated::gold_of(&i.gold));
            let f = single.get(a.episode.as_str()).copied();
            let outcome = f.and_then(|f| f.outcome_over(Part::All)).map(|o| o.outcome);
            let refused_kinds: Vec<&str> = f
                .map(|f| {
                    f.diagnostics
                        .iter()
                        .filter(|d| d.severity == "error")
                        .map(|d| d.kind.as_str())
                        .collect()
                })
                .unwrap_or_default();
            let invalid = outcome == Some(crate::kernel::Outcome::Invalid);
            let parsed =
                f.is_some() && !(invalid && refused_kinds.iter().any(|k| PARSE_KINDS.contains(k)));
            let loaded = f.is_some() && !invalid;
            let said = match a.answer.case {
                Case::Lines => Some("one"),
                Case::Several | Case::NoRow => Some("ambiguous"),
                Case::Inconsistent => Some("unsatisfiable"),
                _ => None,
            };
            let v = gold.as_ref().map(|g| stated::read(&a.answer, g));
            // The rule's other value: an incomplete program's answer is the
            // unsatisfiable text.
            let v_inc = gold.as_ref().map(|g| {
                if a.answer.case == Case::Incomplete {
                    let mut alt = a.answer.clone();
                    alt.case = Case::Inconsistent;
                    alt.fixed = Some(crate::answer::CONTRADICT.to_string());
                    stated::read(&alt, g).verdict
                } else {
                    v.as_ref().map(|v| v.verdict.clone()).unwrap_or_default()
                }
            });
            let text = a.answer.text();
            let sentence = gold.as_ref().and_then(|g| g.sentence.clone());
            let exact = sentence
                .as_ref()
                .map(|s| a.answer.case.is_answer() && stated::exact(&text, s));
            let contains = match (&gold, &sentence) {
                (Some(g), Some(_)) => Some(a.answer.case.is_answer() && stated::contains(&text, g)),
                _ => None,
            };
            let stand_in = inst
                .and_then(|i| i.gold.answer.as_deref())
                .map(|g| crate::answer::score(&a.answer, g).verdict);
            let reading = r
                .readings
                .as_ref()
                .and_then(|rs| rs.iter().find(|x| x.episode == a.episode))
                .cloned();
            let word = |x: &Option<crate::readings::Reading>| -> Option<String> {
                let x = x.as_ref()?;
                Some(match (x.outcome, &x.class) {
                    (_, Some(c)) => c.clone(),
                    (Some(o), None) => serde_json::to_value(o)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_string))
                        .unwrap_or_default(),
                    (None, None) => "fault".to_string(),
                })
            };
            let (single_c, maximal_c, described_c, certified) = match &reading {
                Some(x) => (
                    word(&x.single).or_else(|| Some("no-program".to_string())),
                    word(&x.maximal).or_else(|| Some("no-program".to_string())),
                    word(&x.described).or_else(|| Some("no-program".to_string())),
                    READINGS
                        .iter()
                        .zip([&x.single, &x.maximal, &x.described])
                        .filter(|(_, r)| r.as_ref().is_some_and(|r| r.certified) && !x.flagged)
                        .map(|(n, _)| n.to_string())
                        .collect(),
                ),
                None => (None, None, None, Vec::new()),
            };
            let mut shape = Vec::new();
            if let Some(c) = inst.and_then(|i| i.gold.class.as_deref()) {
                shape.push(format!("class={c}"));
            }
            if let Some(x) = &reading {
                if let Some(w) = &x.shape.writer {
                    shape.push(format!("writer={w}"));
                }
                if let Some(o) = x.shape.owes {
                    shape.push(format!("owes={}", if o { "yes" } else { "no" }));
                }
                if let Some(n) = x.shape.candidates {
                    shape.push(format!("universe={}", universe(n)));
                }
            }
            Scored {
                gold: gold.is_some(),
                sentence: sentence.is_some(),
                right: v.as_ref().is_some_and(|v| v.verdict == "right"),
                right_incomplete: v_inc.as_deref() == Some("right"),
                no_answer: !a.answer.case.is_answer(),
                claim_given: inst.is_some_and(|i| i.gold.claim.is_some()),
                public: EpisodeScore {
                    episode: a.episode.clone(),
                    instance: a.instance.clone(),
                    family: inst
                        .and_then(|i| i.family.clone())
                        .unwrap_or_else(|| "none".to_string()),
                    class: inst.and_then(|i| i.gold.class.clone()),
                    outcome: outcome.and_then(|o| {
                        serde_json::to_value(o)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_string))
                    }),
                    parsed,
                    loaded,
                    case: a.answer.case.word().to_string(),
                    answer: text,
                    said: said.map(str::to_string),
                    verdict: v.as_ref().map(|v| v.verdict.clone()),
                    why: v.as_ref().map(|v| v.why.clone()),
                    read: v.as_ref().map(|v| v.read.clone()),
                    verdict_incomplete_unsatisfiable: v_inc,
                    stand_in,
                    exact,
                    contains,
                    single: single_c,
                    maximal: maximal_c,
                    described: described_c,
                    certified,
                    claim: reading.as_ref().map(|x| x.claim.verdict.clone()),
                    shape,
                },
                reading,
            }
        })
        .collect()
}

/// A share over the episodes `over` admits, hit where `hit` holds, by
/// family; and by shape where `shapes`.
fn grouped(
    s: &[Scored],
    over: impl Fn(&Scored) -> bool,
    hit: impl Fn(&Scored) -> bool,
    shapes: bool,
) -> Value {
    let mut g = Grouped::default();
    for x in s.iter().filter(|x| over(x)) {
        let h = hit(x) as u64;
        g.n += h;
        g.d += 1;
        let f = g.families.entry(x.public.family.clone()).or_default();
        f.0 += h;
        f.1 += 1;
        if shapes {
            for k in &x.public.shape {
                let e = g.shapes.entry(k.clone()).or_default();
                e.0 += h;
                e.1 += 1;
            }
        }
    }
    // A family the record holds and the share counts nothing of is listed,
    // with nothing to count it over.
    for x in s {
        g.families.entry(x.public.family.clone()).or_default();
    }
    Value::Grouped(g)
}

fn us(x: u64) -> f64 {
    x as f64 / 1_000_000.0
}

/// Every metric's value on a record, by name.
fn values(r: &Record, s: &[Scored]) -> BTreeMap<&'static str, Value> {
    let mut m: BTreeMap<&'static str, Value> = BTreeMap::new();
    let na = |why: &str| Value::NotApplicable(why.to_string());
    let episodes = r.answers.len() as u64;

    // The record.
    m.insert("episodes", Value::Count(episodes));
    m.insert("instances", Value::Count(r.instances.len() as u64));
    let golds = r
        .instances
        .iter()
        .filter(|i| stated::gold_of(&i.gold).is_some())
        .count() as u64;
    m.insert("gold.answers", Value::Count(golds));
    let complete = s.iter().filter(|x| x.public.outcome.is_some()).count() as u64;
    m.insert("programs.complete", Value::Share(complete, episodes));
    for (name, case) in [
        ("answer.lines", "lines"),
        ("answer.several", "several"),
        ("answer.no-row", "no-row"),
        ("answer.inconsistent", "inconsistent"),
        ("answer.incomplete", "incomplete"),
        ("answer.not-decided", "not-decided"),
        ("answer.flagged", "flagged"),
        ("answer.invalid", "invalid"),
        ("answer.no-query", "no-query"),
    ] {
        let n = r.answers.iter().filter(|a| a.case == case).count() as u64;
        m.insert(name, Value::Share(n, episodes));
    }
    m.insert(
        "answer.given",
        Value::Share(s.iter().filter(|x| !x.no_answer).count() as u64, episodes),
    );
    let replayed = r.config.model.answered_by.starts_with("replay");
    m.insert(
        "record.dirty",
        Value::Count(r.config.repository.dirty as u64),
    );
    m.insert("record.replayed", Value::Count(replayed as u64));
    m.insert(
        "record.on-battery",
        Value::Count(r.machine.on_battery() as u64),
    );

    // H1.
    let no_gold = "no instance has a gold the rule reads";
    let any_gold = s.iter().any(|x| x.gold);
    let g = |x: &Scored| x.gold;
    if any_gold {
        m.insert("h1.accuracy", grouped(s, g, |x| x.right, false));
        m.insert(
            "h1.wrong",
            grouped(
                s,
                g,
                |x| x.public.verdict.as_deref() == Some("wrong"),
                false,
            ),
        );
        m.insert("h1.no-answer", grouped(s, g, |x| x.no_answer, false));
        m.insert(
            "h1.accuracy.incomplete-unsatisfiable",
            grouped(s, g, |x| x.right_incomplete, false),
        );
    } else {
        for n in [
            "h1.accuracy",
            "h1.wrong",
            "h1.no-answer",
            "h1.accuracy.incomplete-unsatisfiable",
        ] {
            m.insert(n, na(no_gold));
        }
    }
    if s.iter().any(|x| x.sentence) {
        m.insert(
            "h1.exact-match",
            grouped(s, |x| x.sentence, |x| x.public.exact == Some(true), false),
        );
        m.insert(
            "h1.containment",
            grouped(
                s,
                |x| x.sentence,
                |x| x.public.contains == Some(true),
                false,
            ),
        );
    } else {
        m.insert("h1.exact-match", na("no instance has a gold sentence"));
        m.insert("h1.containment", na("no instance has a gold sentence"));
    }
    let class = |x: &Scored, c: &str| x.public.class.as_deref() == Some(c);
    m.insert(
        "h1.accuracy.one",
        if s.iter().any(|x| class(x, "one") && x.gold) {
            grouped(s, |x| class(x, "one") && x.gold, |x| x.right, false)
        } else {
            na("no instance of the class one has a gold the rule reads")
        },
    );
    let has_class = s.iter().any(|x| x.public.class.is_some());
    let detect = |m: &mut BTreeMap<&'static str, Value>,
                  p: &'static str,
                  rc: &'static str,
                  said: &dyn Fn(&Scored) -> Option<String>,
                  word: &str,
                  gold: &str| {
        if !has_class {
            m.insert(p, na("no instance has a gold class"));
            m.insert(rc, na("no instance has a gold class"));
            return;
        }
        let over = |x: &Scored| x.public.class.is_some();
        m.insert(
            p,
            grouped(
                s,
                |x| over(x) && said(x).as_deref() == Some(word),
                |x| class(x, gold),
                false,
            ),
        );
        m.insert(
            rc,
            grouped(
                s,
                |x| class(x, gold),
                |x| said(x).as_deref() == Some(word),
                false,
            ),
        );
    };
    let rule_said = |x: &Scored| x.public.said.clone();
    detect(
        &mut m,
        "h1.ambiguity.precision",
        "h1.ambiguity.recall",
        &rule_said,
        "ambiguous",
        "ambiguous",
    );
    detect(
        &mut m,
        "h1.contradiction.precision",
        "h1.contradiction.recall",
        &rule_said,
        "unsatisfiable",
        "unsatisfiable",
    );
    m.insert(
        "h1.right-for-its-reason",
        na("a slot: the count needs the contract's check to say which findings are on the answer's path"),
    );

    // The gold claim.
    let readings_taken = r.readings.is_some();
    let no_readings = "the record has no readings.jsonl: einaf readings writes it";
    let claimed = |x: &Scored| x.claim_given && x.reading.is_some();
    let with_claim = s.iter().any(claimed);
    for (name, verdicts) in [
        ("h1.claim.held", &["held"][..]),
        ("h1.claim.refuted", &["refuted"][..]),
        ("h1.claim.not-comparable", &["not-comparable"][..]),
        ("h1.claim.not-decided", &["not-decided", "not-taken"][..]),
    ] {
        m.insert(
            name,
            if !readings_taken {
                na(no_readings)
            } else if !with_claim {
                na("no instance carries a gold claim")
            } else {
                grouped(
                    s,
                    claimed,
                    |x| {
                        x.public
                            .claim
                            .as_deref()
                            .is_some_and(|c| verdicts.contains(&c))
                    },
                    false,
                )
            },
        );
    }
    for (name, claim, right) in [
        ("h1.claim-rule.held-right", "held", true),
        ("h1.claim-rule.held-wrong", "held", false),
        ("h1.claim-rule.refuted-right", "refuted", true),
        ("h1.claim-rule.refuted-wrong", "refuted", false),
    ] {
        m.insert(
            name,
            if !readings_taken {
                na(no_readings)
            } else if !with_claim {
                na("no instance carries a gold claim")
            } else {
                Value::Count(
                    s.iter()
                        .filter(|x| {
                            x.public.claim.as_deref() == Some(claim) && x.right == right && x.gold
                        })
                        .count() as u64,
                )
            },
        );
    }

    // The outcomes by the gold class.
    for c in CLASSES {
        for o in [
            "invalid",
            "flagged",
            "not-decided",
            "inconsistent",
            "incomplete",
            "several",
            "one",
            "no-program",
        ] {
            let name = DEFINITIONS
                .iter()
                .find(|d| d.name == format!("h1.outcome.{c}.{o}"))
                .expect("a cell of the outcomes by class is defined")
                .name;
            m.insert(
                name,
                if s.iter().any(|x| class(x, c)) {
                    grouped(
                        s,
                        |x| class(x, c),
                        |x| x.public.outcome.as_deref().unwrap_or("no-program") == o,
                        false,
                    )
                } else {
                    na("no instance of the class")
                },
            );
        }
    }

    // Each reading's word, as a class, beside the rule's.
    for rd in READINGS {
        let at = |x: &Scored| -> Option<String> {
            match rd {
                "single" => x.public.single.clone(),
                "maximal" => x.public.maximal.clone(),
                _ => x.public.described.clone(),
            }
        };
        let names = |part: &str| -> &'static str {
            DEFINITIONS
                .iter()
                .find(|d| d.name == format!("h1.{rd}.{part}"))
                .expect("a reading's detection is defined")
                .name
        };
        if !readings_taken {
            for p in [
                "ambiguity.precision",
                "ambiguity.recall",
                "contradiction.precision",
                "contradiction.recall",
                "differs",
            ] {
                m.insert(names(p), na(no_readings));
            }
            continue;
        }
        detect(
            &mut m,
            names("ambiguity.precision"),
            names("ambiguity.recall"),
            &at,
            "ambiguous",
            "ambiguous",
        );
        detect(
            &mut m,
            names("contradiction.precision"),
            names("contradiction.recall"),
            &at,
            "unsatisfiable",
            "unsatisfiable",
        );
        let as_class = |w: Option<String>| match w.as_deref() {
            Some("one" | "ambiguous" | "unsatisfiable") => w,
            _ => None,
        };
        m.insert(
            names("differs"),
            grouped(
                s,
                |x| x.reading.is_some(),
                |x| as_class(at(x)) != x.public.said,
                false,
            ),
        );
    }

    // H2.
    m.insert("h2.parse", grouped(s, |_| true, |x| x.public.parsed, false));
    m.insert("h2.load", grouped(s, |_| true, |x| x.public.loaded, false));
    m.insert(
        "h2.acceptance",
        grouped(
            s,
            |_| true,
            |x| {
                matches!(
                    x.public.outcome.as_deref(),
                    Some("inconsistent" | "incomplete" | "several" | "one")
                )
            },
            false,
        ),
    );
    for (name, word) in [
        ("outcome.invalid", "invalid"),
        ("outcome.flagged", "flagged"),
        ("outcome.not-decided", "not-decided"),
        ("outcome.inconsistent", "inconsistent"),
        ("outcome.incomplete", "incomplete"),
        ("outcome.several", "several"),
        ("outcome.one", "one"),
    ] {
        m.insert(
            name,
            grouped(
                s,
                |_| true,
                |x| x.public.outcome.as_deref() == Some(word),
                false,
            ),
        );
    }
    m.insert(
        "outcome.no-program",
        grouped(s, |_| true, |x| x.public.outcome.is_none(), false),
    );

    // H4.
    let calls = r.calls.len() as u64;
    let back: Vec<_> = r
        .calls
        .iter()
        .filter_map(|c| c.generation.as_ref())
        .collect();
    m.insert("calls", Value::Count(calls));
    m.insert(
        "calls.failed",
        Value::Share(
            r.calls.iter().filter(|c| c.failure.is_some()).count() as u64,
            calls,
        ),
    );
    let sum = |f: &dyn Fn(&crate::model::Generation) -> u64| back.iter().map(|g| f(g)).sum::<u64>();
    let generated = sum(&|g| g.envelope.generation.count() as u64);
    m.insert(
        "tokens.prompt",
        Value::Count(sum(&|g| g.envelope.prompt.tokens as u64)),
    );
    m.insert("tokens.generated", Value::Count(generated));
    m.insert(
        "tokens.thinking",
        Value::Count(sum(&|g| g.envelope.generation.thinking as u64)),
    );
    let n_back = back.len() as u64;
    for (name, stop) in [
        ("stop.end-of-turn", Stop::EndOfTurn),
        ("stop.max-tokens", Stop::MaxTokens),
        ("stop.context-full", Stop::ContextFull),
        ("stop.loop", Stop::Loop),
    ] {
        let n = back
            .iter()
            .filter(|g| g.envelope.generation.stop == stop)
            .count() as u64;
        m.insert(name, Value::Share(n, n_back));
    }
    m.insert(
        "wall.model",
        if replayed {
            na("the calls were replayed: their times are the recorded run's, on a machine this record does not describe")
        } else {
            Value::Seconds(
                back.iter()
                    .map(|g| g.envelope.generation.prompt_ms + g.envelope.generation.generation_ms)
                    .sum::<f64>()
                    / 1_000.0,
            )
        },
    );
    // A call's objects share its load: once a call, a call being an
    // episode's step.
    let mut loads: BTreeMap<(&str, &str), u64> = BTreeMap::new();
    for k in &r.kernel {
        loads.insert(
            (k.episode.as_str(), k.step.as_str()),
            k.feedback.work.load_us,
        );
    }
    m.insert("wall.kernel.load", Value::Seconds(us(loads.values().sum())));
    m.insert(
        "wall.kernel.ask",
        Value::Seconds(us(r.kernel.iter().map(|k| k.feedback.work.ask_us).sum())),
    );
    m.insert("kernel.questions", Value::Count(r.kernel.len() as u64));
    m.insert(
        "kernel.faults",
        Value::Count(
            r.kernel
                .iter()
                .filter(|k| k.feedback.fault.is_some())
                .count() as u64,
        ),
    );
    let saturations: u64 = r
        .kernel
        .iter()
        .filter_map(|k| k.feedback.work.saturations)
        .sum();
    m.insert("kernel.saturations", Value::Count(saturations));
    m.insert(
        "kernel.facts",
        Value::Count(r.kernel.iter().filter_map(|k| k.feedback.work.facts).sum()),
    );
    m.insert(
        "kernel.layers",
        Value::Count(r.kernel.iter().filter_map(|k| k.feedback.work.layers).sum()),
    );
    match &r.kernel_cost {
        Some(cost) => {
            m.insert("kernel.replay.questions", Value::Count(cost.len() as u64));
            m.insert(
                "kernel.replay.load",
                Value::Seconds(us(cost.iter().map(|c| c.load_us).sum())),
            );
            m.insert(
                "kernel.replay.ask",
                Value::Seconds(us(cost.iter().map(|c| c.ask_us).sum())),
            );
            m.insert(
                "kernel.replay.peak-kib",
                match cost.iter().filter_map(|c| c.peak_kib).max() {
                    Some(p) => Value::Count(p),
                    None => na("no replay's process said its peak"),
                },
            );
        }
        None => {
            for n in [
                "kernel.replay.questions",
                "kernel.replay.load",
                "kernel.replay.ask",
                "kernel.replay.peak-kib",
            ] {
                m.insert(
                    n,
                    na("the record has no kernel_cost.jsonl: einaf kernel-cost writes it"),
                );
            }
        }
    }
    let right = s.iter().filter(|x| x.right).count() as u64;
    for (name, over) in [
        ("cost.tokens-per-right", generated),
        ("cost.calls-per-right", calls),
        ("cost.saturations-per-right", saturations),
    ] {
        m.insert(
            name,
            if !any_gold {
                na(no_gold)
            } else if right == 0 {
                na("no answer is right: nothing to divide by")
            } else {
                Value::Share(over, right)
            },
        );
    }

    // Certified.
    for rd in READINGS {
        let names = |part: &str| -> &'static str {
            DEFINITIONS
                .iter()
                .find(|d| {
                    d.name
                        == if part.is_empty() {
                            format!("certified.{rd}")
                        } else {
                            format!("certified.{rd}.{part}")
                        }
                })
                .expect("a reading's metric is defined")
                .name
        };
        if !readings_taken {
            for p in ["", "not-decided", "p-correct", "p-faithful"] {
                m.insert(names(p), na(no_readings));
            }
            continue;
        }
        let reading = |x: &Scored| -> Option<crate::readings::Reading> {
            let y = x.reading.as_ref()?;
            match rd {
                "single" => y.single.clone(),
                "maximal" => y.maximal.clone(),
                _ => y.described.clone(),
            }
        };
        let certified = |x: &Scored| x.public.certified.iter().any(|c| c == rd);
        m.insert(
            names(""),
            grouped(s, |x| x.reading.is_some(), certified, false),
        );
        m.insert(
            names("not-decided"),
            grouped(
                s,
                |x| x.reading.is_some(),
                |x| {
                    reading(x)
                        .is_some_and(|r| r.outcome == Some(crate::kernel::Outcome::NotDecided))
                },
                false,
            ),
        );
        m.insert(
            names("p-correct"),
            if any_gold {
                grouped(s, |x| certified(x) && x.gold, |x| x.right, true)
            } else {
                na(no_gold)
            },
        );
        m.insert(
            names("p-faithful"),
            na("faithfulness is not measured yet: its events are the loop's"),
        );
    }
    if readings_taken {
        m.insert(
            "certified.flagged",
            grouped(
                s,
                |x| x.reading.is_some(),
                |x| x.reading.as_ref().is_some_and(|y| y.flagged),
                false,
            ),
        );
        m.insert(
            "certified.disagree",
            Value::Count(
                s.iter()
                    .filter(|x| x.reading.as_ref().is_some_and(|y| !y.disagree.is_empty()))
                    .count() as u64,
            ),
        );
    } else {
        m.insert("certified.flagged", na(no_readings));
        m.insert("certified.disagree", na(no_readings));
    }

    // The stand-in.
    let stand_ins = s.iter().filter(|x| x.public.stand_in.is_some()).count() as u64;
    for (name, verdict) in [
        ("stand-in.right", "right"),
        ("stand-in.wrong", "wrong"),
        ("stand-in.no-answer", "no-answer"),
    ] {
        m.insert(
            name,
            if stand_ins == 0 {
                na("the plan gives no gold short answer")
            } else {
                Value::Share(
                    s.iter()
                        .filter(|x| x.public.stand_in.as_deref() == Some(verdict))
                        .count() as u64,
                    stand_ins,
                )
            },
        );
    }
    let both: Vec<&Scored> = s
        .iter()
        .filter(|x| x.public.stand_in.is_some() && x.public.verdict.is_some())
        .collect();
    m.insert(
        "stand-in.agrees",
        if both.is_empty() {
            na("no episode is read by both")
        } else {
            Value::Share(
                both.iter()
                    .filter(|x| x.public.stand_in == x.public.verdict)
                    .count() as u64,
                both.len() as u64,
            )
        },
    );
    m
}
