//! **The plan of an experiment**, `einaf-plan/1`: what is to be run, written
//! before the run and committed. The arm and its fields, the formalization's
//! options, the seeds, the model by name (and by its file's digest where the
//! plan pins one), what answers the calls, the split, and the instances, each
//! a text, its answer line and its gold answer.
//!
//! **An arm's name is derived from its fields and checked** ([`arm_of`]): a
//! plan whose `arm` is not what its arrangement, strategy, level and thinking
//! make it is refused, and so is an arm this EinAf cannot run yet.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::formalize::Options;
use crate::prompts;

use super::{PLAN_SCHEMA, digest};

/// **What an experiment runs.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// [`PLAN_SCHEMA`].
    pub schema: String,
    /// `exp-NNNN`, set when it is registered.
    #[serde(default)]
    pub id: Option<String>,
    /// A line: what is run.
    pub title: String,
    /// **What the record is evidence for**, written before the run.
    pub evidence_for: String,
    /// **The reading each outcome has**, a sentence each, written before the
    /// run.
    pub readings: Vec<String>,
    /// `B0` to `B6`, as [`arm_of`] derives it.
    pub arm: String,
    /// A condition beside the arm's own, named: `null` in a main arm.
    #[serde(default)]
    pub variant: Option<String>,
    /// `filter`, `tool` or `none` (the model alone).
    pub arrangement: String,
    /// The feedback level, `F0` to `F8`; `null` where nothing is fed back.
    pub level: Option<String>,
    /// `one-shot`, `repair` or `regenerate`; `none` for the model alone.
    pub strategy: String,
    /// Whether the model thinks before it answers.
    pub thinking: bool,
    /// The formalization: the one shot's options, a directory of modules
    /// given, the formatters.
    pub formalization: Formalization,
    /// One episode an instance a seed.
    pub seeds: Vec<u32>,
    pub model: ModelPlan,
    /// What answers the calls: `model`, the model's file given to `einaf
    /// run`; `replay`, each instance's recorded calls, a request by the
    /// call whose digest is its own; or `replay-in-order`, the same calls in
    /// their order, whatever the requests are (`crate::model::replay::InOrder`):
    /// a record made under prompts that have changed since, its generations
    /// read as they were and judged as today's kernel judges them.
    pub runtime: String,
    pub benchmark: BenchmarkPlan,
    pub instances: Vec<InstancePlan>,
}

/// The formalization's settings, as `einaf from-text` takes them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Formalization {
    pub options: Options,
    /// A directory of modules given beside the library, from the
    /// repository's root; `null` in a main arm.
    #[serde(default)]
    pub module_dir: Option<String>,
    /// The answer's formatters on.
    #[serde(default = "yes")]
    pub format: bool,
}

fn yes() -> bool {
    true
}

/// The model a plan names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPlan {
    /// A name for people: `qwen3.5:4b`. The file's digest is what names it.
    pub name: String,
    /// The file's `sha256:`, where the plan pins it: a run whose calls come
    /// back from another file is abandoned.
    #[serde(default)]
    pub file_sha256: Option<String>,
}

/// The benchmark and the split the instances are drawn from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenchmarkPlan {
    /// The benchmark's version; `null` before there is one.
    #[serde(default)]
    pub version: Option<String>,
    /// The split's name: `dev`, `val`, `test`, or a name of the plan's own.
    pub split: String,
    /// **Why this run opens `test`**: the split `test` is read only by a plan
    /// that gives a reason here.
    #[serde(default)]
    pub opens_test: Option<String>,
}

/// One instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstancePlan {
    /// Its name, unique in the plan: a folder of `programs/`.
    pub id: String,
    /// The text's file, from the repository's root.
    pub text: String,
    /// `sha256:` of the text, filled when the plan is registered: the run
    /// holds the file to it.
    #[serde(default)]
    pub text_sha256: Option<String>,
    /// `zebra`, `word` or `generic`.
    pub answer_line: String,
    pub gold: Gold,
    /// Its family, where the plan says one.
    #[serde(default)]
    pub family: Option<String>,
    /// Under a replay runtime, the recorded calls that answer its
    /// requests, from the repository's root.
    #[serde(default)]
    pub replay: Option<String>,
}

