//! **`einaf run`**: an experiment's plan run, its record written once under
//! the experiment's `out/`.
//!
//! Before the first call it refuses what would make the record name what it
//! did not run: an experiment not registered (no plan, no pre-registration),
//! one with a record already, a build or a checkout that is not the code of
//! its commit or a library that is not its manifest's (unless told to go on,
//! and then the record says `dirty`), a text that is not the one registered,
//! and the split `test` with no reason given. Then it takes the machine,
//! writes the instances, and runs each episode (an instance under a seed)
//! through the one shot, [`crate::from_text::run`], writing each episode's
//! calls, programs, questions, answer and whole run as it ends; and last
//! `config.json`, from the plan and from what the calls and the kernel
//! said, and the derived files: the readings of *certified*
//! ([`crate::readings`]) and the metrics. A run that fails after its first file is
//! marked `abandoned` in the index, with why, and its `out/` stays.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::formalize::{Input, Mode};
use crate::from_text::{self, FromText};
use crate::kernel::{self, Feedback};
use crate::model::replay::{InOrder, Replay};
use crate::model::{Envelope, Recorded, Runtime};
use crate::prompts;

use super::config::{
    Benchmark, Budget, Config, Digested, Instance, Kernel, Model, Questions, SamplerOf,
};
use super::plan::Plan;
use super::{
    ANSWER_LINE_SCHEMA, ANSWERS, CONFIG, EPISODE_SCHEMA, EPISODES, GENERATIONS, INSTANCE_SCHEMA,
    INSTANCES, KERNEL, KERNEL_LINE_SCHEMA, MACHINE, METRICS, OUT, PLAN, PROGRAMS, README,
    RECORD_SCHEMA, digest, identity, index, machine,
};

/// How a run keeps its calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calls {
    /// Each call whole: its request beside what came back.
    Whole,
    /// Each call slim: its request's digest and what came back, the
    /// generated tokens their digest (`crate::model::Slim`).
    Slim,
}

impl Calls {
    pub fn word(self) -> &'static str {
        match self {
            Calls::Whole => "whole",
            Calls::Slim => "slim",
        }
    }
}

/// What `einaf run` is told beside the experiment.
#[derive(Clone, Copy, Debug)]
pub struct RunOptions {
    /// Go on where the record would not be the code of its commit, and say so.
    pub allow_dirty: bool,
    pub calls: Calls,
}

/// What opens the model, once every refusal has been made: loading the
/// model is the run's first cost.
pub type Open<'a> = &'a mut dyn FnMut() -> Result<Box<dyn Runtime>, String>;

