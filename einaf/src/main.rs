//! `einaf`: EinAf's command.
//!
//! Two subcommands, each one bounded call of the kernel,
//! [`einaf::kernel::call`], on one program and one question:
//! `einaf outcome FILE` prints the outcome under each reading the question
//! gives, and `einaf feedback FILE` prints the whole feedback object as
//! JSON. The outcome is read off the object. Every outcome exits 0; a usage
//! error exits 2, and a fault of the kernel's 1.
//!
//! And the model's ([`einaf::model`]): `einaf render` renders a request's
//! prompt through a chat template, `einaf generate` makes one call and
//! prints its record, `einaf model` loads the model and prints its pin, and
//! `einaf probe` writes the probe's plan and runs it; `einaf steps` runs the
//! formalization in steps ([`einaf::formalize`]) and the contract's check,
//! and `einaf catalogue` prints the catalogue the steps select from;
//! `einaf from-text` runs the one shot ([`einaf::from_text`]), a text to a
//! program and the short answer it prints; `einaf analysis` writes a
//! text's recorded analysis by trained parsers in one of the forms step 1 is
//! given it in ([`einaf::analysis`]); `einaf rules` reads step 1's facts off a
//! parse by Ein rules ([`einaf::by_rules`]); `einaf loops` holds the stop on a
//! loop to recorded generations ([`einaf::model::Detector`]); `einaf
//! tool-probe` runs an episode of the tool, probed ([`einaf::tool_probe`]).
//! A call is answered by
//! the model (`--model PATH` or `$EINAF_MODEL`, with the `llama` feature) or
//! by a record (`--replay FILE`, always).

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use einaf::kernel::{Bounds, Feedback, Part, Question, Source, call};

const USAGE: &str = "\
usage: einaf outcome FILE [QUESTION] [BOUNDS]
       einaf feedback FILE [QUESTION] [BOUNDS]
       einaf render --template FILE REQUEST.json
       einaf generate RUNTIME [--under CONDITION.json] REQUEST.json...
       einaf loops scan [RULE] RECORD...
       einaf loops fixture --vocab MODEL [RULE] RECORD...
       einaf loops bound --vocab MODEL --comment-lines N RECORD...
       einaf grammar write [--check]
       einaf grammar accept [--grammar FILE] [--root NAME] FILE...
       einaf grammar sample [--grammar FILE] [--root NAME] [--seed N] [--count N]
       einaf grammar render whole|1|2|2b|3 [--program FILE] [--text FILE] [--fence] [--after-thinking]
                [--thinking | --thinking-begun] [--request]
       einaf grammar catalogue
       einaf grammar llama RUNTIME [--grammar FILE] [--root NAME] [--list FILE] [--special] FILE...
       einaf grammar --json-schema FILE
       einaf model --model PATH [--ctx N] [--verbose]
       einaf probe plan [--out FILE]
       einaf probe run --plan FILE --out FILE RUNTIME [--only PREFIX]...
       einaf steps run TEXT --out DIR RUNTIME [--id ID] [--answer-line zebra|word|generic]
                [--mode steps|whole] [--no-grammar] [--request-mode MODE] [--think-budget N] [--guide 1|2]
                [--catalogue whole|minimal] [--max-tokens N] [-T SECONDS]
                [--cut end|keep-forms] [--loop-stop] [--comment-lines N] [--through 1|2|3]
                [ANALYSIS | --start PROGRAM | --step1 PROGRAM]
       einaf steps check PROGRAM [--text TEXT] [--step 1|2|3] [--catalogue whole|minimal]
       einaf catalogue [--minimal] [--generated] [--grammar] [--tokens MODEL]
       einaf from-text TEXT RUNTIME [--id ID] [--answer-line zebra|word|generic]
                [--mode steps|whole] [--no-grammar] [--request-mode MODE] [--think-budget N] [--guide 1|2]
                [--catalogue whole|minimal] [--module-dir DIR] [--max-tokens N]
                [-T SECONDS] [--seed N] [--cut keep-forms|end] [--loop-stop]
                [--comment-lines N] [--no-format] [--out FILE] [--explain FILE.md] [--record DIR] [--gold-answer GOLD]
                [ANALYSIS | --start PROGRAM | --step1 PROGRAM]
       einaf analysis show FILE [--parser spring|xfm|ibm|model] [--form penman|lines|facts]
                [--entities] [--block]
       einaf analysis show FILE --dependencies
       einaf analysis counts FILE...
       einaf analysis model FILE --out OUT RUNTIME [--calls CALLS] [--max-tokens N] [--seed N]
                [--no-loop-stop]
       einaf rules run FILE [--parse spring|xfm|ibm|spacy] [--rules v1|v2] [--out DIR]
       einaf rules check
       einaf thinking questions 1|2|3|whole [--guide | --scaffold | --headings]
       einaf thinking read RUN [--hand DIR]
       einaf thinking check ANALYSIS PART --step 1|2|3 [--writer WRITER]
       einaf thinking joined DIR --step 1|2|3 [--begun]
       einaf thinking programs STEP1 STEP1
       einaf register PLAN.json [--experiments DIR]
       einaf run ID [--experiments DIR] [RUNTIME] [--allow-dirty] [--calls whole|slim]
       einaf readings RECORD...
       einaf kernel-cost RECORD...
       einaf evaluate RECORD...
       einaf report RECORD... [--title TEXT] [--out FILE] [--allow-mixed] [--by]
                [--episodes]
       einaf identity
       einaf tool-probe run --text FILE --line FILE --out DIR RUNTIME [--id ID] [--seed N]
                [--max-calls N] [--budget N] [--reply-chars N] [-T SECONDS] [--greedy]
                [--thinking-off] [--no-loop-stop] [--no-keep] [--no-system]
       einaf tool-probe reply PROGRAM [--reply-chars N] [-T SECONDS]
       einaf tool-probe declaration [--json]
       einaf tool-probe request --text FILE --line FILE [the options of run]
       einaf tool-probe tokens MODEL FILE...