/// The gold of an instance, as far as the plan has one. Every field but the
/// first two is left out where it is `null`, so that a plan written before
/// it was added reads and writes as it did.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gold {
    /// The gold short answer as the stand-in reader reads it
    /// (`crate::answer::score`): `@undetermined`, `@contradiction`, or
    /// claims separated by `|`. Where [`Gold::values`] is `null`, the answer's
    /// comparison reads its claims as values (`crate::metrics::stated`).
    #[serde(default)]
    pub answer: Option<String>,
    /// `one`, `ambiguous` or `unsatisfiable`.
    #[serde(default)]
    pub class: Option<String>,
    /// **The gold sentence**: what the canonical program prints, through its
    /// answer query's `:goal-text`; on an instance of no single answer, the
    /// fixed text of its class. What *exact match* and *containment* compare.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentence: Option<String>,
    /// **The values the gold sentence binds**, each by what it is bound to:
    /// what an answer is scored on (`crate::metrics::stated`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<Binding>>,
    /// **The instance's answer domain**: the names a question of *who* or
    /// *which* ranges over, where the instance has one: another of them in
    /// a value's place makes the answer wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<Vec<String>>,
    /// **The gold claim**: a `(query :goal … :expect …)` form, Ein's text,
    /// put to an arm's final program and checked by the kernel
    /// (`crate::readings`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
}

/// **A value the gold sentence binds, and what it binds it to.**
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    /// The words that name its place, case aside: `drinks water`, `Bob`;
    /// empty where the question asks for this one value.
    pub of: String,
    /// The value, as the gold sentence states it: `Norwegian`, `3`.
    pub value: String,
}

/// **The arm a plan's fields make**: B0 the model alone, thinking off; B1
/// the model alone, thinking; B2 the filter, one shot; B3, B4 and B5 the
/// filter repairing at F0, F2 and F8; B6 the tool. `None` where the fields
/// make none of the seven.
pub fn arm_of(
    arrangement: &str,
    strategy: &str,
    level: Option<&str>,
    thinking: bool,
) -> Option<&'static str> {
    match (arrangement, strategy, level, thinking) {
        ("none", "none", None, false) => Some("B0"),
        ("none", "none", None, true) => Some("B1"),
        ("filter", "one-shot", None, false) => Some("B2"),
        ("filter", "repair", Some("F0"), false) => Some("B3"),
        ("filter", "repair", Some("F2"), false) => Some("B4"),
        ("filter", "repair", Some("F8"), false) => Some("B5"),
        ("tool", "tool", Some(_), true) => Some("B6"),
        _ => None,
    }
}

/// The arms this EinAf runs: the one shot. The loop, the tool and the model
/// alone are arms of their own, run when they are built.
pub const RUNNABLE: [&str; 1] = ["B2"];

impl Plan {
    /// **The plan's own checks**: its schema, its arm against its fields
    /// and among those that run, the runtime, at least one seed and one
    /// instance, each instance's name unique and a folder's name, its answer
    /// line known, a replay file under a `replay` runtime, and the split
    /// `test` opened only with a reason.
    pub fn check(&self) -> Result<(), String> {
        if self.schema != PLAN_SCHEMA {
            return Err(format!("a plan is {PLAN_SCHEMA}, not {}", self.schema));
        }
        let derived = arm_of(
            &self.arrangement,
            &self.strategy,
            self.level.as_deref(),
            self.thinking,
        );
        if derived != Some(self.arm.as_str()) {
            return Err(format!(
                "the arm is {}, and its fields (arrangement {}, strategy {}, level {}, thinking {}) make {}",
                self.arm,
                self.arrangement,
                self.strategy,
                self.level.as_deref().unwrap_or("none"),
                self.thinking,
                derived.unwrap_or("no arm")
            ));
        }
        if !RUNNABLE.contains(&self.arm.as_str()) {
            return Err(format!(
                "this EinAf runs the arms {} and not {}: the loop, the tool and the model alone are built apart",
                RUNNABLE.join(", "),
                self.arm
            ));
        }
        if !matches!(
            self.runtime.as_str(),
            "model" | "replay" | "replay-in-order"
        ) {
            return Err(format!(
                "the runtime is model, replay or replay-in-order, not {}",
                self.runtime
            ));
        }
        if self.seeds.is_empty() {
            return Err("a plan runs one seed or more".to_string());
        }
        if self.instances.is_empty() {
            return Err("a plan runs one instance or more".to_string());
        }
        if self.title.trim().is_empty() || self.evidence_for.trim().is_empty() {
            return Err("a plan says what it runs (title) and what its record is evidence for (evidence_for)".to_string());
        }
        if self.readings.is_empty() {
            return Err(
                "a plan states the reading each outcome has (readings), before the run".to_string(),
            );
        }
        let mut seen = BTreeSet::new();
        for i in &self.instances {
            let name_ok = !i.id.is_empty()
                && i.id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
                && !i.id.starts_with('.');
            if !name_ok {
                return Err(format!(
                    "instance {:?}: a name of letters, digits, '-', '_' and '.'",
                    i.id
                ));
            }
            if !seen.insert(i.id.as_str()) {
                return Err(format!("instance {} is named twice", i.id));
            }
            if prompts::answer_line(&i.answer_line).is_none() {
                return Err(format!(
                    "instance {}: the answer line {} is none of EinAf's",
                    i.id, i.answer_line
                ));
            }
            if self.runtime != "model" && i.replay.is_none() {
                return Err(format!(
                    "instance {}: a replay runtime names each instance's recorded calls",
                    i.id
                ));
            }
            if let Some(c) = &i.gold.class
                && !matches!(c.as_str(), "one" | "ambiguous" | "unsatisfiable")
            {
                return Err(format!(
                    "instance {}: a gold class is one, ambiguous or unsatisfiable, not {c}",
                    i.id
                ));
            }
            if let Some(values) = &i.gold.values
                && (values.is_empty() || values.iter().any(|b| b.value.trim().is_empty()))
            {
                return Err(format!(
                    "instance {}: the gold's values are one value or more, none empty",
                    i.id
                ));
            }
        }
        if self.benchmark.split == "test" && self.benchmark.opens_test.is_none() {
            return Err(
                "the split test is read only by a plan that says why it opens it (benchmark.opens_test)"
                    .to_string(),
            );
        }
        Ok(())
    }