/// **Run the experiment `id`** under `experiments`, its calls answered by
/// the model `open` loads where the plan's runtime is the model, by each
/// instance's recorded calls where it is a replay (and `open` is `None`).
/// Returns the record's directory.
pub fn run(
    experiments: &Path,
    id: &str,
    open: Option<Open<'_>>,
    opts: RunOptions,
) -> Result<PathBuf, String> {
    let dir = experiments.join(id);
    let plan_text = std::fs::read_to_string(dir.join(PLAN))
        .map_err(|_| format!("{id} is not registered: {} has no {PLAN}", dir.display()))?;
    if !dir.join(README).is_file() {
        return Err(format!(
            "{id} has no pre-registration ({README}): an experiment is registered by einaf register before it runs"
        ));
    }
    let plan: Plan = serde_json::from_str(&plan_text).map_err(|e| format!("{id}/{PLAN}: {e}"))?;
    plan.check()?;
    if plan.id.as_deref() != Some(id) {
        return Err(format!(
            "{id}/{PLAN} names the experiment {}",
            plan.id.as_deref().unwrap_or("none")
        ));
    }
    let out = dir.join(OUT);
    if out.exists() {
        return Err(format!(
            "{id} has a record already ({}): a record is written once, and a run again is a new id",
            out.display()
        ));
    }

    // What the record names of the code, before anything is written.
    let mut repository = identity::now(Path::new("."));
    let stdlib = kernel::stdlib_id();
    if !stdlib.differ.is_empty() {
        repository.why.push(format!(
            "the library's files are not its manifest's: {}",
            stdlib.differ.join(", ")
        ));
    }
    repository.dirty = !repository.why.is_empty();
    if repository.dirty && !opts.allow_dirty {
        return Err(format!(
            "the record would not name its code: {}. --allow-dirty runs it and records it dirty",
            repository.why.join("; ")
        ));
    }

    // The instances, each text held to the one registered.
    let mut instances = Vec::new();
    for i in &plan.instances {
        let text = std::fs::read_to_string(&i.text).map_err(|e| format!("{}: {e}", i.text))?;
        let sha = digest(text.as_bytes());
        if i.text_sha256.as_deref() != Some(sha.as_str()) {
            return Err(format!(
                "instance {}: {} is not the text registered ({} now, {} registered)",
                i.id,
                i.text,
                sha,
                i.text_sha256.as_deref().unwrap_or("none")
            ));
        }
        let line = prompts::answer_line(&i.answer_line).expect("a checked plan");
        let replay = match &i.replay {
            Some(p) => {
                let bytes = std::fs::read(p).map_err(|e| format!("{p}: {e}"))?;
                Some(Digested {
                    path: p.clone(),
                    sha256: digest(&bytes),
                })
            }
            None => None,
        };
        instances.push(Instance {
            schema: INSTANCE_SCHEMA.to_string(),
            id: i.id.clone(),
            family: i.family.clone(),
            text_path: i.text.clone(),
            text_sha256: sha,
            text,
            answer_line: i.answer_line.clone(),
            answer_line_sha256: line.template.sha256(),
            gold: i.gold.clone(),
            replay,
        });
    }
    let mut open = match (plan.runtime.as_str(), open) {
        ("model", Some(o)) => Some(o),
        ("model", None) => {
            return Err(format!(
                "{id} runs the model: give its file (--model PATH or $EINAF_MODEL)"
            ));
        }
        (_, Some(_)) => {
            return Err(format!(
                "{id} is answered by its instances' recorded calls, as its plan says: no runtime is given"
            ));
        }
        (_, None) => None,
    };
    index::set_status(experiments, id, "registered")
        .map_err(|e| format!("{e}: an experiment is run from the folder its index lists it in"))?;
    let mut model = match &mut open {
        Some(o) => Some(o()?),
        None => None,
    };

    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    index::set_status(experiments, id, "recording")?;
    let written = write_record(
        &out,
        &plan,
        &plan_text,
        &instances,
        model.as_deref_mut(),
        &repository,
        &stdlib,
        opts,
    );
    match written {
        Ok(config) => {
            let commit = config
                .repository
                .commit
                .as_deref()
                .map(|c| &c[..c.len().min(8)])
                .unwrap_or("no commit");
            let status = if config.repository.dirty {
                format!("recorded at `{commit}`, dirty")
            } else {
                format!("recorded at `{commit}`")
            };
            index::set_status(experiments, id, &status)?;
            let record = super::Record::open(&out)?;
            crate::readings::write(&record)?;
            let record = super::Record::open(&out)?;
            let metrics = crate::metrics::evaluate(&record);
            std::fs::write(out.join(METRICS), metrics.to_json())
                .map_err(|e| format!("{}: {e}", out.display()))?;
            Ok(out)
        }
        Err(why) => {
            let _ = index::set_status(experiments, id, &format!("abandoned: {why}"));
            Err(why)
        }
    }
}

/// A file of the record, opened once.
fn create(path: &Path) -> Result<File, String> {
    File::create(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn line<T: Serialize>(f: &mut File, value: &T) -> Result<(), String> {
    let json = serde_json::to_string(value).expect("a record's line is JSON");
    writeln!(f, "{json}").map_err(|e| e.to_string())
}

/// A call as `generations.jsonl` keeps it: whose it was, and the call.
#[derive(Serialize)]
struct CallLine<'a, T: Serialize> {
    episode: &'a str,
    step: Option<&'a str>,
    #[serde(flatten)]
    call: T,
}

/// A line of `kernel.jsonl`.
#[derive(Serialize)]
struct KernelLineOut<'a> {
    schema: &'static str,
    instance: &'a str,
    seed: u32,
    episode: &'a str,
    step: &'a str,
    program: Option<String>,
    feedback: &'a Feedback,
}

/// A line of `answers.jsonl`.
#[derive(Serialize)]
struct AnswerLineOut<'a> {
    schema: &'static str,
    instance: &'a str,
    seed: u32,
    episode: &'a str,
    case: &'static str,
    from: &'a str,
    text: String,
    kernel_text: String,
    answer: &'a crate::answer::Answer,
}

