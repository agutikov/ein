//! **The kernel's own cost, by replay**, `kernel_cost.jsonl`: a derived file
//! of a record, a line a question. A time taken during a run, with the model
//! in the same process and on the same machine, is the episode's latency; the
//! kernel's cost is taken apart, by asking **each recorded question again of
//! its recorded program in a process that holds no model**, one question a
//! process, so that the process's peak resident memory is the load's and that
//! question's. The questions are every object of `kernel.jsonl` and the
//! readings' own (`readings.jsonl`), the gold claim's aside, which is of the
//! program with the claim after it.
//!
//! **The replay's work is held equal to the record's**: the kernel is
//! deterministic, so a difference in `saturations` or `facts` is a finding,
//! and the file is not written over it. A question a clock stopped is the
//! exception: where it stops depends on the machine, and its line says
//! `clock` and is not compared. **A replay on battery is refused**, and the
//! line names the power source and the processors the process may run on.
//!
//! The child is `einaf kernel-cost --one …`, the same binary: the bounded
//! call under the recorded bounds, its two walls as EinAf's clock takes them
//! ([`crate::kernel::Work`]'s `load_us` and `ask_us`), and the process's peak
//! resident memory, `VmHWM`, as Linux reports it.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::kernel::{self, Bounds, Feedback, Question, Source};
use crate::metrics::Evaluator;
use crate::record::{KERNEL_COST, Record, identity, machine};

/// A line of `kernel_cost.jsonl`.
pub const SCHEMA: &str = "einaf-kernel-cost/1";

/// **One question, replayed.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CostLine {
    pub schema: String,
    pub episode: String,
    /// The kernel line's step, or `reading` for a reading's question.
    pub step: String,
    /// The program, by its path in the record.
    pub program: String,
    /// The question, as `ein solve`'s flags.
    pub question: String,
    /// The load and the judgement of the mechanisms, in microseconds.
    pub load_us: u64,
    /// The question, asked and read, in microseconds.
    pub ask_us: u64,
    /// The replay process's peak resident memory, in KiB; `null` where the
    /// system does not say it.
    pub peak_kib: Option<u64>,
    /// The work, the record's and the replay's alike.
    pub saturations: Option<u64>,
    pub facts: Option<u64>,
    /// `equal`, the replay's work the record's; `clock`, a question the
    /// clock stopped, not compared.
    pub work: String,
    pub taken_by: Evaluator,
    /// The power source and the processors the replay could run on.
    pub power: String,
    pub cpus: Option<String>,
    /// The load average when the replay began: one, five and fifteen
    /// minutes.
    #[serde(default)]
    pub load: Option<[f64; 3]>,
}

/// What a child reports of one question.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Replayed {
    pub load_us: u64,
    pub ask_us: u64,
    pub peak_kib: Option<u64>,
    pub saturations: Option<u64>,
    pub facts: Option<u64>,
    /// Whether the clock stopped it.
    pub clock: bool,
}

/// A question by its flags, as an object's `asked.question` writes them.
pub fn question_of(flags: &str) -> Option<Question> {
    Question::ALL.into_iter().find(|q| q.flags() == flags)
}

/// Whether an object's run was stopped by the clock.
fn clocked(f: &Feedback) -> bool {
    f.readings
        .as_ref()
        .and_then(|r| r.stopped.as_ref())
        .is_some_and(|s| s.why == "clock")
        || f.diagnostics.iter().any(|d| d.kind == "deadline")
}

/// **The child's part**: one question of one program, in this process.
pub fn one(
    program: &Path,
    name: &str,
    base_dir: Option<&Path>,
    question: Question,
    bounds: Bounds,
) -> Result<Replayed, String> {
    let text =
        std::fs::read_to_string(program).map_err(|e| format!("{}: {e}", program.display()))?;
    let f = kernel::call(
        Source::Text {
            text: &text,
            name,
            base_dir,
        },
        &[question],
        bounds,
    )
    .remove(0);
    Ok(Replayed {
        load_us: f.work.load_us,
        ask_us: f.work.ask_us,
        peak_kib: peak_kib(),
        saturations: f.work.saturations,
        facts: f.work.facts,
        clock: clocked(&f),
    })
}

