//! **The metrics of a record**, `einaf-metrics/1`: each a function of the
//! record's taken files and of nothing else ([`evaluate`]), so that two
//! evaluations of one record are the same bytes, and a number that cannot be
//! traced to a record is in no table.
//!
//! **Every metric is defined once**, in [`DEFINITIONS`], by its name, its
//! layer and what it counts, and is present in every evaluation in that
//! order: a count of nothing is 0, and a metric that cannot be taken on a
//! record is `n/a` with the reason, never 0. A metric carries its value, its
//! numerator and its denominator where it is a share of something.
//!
//! **What is defined so far is the record's census**: episodes, calls,
//! tokens and stops, the kernel's questions and work, the complete program's
//! outcome under `--single` and the answer's case; and **the stand-in
//! reader's verdicts** (`crate::answer::score` against the plan's gold short
//! answer), which the one shot's numbers were read with and which the
//! answer's comparison replaces. The rule a metric was read under is named
//! in [`Metrics::rules`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::kernel::Part;
use crate::model::Stop;
use crate::record::Record;
use crate::record::identity;

/// The schema of `metrics.json`.
pub const SCHEMA: &str = "einaf-metrics/1";

/// **A metric's definition.**
#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: &'static str,
    /// `census`, `stand-in`, and the layers the answer's comparison adds.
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

/// **Every metric, in the order an evaluation and a table list them.**
pub const DEFINITIONS: [Definition; 42] = [
    def(
        "episodes",
        "census",
        "episodes recorded, an instance under a seed",
    ),
    def("instances", "census", "the instances of the split"),
    def("calls", "census", "calls of the model"),
    def(
        "calls.failed",
        "census",
        "calls that came back a failure, of the calls",
    ),
    def(
        "tokens.prompt",
        "census",
        "the prompts' tokens, summed over the calls that came back",
    ),
    def(
        "tokens.generated",
        "census",
        "the generated tokens, the thinking's included, summed",
    ),
    def("tokens.thinking", "census", "the thinking's tokens, summed"),
    def(
        "stop.end-of-turn",
        "census",
        "generations the model ended, of the calls that came back",
    ),
    def(
        "stop.max-tokens",
        "census",
        "generations the budget of a call ended",
    ),
    def(
        "stop.context-full",
        "census",
        "generations a full context ended",
    ),
    def(
        "stop.loop",
        "census",
        "generations the stop on a loop ended",
    ),
    Definition {
        name: "wall.model",
        layer: "census",
        what: "seconds the model took, its prompts' evaluation and its generation, summed",
        wall: true,
    },
    def(
        "kernel.questions",
        "census",
        "questions asked of the kernel",
    ),
    def(
        "kernel.faults",
        "census",
        "questions at which the kernel faulted",
    ),
    def(
        "kernel.saturations",
        "census",
        "saturations, summed over the questions that report them",
    ),
    def(
        "kernel.facts",
        "census",
        "facts beyond root, summed over the questions that report them",
    ),
    def(
        "programs.complete",
        "census",
        "episodes that assembled a complete program, of the episodes",
    ),
    def(
        "outcome.invalid",
        "census",
        "complete programs refused, under --single over all of R, of the episodes",
    ),
    def(
        "outcome.flagged",
        "census",
        "complete programs the static check flags, under --single",
    ),
    def(
        "outcome.not-decided",
        "census",
        "complete programs a bound stopped, under --single",
    ),
    def(
        "outcome.inconsistent",
        "census",
        "complete programs whose R is empty and every node dead, under --single",
    ),
    def(
        "outcome.incomplete",
        "census",
        "complete programs whose R is empty and a node owes, under --single",
    ),
    def(
        "outcome.several",
        "census",
        "complete programs with two states or more, under --single",
    ),
    def(
        "outcome.one",
        "census",
        "complete programs with one state, under --single",
    ),
    def(
        "outcome.no-program",
        "census",
        "episodes with no complete program",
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
        "gold.answers",
        "census",
        "instances whose plan gives a gold short answer",
    ),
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
}

/// Which EinAf evaluated a record.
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
    /// The value: a count, a share, or seconds; `null` where it is `n/a`.
    pub value: Option<serde_json::Value>,
    /// What was counted, and over what, where it is a share.
    pub numerator: Option<u64>,
    pub denominator: Option<u64>,
    /// Why it cannot be taken on this record; `null` where it is taken.
    pub na: Option<String>,
    /// A wall clock.
    #[serde(default)]
    pub wall: bool,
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

/// What a definition's metric came to on a record.
#[derive(Clone)]
enum Value {
    Count(u64),
    Share(u64, u64),
    Seconds(f64),
    NotApplicable(String),
}

