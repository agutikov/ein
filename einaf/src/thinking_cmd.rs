//! `einaf thinking`: guided thinking's questions as a prompt shows them, and
//! a run's thinking read ([`einaf::thinking`]): `questions`, the questions of
//! a step, the guide or the scaffold; `read`, each step of a recorded run
//! whose model thought, its thinking cut at its headings and held to the
//! step's own output, and, given the steps by hand, to the hand's analysis
//! and the hand's step 1; `check`, an analysis held to a step's part.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use einaf::formalize::{self, Run, StepRun};
use einaf::thinking::{self, Analysis, Of, Part};
use serde_json::{Value, json};

use crate::usage_error;

/// `einaf thinking questions|read|check`.
pub fn thinking(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("questions") => questions(&args[1..]),
        Some("read") => read(&args[1..]),
        Some("check") => check(&args[1..]),
        Some("joined") => joined(&args[1..]),
        Some("programs") => programs(&args[1..]),
        _ => usage_error("thinking takes `questions`, `read`, `check`, `joined` or `programs`"),
    }
}

fn of(word: &str) -> Option<Of> {
    match word {
        "1" => Some(Of::Step1),
        "2" => Some(Of::Step2),
        "2b" | "3" => Some(Of::Step3),
        "whole" => Some(Of::Whole),
        _ => None,
    }
}

/// `einaf thinking questions 1|2|3|whole [--guide | --scaffold | --headings]`.
fn questions(args: &[String]) -> ExitCode {
    let (mut which, mut what) = (None, "questions");
    for a in args {
        match a.as_str() {
            "--guide" => what = "guide",
            "--guide2" => what = "guide2",
            "--scaffold" => what = "scaffold",
            "--headings" => what = "headings",
            s => match of(s) {
                Some(o) => which = Some(o),
                None => return usage_error(&format!("unknown argument {s}")),
            },
        }
    }
    let Some(o) = which else {
        return usage_error("questions takes 1, 2, 3 or whole");
    };
    match what {
        "guide" => print!("{}", thinking::guide(o)),
        "guide2" => print!("{}", thinking::guide_of(o, 2)),
        "scaffold" => print!("{}", thinking::scaffold(o)),
        "headings" => println!("{}", thinking::headings(o).join("\n")),
        _ => print!("{}", thinking::questions_text(o)),
    }
    ExitCode::SUCCESS
}

/// The formalization's record of a run: `einaf steps run`'s `run.json`, or
/// `einaf from-text`'s, whose `run` it is.
fn load_run(path: &Path) -> Result<Run, String> {
    let file = if path.is_dir() {
        path.join("run.json")
    } else {
        path.to_path_buf()
    };
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let run = if v.get("steps").is_some() {
        v
    } else {
        v.get("run")
            .cloned()
            .ok_or("no formalization in the record")?
    };
    serde_json::from_value(run).map_err(|e| format!("{}: {e}", file.display()))
}

fn parts_json(parts: &[Part]) -> Value {
    Value::Array(
        parts
            .iter()
            .map(|p| {
                json!({
                    "part": p.part,
                    "both": p.both,
                    "analysis_only": p.analysis_only,
                    "program_only": p.program_only,
                })
            })
            .collect(),
    )
}

/// The step's own output, its part of the program: what it wrote.
fn own(step: &StepRun) -> String {
    step.output.clone().unwrap_or_default()
}