/// This process's peak resident memory, `VmHWM`, in KiB.
pub fn peak_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|l| {
        let rest = l.strip_prefix("VmHWM:")?;
        rest.trim().strip_suffix("kB")?.trim().parse().ok()
    })
}

/// One question to replay: whose, of which program, and its object.
struct Job<'a> {
    episode: &'a str,
    instance: &'a str,
    step: String,
    program: &'a str,
    feedback: &'a Feedback,
}

/// **Replay a record's questions**, each in a child process of `exe`, and
/// write `kernel_cost.jsonl`. Refused on battery, and where a replay's work
/// differs from the record's.
pub fn write(record: &Record, exe: &Path) -> Result<PathBuf, String> {
    let m = machine::take();
    if m.on_battery() {
        return Err(
            "the machine is on battery: the kernel's cost is taken on AC alone".to_string(),
        );
    }
    let build = identity::build();
    let taken_by = Evaluator {
        dirty: build.commit.is_none() || !build.dirty.is_empty(),
        commit: build.commit,
    };
    let base_dir = record.config.formalization.module_dir.clone();
    let mut jobs: Vec<Job<'_>> = Vec::new();
    for k in &record.kernel {
        if let Some(p) = &k.program {
            jobs.push(Job {
                episode: &k.episode,
                instance: &k.instance,
                step: k.step.clone(),
                program: p,
                feedback: &k.feedback,
            });
        }
    }
    for r in record.readings.iter().flatten() {
        if let Some(p) = &r.program {
            for f in &r.asked {
                jobs.push(Job {
                    episode: &r.episode,
                    instance: &r.instance,
                    step: "reading".to_string(),
                    program: p,
                    feedback: f,
                });
            }
        }
    }
    let mut text = String::new();
    for j in &jobs {
        if question_of(&j.feedback.asked.question).is_none() {
            return Err(format!(
                "{}: the question {} is none of EinAf's",
                j.episode, j.feedback.asked.question
            ));
        }
        // The name the run gave a step's program is its step's; the
        // complete program's, the instance's.
        let name = match j.step.as_str() {
            "complete" | "answer" | "reading" => format!("{}.ein", j.instance),
            s => format!("{}.step{s}.ein", j.instance),
        };
        let a = &j.feedback.asked;
        let mut cmd = Command::new(exe);
        cmd.arg("kernel-cost")
            .arg("--one")
            .arg(record.dir.join(j.program))
            .args(["--name", &name, "--question", &a.question])
            .args(["--budget", &a.budget.to_string()])
            .args(["--limit", &a.limit.to_string()]);
        if let Some(s) = a.max_steps {
            cmd.args(["--max-steps", &s.to_string()]);
        }
        if let Some(c) = a.clock_us {
            cmd.args(["--clock-us", &c.to_string()]);
        }
        if let Some(d) = &base_dir {
            cmd.args(["--base-dir", d]);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("{}: {e}", exe.display()))?;
        if !out.status.success() {
            return Err(format!(
                "{} {}: the replay failed: {}",
                j.episode,
                a.question,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let r: Replayed = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("{} {}: the replay's report: {e}", j.episode, a.question))?;
        let stopped = r.clock || clocked(j.feedback);
        let w = &j.feedback.work;
        if !stopped && (r.saturations != w.saturations || r.facts != w.facts) {
            return Err(format!(
                "{} step {} {}: the replay's work is not the record's (saturations {:?} against {:?}, facts {:?} against {:?}): a finding, and no file is written over it",
                j.episode, j.step, a.question, r.saturations, w.saturations, r.facts, w.facts
            ));
        }
        let line = CostLine {
            schema: SCHEMA.to_string(),
            episode: j.episode.to_string(),
            step: j.step.clone(),
            program: j.program.to_string(),
            question: a.question.clone(),
            load_us: r.load_us,
            ask_us: r.ask_us,
            peak_kib: r.peak_kib,
            saturations: r.saturations,
            facts: r.facts,
            work: if stopped { "clock" } else { "equal" }.to_string(),
            taken_by: taken_by.clone(),
            power: m.power.source.clone(),
            cpus: m.cpu.allowed.clone(),
            load: m.cpu.load,
        };
        text.push_str(&serde_json::to_string(&line).expect("a line is JSON"));
        text.push('\n');
    }
    let path = record.dir.join(KERNEL_COST);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}
