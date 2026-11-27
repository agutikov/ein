//! **What was run**, `config.json`, `einaf-record/1`: the arm and its
//! fields, the formalization, the budget, the repository, the kernel, the
//! model, the sampler, the prompts, the split, and how the calls are kept.
//! `einaf run` writes it once, when the run ends, from the plan and from
//! what the run found; **a record whose `config.json` lacks a field of
//! [`REQUIRED`] is refused**, with the field named ([`check`]), and so is a
//! schema this EinAf does not know.
//!
//! A field whose value does not apply is `null`, never left out: a missing
//! field is a broken record, a `null` one a statement.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::Sampler;

use super::RECORD_SCHEMA;
use super::identity::Repository;
use super::plan::{Formalization, Gold};

/// **Every field a record's `config.json` holds**, by its path, a parent
/// before its children: the order in which [`check`] looks for them, so that
/// the first missing is the one named.
pub const REQUIRED: [&str; 57] = [
    "schema",
    "id",
    "title",
    "plan_sha256",
    "arm",
    "variant",
    "arrangement",
    "level",
    "strategy",
    "thinking",
    "grammar",
    "formalization",
    "formalization.options",
    "formalization.module_dir",
    "budget",
    "budget.generated_tokens_per_call",
    "budget.generated_tokens",
    "budget.iterations",
    "budget.tool_calls",
    "repository",
    "repository.commit",
    "repository.code_sha256",
    "repository.dirty",
    "repository.why",
    "kernel",
    "kernel.version",
    "kernel.protocol",
    "kernel.stdlib_manifest_sha256",
    "kernel.stdlib_from",
    "kernel.stdlib_differ",
    "kernel.config",
    "kernel.questions",
    "kernel.region_budget",
    "kernel.region_limit",
    "kernel.max_steps",
    "kernel.deadline_s",
    "kernel.worker",
    "kernel.jobs",
    "kernel.allocator",
    "model",
    "model.name",
    "model.answered_by",
    "model.file_sha256",
    "model.binding",
    "model.llama_cpp",
    "model.backend",
    "model.context",
    "model.chat_template",
    "sampler",
    "sampler.chain",
    "sampler.seeds",
    "prompts",
    "benchmark",
    "benchmark.split",
    "benchmark.split_digest",
    "benchmark.opens_test",
    "calls",
];

/// **`config.json`**.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// [`RECORD_SCHEMA`].
    pub schema: String,
    pub id: String,
    pub title: String,
    /// `sha256:` of the experiment's `plan.json` as the run read it.
    pub plan_sha256: String,
    pub arm: String,
    pub variant: Option<String>,
    pub arrangement: String,
    pub level: Option<String>,
    pub strategy: String,
    pub thinking: bool,
    /// How the output is held to Ein: `steps` (a step's grammar rendered for
    /// each request), `whole` (Ein's whole grammar from its root) or `none`.
    /// Each call's envelope names the grammar it was under by its digest.
    pub grammar: String,
    pub formalization: Formalization,
    pub budget: Budget,
    pub repository: Repository,
    pub kernel: Kernel,
    pub model: Model,
    pub sampler: SamplerOf,
    /// **Every text a prompt was made from**, by its digest: each template
    /// rendered, the excerpt, the catalogue, each answer line.
    pub prompts: BTreeMap<String, String>,
    pub benchmark: Benchmark,
    /// How `generations.jsonl` keeps a call: `whole` (the request with it) or
    /// `slim` (its digest).
    pub calls: String,
}

/// **The budget** an instance is given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    /// The generated tokens of one call, the thinking included.
    pub generated_tokens_per_call: u32,
    /// The generated tokens of one instance, over its calls; `null` where
    /// only a call is bounded.
    pub generated_tokens: Option<u64>,
    /// The programs an episode may write.
    pub iterations: u32,
    /// The calls of Ein the tool may make; `null` where Ein is no tool.
    pub tool_calls: Option<u32>,
}