/// `einaf thinking read RUN [--hand DIR]`: a JSON line a step.
fn read(args: &[String]) -> ExitCode {
    let (mut run_path, mut hand) = (None::<PathBuf>, None::<PathBuf>);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--hand" => hand = it.next().map(PathBuf::from),
            s if !s.starts_with('-') && run_path.is_none() => run_path = Some(s.into()),
            s => return usage_error(&format!("unknown argument {s}")),
        }
    }
    let Some(path) = run_path else {
        return usage_error("read takes a run's record, its directory or its run.json");
    };
    let run = match load_run(&path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let hand_file = |n: &str| -> Option<String> {
        hand.as_ref()
            .and_then(|d| std::fs::read_to_string(d.join(n)).ok())
    };
    let hand_parts = match (
        hand_file("step1.ein"),
        hand_file("step2.ein"),
        hand_file("step3.ein"),
    ) {
        (Some(a), Some(b), Some(c)) => Some(formalize::hand_parts(&a, &b, &c)),
        _ => None,
    };
    for step in &run.steps {
        let Some(t) = &step.thinking else {
            continue;
        };
        let of = thinking::Of::of_step(&step.step).unwrap_or(Of::Step1);
        let a = Analysis::parse(&t.text);
        let shape = a.shape(&thinking::headings(of));
        let mut line = json!({
            "id": run.id,
            "step": step.step,
            "mode": t.mode.word(),
            "closed": t.closed,
            "closed_at": t.closed_at,
            "thinking_tokens": t.tokens,
            "generated_tokens": step.generated_tokens,
            "stop": step.stop,
            "shape": shape,
            "sections": a.sections.len(),
        });
        let output = own(step);
        let writer = step.judged.as_ref().and_then(|j| j.root.writer.clone());
        match of {
            Of::Step1 => {
                let r = thinking::read1(&a);
                line["unread"] = json!(r.unread.len());
                if let Some(p) = thinking::program1(&output) {
                    line["self"] = parts_json(&thinking::compare1(&r, &p));
                }
                if let Some(h) = hand_file("thinking1.txt") {
                    let hr = thinking::read1(&Analysis::parse(&h));
                    line["hand_analysis"] = parts_json(&thinking::compare1_analyses(&r, &hr));
                }
            }
            Of::Step2 | Of::Step3 | Of::Whole => {
                let said = thinking::read_selected(&a);
                let done = thinking::part_selected(&output);
                line["self"] =
                    parts_json(&thinking::compare_selected(&said, &done, writer.as_deref()));
                line["writer"] = json!(writer);
            }
        }
        if step.step == "1"
            && let Some(hp) = &hand_parts
            && let (Some(mine), Some(theirs)) =
                (thinking::program1(&output), thinking::program1(&hp[0]))
        {
            line["hand_step"] = parts_json(&thinking::compare1_programs(&mine, &theirs));
        }
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// `einaf thinking check ANALYSIS PART --step 1|2|3 [--writer W]`: an
/// analysis held to a step's own part, a part a line.
fn check(args: &[String]) -> ExitCode {
    let (mut files, mut step, mut writer) = (Vec::new(), None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--step" => step = it.next().and_then(|s| of(s)),
            "--writer" => writer = it.next().cloned(),
            s if !s.starts_with('-') => files.push(s.to_string()),
            s => return usage_error(&format!("unknown argument {s}")),
        }
    }
    let ([analysis, part], Some(o)) = (&files[..], step) else {
        return usage_error("check takes ANALYSIS PART --step 1|2|3");
    };
    let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let (a, p) = match (read(analysis), read(part)) {
        (Ok(a), Ok(p)) => (a, p),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let a = Analysis::parse(&a);
    let shape = a.shape(&thinking::headings(o));
    println!(
        "shape: {} ({} sections, {} answered none, {} lines){}",
        if shape.in_order {
            "in order"
        } else {
            "not in order"
        },
        a.sections.len(),
        shape.none,
        shape.lines,
        if shape.missing.is_empty() {
            String::new()
        } else {
            format!("; missing {}", shape.missing.join(", "))
        }
    );
    let parts = match o {
        Of::Step1 => {
            let r = thinking::read1(&a);
            match thinking::program1(&p) {
                Some(prog) => thinking::compare1(&r, &prog),
                None => {
                    eprintln!("error: the part does not parse");
                    return ExitCode::from(1);
                }
            }
        }
        _ => thinking::compare_selected(
            &thinking::read_selected(&a),
            &thinking::part_selected(&p),
            writer.as_deref(),
        ),
    };
    let mut agree = true;
    for p in &parts {
        agree &= p.agrees();
        println!(
            "{:<12} both {:>3}  the analysis alone {:?}  the part alone {:?}",
            p.part, p.both, p.analysis_only, p.program_only
        );
    }
    if agree {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// `einaf thinking joined DIR --step 1|2|3 [--begun]`: the analysis by hand
/// of a text before a step, `</think>`, and the step's part by hand in its
/// fence, from the contract's directory `DIR` (`thinkingN.txt` and
/// `stepN.ein`): the text a held request's output is, which the joined
/// grammar accepts; `--begun`, without the first heading the scaffold writes.
fn joined(args: &[String]) -> ExitCode {
    let (mut dir, mut step, mut begun) = (None::<PathBuf>, None::<usize>, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--step" => {
                step = it
                    .next()
                    .and_then(|s| s.parse().ok())
                    .filter(|n| (1..=3).contains(n))
            }
            "--begun" => begun = true,
            s if !s.starts_with('-') => dir = Some(s.into()),
            s => return usage_error(&format!("unknown argument {s}")),
        }
    }
    let (Some(dir), Some(n)) = (dir, step) else {
        return usage_error("joined takes DIR --step 1|2|3");
    };
    let read = |f: &str| {
        std::fs::read_to_string(dir.join(f)).map_err(|e| format!("{}: {e}", dir.join(f).display()))
    };
    let files = (
        read(&format!("thinking{n}.txt")),
        read("step1.ein"),
        read("step2.ein"),
        read("step3.ein"),
    );
    let (analysis, s1, s2, s3) = match files {
        (Ok(a), Ok(b), Ok(c), Ok(d)) => (a, b, c, d),
        (Err(e), ..) | (_, Err(e), ..) | (_, _, Err(e), _) | (.., Err(e)) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let parts = formalize::hand_parts(&s1, &s2, &s3);
    let mut text = thinking::joined_text(&analysis, &parts[n - 1]);
    if begun {
        let of = [Of::Step1, Of::Step2, Of::Step3][n - 1];
        let first = format!("{}\n", thinking::headings(of)[0]);
        text = text.strip_prefix(&first).unwrap_or(&text).to_string();
    }
    print!("{text}");
    ExitCode::SUCCESS
}

/// `einaf thinking programs A B`: two step-1 programs held to each other,
/// names folded, a part each as a JSON array: what their statements quote,
/// their names, memberships, declarations, numerals, goals and facts.
fn programs(args: &[String]) -> ExitCode {
    let [a, b] = args else {
        return usage_error("programs takes two step-1 programs");
    };
    let read = |p: &str| {
        std::fs::read_to_string(p)
            .ok()
            .and_then(|t| thinking::program1(&t))
    };
    match (read(a), read(b)) {
        (Some(x), Some(y)) => {
            println!("{}", parts_json(&thinking::compare1_programs(&x, &y)));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("error: a program does not read or does not parse");
            ExitCode::from(1)
        }
    }
}
