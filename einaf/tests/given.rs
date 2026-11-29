//! **What step 1 is given, with no model**: a run that makes step 1 alone
//! (`--through 1`); a step-1 program written before the run, shown to the
//! model as step 1's start (`--start`) or taken as step 1 itself
//! (`--step1`), its request and record; and **the model's own analysis**
//! (`einaf analysis model`), its grammar over every graph the trained parsers
//! wrote, a sentence a call, written as a parser beside theirs and given to
//! step 1 as theirs is. Each on calls a scripted runtime answers, and the
//! commands end to end on those calls replayed.

use std::path::PathBuf;
use std::process::Command;

use einaf::analysis::{self, Choice, Form, Given, model, penman};
use einaf::catalogue::Catalogue;
use einaf::formalize::{self, Begin, Given1, Input, Mode, Options, Run};
use einaf::grammar::gbnf::Compiled;
use einaf::model::{Failure, Generation, Message, Prompt, Recorded, Request, Runtime};
use einaf::prompts;

const TEXTS: [&str; 6] = ["apples", "more", "seating", "together", "youngest", "zebra"];

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(package().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn analysis_file(text: &str) -> PathBuf {
    package()
        .join("tests/fixtures/analysis")
        .join(format!("{text}.json"))
}

fn input(text: &str) -> Input {
    Input {
        id: text.to_string(),
        text: read(&format!("contract/{text}/text.txt")),
        answer_line: prompts::answer_line("generic").expect("an answer line"),
    }
}

/// The steps by hand of a text, a generation a step.
fn hand(text: &str) -> [String; 3] {
    let f = |n: &str| read(&format!("contract/{text}/{n}"));
    formalize::hand_parts(&f("step1.ein"), &f("step2.ein"), &f("step3.ein"))
}

/// A directory of the test's own under the temporary directory, removed
/// when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let d = std::env::temp_dir().join(format!("einaf-given-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("a scratch directory");
        Scratch(d)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// **A runtime that answers each request with the next of its texts**, in a
/// fenced block or as it stands, with the envelope of a recorded call; every
/// request kept.
struct Scripted {
    answers: Vec<String>,
    fence: bool,
    envelope: Generation,
    asked: Vec<Request>,
}

impl Scripted {
    fn new(answers: Vec<String>, fence: bool) -> Scripted {
        let line = read("tests/fixtures/model/calls.jsonl")
            .lines()
            .next()
            .expect("a recorded call")
            .to_string();
        let r: Recorded = serde_json::from_str(&line).expect("a record");
        Scripted {
            answers,
            fence,
            envelope: r.generation.expect("a generation"),
            asked: Vec::new(),
        }
    }
}

impl Runtime for Scripted {
    fn generate(&mut self, request: &Request) -> Result<Generation, Failure> {
        self.asked.push(request.clone());
        if self.answers.is_empty() {
            return Err(Failure::NotRecorded {
                digest: "none left".to_string(),
            });
        }
        let mut g = self.envelope.clone();
        let a = self.answers.remove(0);
        g.answer = if self.fence {
            format!("```ein\n{}\n```", a.trim_end())
        } else {
            a
        };
        Ok(g)
    }
}

fn user(r: &Request) -> &str {
    let Prompt::Chat { messages, .. } = &r.prompt else {
        panic!("a chat")
    };
    let m: &Message = messages.last().expect("a user message");
    &m.content
}

fn run(
    text: &str,
    answers: Vec<String>,
    options: Options,
    given1: Option<&Given1>,
) -> (Run, Scripted, Vec<Recorded>) {
    let mut rt = Scripted::new(answers, true);
    let mut calls = Vec::new();
    let run = formalize::run_begun(
        &mut rt,
        &input(text),
        options,
        Catalogue::new(options.catalogue),
        None,
        given1,
        &mut calls,
    )
    .expect("runs");
    (run, rt, calls)
}

/// **`--through 1` makes step 1 alone**: one call, step 1's request the
/// plain run's, its program judged at root as the plain run's step 1 is,
/// and the run stopped there and saying so, no complete program; `--through
/// 2` stops before step 3.
#[test]
fn a_run_through_step_1_makes_step_1_alone_as_the_whole_run_makes_it() {
    for text in TEXTS {
        let (plain, plain_rt, _) = run(text, hand(text).to_vec(), Options::default(), None);
        let one = Options {
            through: Some(1),
            ..Options::default()
        };
        let (r, rt, calls) = run(text, hand(text).to_vec(), one, None);
        assert_eq!(
            (rt.asked.len(), calls.len(), r.steps.len()),
            (1, 1, 1),
            "{text}"
        );
        assert_eq!(rt.asked[0].digest(), plain_rt.asked[0].digest(), "{text}");
        assert_eq!(r.steps[0].program, plain.steps[0].program, "{text}");
        assert_eq!(
            r.steps[0].judged.as_ref().map(|j| &j.check),
            plain.steps[0].judged.as_ref().map(|j| &j.check),
            "{text}"
        );
        assert!(r.program.is_none() && r.complete.is_none(), "{text}");
        assert!(
            r.stopped
                .as_deref()
                .is_some_and(|s| s.contains("through 1")),
            "{text}: {:?}",
            r.stopped
        );
        assert_eq!(r.options.through, Some(1));
        let back: Run = serde_json::from_value(serde_json::to_value(&r).unwrap()).unwrap();
        assert_eq!(back.options.through, Some(1));
        let json = serde_json::to_value(&plain).unwrap();
        assert!(
            json["options"].get("through").is_none() && json.get("given1").is_none(),
            "a run with neither writes the keys"
        );
    }
    let two = Options {
        through: Some(2),
        ..Options::default()
    };
    let (r, _, _) = run("zebra", hand("zebra").to_vec(), two, None);
    assert!(r.steps.iter().all(|s| s.step != "3"));
    assert!(
        r.stopped
            .as_deref()
            .is_some_and(|s| s.contains("through 2"))
    );
}

/// **A step-1 program shown as step 1's start**: step 1's request is the
/// plain one under `steps/step1-start.v1.md`, the program fenced after the
/// text under the template's paragraph and nothing else; every later request
/// is the plain run's where step 1 wrote the same; the record names the file
/// and its digest.
#[test]
fn a_start_is_shown_after_the_text_and_the_record_names_it() {
    let text = "zebra";
    let start = Given1::of(&read("contract/zebra/step1.ein"), "step1.ein", Begin::Start);
    let (plain, plain_rt, _) = run(text, hand(text).to_vec(), Options::default(), None);
    let (with, rt, _) = run(text, hand(text).to_vec(), Options::default(), Some(&start));
    assert_eq!(with.steps[0].template, prompts::STEP1_START.file);
    assert_eq!(with.steps[0].template_sha256, prompts::STEP1_START.sha256());
    let asked = user(&rt.asked[0]);
    let block = format!("\n```\n{}\n```\n", start.program.trim_end());
    assert!(
        asked.contains(&block),
        "the program is not fenced after the text"
    );
    // The plain request, the paragraph and the block taken out.
    let template = prompts::STEP1_START.text;
    let paragraph = template
        .lines()
        .find(|l| l.starts_with("A draft of step 1"))
        .expect("the paragraph");
    let cut = asked.replacen(&format!("{paragraph}\n{block}\n"), "", 1);
    assert_eq!(cut, user(&plain_rt.asked[0]));
    for (a, b) in rt.asked.iter().zip(&plain_rt.asked).skip(1) {
        assert_eq!(a.digest(), b.digest(), "a later step's request moved");
    }
    assert_eq!(with.program, plain.program);
    let g = with.given1.as_ref().expect("the record names the start");
    assert_eq!(
        (g.how, g.sha256.as_str()),
        (Begin::Start, start.sha256.as_str())
    );
    let back: Run = serde_json::from_value(serde_json::to_value(&with).unwrap()).unwrap();
    assert_eq!(back.given1, with.given1);
}

/// **A step-1 program taken as step 1**: no call for step 1, its step the
/// template `given` with the program's digest, judged at root as a step 1
/// the model wrote is; given the hand's step 1, the run's later requests,
/// its program and its judgements are the plain run's whose model wrote the
/// hand's step 1.
#[test]
fn a_step_1_given_whole_is_judged_as_one_written_and_the_run_goes_on_from_it() {
    for text in TEXTS {
        let [s1, s2, s3] = hand(text);
        let step = Given1::of(&s1, "step1.ein", Begin::Step);
        let (plain, plain_rt, _) = run(
            text,
            vec![s1.clone(), s2.clone(), s3.clone()],
            Options::default(),
            None,
        );
        let (with, rt, calls) = run(text, vec![s2, s3], Options::default(), Some(&step));
        assert_eq!(rt.asked.len(), plain_rt.asked.len() - 1, "{text}");
        assert_eq!(calls.len(), rt.asked.len(), "{text}");
        for (a, b) in rt.asked.iter().zip(plain_rt.asked.iter().skip(1)) {
            assert_eq!(a.digest(), b.digest(), "{text}: a later request moved");
        }
        let s = &with.steps[0];
        assert_eq!(s.template, formalize::GIVEN, "{text}");
        assert_eq!(s.template_sha256, step.sha256, "{text}");
        assert!(
            s.digest.is_empty() && s.generated_tokens.is_none(),
            "{text}"
        );
        assert_eq!(s.program, plain.steps[0].program, "{text}");
        assert_eq!(
            s.judged.as_ref().map(|j| &j.check),
            plain.steps[0].judged.as_ref().map(|j| &j.check),
            "{text}"
        );
        assert_eq!(with.program, plain.program, "{text}");
        assert_eq!(
            with.complete.as_ref().map(|c| &c.check),
            plain.complete.as_ref().map(|c| &c.check),
            "{text}"
        );
        assert_eq!(with.given1.as_ref().map(|g| g.how), Some(Begin::Step));
    }
}

/// **Refused before any call**: a step-1 program given to the whole program
/// in one call, and one given beside an analysis.
#[test]
fn a_step_1_program_that_does_not_fit_the_run_is_refused_before_any_call() {
    let g = Given1::of(&read("contract/zebra/step1.ein"), "step1.ein", Begin::Start);
    let whole = Options {
        mode: Mode::Whole,
        ..Options::default()
    };
    let mut rt = Scripted::new(Vec::new(), true);
    let mut calls = Vec::new();
    let e = formalize::run_begun(
        &mut rt,
        &input("zebra"),
        whole,
        Catalogue::new(whole.catalogue),
        None,
        Some(&g),
        &mut calls,
    )
    .unwrap_err();
    assert!(e.contains("whole program"), "{e}");
    let a = Given::read(&analysis_file("zebra"), Choice::default()).unwrap();
    let e = formalize::run_begun(
        &mut rt,
        &input("zebra"),
        Options::default(),
        Catalogue::new(Options::default().catalogue),
        Some(&a),
        Some(&g),
        &mut calls,
    )
    .unwrap_err();
    assert!(e.contains("not given together"), "{e}");
    assert!(rt.asked.is_empty() && calls.is_empty());
}

/// Every graph a trained parser wrote of the six texts, its markers
/// removed, by text, parser and sentence.
fn recorded_graphs() -> Vec<(String, String, usize, String)> {
    let mut out = Vec::new();
    for t in TEXTS {
        let a: analysis::Analysis =
            serde_json::from_str(&read(&format!("tests/fixtures/analysis/{t}.json"))).unwrap();
        for p in &a.amr {
            for g in &p.graphs {
                if let Some(text) = &g.penman {
                    let plain = penman::without_alignments(text).unwrap_or_else(|_| text.clone());
                    out.push((
                        t.to_string(),
                        p.parser.clone(),
                        g.n,
                        plain.trim().to_string(),
                    ));
                }
            }
        }
    }
    out
}

/// **The grammar of the model's analysis takes every graph the parsers
/// wrote**: each of the three parsers' graphs of the six texts, its markers
/// removed, and each example of the prompt, which reads as a graph; and it
/// refuses a marker, a second graph, text after the graph and a character of
/// the chat template.
#[test]
fn the_grammar_of_the_models_analysis_takes_every_graph_the_parsers_wrote() {
    let g = Compiled::parse(&model::grammar()).expect("the grammar reads");
    let graphs = recorded_graphs();
    assert_eq!(graphs.len(), 102, "three parsers, 34 sentences");
    for (t, p, n, text) in &graphs {
        assert!(
            g.accepts("root", text).unwrap().accepted(),
            "{t}.{p}.{n}:\n{text}"
        );
    }
    let examples: Vec<&str> = analysis::MODEL_AMR
        .text
        .split("\n\n")
        .filter(|b| b.starts_with("# ::snt ") && b.contains('('))
        .map(|b| b.split_once('\n').unwrap().1)
        .collect();
    assert_eq!(examples.len(), 4);
    for e in examples {
        assert!(g.accepts("root", e.trim()).unwrap().accepted(), "{e}");
        assert!(penman::read(e).is_ok(), "{e}");
    }
    let (_, _, _, first) = &graphs[0];
    for no in [
        format!("{first}\n{first}"),
        format!("{first} and more"),
        "(z1 / drink-01~e.2)".to_string(),
        "(z1 / name :op1 \"</think>\")".to_string(),
    ] {
        assert!(!g.accepts("root", &no).unwrap().accepted(), "{no}");
    }
}

/// **The model's analysis, a sentence a call, is written as a parser beside
/// the others and given to step 1 as theirs is**: answered with SPRING's
/// graphs, one call a sentence, each the sentence alone in the prompt under
/// the grammar from the first token, thinking off, greedy, the stop on a
/// loop; the parse `model`, one graph a sentence, read by the analysis as
/// SPRING's are, and its PENMAN form SPRING's; the parse replaced where the
/// file holds one of its name; a call that failed, no graph and a note.
#[test]
fn the_models_analysis_is_a_parser_beside_the_others() {
    for t in TEXTS {
        let base = Given::read(&analysis_file(t), Choice::default()).unwrap();
        let spring: Vec<String> = base
            .analysis
            .amr
            .iter()
            .find(|p| p.parser == "spring")
            .unwrap()
            .graphs
            .iter()
            .map(|g| penman::without_alignments(g.penman.as_ref().unwrap()).unwrap())
            .collect();
        let mut rt = Scripted::new(spring.clone(), false);
        let mut calls = Vec::new();
        let parse = model::parse(
            &mut rt,
            &base.analysis,
            model::Options::default(),
            &mut calls,
        );
        assert_eq!(rt.asked.len(), base.analysis.sentences.len(), "{t}");
        for (r, s) in rt.asked.iter().zip(&base.analysis.sentences) {
            assert!(user(r).ends_with(&format!("# ::snt {s}")), "{t}");
            assert!(!r.thinking);
            let gr = r.grammar.as_ref().expect("a grammar");
            assert_eq!(
                (gr.root.as_str(), gr.text.as_str()),
                ("root", model::grammar().as_str())
            );
            assert_eq!(r.loop_stop, Some(einaf::model::LoopStop::STAGE));
        }
        assert_eq!(parse.parser, model::PARSER);
        assert!(!parse.aligner.shown());
        let with = model::with_parse(base.analysis.clone(), parse.clone());
        assert_eq!(with.amr.len(), base.analysis.amr.len() + 1);
        let again = model::with_parse(with.clone(), parse);
        assert_eq!(again, with, "{t}: a parse of the same name is replaced");
        let text = serde_json::to_string(&with).unwrap();
        let choice = |parser: &str| Choice {
            parser: parser.to_string(),
            form: Form::Penman,
            entities: false,
        };
        let ours = Given::of(&text, "model.json", choice(model::PARSER)).unwrap();
        let theirs = Given::of(&text, "model.json", choice("spring")).unwrap();
        assert_eq!(ours.counts().graphs, base.analysis.sentences.len(), "{t}");
        assert_eq!(ours.form(), theirs.form(), "{t}");
    }
    let base = Given::read(&analysis_file("youngest"), Choice::default()).unwrap();
    let mut rt = Scripted::new(vec!["(y / young)".to_string()], false);
    let mut calls = Vec::new();
    let parse = model::parse(
        &mut rt,
        &base.analysis,
        model::Options::default(),
        &mut calls,
    );
    assert!(parse.graphs[0].penman.is_some() && parse.graphs[1].penman.is_none());
    assert!(
        parse.graphs[1]
            .notes
            .iter()
            .any(|n| n.starts_with("failure"))
    );
}

fn einaf(args: &[std::ffi::OsString]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_einaf"))
        .args(args)
        .current_dir(ein_corpus::repo_root())
        .output()
        .expect("einaf runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8(out.stdout).expect("UTF-8"),
        String::from_utf8(out.stderr).expect("UTF-8"),
    )
}

fn write_calls(path: &std::path::Path, calls: &[Recorded]) {
    let lines: Vec<String> = calls
        .iter()
        .map(|c| serde_json::to_string(c).expect("JSON"))
        .collect();
    std::fs::write(path, lines.join("\n") + "\n").expect("written");
}

/// **The commands end to end, on calls replayed**: `einaf analysis model`
/// writes the analysis with the model's parse and its calls; `einaf steps run
/// --through 1`, `--start` and `--step1` and `einaf from-text --step1` give
/// the runs the library gives; a step-1 program beside an analysis, and two
/// of them, refused with the usage's exit.
#[test]
fn the_commands_take_a_step_1_program_and_the_models_analysis() {
    let scratch = Scratch::new("cli");
    let o = |s: &str| std::ffi::OsString::from(s);

    // The model's analysis, from a scripted run's calls.
    let base = Given::read(&analysis_file("youngest"), Choice::default()).unwrap();
    let answers: Vec<String> = base.analysis.amr[0]
        .graphs
        .iter()
        .map(|g| penman::without_alignments(g.penman.as_ref().unwrap()).unwrap())
        .collect();
    let mut rt = Scripted::new(answers, false);
    let mut calls = Vec::new();
    let parse = model::parse(
        &mut rt,
        &base.analysis,
        model::Options::default(),
        &mut calls,
    );
    let want = model::with_parse(base.analysis.clone(), parse);
    let record = scratch.0.join("amr-calls.jsonl");
    write_calls(&record, &calls);
    let out = scratch.0.join("youngest.model.json");
    let (code, stdout, stderr) = einaf(&[
        o("analysis"),
        o("model"),
        analysis_file("youngest").into(),
        o("--out"),
        out.clone().into(),
        o("--replay"),
        record.clone().into(),
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.contains("youngest.model.json"));
    assert!(
        scratch.0.join("calls.jsonl").exists(),
        "the calls beside OUT"
    );
    let got: analysis::Analysis =
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(got, want);

    // The runs: through step 1, a start, step 1 given whole.
    let text = package().join("contract/zebra/text.txt");
    let step1 = package().join("contract/zebra/step1.ein");
    let cases: [(&str, Vec<String>, Options, Option<Given1>); 3] = [
        (
            "through",
            hand("zebra").to_vec(),
            Options {
                through: Some(1),
                ..Options::default()
            },
            None,
        ),
        (
            "start",
            hand("zebra").to_vec(),
            Options::default(),
            Some(Given1::read(&step1, Begin::Start).unwrap()),
        ),
        (
            "step1",
            hand("zebra")[1..].to_vec(),
            Options::default(),
            Some(Given1::read(&step1, Begin::Step).unwrap()),
        ),
    ];
    for (flag, answers, options, given1) in cases {
        let (lib, _, calls) = run("zebra", answers, options, given1.as_ref());
        let record = scratch.0.join(format!("{flag}.jsonl"));
        write_calls(&record, &calls);
        let dir = scratch.0.join(flag);
        let mut args = vec![
            o("steps"),
            o("run"),
            text.clone().into(),
            o("--out"),
            dir.clone().into(),
            o("--answer-line"),
            o("generic"),
            o("--replay"),
            record.clone().into(),
        ];
        match flag {
            "through" => args.extend([o("--through"), o("1")]),
            f => args.extend([o(&format!("--{f}")), step1.clone().into()]),
        }
        let (code, stdout, stderr) = einaf(&args);
        assert_eq!(code, 0, "{flag}: {stderr}");
        let again: Run =
            serde_json::from_str(&std::fs::read_to_string(dir.join("run.json")).unwrap()).unwrap();
        assert!(
            again.steps.iter().all(|s| s.failure.is_none()),
            "{flag}: a request found no call"
        );
        assert_eq!(again.program, lib.program, "{flag}");
        assert_eq!(again.steps.len(), lib.steps.len(), "{flag}");
        assert_eq!(
            again.given1.as_ref().map(|g| g.how),
            lib.given1.as_ref().map(|g| g.how),
            "{flag}"
        );
        match flag {
            "through" => assert!(stdout.contains("through step 1"), "{stdout}"),
            "start" => assert!(stdout.contains("as its start"), "{stdout}"),
            _ => assert!(stdout.contains("given, no call"), "{stdout}"),
        }
        if flag == "step1" {
            let dir = scratch.0.join("from-text");
            let (code, _, stderr) = einaf(&[
                o("from-text"),
                text.clone().into(),
                o("--record"),
                dir.clone().into(),
                o("--replay"),
                record.clone().into(),
                o("--step1"),
                step1.clone().into(),
            ]);
            assert_eq!(code, 0, "{stderr}");
            assert!(stderr.contains("given, no call"), "{stderr}");
            let config: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(dir.join("config.json")).unwrap())
                    .unwrap();
            assert_eq!(config["given1"]["how"], "step");
        }
    }

    // Refused before any call.
    for extra in [
        vec![o("--analysis"), analysis_file("zebra").into()],
        vec![o("--start"), step1.clone().into()],
    ] {
        let mut args = vec![
            o("steps"),
            o("run"),
            text.clone().into(),
            o("--out"),
            scratch.0.join("no").into(),
            o("--replay"),
            record.clone().into(),
            o("--step1"),
            step1.clone().into(),
        ];
        args.extend(extra);
        let (code, _, stderr) = einaf(&args);
        assert_eq!(code, 2, "{stderr}");
    }
}
