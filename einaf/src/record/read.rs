//! **A record, read back**: its configuration checked ([`super::config::check`]),
//! and each taken file a metric reads, line by line. What `einaf evaluate`
//! and `einaf report` read, and nothing else: no file outside the record,
//! no call of the model or of the kernel.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::answer::Answer;
use crate::kernel::Feedback;
use crate::model::{Failure, Generation};

use super::config::{self, Config, Instance};
use super::machine::Machine;
use super::{ANSWERS, CONFIG, GENERATIONS, INSTANCES, KERNEL, MACHINE, digest};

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
            dir,
        })
    }

    /// The instance an episode is of.
    pub fn instance(&self, id: &str) -> Option<&Instance> {
        self.instances.iter().find(|i| i.id == id)
    }
}

fn lines<T: DeserializeOwned>(text: &str, name: &str) -> Result<Vec<T>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("{name} line {}: {e}", n + 1)))
        .collect()
}