outcome   the outcome of an Ein program under one question about its answer, R:
          invalid, flagged, not decided, inconsistent, incomplete, several or
          one, under each reading the question gives (the part of R one and
          several are counted over)
feedback  the feedback object of the same call, einaf-feedback/1, as JSON

QUESTION, as `ein solve` asks it (none: describe all of R):
  --single               is R one state?
  --maximal --single     is the maximal line one state?
  --minimal --single     is the minimal line one state?
  --maximal, --minimal   the line, every state of it
  --count                R's two counts
  --no-search            root alone; R is not searched

BOUNDS, each set on every call:
  --region-budget N      the facts budget, 1048576 by default
  --region-limit N       the largest cube a flagged program gets, 16 by default
  --max-steps N          the firings one saturation may take, 1048576 by default
  -T, --max-time SECONDS the wall clock, none by default

render    a request's prompt, rendered through a chat template, as text
generate  a call of the model a request, in order, in one process; its record
          as one JSON line a call. `--under` makes each request again under
          a condition (einaf-condition, JSON): a stop on a loop
          (`loop_stop`), a bound on its step grammar's comment lines
          (`comment_lines`), a sampler chain (`sampler`), its prompt as it is
loops     the stop on a loop over recorded generations, with no model: `scan`
          where the stop would have ended each generation a record holds
          with its tokens, a JSON line each; `fixture` each one the budget
          cut in a loop the stop ends, or the stop ended, with its tokens to
          the stop and its cycle's pieces (`llama`, the model's vocabulary
          alone); `bound` the
          token at which a step's grammar bounded to N comment lines in a
          row refuses each recorded generation under one (`llama`)
grammar   the grammars: `write` writes einaf/grammars/ein.gbnf from ein.l and
          ein.y and its manifest (`--check`: write nothing, exit 1 where they
          differ); `accept` runs EinAf's acceptor of a grammar on files (the
          whole grammar from its root `program` by default); `sample` writes
          texts a grammar allows; `render` writes the whole grammar's root
          `root` or a step's grammar for a program, or the grammar a request
          carries; `catalogue` the catalogue the steps' grammars are rendered
          on; `llama` reads files through llama.cpp's grammar sampler with
          the model's vocabulary (`llama`; `--special`: a marker of the chat
          template one token, as the model generates it); `--json-schema`
          the GBNF llama.cpp writes for
          a JSON schema (`llama`)
