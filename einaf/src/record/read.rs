//! **A record, read back**: its configuration checked ([`super::config::check`]),
//! each taken file a metric reads, line by line, and the derived files a
//! metric reads where they have been written (`readings.jsonl`,
//! `kernel_cost.jsonl`): a metric over a derived file the record lacks is
//! `n/a`, naming the command that writes it. What `einaf evaluate` and
//! `einaf report` read, and nothing else: no file outside the record, no
//! call of the model or of the kernel.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::answer::Answer;
use crate::formalize::RootSummary;
use crate::kernel::Feedback;
use crate::kernel_cost::CostLine;
use crate::model::{Failure, Generation};
use crate::readings::ReadingLine;

use super::config::{self, Config, Instance};
use super::machine::Machine;
use super::{
    ANSWERS, CONFIG, EPISODES, GENERATIONS, INSTANCES, KERNEL, KERNEL_COST, MACHINE, READINGS,
    digest,
};

/// **A record**, its taken files read.
#[derive(Clone, Debug)]
pub struct Record {
    pub dir: PathBuf,
    pub config: Config,
    /// `sha256:` of `config.json` as it stands: what a table's footer names.
    pub config_sha256: String,
    pub machine: Machine,
    pub instances: Vec<Instance>,
    pub calls: Vec<Call>,
    pub kernel: Vec<KernelLine>,
    pub answers: Vec<AnswerLine>,
    /// Each episode, as far as a metric reads it: root as the complete
    /// program's judgement found it.
    pub episodes: Vec<EpisodeOf>,
    /// Derived: the readings of *certified*, where `einaf readings` wrote
    /// them.
    pub readings: Option<Vec<ReadingLine>>,
    /// Derived: the kernel's cost by replay, where `einaf kernel-cost` wrote
    /// it.
    pub kernel_cost: Option<Vec<CostLine>>,
}

/// A call as `generations.jsonl` keeps it, whole or slim: what came back.
#[derive(Clone, Debug, Deserialize)]
pub struct Call {
    pub episode: String,
    pub step: Option<String>,
    pub digest: String,
    pub generation: Option<Generation>,
    pub failure: Option<Failure>,
}

/// A line of `kernel.jsonl`: whose question it was, and its object.
#[derive(Clone, Debug, Deserialize)]
pub struct KernelLine {
    pub schema: String,
    pub instance: String,
    pub seed: u32,
    pub episode: String,
    /// `1`, `2`, `2b`, `3` or `whole`: a step's program judged at root;
    /// `complete`: the complete program; `answer`: a question its answer
    /// needed.
    pub step: String,
    /// The program asked, by its path in the record.
    pub program: Option<String>,
    pub feedback: Feedback,
}

/// A line of `episodes.jsonl`, the parts a metric reads: the complete
/// program's judgement at root.
#[derive(Clone, Debug, Deserialize)]
pub struct EpisodeOf {
    pub episode: String,
    pub run: EpisodeRun,
}

/// The one shot's run, `einaf-from-text/1`, as far as it is read.
#[derive(Clone, Debug, Deserialize)]
pub struct EpisodeRun {
    pub run: EpisodeFormalization,
}

/// The formalization's run, as far as it is read.
#[derive(Clone, Debug, Deserialize)]
pub struct EpisodeFormalization {
    #[serde(default)]
    pub complete: Option<EpisodeJudged>,
}

/// The complete program's judgement, as far as it is read.
#[derive(Clone, Debug, Deserialize)]
pub struct EpisodeJudged {
    pub root: RootSummary,
}

impl EpisodeOf {
    /// Root as the complete program's judgement found it.
    pub fn root(&self) -> Option<&RootSummary> {
        self.run.run.complete.as_ref().map(|c| &c.root)
    }
}

/// A line of `answers.jsonl`.
#[derive(Clone, Debug, Deserialize)]
pub struct AnswerLine {
    pub schema: String,
    pub instance: String,
    pub seed: u32,
    pub episode: String,
    pub case: String,
    pub from: String,
    pub text: String,
    pub kernel_text: String,
    pub answer: Answer,
}

impl Record {
    /// **Read the record at `dir`**: an experiment's folder (its `out/`) or a
    /// record's own. A missing file or field is an error naming it.
    pub fn open(dir: &Path) -> Result<Record, String> {
        let dir = super::record_dir(dir);
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name))
                .map_err(|_| format!("the record {} lacks {name}", dir.display()))
        };
        let text = read(CONFIG)?;
        let config = config::check(&text)?;
        let machine: Machine =
            serde_json::from_str(&read(MACHINE)?).map_err(|e| format!("{MACHINE}: {e}"))?;
        Ok(Record {
            config_sha256: digest(text.as_bytes()),
            config,
            machine,
            instances: lines(&read(INSTANCES)?, INSTANCES)?,
            calls: lines(&read(GENERATIONS)?, GENERATIONS)?,
            kernel: lines(&read(KERNEL)?, KERNEL)?,
            answers: lines(&read(ANSWERS)?, ANSWERS)?,
            episodes: lines(&read(EPISODES)?, EPISODES)?,
            readings: derived(&dir, READINGS)?,
            kernel_cost: derived(&dir, KERNEL_COST)?,
            dir,
        })
    }

    /// The instance an episode is of.
    pub fn instance(&self, id: &str) -> Option<&Instance> {
        self.instances.iter().find(|i| i.id == id)
    }
}

/// A derived file's lines, where it has been written.
fn derived<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<Option<Vec<T>>, String> {
    match std::fs::read_to_string(dir.join(name)) {
        Ok(text) => lines(&text, name).map(Some),
        Err(_) => Ok(None),
    }
}

fn lines<T: DeserializeOwned>(text: &str, name: &str) -> Result<Vec<T>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("{name} line {}: {e}", n + 1)))
        .collect()
}