    /// Fill each instance's text digest from its file as it stands; a text
    /// that cannot be read is an error.
    pub fn fill_digests(&mut self) -> Result<(), String> {
        for i in &mut self.instances {
            let bytes = std::fs::read(&i.text).map_err(|e| format!("{}: {e}", i.text))?;
            i.text_sha256 = Some(digest(&bytes));
        }
        Ok(())
    }

    /// **The pre-registration**, the experiment's `README.md`: what the
    /// record is evidence for and the reading each outcome has, then the
    /// plan in a table. Written when the plan is registered, before the run.
    pub fn preregistration(&self, id: &str, date: &str) -> String {
        let mut s = format!("# {id} — {}\n\n", self.title);
        s.push_str(&format!(
            "**Registered** {date}, before its run, by `einaf register`; the plan is [`plan.json`](plan.json). \
             The record is written by `einaf run {id}` under `out/`, which git ignores.\n\n"
        ));
        s.push_str("## What the record is evidence for\n\n");
        s.push_str(self.evidence_for.trim());
        s.push_str("\n\n## The reading each outcome has\n\n");
        for r in &self.readings {
            s.push_str(&format!("- {}\n", r.trim()));
        }
        s.push_str("\n## The plan\n\n| | |\n|---|---|\n");
        let o = &self.formalization.options;
        let rows = [
            ("arm", self.arm.clone()),
            (
                "variant",
                self.variant.clone().unwrap_or_else(|| "none".to_string()),
            ),
            (
                "arrangement, strategy, level",
                format!(
                    "{}, {}, {}",
                    self.arrangement,
                    self.strategy,
                    self.level.as_deref().unwrap_or("none")
                ),
            ),
            ("thinking", self.thinking.to_string()),
            (
                "the model",
                match &self.model.file_sha256 {
                    Some(d) => format!("{} (`{d}`)", self.model.name),
                    None => self.model.name.clone(),
                },
            ),
            ("calls answered by", self.runtime.clone()),
            (
                "formalization",
                format!(
                    "mode {}, grammar {}, catalogue {}, {} generated tokens a call, a clock of {} s a kernel call, cut {}{}{}",
                    serde_plain(&o.mode),
                    if o.grammar { "on" } else { "off" },
                    serde_plain(&o.catalogue),
                    o.max_tokens,
                    o.clock_s,
                    serde_plain(&o.cut),
                    if o.loop_stop.is_some() {
                        ", the stop on a loop"
                    } else {
                        ""
                    },
                    o.comment_lines
                        .map(|n| format!(", {n} comment lines in a row"))
                        .unwrap_or_default()
                ),
            ),
            (
                "modules given",
                self.formalization
                    .module_dir
                    .clone()
                    .unwrap_or_else(|| "none".to_string()),
            ),
            (
                "seeds",
                self.seeds
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            (
                "split",
                format!(
                    "{}{}",
                    self.benchmark.split,
                    self.benchmark
                        .opens_test
                        .as_ref()
                        .map(|w| format!(" (opens test: {w})"))
                        .unwrap_or_default()
                ),
            ),
            ("instances", self.instances.len().to_string()),
        ];
        for (k, v) in rows {
            s.push_str(&format!("| {k} | {v} |\n"));
        }
        s.push_str("\n| instance | text | answer line | gold |\n|---|---|---|---|\n");
        for i in &self.instances {
            s.push_str(&format!(
                "| {} | `{}` | {} | {} |\n",
                i.id,
                i.text,
                i.answer_line,
                i.gold.answer.as_deref().unwrap_or("none")
            ));
        }
        s
    }
}

/// A unit enum's JSON name, as the plan writes it.
fn serde_plain<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}
