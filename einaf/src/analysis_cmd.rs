//! `einaf analysis`: a text's recorded analysis written in one of its forms,
//! as step 1's prompt holds it or alone; its counts; the model's own graphs
//! of its sentences. And the options by which `einaf steps run` and `einaf
//! from-text` give step 1 an analysis.

use std::path::PathBuf;
use std::process::ExitCode;

use einaf::analysis::{self, Choice, Form, Given};
use einaf::model::Recorded;

use crate::model_cmd::{Opened, RuntimeArgs};
use crate::usage_error;

/// **The options that give a run an analysis**: `--analysis FILE`,
/// `--analysis-parser P`, `--analysis-form F`, `--analysis-entities`.
pub struct AnalysisArgs {
    file: Option<PathBuf>,
    choice: Choice,
    /// An option of the analysis's other than its file was given.
    other: Option<&'static str>,
}

impl AnalysisArgs {
    pub fn new() -> AnalysisArgs {
        AnalysisArgs {
            file: None,
            choice: Choice::default(),
            other: None,
        }
    }

    /// Take `a` where it is an option of the analysis: `Ok(true)`, its value
    /// read from `it`.
    pub fn take(&mut self, a: &str, it: &mut std::slice::Iter<'_, String>) -> Result<bool, String> {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} takes a value"));
        match a {
            "--analysis" => self.file = Some(value("--analysis")?.into()),
            "--analysis-parser" => {
                self.choice.parser = value("--analysis-parser")?;
                self.other = Some("--analysis-parser");
            }
            "--analysis-form" => {
                let v = value("--analysis-form")?;
                self.choice.form = Form::parse(&v)
                    .ok_or(format!("--analysis-form {v}: penman, lines or facts"))?;
                self.other = Some("--analysis-form");
            }
            "--analysis-entities" => {
                self.choice.entities = true;
                self.other = Some("--analysis-entities");
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The analysis given, read and checked, or none.
    pub fn open(self) -> Result<Option<Given>, String> {
        match (self.file, self.other) {
            (Some(f), _) => Given::read(&f, self.choice).map(Some),
            (None, Some(o)) => Err(format!("{o} takes --analysis FILE beside it")),
            (None, None) => Ok(None),
        }
    }
}

/// A run's analysis in a line, for a run's summary.
pub fn line(a: &analysis::AnalysisOf) -> String {
    format!(
        "step 1 given the analysis {} ({}): {}'s graphs as {}{}{}",
        a.file,
        a.sha256,
        a.parser,
        a.form.word(),
        if a.words { ", a node's words" } else { "" },
        if a.entities.is_some() {
            ", the named entities beside"
        } else {
            ""
        }
    )
}

/// `einaf analysis show|counts|model`.
pub fn analysis(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("show") => show(&args[1..]),
        Some("counts") => counts(&args[1..]),
        Some("model") => model(&args[1..]),
        _ => usage_error("analysis takes `show`, `counts` or `model`"),
    }
}

/// `einaf analysis model FILE --out OUT RUNTIME [--calls CALLS] [--max-tokens
/// N] [--seed N] [--no-loop-stop]`: the model's own graph of each sentence
/// of a recorded analysis, a call a sentence, written into a copy of the
/// analysis as the parser `model` (OUT), every call recorded (CALLS, by
/// default `calls.jsonl` beside OUT), which `--replay` answers again.
fn model(args: &[String]) -> ExitCode {
    use einaf::analysis::model as m;
    let mut rt = RuntimeArgs::new();
    let mut options = m::Options::default();
    let (mut file, mut out, mut calls_path) = (None::<PathBuf>, None::<PathBuf>, None::<PathBuf>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match rt.take(a, &mut it) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(e) => return usage_error(&e),
        }
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} takes a value"));
        let r: Result<(), String> = (|| {
            match a.as_str() {
                "--out" => out = Some(value("--out")?.into()),
                "--calls" => calls_path = Some(value("--calls")?.into()),
                "--max-tokens" => {
                    let v = value("--max-tokens")?;
                    options.max_tokens = v.parse().map_err(|_| format!("--max-tokens {v}"))?;
                }
                "--seed" => {
                    let v = value("--seed")?;
                    options.seed = v.parse().map_err(|_| format!("--seed {v}"))?;
                }
                "--no-loop-stop" => options.loop_stop = None,
                s if s.starts_with('-') => return Err(format!("unknown option {s}")),
                s if file.is_none() => file = Some(s.into()),
                s => return Err(format!("one file only: {s}")),
            }
            Ok(())
        })();
        if let Err(e) = r {
            return usage_error(&e);
        }
    }
    let (Some(file), Some(out)) = (file, out) else {
        return usage_error("analysis model takes a FILE and --out OUT");
    };
    let given = match Given::read(&file, Choice::default()) {
        Ok(g) => g,
        Err(e) => return usage_error(&e),
    };
    let mut runtime = match rt.open() {
        Ok(r) => r,
        Err(Opened::Failed(f)) => {
            eprintln!("error: the model did not load: {f}");
            return ExitCode::from(1);
        }
        Err(e) => return usage_error(&e.to_string()),
    };
    let mut calls: Vec<Recorded> = Vec::new();
    let parse = m::parse(runtime.as_mut(), &given.analysis, options, &mut calls);
    for (g, c) in parse.graphs.iter().zip(&calls) {
        let read = g
            .penman
            .as_deref()
            .map(|p| match analysis::penman::read(p) {
                Ok(graph) => format!("{} nodes", graph.nodes.len()),
                Err(e) => format!("does not read: {e}"),
            })
            .unwrap_or_else(|| "no graph".to_string());
        let (tokens, stop) = c
            .generation
            .as_ref()
            .map(|x| {
                (
                    x.envelope.generation.count(),
                    serde_json::to_value(x.envelope.generation.stop)
                        .ok()
                        .and_then(|v| v.as_str().map(str::to_string))
                        .unwrap_or_default(),
                )
            })
            .unwrap_or((0, "failed".to_string()));
        eprintln!("sentence {:>2}: {tokens} tokens ({stop}), {read}", g.n);
    }
    let analysis = m::with_parse(given.analysis, parse);
    let calls_path = calls_path.unwrap_or_else(|| {
        out.parent()
            .unwrap_or(std::path::Path::new("."))
            .join("calls.jsonl")
    });
    let written = (|| -> Result<(), String> {
        let json = serde_json::to_string_pretty(&analysis).expect("an analysis is JSON") + "\n";
        std::fs::write(&out, json).map_err(|e| format!("{}: {e}", out.display()))?;
        let lines: String = calls
            .iter()
            .map(|c| serde_json::to_string(c).expect("a call is JSON") + "\n")
            .collect();
        std::fs::write(&calls_path, lines).map_err(|e| format!("{}: {e}", calls_path.display()))
    })();
    if let Err(e) = written {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    println!("{}", out.display());
    ExitCode::SUCCESS
}

/// `einaf analysis show FILE [--parser P] [--form F] [--entities] [--block]`,
/// or `--dependencies`, the dependency parse as facts.
fn show(args: &[String]) -> ExitCode {
    let mut choice = Choice::default();
    let (mut file, mut block, mut dependencies) = (None::<PathBuf>, false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let r: Result<(), String> = (|| {
            match a.as_str() {
                "--parser" => choice.parser = it.next().cloned().ok_or("--parser takes a value")?,
                "--form" => {
                    let v = it.next().ok_or("--form takes a value")?;
                    choice.form =
                        Form::parse(v).ok_or(format!("--form {v}: penman, lines or facts"))?;
                }
                "--entities" => choice.entities = true,
                "--block" => block = true,
                "--dependencies" => dependencies = true,
                s if s.starts_with('-') => return Err(format!("unknown option {s}")),
                s if file.is_none() => file = Some(s.into()),
                s => return Err(format!("one file only: {s}")),
            }
            Ok(())
        })();
        if let Err(e) = r {
            return usage_error(&e);
        }
    }
    let Some(file) = file else {
        return usage_error("analysis show takes a FILE");
    };
    match Given::read(&file, choice) {
        Ok(g) if dependencies => match analysis::dependencies::program(&g) {
            Ok(p) => {
                print!("{}", p.text);
                ExitCode::SUCCESS
            }
            Err(e) => usage_error(&e),
        },
        Ok(g) => {
            print!("{}", if block { g.block() } else { g.form() });
            ExitCode::SUCCESS
        }
        Err(e) => usage_error(&e),
    }
}

/// `einaf analysis counts FILE...`: for each file and each parser, its
/// graphs, its nodes, the nodes its aligner gave a word, and the facts its
/// facts form holds.
fn counts(args: &[String]) -> ExitCode {
    if args.is_empty() {
        return usage_error("analysis counts takes one FILE or more");
    }
    println!("text\tparser\taligner\tgraphs\tnodes\taligned\tno word\tfacts");
    for f in args {
        let first = match Given::read(std::path::Path::new(f), Choice::default()) {
            Ok(g) => g,
            Err(e) => return usage_error(&e),
        };
        for p in &first.analysis.amr {
            let g = Given {
                choice: Choice {
                    parser: p.parser.clone(),
                    form: Form::Facts,
                    entities: false,
                },
                ..first.clone()
            };
            let c = g.counts();
            println!(
                "{}\t{}\t{}\t{}/{}\t{}\t{}\t{}\t{}",
                g.analysis.text,
                p.parser,
                p.aligner.kind,
                c.graphs,
                c.sentences,
                c.nodes,
                c.aligned,
                c.nodes - c.aligned,
                analysis::facts::program(&g).facts
            );
        }
    }
    ExitCode::SUCCESS
}