/// A line of `episodes.jsonl`.
#[derive(Serialize)]
struct EpisodeOut<'a> {
    schema: &'static str,
    instance: &'a str,
    seed: u32,
    episode: &'a str,
    run: &'a FromText,
}

#[allow(clippy::too_many_arguments)]
fn write_record(
    out: &Path,
    plan: &Plan,
    plan_text: &str,
    instances: &[Instance],
    mut model: Option<&mut (dyn Runtime + 'static)>,
    repository: &identity::Repository,
    stdlib: &kernel::StdlibId,
    opts: RunOptions,
) -> Result<Config, String> {
    let json = |v: &dyn erased::Json| v.pretty() + "\n";
    std::fs::write(out.join(MACHINE), json(&machine::take()))
        .map_err(|e| format!("{MACHINE}: {e}"))?;
    let mut f = create(&out.join(INSTANCES))?;
    for i in instances {
        line(&mut f, i)?;
    }
    drop(f);
    let split_digest =
        digest(&std::fs::read(out.join(INSTANCES)).map_err(|e| format!("{INSTANCES}: {e}"))?);

    let mut generations = create(&out.join(GENERATIONS))?;
    let mut kernel_lines = create(&out.join(KERNEL))?;
    let mut answers = create(&out.join(ANSWERS))?;
    let mut episodes = create(&out.join(EPISODES))?;

    let base = from_text::Config {
        options: plan.formalization.options,
        module_dir: plan.formalization.module_dir.as_ref().map(PathBuf::from),
        format: plan.formalization.format,
        analysis: None,
        given1: None,
    };
    let mut prompts_used: BTreeMap<String, String> = BTreeMap::new();
    let mut first: Option<Envelope> = None;
    let mut agree = true;
    for inst in instances {
        let answer_line = prompts::answer_line(&inst.answer_line).expect("a checked plan");
        prompts_used.insert(
            answer_line.template.file.to_string(),
            inst.answer_line_sha256.clone(),
        );
        for &seed in &plan.seeds {
            let episode = format!("{}/{seed}", inst.id);
            let mut config = base.clone();
            config.options.seed = seed;
            let input = Input {
                id: inst.id.clone(),
                text: inst.text.clone(),
                answer_line,
            };
            let mut calls: Vec<Recorded> = Vec::new();
            // A replay answers each episode afresh: by digest, or in order
            // from the record's first call.
            let mut replay: Option<Box<dyn Runtime>> = match (&inst.replay, plan.runtime.as_str()) {
                (Some(d), "replay-in-order") => {
                    Some(Box::new(InOrder::from_file(Path::new(&d.path))?))
                }
                (Some(d), _) => Some(Box::new(Replay::from_file(Path::new(&d.path))?)),
                (None, _) => None,
            };
            let runtime: &mut dyn Runtime = match (&mut replay, &mut model) {
                (Some(r), _) => &mut **r,
                (None, Some(m)) => &mut **m,
                (None, None) => unreachable!("a run has a runtime"),
            };
            let t0 = std::time::Instant::now();
            let mut ft = from_text::run(runtime, &input, &config, &mut calls)
                .map_err(|e| format!("episode {episode}: {e}"))?;
            eprintln!(
                "einaf run: episode {episode}: {} ({} calls), {:.1} s",
                ft.answer.case.word(),
                calls.len(),
                t0.elapsed().as_secs_f64()
            );
            name_the_commit(&mut ft, repository.commit.as_deref());

            // The model the calls came back from.
            for c in &calls {
                let Some(g) = &c.generation else { continue };
                let e = &g.envelope;
                if let Some(pin) = &plan.model.file_sha256
                    && &e.model.sha256 != pin
                {
                    return Err(format!(
                        "episode {episode}: a call came back from the model {}, and the plan pins {pin}",
                        e.model.sha256
                    ));
                }
                match &first {
                    None => first = Some(e.clone()),
                    Some(f) => agree &= same_model(f, e),
                }
            }

            // The calls, each with its step.
            let step_of: BTreeMap<&str, &str> = ft
                .run
                .steps
                .iter()
                .map(|s| (s.digest.as_str(), s.step.as_str()))
                .collect();
            for c in &calls {
                let step = step_of.get(c.digest.as_str()).copied();
                match opts.calls {
                    Calls::Whole => line(
                        &mut generations,
                        &CallLine {
                            episode: &episode,
                            step,
                            call: c,
                        },
                    )?,
                    Calls::Slim => line(
                        &mut generations,
                        &CallLine {
                            episode: &episode,
                            step,
                            call: c.slim(),
                        },
                    )?,
                }
            }

            // The programs, and every question asked of them.
            let at = out.join(PROGRAMS).join(&inst.id).join(seed.to_string());
            std::fs::create_dir_all(&at).map_err(|e| format!("{}: {e}", at.display()))?;
            let rel = |file: &str| format!("{PROGRAMS}/{}/{seed}/{file}", inst.id);
            for s in &ft.run.steps {
                let file = format!("step{}.ein", s.step);
                if let Some(p) = &s.program {
                    std::fs::write(at.join(&file), p).map_err(|e| format!("{file}: {e}"))?;
                }
                // The last step's program is the complete one, and its
                // judgement is the complete program's, the same call: each
                // question asked is one line, written below.
                if s.program.is_some() && s.program == ft.run.program {
                    continue;
                }
                for f in s.judged.iter().flat_map(|j| &j.feedback) {
                    line(
                        &mut kernel_lines,
                        &KernelLineOut {
                            schema: KERNEL_LINE_SCHEMA,
                            instance: &inst.id,
                            seed,
                            episode: &episode,
                            step: &s.step,
                            program: s.program.as_ref().map(|_| rel(&file)),
                            feedback: f,
                        },
                    )?;
                }
            }
            if let Some(p) = &ft.run.program {
                std::fs::write(at.join("program.ein"), p)
                    .map_err(|e| format!("program.ein: {e}"))?;
            }
            std::fs::write(
                at.join("program.sidecar.json"),
                json(&from_text::sidecar(&ft.run)),
            )
            .map_err(|e| format!("program.sidecar.json: {e}"))?;
            let complete = ft.run.complete.as_ref().map_or(0, |c| c.feedback.len());
            for (n, f) in ft.asked.iter().enumerate() {
                line(
                    &mut kernel_lines,
                    &KernelLineOut {
                        schema: KERNEL_LINE_SCHEMA,
                        instance: &inst.id,
                        seed,
                        episode: &episode,
                        step: if n < complete { "complete" } else { "answer" },
                        program: ft.run.program.as_ref().map(|_| rel("program.ein")),
                        feedback: f,
                    },
                )?;
            }

            line(
                &mut answers,
                &AnswerLineOut {
                    schema: ANSWER_LINE_SCHEMA,
                    instance: &inst.id,
                    seed,
                    episode: &episode,
                    case: ft.answer.case.word(),
                    from: &ft.answer.from,
                    text: ft.answer.text(),
                    kernel_text: ft.answer.kernel_text(),
                    answer: &ft.answer,
                },
            )?;
            line(
                &mut episodes,
                &EpisodeOut {
                    schema: EPISODE_SCHEMA,
                    instance: &inst.id,
                    seed,
                    episode: &episode,
                    run: &ft,
                },
            )?;
            let of = from_text::config_of(&ft, &config, &calls);
            for (file, sha) in of.templates {
                prompts_used.insert(file, sha);
            }
            prompts_used.insert(prompts::EXCERPT.file.to_string(), of.excerpt_sha256);
            prompts_used.insert("catalogue".to_string(), of.catalogue_sha256);
        }
    }
    for f in [
        &mut generations,
        &mut kernel_lines,
        &mut answers,
        &mut episodes,
    ] {
        f.flush().map_err(|e| e.to_string())?;
    }

    let id = kernel::identity();
    let bounds = base.bounds();
    let options = plan.formalization.options;
    let e = first.as_ref();
    let config = Config {
        schema: RECORD_SCHEMA.to_string(),
        id: plan.id.clone().expect("a registered plan"),
        title: plan.title.clone(),
        plan_sha256: digest(plan_text.as_bytes()),
        arm: plan.arm.clone(),
        variant: plan.variant.clone(),
        arrangement: plan.arrangement.clone(),
        level: plan.level.clone(),
        strategy: plan.strategy.clone(),
        thinking: plan.thinking,
        grammar: match (options.grammar, options.mode) {
            (false, _) => "none",
            (true, Mode::Steps) => "steps",
            (true, Mode::Whole) => "whole",
        }
        .to_string(),
        formalization: plan.formalization.clone(),
        budget: Budget {
            generated_tokens_per_call: options.max_tokens,
            generated_tokens: None,
            iterations: 1,
            tool_calls: None,
        },
        repository: repository.clone(),
        kernel: Kernel {
            version: id.version,
            protocol: id.protocol,
            stdlib_manifest_sha256: stdlib.manifest_sha256.clone(),
            stdlib_from: stdlib.from.clone(),
            stdlib_dir: stdlib.dir.clone(),
            stdlib_differ: stdlib.differ.clone(),
            config: kernel::default_config().into_iter().collect(),
            questions: Questions {
                each_step: vec!["--no-search".to_string()],
                complete: vec!["--no-search".to_string(), "--single".to_string()],
                answer: vec!["describe".to_string()],
            },
            region_budget: bounds.budget,
            region_limit: bounds.limit,
            max_steps: bounds.max_steps,
            deadline_s: bounds.clock.map(|c| c.as_secs()),
            worker: None,
            jobs: kernel::jobs(),
            allocator: "system".to_string(),
            debug_assertions: cfg!(debug_assertions),
        },
        model: Model {
            name: plan.model.name.clone(),
            answered_by: plan.runtime.clone(),
            replayed: instances.iter().filter_map(|i| i.replay.clone()).collect(),
            file_sha256: e.map(|e| e.model.sha256.clone()),
            architecture: e.map(|e| e.model.architecture.clone()),
            size_label: e.map(|e| e.model.size_label.clone()),
            quantization: e.map(|e| e.model.quantization.clone()),
            binding: e.map(|e| e.runtime.binding.clone()),
            binding_version: e.map(|e| e.runtime.binding_version.clone()),
            llama_cpp: e.map(|e| e.runtime.llama_cpp.clone()),
            backend: e.map(|e| e.runtime.backend.clone()),
            device: e.map(|e| e.runtime.device.clone()),
            gpu_layers: e.map(|e| e.runtime.gpu_layers),
            context: e.map(|e| e.context.n_ctx),
            chat_template: e.and_then(|e| e.template.as_ref().map(|t| t.sha256.clone())),
            calls_agree: agree,
        },
        sampler: SamplerOf {
            chain: e.map(|e| e.sampler.chain.clone()),
            seeds: plan.seeds.clone(),
            max_tokens: options.max_tokens,
        },
        prompts: prompts_used,
        benchmark: Benchmark {
            version: plan.benchmark.version.clone(),
            split: plan.benchmark.split.clone(),
            split_digest,
            instances: instances.len(),
            opens_test: plan.benchmark.opens_test.clone(),
        },
        calls: opts.calls.word().to_string(),
    };
    std::fs::write(out.join(CONFIG), json(&config)).map_err(|e| format!("{CONFIG}: {e}"))?;
    Ok(config)
}

/// Whether two envelopes name one model, runtime and context.
fn same_model(a: &Envelope, b: &Envelope) -> bool {
    a.model == b.model
        && a.runtime == b.runtime
        && a.context.n_ctx == b.context.n_ctx
        && a.template.as_ref().map(|t| &t.sha256) == b.template.as_ref().map(|t| &t.sha256)
}

/// **Every feedback object of an episode names the record's commit**: the
/// call leaves it `null`, and the record knows it.
fn name_the_commit(ft: &mut FromText, commit: Option<&str>) {
    let mut set = |f: &mut Feedback| f.kernel.commit = commit.map(str::to_string);
    for s in &mut ft.run.steps {
        if let Some(j) = &mut s.judged {
            j.feedback.iter_mut().for_each(&mut set);
        }
    }
    if let Some(c) = &mut ft.run.complete {
        c.feedback.iter_mut().for_each(&mut set);
    }
    ft.asked.iter_mut().for_each(&mut set);
}

mod erased {
    /// A value written as pretty JSON.
    pub trait Json {
        fn pretty(&self) -> String;
    }

    impl<T: serde::Serialize> Json for T {
        fn pretty(&self) -> String {
            serde_json::to_string_pretty(self).expect("a record's part is JSON")
        }
    }
}