/// **The kernel a record names**, beside the repository's commit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kernel {
    /// Ein's version and its events' protocol, as `ein --version` prints them.
    pub version: String,
    pub protocol: String,
    /// `sha256:` of the library's manifest, as the library resolves it.
    pub stdlib_manifest_sha256: Option<String>,
    /// Which of the three places answered: `override`, `checkout` or
    /// `embedded`; and the directory.
    pub stdlib_from: String,
    #[serde(default)]
    pub stdlib_dir: String,
    /// **The files of the library that are not those its manifest lists**:
    /// empty, the digest names the files.
    pub stdlib_differ: Vec<String>,
    /// The kernel's flags at their defaults, `(config …)`'s fields. A
    /// program's own `(config …)` is in its text.
    pub config: BTreeMap<String, bool>,
    /// **The questions the arrangement asks**, as `ein solve`'s flags, by
    /// what they are asked of. The work and what is known depend on them, and
    /// each line of `kernel.jsonl` says what was asked of it.
    pub questions: Questions,
    /// `--region-budget`, `--region-limit`, `--max-steps`, and the clock of
    /// each call in seconds.
    pub region_budget: u64,
    pub region_limit: u32,
    pub max_steps: Option<u64>,
    pub deadline_s: Option<u64>,
    /// A worker process's own bounds, where a call is made in one; `null`:
    /// every call is in EinAf's process.
    pub worker: Option<serde_json::Value>,
    /// The kernel's threads.
    pub jobs: usize,
    /// The allocator of EinAf's build: a wall or a peak taken in EinAf's
    /// process is not the `ein` binary's, which links its own.
    pub allocator: String,
    /// Whether the build checks debug assertions and overflows (the `gate`
    /// profile does, `--release` does not): a time taken under them is not a
    /// release build's.
    #[serde(default)]
    pub debug_assertions: bool,
}

/// The questions of an arrangement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Questions {
    /// Asked of each step's program.
    pub each_step: Vec<String>,
    /// Asked of the complete program.
    pub complete: Vec<String>,
    /// Asked of the complete program where the answer needs it, and when.
    pub answer: Vec<String>,
}

/// **The model a record names**: the plan's name, what answered the calls,
/// and the constant part of the first call's envelope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub name: String,
    /// `model`: the model's file, loaded in EinAf's process; `replay`: each
    /// call answered by the recorded call of its request's digest;
    /// `replay-in-order`: by the recorded calls in their order. The records
    /// read are named below.
    pub answered_by: String,
    /// The recorded calls a replay read, each by its path and digest.
    #[serde(default)]
    pub replayed: Vec<Digested>,
    /// The constant part of the envelope, from the first call that came
    /// back; `null` where none did.
    pub file_sha256: Option<String>,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub size_label: Option<String>,
    #[serde(default)]
    pub quantization: Option<String>,
    pub binding: Option<String>,
    #[serde(default)]
    pub binding_version: Option<String>,
    pub llama_cpp: Option<String>,
    pub backend: Option<String>,
    #[serde(default)]
    pub device: Option<String>,
    #[serde(default)]
    pub gpu_layers: Option<u32>,
    /// The context's length in tokens.
    pub context: Option<u32>,
    /// `sha256:` of the chat template.
    pub chat_template: Option<String>,
    /// Whether every call's envelope names the same model, runtime and
    /// context as the first.
    #[serde(default)]
    pub calls_agree: bool,
}

/// A file a record read, by its path and digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Digested {
    pub path: String,
    pub sha256: String,
}

/// The sampler of the calls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SamplerOf {
    /// The chain, as the first call's envelope names it; `null` where no call
    /// came back.
    pub chain: Option<Vec<Sampler>>,
    /// The seed of each episode.
    pub seeds: Vec<u32>,
    /// The budget of one call.
    #[serde(default)]
    pub max_tokens: u32,
}

/// The split.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Benchmark {
    #[serde(default)]
    pub version: Option<String>,
    pub split: String,
    /// `sha256:` of `instances.jsonl` as written: the instances, their texts
    /// and their gold answers.
    pub split_digest: String,
    #[serde(default)]
    pub instances: usize,
    /// Why the run opens `test`; `null` for any other split.
    #[serde(default)]
    pub opens_test: Option<String>,
}

/// A line of `instances.jsonl`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instance {
    pub schema: String,
    pub id: String,
    pub family: Option<String>,
    /// The text's file, from the repository's root, its digest and the text.
    pub text_path: String,
    pub text_sha256: String,
    pub text: String,
    pub answer_line: String,
    pub answer_line_sha256: String,
    pub gold: Gold,
    /// The recorded calls that answered its requests, under a replay.
    pub replay: Option<Digested>,
}

/// **Check a `config.json`**: its schema is this EinAf's, and every field of
/// [`REQUIRED`] is there; then read it.
pub fn check(text: &str) -> Result<Config, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("config.json is no JSON: {e}"))?;
    match value.get("schema").and_then(|s| s.as_str()) {
        Some(RECORD_SCHEMA) => {}
        Some(other) => {
            return Err(format!(
                "config.json is {other}, and this EinAf reads {RECORD_SCHEMA}"
            ));
        }
        None => return Err("config.json lacks the field schema".to_string()),
    }
    for path in REQUIRED {
        let mut at = &value;
        for key in path.split('.') {
            match at.get(key) {
                Some(v) => at = v,
                None => return Err(format!("config.json lacks the field {path}")),
            }
        }
    }
    serde_json::from_value(value).map_err(|e| format!("config.json: {e}"))
}
