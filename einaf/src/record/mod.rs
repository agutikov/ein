//! **The experiment record**: one run of an arm over a set of instances, as
//! one directory, so that every number a table shows is a function of a
//! record and names what it came from.
//!
//! **An experiment is registered before it runs** ([`register`]): its plan
//! (`plan.json`, [`plan::Plan`]) and its pre-registration (`README.md`, what
//! the record is evidence for and the reading each outcome has) are written
//! under `einaf/experiments/exp-NNNN/`, and its line is added to the index,
//! `einaf/experiments/README.md`, which allocates the id. Those are the
//! experiment's inputs, and are committed. **The record is what the run
//! writes** ([`run::run`]), under the experiment's `out/`, which git ignores:
//! it is written again by running the plan again, with the model or from a
//! recording, and is kept on the host that ran it.
//!
//! **A record is written once.** `einaf run` refuses an experiment whose
//! `out/` exists, and writes the *taken* files once: [`CONFIG`] (what was run,
//! `einaf-record/1`, [`config::Config`]), [`MACHINE`], [`INSTANCES`],
//! [`GENERATIONS`], [`PROGRAMS`], [`KERNEL`], [`ANSWERS`] and [`EPISODES`].
//! A *derived* file is a function of the taken ones and is written only by
//! the command that owns it, which names its own commit in it: [`READINGS`],
//! by `einaf readings` ([`crate::readings`]), which `einaf run` takes at its
//! end; [`KERNEL_COST`], by `einaf kernel-cost` ([`crate::kernel_cost`]);
//! and [`METRICS`], by `einaf evaluate` ([`crate::metrics`]). A table is
//! `einaf report`'s, from records alone ([`report`]).
//!
//! [The experiment record](../../../docs/einaf/11-record.md) is this module's
//! page: the layout file by file, the plan, the config key by key, the
//! commands.

pub mod config;
/// **The repository's state as git says it**: the commit, the code trees'
/// objects, and the paths the working tree changes, read by one function
/// that the build script includes and `einaf run` calls.
pub mod git;
pub mod identity;
pub mod index;
pub mod machine;
pub mod plan;
pub mod read;
pub mod report;
pub mod run;

use std::path::{Path, PathBuf};

pub use config::Config;
pub use plan::Plan;
pub use read::Record;

/// `config.json`'s schema: what was run. The number moves when a field is
/// removed or renamed, or changes its meaning; a field added that a reader
/// may lack keeps it.
pub const RECORD_SCHEMA: &str = "einaf-record/1";
/// `plan.json`'s schema: what is to be run.
pub const PLAN_SCHEMA: &str = "einaf-plan/1";
/// `machine.json`'s schema.
pub const MACHINE_SCHEMA: &str = "einaf-machine/1";
/// A line of `instances.jsonl`.
pub const INSTANCE_SCHEMA: &str = "einaf-instance/1";
/// A line of `kernel.jsonl`: a feedback object and whose question it was.
pub const KERNEL_LINE_SCHEMA: &str = "einaf-kernel-line/1";
/// A line of `answers.jsonl`.
pub const ANSWER_LINE_SCHEMA: &str = "einaf-answer-line/1";
/// A line of `episodes.jsonl`: an episode whole.
pub const EPISODE_SCHEMA: &str = "einaf-episode/1";

/// What was run.
pub const CONFIG: &str = "config.json";
/// The machine as the run found it.
pub const MACHINE: &str = "machine.json";
/// The instances, a line each, texts and gold answers whole.
pub const INSTANCES: &str = "instances.jsonl";
/// Every call of the model, a line each: the call whole, or slim.
pub const GENERATIONS: &str = "generations.jsonl";
/// Every program the model's calls made, as assembled.
pub const PROGRAMS: &str = "programs";
/// Every question asked of the kernel, a feedback object a line.
pub const KERNEL: &str = "kernel.jsonl";
/// The answer of each episode.
pub const ANSWERS: &str = "answers.jsonl";
/// Each episode whole: the one shot's run, its steps, its questions and its
/// answer.
pub const EPISODES: &str = "episodes.jsonl";
/// Derived: the readings of *certified* and the gold claim's verdict, by
/// `einaf readings` ([`crate::readings`]).
pub const READINGS: &str = "readings.jsonl";
/// Derived: the kernel's own wall and peak memory, by replay, by `einaf
/// kernel-cost` ([`crate::kernel_cost`]).
pub const KERNEL_COST: &str = "kernel_cost.jsonl";
/// Derived: the metrics, by `einaf evaluate`.
pub const METRICS: &str = "metrics.json";

/// The experiment's plan, committed.
pub const PLAN: &str = "plan.json";
/// The experiment's pre-registration, committed; and the index, the folder's
/// own `README.md`.
pub const README: &str = "README.md";
/// The record, under the experiment's folder: what git ignores.
pub const OUT: &str = "out";

/// The experiments' folder from the repository's root.
pub const EXPERIMENTS: &str = "einaf/experiments";

/// **Where an experiment's record is**: `DIR/out` for an experiment's
/// folder (it holds `plan.json`), else `DIR` itself.
pub fn record_dir(dir: &Path) -> PathBuf {
    if dir.join(PLAN).is_file() {
        dir.join(OUT)
    } else {
        dir.to_path_buf()
    }
}

/// An experiment's id: `exp-` and four digits or more, in order.
pub fn id_of(n: u32) -> String {
    format!("exp-{n:04}")
}

/// The number of an id, where it is one.
pub fn number_of(id: &str) -> Option<u32> {
    let digits = id.strip_prefix("exp-")?;
    if digits.len() < 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// **Register an experiment**: allocate the next id under `experiments`,
/// write its `plan.json` and its pre-registration, and add its line to the
/// index. `plan` is checked first ([`plan::Plan::check`]), and each text's
/// digest is filled from the file as it stands, which `einaf run` holds the
/// text to. Returns the id.
pub fn register(experiments: &Path, mut plan: Plan, date: &str) -> Result<String, String> {
    plan.check()?;
    plan.fill_digests()?;
    let n = index::next_number(experiments)?;
    let id = id_of(n);
    plan.id = Some(id.clone());
    let dir = experiments.join(&id);
    if dir.exists() {
        return Err(format!("{} exists: an id is never reused", dir.display()));
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let json = serde_json::to_string_pretty(&plan).expect("a plan is JSON") + "\n";
    std::fs::write(dir.join(PLAN), json).map_err(|e| format!("{}: {e}", dir.display()))?;
    std::fs::write(dir.join(README), plan.preregistration(&id, date))
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    index::add(experiments, &id, &plan, date)?;
    Ok(id)
}

/// **The plan an experiment was registered with**, as its `plan.json` holds
/// it.
pub fn plan_of(experiments: &Path, id: &str) -> Result<Plan, String> {
    let path = experiments.join(id).join(PLAN);
    let text = std::fs::read_to_string(&path)
        .map_err(|_| format!("{id} is not registered: there is no {}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// SHA-256 of `bytes`, as a record names a digest.
pub fn digest(bytes: &[u8]) -> String {
    crate::model::sha256_hex(bytes)
}
