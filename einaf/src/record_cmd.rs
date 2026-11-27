//! The experiment record's subcommands of `einaf` ([`einaf::record`]):
//! `register` a plan, `run` it, take a record's `readings`
//! ([`einaf::readings`]) and its `kernel-cost` ([`einaf::kernel_cost`]),
//! `evaluate` a record, `report` records as a table, and `identity`, what a
//! record made now would name of the repository, the kernel and the machine.

use std::path::PathBuf;
use std::process::ExitCode;

use einaf::kernel;
use einaf::record::{
    self, Plan, Record,
    report::{ReportOptions, report},
    run::{Calls, RunOptions, run},
};

use crate::model_cmd::{Opened, RuntimeArgs};
use crate::usage_error;

fn experiments_of(dir: Option<PathBuf>) -> PathBuf {
    dir.unwrap_or_else(|| PathBuf::from(record::EXPERIMENTS))
}

/// `einaf register PLAN.json [--experiments DIR]`: the id on stdout.
pub fn register(args: &[String]) -> ExitCode {
    let (mut plan, mut dir) = (None::<PathBuf>, None::<PathBuf>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--experiments" => match it.next() {
                Some(d) => dir = Some(d.into()),
                None => return usage_error("--experiments takes a directory"),
            },
            s if s.starts_with('-') => return usage_error(&format!("unknown option {s}")),
            s if plan.is_none() => plan = Some(s.into()),
            s => return usage_error(&format!("one plan only: {s}")),
        }
    }
    let Some(path) = plan else {
        return usage_error("register takes a PLAN.json");
    };
    let parsed = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}", path.display()))
        .and_then(|t| {
            serde_json::from_str::<Plan>(&t).map_err(|e| format!("{}: {e}", path.display()))
        });
    let plan = match parsed {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    let experiments = experiments_of(dir);
    match record::register(&experiments, plan, &record::machine::today()) {
        Ok(id) => {
            println!("{id}");
            eprintln!(
                "einaf register: {} written, and its line in {}",
                experiments.join(&id).display(),
                experiments.join(record::README).display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// `einaf run ID [--experiments DIR] [RUNTIME] [--allow-dirty] [--calls
/// whole|slim]`: the record's directory on stdout.
pub fn run_cmd(args: &[String]) -> ExitCode {
    let mut rt = RuntimeArgs::new();
    let (mut id, mut dir) = (None::<String>, None::<PathBuf>);
    let mut opts = RunOptions {
        allow_dirty: false,
        calls: Calls::Whole,
    };
    let mut runtime_given = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match rt.take(a, &mut it) {
            Ok(true) => {
                runtime_given = true;
                continue;
            }
            Ok(false) => {}
            Err(e) => return usage_error(&e),
        }
        match a.as_str() {
            "--experiments" => match it.next() {
                Some(d) => dir = Some(d.into()),
                None => return usage_error("--experiments takes a directory"),
            },
            "--allow-dirty" => opts.allow_dirty = true,
            "--calls" => match it.next().map(String::as_str) {
                Some("whole") => opts.calls = Calls::Whole,
                Some("slim") => opts.calls = Calls::Slim,
                other => {
                    return usage_error(&format!("--calls {}: whole or slim", other.unwrap_or("")));
                }
            },
            s if s.starts_with('-') => return usage_error(&format!("unknown option {s}")),
            s if id.is_none() => id = Some(s.to_string()),
            s => return usage_error(&format!("one experiment only: {s}")),
        }
    }
    let Some(id) = id else {
        return usage_error("run takes an experiment's id, exp-NNNN");
    };
    let experiments = experiments_of(dir);
    let plan = match record::plan_of(&experiments, &id) {
        Ok(p) => p,
        Err(e) => return usage_error(&e),
    };
    let mut open = || {
        rt.open().map_err(|e| match e {
            Opened::Failed(f) => format!("the model did not load: {f}"),
            Opened::Usage(u) => u,
        })
    };
    let open: Option<record::run::Open<'_>> = match plan.runtime.as_str() {
        "model" => Some(&mut open),
        _ if runtime_given => {
            return usage_error(&format!(
                "{id} is answered by its instances' recorded calls, as its plan says: give no runtime"
            ));
        }
        _ => None,
    };
    match run(&experiments, &id, open, opts) {
        Ok(out) => {
            println!("{}", out.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// `einaf readings RECORD...`: each record's `readings.jsonl` written; the
/// path of each on stdout.
pub fn readings(args: &[String]) -> ExitCode {
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return usage_error("readings takes one record or more, and no option");
    }
    for a in args {
        match Record::open(&PathBuf::from(a)).and_then(|r| einaf::readings::write(&r)) {
            Ok(path) => println!("{}", path.display()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

/// `einaf kernel-cost RECORD...`: each record's `kernel_cost.jsonl`, by
/// replay; `einaf kernel-cost --one PROGRAM --name NAME --question Q
/// --budget B --limit L [--max-steps S] [--clock-us C] [--base-dir D]`, the
/// child that replays one question, its report on stdout as JSON.
pub fn kernel_cost(args: &[String]) -> ExitCode {
    if args.first().map(String::as_str) == Some("--one") {
        return kernel_cost_one(&args[1..]);
    }
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return usage_error("kernel-cost takes one record or more, and no option");
    }
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error: this executable: {e}");
            return ExitCode::from(1);
        }
    };
    for a in args {
        match Record::open(&PathBuf::from(a)).and_then(|r| einaf::kernel_cost::write(&r, &exe)) {
            Ok(path) => println!("{}", path.display()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

fn kernel_cost_one(args: &[String]) -> ExitCode {
    let mut it = args.iter();
    let Some(program) = it.next() else {
        return usage_error("--one takes a program");
    };
    let (mut name, mut question, mut base_dir) = (None, None, None::<PathBuf>);
    let mut bounds = kernel::Bounds {
        max_steps: None,
        ..kernel::Bounds::default()
    };
    while let Some(a) = it.next() {
        let Some(v) = it.next() else {
            return usage_error(&format!("{a} takes a value"));
        };
        let num = |v: &str| {
            v.parse::<u64>()
                .map_err(|_| format!("{a}: {v} is no number"))
        };
        let set = match a.as_str() {
            "--name" => {
                name = Some(v.clone());
                Ok(())
            }
            "--question" => match einaf::kernel_cost::question_of(v) {
                Some(q) => {
                    question = Some(q);
                    Ok(())
                }
                None => Err(format!("--question {v}: none of EinAf's")),
            },
            "--budget" => num(v).map(|n| bounds.budget = n),
            "--limit" => num(v).map(|n| bounds.limit = n as u32),
            "--max-steps" => num(v).map(|n| bounds.max_steps = Some(n)),
            "--clock-us" => {
                num(v).map(|n| bounds.clock = Some(std::time::Duration::from_micros(n)))
            }
            "--base-dir" => {
                base_dir = Some(v.into());
                Ok(())
            }
            s => Err(format!("unknown option {s}")),
        };
        if let Err(e) = set {
            return usage_error(&e);
        }
    }
    let (Some(name), Some(question)) = (name, question) else {
        return usage_error("--one takes --name and --question");
    };
    match einaf::kernel_cost::one(
        std::path::Path::new(program),
        &name,
        base_dir.as_deref(),
        question,
        bounds,
    ) {
        Ok(r) => {
            println!("{}", serde_json::to_string(&r).expect("JSON"));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// `einaf evaluate RECORD...`: each record's `metrics.json` written; the
/// path of each on stdout.
pub fn evaluate(args: &[String]) -> ExitCode {
    if args.is_empty() || args.iter().any(|a| a.starts_with('-')) {
        return usage_error("evaluate takes one record or more, and no option");
    }
    for a in args {
        let written = Record::open(&PathBuf::from(a)).and_then(|r| {
            let path = r.dir.join(record::METRICS);
            std::fs::write(&path, einaf::metrics::evaluate(&r).to_json())
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(path)
        });
        match written {
            Ok(path) => println!("{}", path.display()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

/// `einaf report RECORD... [--title T] [--out FILE] [--allow-mixed] [--by]
/// [--episodes]`: the table on stdout, or in FILE.
pub fn report_cmd(args: &[String]) -> ExitCode {
    let mut opts = ReportOptions::default();
    let (mut dirs, mut out) = (Vec::<PathBuf>::new(), None::<PathBuf>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--title" => match it.next() {
                Some(t) => opts.title = Some(t.clone()),
                None => return usage_error("--title takes a text"),
            },
            "--out" => match it.next() {
                Some(f) => out = Some(f.into()),
                None => return usage_error("--out takes a file"),
            },
            "--allow-mixed" => opts.allow_mixed = true,
            "--by" => opts.by = true,
            "--episodes" => opts.episodes = true,
            s if s.starts_with('-') => return usage_error(&format!("unknown option {s}")),
            s => dirs.push(s.into()),
        }
    }
    match report(&dirs, &opts) {
        Ok(table) => match out {
            Some(path) => match std::fs::write(&path, table) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {}: {e}", path.display());
                    ExitCode::from(1)
                }
            },
            None => {
                print!("{table}");
                ExitCode::SUCCESS
            }
        },
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// `einaf identity`: what a record made now names, as JSON.
pub fn identity(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        return usage_error("identity takes no argument");
    }
    let k = kernel::identity();
    let value = serde_json::json!({
        "repository": record::identity::now(std::path::Path::new(".")),
        "kernel": {
            "version": k.version,
            "protocol": k.protocol,
            "stdlib": kernel::stdlib_id(),
            "config": kernel::default_config().into_iter().collect::<std::collections::BTreeMap<_, _>>(),
            "jobs": kernel::jobs(),
        },
        "machine": record::machine::take(),
    });
    println!("{}", serde_json::to_string_pretty(&value).expect("JSON"));
    ExitCode::SUCCESS
}
