//! `einaf rules`: step 1's facts read off a text's parse by Ein rules, with
//! no model ([`einaf::by_rules`]): `run`, the rules on one recorded analysis's
//! parse, the pass, the program again and the step-1 program judged, and,
//! given a theory written after it, the whole program solved
//! ([`einaf::by_rules::theory`]); and `check`, the rule files held to their
//! parses' closed vocabularies.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use einaf::analysis::{Choice, Given};
use einaf::by_rules::{self, Parse, Version, theory};
use einaf::kernel::Bounds;

use crate::usage_error;

/// `einaf rules run|check`.
pub fn rules(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("check") => check(&args[1..]),
        _ => usage_error("rules takes `run` or `check`"),
    }
}

fn bounds() -> Bounds {
    Bounds {
        clock: Some(Duration::from_secs(60)),
        ..Bounds::default()
    }
}

/// `einaf rules run FILE [--parse spring|xfm|ibm|spacy] [--rules v1|v2]
/// [--theory FILE]… [--out DIR]`.
fn run(args: &[String]) -> ExitCode {
    let (mut file, mut parse, mut out) = (None::<PathBuf>, None::<Parse>, None::<PathBuf>);
    let mut theories: Vec<PathBuf> = Vec::new();
    let mut version = Version::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--parse" => match it.next().and_then(|v| Parse::from_word(v)) {
                Some(p) => parse = Some(p),
                None => return usage_error("--parse takes spring, xfm, ibm or spacy"),
            },
            "--rules" => match it.next().and_then(|v| Version::from_word(v)) {
                Some(v) => version = v,
                None => return usage_error("--rules takes v1 or v2"),
            },
            "--out" => match it.next() {
                Some(d) => out = Some(d.into()),
                None => return usage_error("--out takes a directory"),
            },
            "--theory" => match it.next() {
                Some(t) => theories.push(t.into()),
                None => return usage_error("--theory takes a file"),
            },
            s if s.starts_with('-') => return usage_error(&format!("unknown option {s}")),
            s if file.is_none() => file = Some(s.into()),
            s => return usage_error(&format!("one file only: {s}")),
        }
    }
    let Some(file) = file else {
        return usage_error("rules run takes a FILE");
    };
    let parse = parse.unwrap_or(Parse::Amr(einaf::analysis::DEFAULT_PARSER.to_string()));
    let choice = Choice {
        parser: match &parse {
            Parse::Amr(p) => p.clone(),
            Parse::Spacy => einaf::analysis::DEFAULT_PARSER.to_string(),
        },
        ..Choice::default()
    };
    let given = match Given::read(&file, choice) {
        Ok(g) => g,
        Err(e) => return usage_error(&e),
    };
    let run = match by_rules::run(&given, &parse, version, bounds()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    let text = given.analysis.sentences.join(" ");
    let judged = by_rules::judge(&run.written.step1, &text, bounds());
    let mut summary = summary(&run, &judged);
    let mut files = Vec::new();
    for t in &theories {
        match std::fs::read_to_string(t) {
            Ok(text) => files.push(theory::File {
                name: t.display().to_string(),
                text,
            }),
            Err(e) => return usage_error(&format!("{}: {e}", t.display())),
        }
    }
    let completed = if files.is_empty() {
        None
    } else {
        match theory::complete(&run.written.step1, &files, bounds()) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    };
    if let Some((_, c)) = &completed {
        summary.push_str(&completed_summary(c));
    }
    match out {
        None => {
            match &completed {
                Some((whole, _)) => print!("{whole}"),
                None => print!("{}", run.written.step1),
            }
            eprint!("{summary}");
        }
        Some(dir) => {
            let write = |name: &str, body: &str| -> Result<(), String> {
                std::fs::write(dir.join(name), body)
                    .map_err(|e| format!("{}: {e}", dir.join(name).display()))
            };
            let json = serde_json::json!({
                "text": run.text,
                "parse": run.parse.word(),
                "rules": run.version.word(),
                "parse_facts": run.parse_facts,
                "derived": run.reading.derived,
                "counts": run.written.counts,
                "agrees": run.agrees(),
                "made": run.made.len(),
                "micros": [run.micros.0, run.micros.1],
                "judged": judged,
                "completed": completed.as_ref().map(|(_, c)| c),
            });
            let done = std::fs::create_dir_all(&dir)
                .map_err(|e| format!("{}: {e}", dir.display()))
                .and_then(|_| write("reading.ein", &run.program))
                .and_then(|_| write("again.ein", &run.again))
                .and_then(|_| write("step1.ein", &run.written.step1))
                .and_then(|_| match &completed {
                    Some((whole, _)) => write("whole.ein", whole),
                    None => Ok(()),
                })
                .and_then(|_| {
                    write(
                        "summary.json",
                        &(serde_json::to_string_pretty(&json).expect("serializes") + "\n"),
                    )
                });
            if let Err(e) = done {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
            print!("{summary}");
        }
    }
    ExitCode::SUCCESS
}

fn summary(run: &by_rules::Run, j: &by_rules::Judged) -> String {
    let c = &run.written.counts;
    let mut s = format!(
        "einaf rules · {} · {} · {}\n",
        run.text,
        run.parse.word(),
        run.version.word()
    );
    s.push_str(&format!(
        "  the program      {} facts of the parse, the reading's vocabulary and {}; root alive, {} facts derived, {} ms\n",
        run.parse_facts,
        run.parse.rules(run.version).file,
        run.reading.derived,
        run.micros.0 / 1000
    ));
    s.push_str(&format!(
        "  the reading      {} statements, {} denials, {} questions, of {} things; {} uncalled, {} called two ways\n",
        c.statements, c.denials, c.questions, c.things, c.uncalled, c.ambiguous
    ));
    if run.version == Version::V2 {
        s.push_str(&format!(
            "  the things       {} described ({} with no clause), {} clauses, {} cut short\n",
            c.descriptions, c.bare, c.clauses, c.cut
        ));
    }
    s.push_str(&format!(
        "  the pass         {} relations ({} declarations), {} names, {} numerals, {} numbers as words, {} memberships\n",
        c.relations, c.declarations, c.names, c.numerals, c.number_words, c.memberships
    ));
    s.push_str(&format!(
        "  again            derives the {} facts the step-1 program states: {}; {} ms\n",
        run.written.facts.len(),
        if run.agrees() { "yes" } else { "NO" },
        run.micros.1 / 1000
    ));
    s.push_str(&format!(
        "  step 1           {}; --no-search: {}; --single: {}; H from {} ({} candidates)\n",
        j.refused
            .as_deref()
            .map(|r| format!("refused: {r}"))
            .unwrap_or_else(|| "loads".to_string()),
        j.no_search,
        j.single,
        j.writer.as_deref().unwrap_or("none"),
        j.candidates
    ));
    let mut kinds: std::collections::BTreeMap<&str, usize> = Default::default();
    for (k, _) in &j.findings {
        *kinds.entry(k).or_default() += 1;
    }
    s.push_str(&format!(
        "  the check        {} findings at step 1{}; {} of a fact inside a fact at step 2\n",
        j.findings.len(),
        if kinds.is_empty() {
            String::new()
        } else {
            format!(
                ": {}",
                kinds
                    .iter()
                    .map(|(k, n)| format!("{k} {n}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
        j.nested_findings.len()
    ));
    s
}

/// The summary's lines of the whole program: what the theory brings, the
/// description of R, and the answer query's classes or a dead root's core.
fn completed_summary(c: &theory::Completed) -> String {
    let mut s = format!(
        "  the theory       {} forms after the step-1 program, none of its facts edited: {}\n",
        c.forms,
        c.files.join(", ")
    );
    s.push_str(&format!(
        "  it brings        {}\n",
        c.brings
            .iter()
            .map(|(k, n)| format!("{k} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    if let Some(r) = &c.refused {
        s.push_str(&format!("  the whole        refused: {r}\n"));
        return s;
    }
    if let Some(f) = &c.fault {
        s.push_str(&format!("  the whole        the kernel's fault: {f}\n"));
        return s;
    }
    let count = |n: Option<u64>, one: &str, many: &str| match n {
        Some(1) => format!("1 {one}"),
        Some(n) => format!("{n} {many}"),
        None => format!("no {many}"),
    };
    s.push_str(&format!(
        "  the whole        {}; describe: {}, {}, {}\n",
        if c.flagged {
            "FLAGGED, not monotone: nothing is claimed of its answer"
        } else {
            "monotone"
        },
        c.outcome,
        count(c.states, "state", "states"),
        count(c.saturations, "saturation", "saturations")
    ));
    for (i, k) in c.classes.iter().enumerate() {
        let rows = if k.rows.is_empty() {
            "no row".to_string()
        } else {
            k.rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|(v, x)| format!("?{v} = {x}"))
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        s.push_str(&format!(
            "  the answer       class {} of {}, {}: {rows}\n",
            i + 1,
            c.classes.len(),
            count(Some(k.states as u64), "state", "states")
        ));
        for line in &k.lines {
            s.push_str(&format!("                   “{line}”\n"));
        }
    }
    for (fact, source) in &c.core {
        s.push_str(&format!(
            "  the core         {fact}{}\n",
            source
                .as_deref()
                .map(|t| format!(" — \"{t}\""))
                .unwrap_or_default()
        ));
    }
    s
}

/// `einaf rules check`: every rule file held to its closed vocabulary.
fn check(args: &[String]) -> ExitCode {
    if let Some(a) = args.first() {
        return usage_error(&format!("rules check takes no argument: {a}"));
    }
    let mut bad = 0;
    for (file, list) in by_rules::rule_files() {
        match by_rules::vocabulary_check(&file, list.as_ref()) {
            Ok(found) => {
                println!(
                    "einaf/rules/{}: {} names outside {}",
                    file.file,
                    found.len(),
                    list.map(|l| format!("einaf/rules/{}", l.file))
                        .unwrap_or_else(|| "EinAf's names".to_string())
                );
                for o in &found {
                    println!("  {} in {}", o.name, o.form);
                }
                bad += found.len();
            }
            Err(e) => {
                println!("{e}");
                bad += 1;
            }
        }
    }
    if bad > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