/// **Evaluate a record**: every metric of [`DEFINITIONS`], from the record's
/// files alone.
pub fn evaluate(record: &Record) -> Metrics {
    let values = census(record);
    let metrics = DEFINITIONS
        .iter()
        .map(|d| {
            let v = values
                .get(d.name)
                .cloned()
                .unwrap_or_else(|| Value::NotApplicable("not computed".to_string()));
            let (value, numerator, denominator, na) = match v {
                Value::Count(n) => (Some(n.into()), Some(n), None, None),
                Value::Share(n, d) if d == 0 => (
                    None,
                    Some(n),
                    Some(d),
                    Some("nothing to count it over".to_string()),
                ),
                Value::Share(n, d) => (
                    Some(serde_json::json!(round(n as f64 / d as f64))),
                    Some(n),
                    Some(d),
                    None,
                ),
                Value::Seconds(s) => (Some(serde_json::json!(round(s))), None, None, None),
                Value::NotApplicable(why) => (None, None, None, Some(why)),
            };
            Metric {
                name: d.name.to_string(),
                layer: d.layer.to_string(),
                value,
                numerator,
                denominator,
                na,
                wall: d.wall,
            }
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
        rules: BTreeMap::from([(
            "answer".to_string(),
            "stand-in: einaf::answer::score against the plan's gold short answer".to_string(),
        )]),
        metrics,
    }
}

/// Four decimals: what a share and a time are written to, so that one
/// record's evaluation is one text.
fn round(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

/// The record's census and the stand-in's verdicts, by name.
fn census(r: &Record) -> BTreeMap<&'static str, Value> {
    let mut m: BTreeMap<&'static str, Value> = BTreeMap::new();
    let episodes = r.answers.len() as u64;
    m.insert("episodes", Value::Count(episodes));
    m.insert("instances", Value::Count(r.instances.len() as u64));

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
    m.insert(
        "tokens.prompt",
        Value::Count(sum(&|g| g.envelope.prompt.tokens as u64)),
    );
    m.insert(
        "tokens.generated",
        Value::Count(sum(&|g| g.envelope.generation.count() as u64)),
    );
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
    let replayed = r.config.model.answered_by.starts_with("replay");
    m.insert(
        "wall.model",
        if replayed {
            Value::NotApplicable(
                "the calls were replayed: their times are the recorded run's, on a machine this record does not describe"
                    .to_string(),
            )
        } else {
            Value::Seconds(
                back.iter()
                    .map(|g| g.envelope.generation.prompt_ms + g.envelope.generation.generation_ms)
                    .sum::<f64>()
                    / 1_000.0,
            )
        },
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
    m.insert(
        "kernel.saturations",
        Value::Count(
            r.kernel
                .iter()
                .filter_map(|k| k.feedback.work.saturations)
                .sum(),
        ),
    );
    m.insert(
        "kernel.facts",
        Value::Count(r.kernel.iter().filter_map(|k| k.feedback.work.facts).sum()),
    );

    // The complete program of each episode, under --single over all of R.
    let single: BTreeMap<&str, &crate::kernel::Feedback> = r
        .kernel
        .iter()
        .filter(|k| k.step == "complete" && k.feedback.asked.ask == "single")
        .filter(|k| k.feedback.asked.which == Part::All)
        .map(|k| (k.episode.as_str(), &k.feedback))
        .collect();
    let complete = r
        .answers
        .iter()
        .filter(|a| {
            r.kernel
                .iter()
                .any(|k| k.episode == a.episode && k.step == "complete")
        })
        .count() as u64;
    m.insert("programs.complete", Value::Share(complete, episodes));
    for (name, word) in [
        ("outcome.invalid", "invalid"),
        ("outcome.flagged", "flagged"),
        ("outcome.not-decided", "not-decided"),
        ("outcome.inconsistent", "inconsistent"),
        ("outcome.incomplete", "incomplete"),
        ("outcome.several", "several"),
        ("outcome.one", "one"),
    ] {
        let n = r
            .answers
            .iter()
            .filter(|a| {
                single
                    .get(a.episode.as_str())
                    .and_then(|f| f.outcome_over(Part::All))
                    .and_then(|o| serde_json::to_value(o.outcome).ok())
                    .is_some_and(|v| v == word)
            })
            .count() as u64;
        m.insert(name, Value::Share(n, episodes));
    }
    m.insert(
        "outcome.no-program",
        Value::Share(episodes - complete, episodes),
    );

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
        Value::Share(
            r.answers
                .iter()
                .filter(|a| a.answer.case.is_answer())
                .count() as u64,
            episodes,
        ),
    );

    // The stand-in reader, against the plan's gold.
    let golds = r
        .instances
        .iter()
        .filter(|i| i.gold.answer.is_some())
        .count() as u64;
    m.insert("gold.answers", Value::Count(golds));
    let mut verdicts: BTreeMap<String, u64> = BTreeMap::new();
    let mut scored = 0;
    for a in &r.answers {
        let Some(gold) = r
            .instance(&a.instance)
            .and_then(|i| i.gold.answer.as_deref())
        else {
            continue;
        };
        scored += 1;
        *verdicts
            .entry(crate::answer::score(&a.answer, gold).verdict)
            .or_default() += 1;
    }
    for (name, verdict) in [
        ("stand-in.right", "right"),
        ("stand-in.wrong", "wrong"),
        ("stand-in.no-answer", "no-answer"),
    ] {
        m.insert(
            name,
            if golds == 0 {
                Value::NotApplicable("the plan gives no gold short answer".to_string())
            } else {
                Value::Share(verdicts.get(verdict).copied().unwrap_or(0), scored)
            },
        );
    }
    m.insert(
        "record.dirty",
        Value::Count(r.config.repository.dirty as u64),
    );
    m.insert("record.replayed", Value::Count(replayed as u64));
    m.insert(
        "record.on-battery",
        Value::Count(r.machine.on_battery() as u64),
    );
    m
}