model     the model loaded, its pin, the runtime and the context as JSON
steps     the formalization in steps: `run` writes a program for a text in three
          calls of the model (or one, `--mode whole`), each under its step's
          grammar inside a fenced block (`--no-grammar`: none), thinking off,
          each step's program judged at root, and writes the run to --out
          (calls.jsonl, every call, which --replay reads; run.json; each
          step's output; program.ein); `--cut` what an output the budget or
          the stop on a loop cut becomes (end, the default: read as it
          stands; keep-forms: the forms written before the cut);
          `--loop-stop` asks every call for the stop on a loop;
          `--comment-lines N` bounds every step's grammar to N comment lines
          in a row; `--through 1` makes step 1 alone (2: steps 1 and 2);
          `--start PROGRAM` shows a step-1 program written before the run
          after the text in step 1's prompt, as its start, and `--step1
          PROGRAM` takes it as step 1, with no call; `check` runs the
          contract's check on a program, its findings for a step's program
catalogue the catalogue of the library the steps select from, as a prompt
          shows it (`--minimal`: the relation algebra's alone); the library's
          rules, generated (`--generated`); the catalogue the steps' grammars
          are rendered on (`--grammar`); its length and the prompts' in the
          model's tokens (`--tokens MODEL`, `llama`)
from-text a text to an Ein program and the short answer it prints, one shot:
          the steps (`--mode whole`: one call), each step's program judged at
          root, the complete program asked --no-search and --single and, where
          the answer query's one class is a lower bound, described; on stdout
          the answer query's lines with their values formatted, or EinAf's
          fixed text, and beneath it why; on stderr each call and question
          with its time. `--module-dir` gives a directory of theory modules
          beside the library; `--cut` what an output the budget or the stop
          on a loop cut becomes (keep-forms: the forms written before the
          cut, repeats dropped; end: the step ends the run); `--loop-stop`,
          `--comment-lines N`, `--start` and `--step1` as `steps run`'s;
          `--no-format`: the kernel's lines as they
          stand; `--out` writes the program, `--explain` the kernel's trace of
          the answer as markdown, `--record` the run's record (every call
          slim, with no request body), `--gold-answer` scores the answer by
          the stand-in reader (`@undetermined`, `@contradiction`, or claims
          separated by `|`)
analysis  a text's analysis by trained parsers, recorded in FILE
          (einaf-analysis/1): `show` writes one parser's graphs (spring by
          default) in one form (penman, the default: each graph as the parser
          printed it; lines: a node a line; facts: Ein facts, a program the
          kernel loads), `--entities` the named entities beside them,
          `--block` as step 1's prompt holds it; `counts` each parser's
          graphs, nodes, nodes aligned to a word, and facts; `show
          --dependencies` the dependency parse the file records, as Ein facts;
          `model` the model's own AMR graph of each sentence, a call a
          sentence under a grammar of PENMAN, written into a copy of the
          analysis as the parser `model` (OUT), every call recorded (CALLS,
          calls.jsonl beside OUT by default)
rules     step 1's facts read off a parse by Ein rules, with no model: `run`
          the rules of einaf/rules/ on one parse of a recorded analysis
          (--parse: an AMR parser's graphs, spring by default, or spaCy's
          dependency parse), EinAf's pass, which makes the relations and the
          names the rules ask for, and the step-1 program it writes, judged
          at root, under --single and by the contract's check (on stdout, the
          summary on stderr; --out DIR writes reading.ein, again.ein,
          step1.ein and summary.json and prints the summary); `check` holds
          each rule file to its parse's closed vocabulary (einaf/rules/
          vocabulary/), exit 1 where a rule names anything else
register  an experiment registered before it runs: the plan (einaf-plan/1)
          checked, the next id given, the plan and its pre-registration
          written under einaf/experiments/ID/ and its line added to the
          index; the id on stdout
run       an experiment run (B2, the one shot, each instance under each
          seed), its record written once under ID/out/: config.json
          (einaf-record/1), machine.json, instances.jsonl, generations.jsonl,
          programs/, kernel.jsonl, answers.jsonl, episodes.jsonl, and the
          derived metrics.json. Refused where the record would not name its
          code (a build or a checkout that differs from its commit, a library
          that is not its manifest's) unless --allow-dirty, and then recorded
          dirty; refused where the record exists. The plan says what answers
          the calls: the model (RUNTIME's --model, or $EINAF_MODEL), or each
          instance's recorded calls. `--calls slim` keeps each call slim
readings  a record's readings.jsonl: each episode's final program asked
          --single, --maximal --single and a description (a question the
          episode asked is read from the record), the class each says and
          whether it certifies, the shape, the answer query's classes, and
          the gold claim put to the program; `einaf run` takes them at its end
kernel-cost
          a record's kernel_cost.jsonl: each recorded question asked again of
          its program in a process that holds no model, its load's wall, its
          question's, the process's peak memory; refused on battery, and
          where a replay's work is not the record's
evaluate  a record's metrics.json (einaf-metrics/1), from its files alone:
          the census, H1 (the answer read by stated/1), H2, H4, each reading
          of certified, the stand-in beside the rule
report    a table of records' metrics, a column a record, its footer naming
          each record and its config's digest; a dirty record, or records of
          two commits, only with --allow-mixed, the caption saying so; no
          wall clock of a record taken on battery. --by adds a row for each
          family's share and each shape's; --episodes a table a row an
          episode, its answer and each verdict
identity  what a record made now names of the repository, the kernel and
          the machine, as JSON
tool-probe the tool, probed: `run` one episode, the function ein_solve
          offered to the model in a conversation on one kept context, each
          call's program through the bounded call and its reply what `ein
          solve` prints, cut; its record under --out (calls.jsonl,
          calls.slim.jsonl, episode.json); `reply` what the function returns
          for a program, with no model; `declaration` the function as the
          model is given it; `request` an episode's first request, as JSON;
          `tokens` a text's length in the model's tokens (`llama`)
probe     the probe of Ein written with no grammar: `plan` writes every run
          as JSON lines, `run` makes each call and judges its answer through
          the kernel, a line a run appended to --out (a run already there is
          not made again)

ANALYSIS, what step 1 is given beside the text (`steps run`, `from-text`):
  --analysis FILE        a recorded analysis of the text (einaf analysis)
  --analysis-parser P    whose graphs: spring (the default), xfm or ibm
  --analysis-form F      penman (the default), lines or facts
  --analysis-entities    the named entities beside the graphs

RUNTIME, what answers a call:
  --model PATH           the model's file, by the binding to llama.cpp (the
                         `llama` feature); $EINAF_MODEL where none is given
  --ctx N                the context's length in tokens, 65536 by default
  --verbose              llama.cpp's own log on stderr
  --replay FILE          a record: each request answered by the call it holds
  --replay-in-order FILE a record answered in order, whatever the requests:
                         a run judged on generations recorded under prompts
                         that have changed since

RULE, the stop on a loop `loops` reads the records by (the stage's by default):
  --repeats K            the times the cycle stands in the tail, 4
  --min-tokens M         the fewest tokens the repeated tail spans, 64
  --max-period P         the longest cycle looked for, 2048
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("outcome") => command(&args[1..], Print::Outcome),
        Some("feedback") => command(&args[1..], Print::Feedback),
        Some("render") => model_cmd::render(&args[1..]),
        Some("generate") => model_cmd::generate(&args[1..]),
        Some("model") => model_cmd::model(&args[1..]),
        Some("grammar") => grammar_cmd::grammar(&args[1..]),
        Some("probe") => model_cmd::probe(&args[1..]),
        Some("steps") => steps_cmd::steps(&args[1..]),
        Some("catalogue") => steps_cmd::catalogue_cmd(&args[1..]),
        Some("from-text") => from_text_cmd::from_text(&args[1..]),
        Some("analysis") => analysis_cmd::analysis(&args[1..]),
        Some("rules") => rules_cmd::rules(&args[1..]),
        Some("thinking") => thinking_cmd::thinking(&args[1..]),
        Some("loops") => loops_cmd::loops(&args[1..]),
        Some("register") => record_cmd::register(&args[1..]),
        Some("run") => record_cmd::run_cmd(&args[1..]),
        Some("readings") => record_cmd::readings(&args[1..]),
        Some("kernel-cost") => record_cmd::kernel_cost(&args[1..]),
        Some("evaluate") => record_cmd::evaluate(&args[1..]),
        Some("report") => record_cmd::report_cmd(&args[1..]),
        Some("identity") => record_cmd::identity(&args[1..]),
        Some("tool-probe") => tool_probe_cmd::tool_probe(&args[1..]),
        Some("-h" | "--help") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => usage_error(
            "expected a subcommand: outcome, feedback, render, generate, grammar, model, probe, steps, catalogue, from-text, analysis, rules, thinking, loops, register, run, readings, kernel-cost, evaluate, report or identity",
        ),
    }
}

mod analysis_cmd;
mod from_text_cmd;
mod grammar_cmd;
mod loops_cmd;
mod model_cmd;
mod record_cmd;
mod rules_cmd;
mod steps_cmd;
mod thinking_cmd;
mod tool_probe_cmd;

fn usage_error(why: &str) -> ExitCode {
    eprintln!("error: {why}\n\n{USAGE}");
    ExitCode::from(2)
}

/// What a subcommand prints of the object.
#[derive(Clone, Copy)]
enum Print {
    Outcome,
    Feedback,
}

/// What a subcommand was asked.
struct Asked {
    file: String,
    question: Question,
    bounds: Bounds,
}

fn parse(args: &[String]) -> Result<Asked, String> {
    let mut file = None;
    let (mut single, mut part, mut count, mut no_search) = (false, None, false, false);
    let mut bounds = Bounds::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--single" => single = true,
            "--maximal" | "--minimal" if part.is_some() => {
                return Err("--minimal and --maximal exclude each other".to_string());
            }
            "--maximal" => part = Some(Part::Maximal),
            "--minimal" => part = Some(Part::Minimal),
            "--count" => count = true,
            "--no-search" => no_search = true,
            "--region-budget" => {
                let v = it.next().ok_or("--region-budget takes a number")?;
                bounds.budget = v
                    .parse()
                    .map_err(|_| format!("--region-budget {v}: not a number of facts"))?;
            }
            "--region-limit" => {
                let v = it.next().ok_or("--region-limit takes a number")?;
                bounds.limit = v
                    .parse()
                    .map_err(|_| format!("--region-limit {v}: not a number of candidates"))?;
            }
            "--max-steps" => {
                let v = it.next().ok_or("--max-steps takes a number")?;
                let n: u64 = v
                    .parse()
                    .map_err(|_| format!("--max-steps {v}: not a number of firings"))?;
                if n == 0 {
                    return Err("--max-steps takes 1 or more".to_string());
                }
                bounds.max_steps = Some(n);
            }
            "-T" | "--max-time" => {
                let v = it.next().ok_or("-T takes a number of seconds")?;
                let s: f64 = v
                    .parse()
                    .map_err(|_| format!("-T {v}: not a number of seconds"))?;
                if !s.is_finite() {
                    return Err(format!("-T {v}: not a number of seconds"));
                }
                bounds.clock = Some(Duration::from_secs_f64(s.max(0.0)));
            }
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            s if file.is_none() => file = Some(s.to_string()),
            s => return Err(format!("one file only: {s}")),
        }
    }
    let file = file.ok_or("expected a FILE")?;
    let asks = [single, count, no_search].iter().filter(|&&b| b).count();
    if asks > 1 {
        return Err("--single, --count and --no-search exclude each other".to_string());
    }
    if part.is_some() && (count || no_search) {
        return Err("--count and --no-search are over all of R".to_string());
    }
    let question = match (single, count, no_search, part) {
        (true, _, _, p) => Question::Single(p.unwrap_or(Part::All)),
        (_, true, _, _) => Question::Count,
        (_, _, true, _) => Question::NoSearch,
        (_, _, _, Some(p)) => Question::Line(p),
        _ => Question::Describe,
    };
    Ok(Asked {
        file,
        question,
        bounds,
    })
}

fn command(args: &[String], print: Print) -> ExitCode {
    let asked = match parse(args) {
        Ok(a) => a,
        Err(why) => return usage_error(&why),
    };
    let f = call(
        Source::File(Path::new(&asked.file)),
        &[asked.question],
        asked.bounds,
    )
    .pop()
    .expect("one object a question");
    match print {
        Print::Feedback => println!("{}", f.to_json()),
        Print::Outcome => print_outcome(&asked, &f),
    }
    if let Some(fault) = &f.fault {
        eprintln!(
            "error: the kernel failed ({}): {}",
            fault.kind, fault.message
        );
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

/// The outcome under each reading, a line each, read off the object; an
/// invalid program's findings on stderr, as `ein solve` prints them.
fn print_outcome(asked: &Asked, f: &Feedback) {
    match asked.question {
        Question::Describe => println!("einaf outcome · {}", asked.file),
        q => println!("einaf outcome · {} {}", asked.file, q.flags()),
    }
    for r in f.outcome.iter().flatten() {
        println!(
            "  {:<13} {:<23} {}",
            r.outcome.word(),
            r.part.words(),
            r.why
        );
    }
    let invalid = f
        .outcome
        .iter()
        .flatten()
        .any(|r| r.outcome == einaf::kernel::Outcome::Invalid);
    if invalid {
        for d in &f.diagnostics {
            eprintln!("{}", d.message);
        }
    }
}
