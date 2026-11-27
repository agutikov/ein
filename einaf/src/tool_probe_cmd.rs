//! `einaf tool-probe`: the tool, probed ([`einaf::tool_probe`]). `run` one
//! episode, a text and its answer line, the function `ein_solve` offered,
//! its record under a folder; `reply` what the function returns for a
//! program, with no model; `declaration` the function as the model is given
//! it; `request` an episode's first request, as `einaf render` takes it;
//! `tokens` how many of the model's tokens a text is, its special tokens
//! parsed (`llama`).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use einaf::model::{Sampler, sha256_hex};
use einaf::tool_probe::{self, Episode, Input, Options};

use crate::model_cmd::RuntimeArgs;
use crate::usage_error;

/// `einaf tool-probe run|reply|declaration|request …`.
pub fn tool_probe(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("reply") => reply(&args[1..]),
        Some("declaration") => declaration(&args[1..]),
        Some("request") => request(&args[1..]),
        Some("tokens") => tokens(&args[1..]),
        _ => usage_error("tool-probe takes run, reply, declaration, request or tokens"),
    }
}

/// The options an episode takes, and the files it is given.
struct Taken {
    options: Options,
    text: Option<PathBuf>,
    line: Option<PathBuf>,
    id: Option<String>,
    out: Option<PathBuf>,
}

impl Taken {
    fn new() -> Self {
        Taken {
            options: Options::default(),
            text: None,
            line: None,
            id: None,
            out: None,
        }
    }

    /// Take an option at `a`; `false` where `a` is none of these.
    fn take(&mut self, a: &str, it: &mut std::slice::Iter<'_, String>) -> Result<bool, String> {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} takes a value"));
        let number = |name: &str, v: String| -> Result<u64, String> {
            v.parse().map_err(|_| format!("{name} {v}: not a number"))
        };
        let o = &mut self.options;
        match a {
            "--text" => self.text = Some(value(a)?.into()),
            "--line" => self.line = Some(value(a)?.into()),
            "--id" => self.id = Some(value(a)?),
            "--out" => self.out = Some(value(a)?.into()),
            "--seed" => o.seed = number(a, value(a)?)? as u32,
            "--max-calls" => o.max_calls = number(a, value(a)?)? as u32,
            "--budget" => o.budget = number(a, value(a)?)? as u32,
            "--reply-chars" => o.reply_chars = number(a, value(a)?)? as usize,
            "-T" | "--max-time" => {
                let v = value(a)?;
                o.clock_s = v
                    .parse()
                    .map_err(|_| format!("{a} {v}: not a number of seconds"))?;
            }
            "--greedy" => o.sampler = Sampler::greedy(),
            "--thinking-off" => o.thinking = false,
            "--no-loop-stop" => o.loop_stop = None,
            "--no-keep" => o.keep = false,
            "--no-system" => o.system = false,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn input(&self) -> Result<(String, String, String), String> {
        let read = |p: &Option<PathBuf>, name: &str| -> Result<String, String> {
            let p = p.as_ref().ok_or(format!("{name} is required"))?;
            std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
        };
        let text = read(&self.text, "--text FILE")?;
        let line = read(&self.line, "--line FILE")?;
        let id = self.id.clone().unwrap_or_else(|| {
            self.text
                .as_ref()
                .and_then(|p| p.file_stem())
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "episode".to_string())
        });
        Ok((id, text, line))
    }
}

/// `einaf tool-probe run --text FILE --line FILE --out DIR RUNTIME [options]`:
/// one episode, its record under DIR: `calls.jsonl`, every turn's call
/// whole; `calls.slim.jsonl`, the same slim; `episode.json`, the episode.
fn run(args: &[String]) -> ExitCode {
    let mut rt = RuntimeArgs::new();
    let mut t = Taken::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match rt.take(a, &mut it) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(e) => return usage_error(&e),
        }
        match t.take(a, &mut it) {
            Ok(true) => {}
            Ok(false) => return usage_error(&format!("unknown argument {a}")),
            Err(e) => return usage_error(&e),
        }
    }
    let (id, text, line) = match t.input() {
        Ok(x) => x,
        Err(e) => return usage_error(&e),
    };
    let Some(out) = t.out.clone() else {
        return usage_error("--out DIR is required");
    };
    let mut runtime = match rt.open() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let mut recorded = Vec::new();
    let input = Input {
        id: &id,
        text: &text,
        answer_line: &line,
    };
    let episode = tool_probe::run(
        runtime.as_mut(),
        &input,
        &t.options,
        &mut recorded,
        &mut |line| eprintln!("einaf: {id}: {line}"),
    );
    if let Err(e) = write(&out, &episode, &recorded) {
        eprintln!("error: {e}");
        return ExitCode::from(1);
    }
    eprintln!(
        "einaf: {id}: {} turn(s), {} call(s), {} tokens generated, ended {:?}",
        episode.turns.len(),
        episode.calls.len(),
        episode.generated,
        episode.ended
    );
    match &episode.answer {
        Some(a) => println!("{a}"),
        None => println!("(no answer: the episode ended {:?})", episode.ended),
    }
    ExitCode::SUCCESS
}

fn write(out: &Path, episode: &Episode, recorded: &[einaf::model::Recorded]) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let lines = |f: &dyn Fn(&einaf::model::Recorded) -> String| -> String {
        recorded.iter().map(|r| f(r) + "\n").collect()
    };
    let whole = lines(&|r| serde_json::to_string(r).expect("JSON"));
    let slim = lines(&|r| serde_json::to_string(&r.slim()).expect("JSON"));
    let ep = serde_json::to_string_pretty(episode).expect("JSON") + "\n";
    for (name, text) in [
        ("calls.jsonl", whole),
        ("calls.slim.jsonl", slim),
        ("episode.json", ep),
    ] {
        let p = out.join(name);
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

/// `einaf tool-probe reply PROGRAM [--reply-chars N] [-T S]`: what the
/// function returns for a program, on stdout; its outcome on stderr.
fn reply(args: &[String]) -> ExitCode {
    let mut t = Taken::new();
    let mut file = None::<PathBuf>;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match t.take(a, &mut it) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(e) => return usage_error(&e),
        }
        if a.starts_with('-') {
            return usage_error(&format!("unknown option {a}"));
        }
        file = Some(a.into());
    }
    let Some(file) = file else {
        return usage_error("tool-probe reply takes a PROGRAM");
    };
    let program = match std::fs::read_to_string(&file) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {}: {e}", file.display());
            return ExitCode::from(2);
        }
    };
    let (r, f) = tool_probe::reply(&program, &t.options);
    print!("{}", r.text);
    let outcome = f
        .outcome
        .iter()
        .flatten()
        .find(|o| o.part == einaf::kernel::Part::All)
        .map(|o| o.outcome.word())
        .unwrap_or("none: the kernel faulted");
    eprintln!(
        "einaf: {} characters back{}; the outcome over all of R: {outcome}",
        r.text.chars().count(),
        match r.cut {
            Some(c) => format!(", {c} cut"),
            None => String::new(),
        }
    );
    ExitCode::SUCCESS
}

/// `einaf tool-probe declaration [--json]`: the function as the model is
/// given it, its description as text (or the declaration as JSON), and its
/// digests on stderr.
fn declaration(args: &[String]) -> ExitCode {
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            s => return usage_error(&format!("unknown argument {s}")),
        }
    }
    let d = tool_probe::declaration();
    let as_json = serde_json::to_string(&d).expect("JSON");
    if json {
        println!("{as_json}");
    } else {
        println!("{}", d.description);
    }
    eprintln!(
        "einaf: {} ({} bytes of description), the declaration {}; the system message {}",
        tool_probe::DESCRIPTION.file,
        d.description.len(),
        sha256_hex(as_json.as_bytes()),
        tool_probe::SYSTEM.sha256()
    );
    ExitCode::SUCCESS
}

/// `einaf tool-probe request --text FILE --line FILE [options]`: an
/// episode's first request, as JSON, as `einaf render` and `einaf generate`
/// take it.
fn request(args: &[String]) -> ExitCode {
    let mut t = Taken::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match t.take(a, &mut it) {
            Ok(true) => {}
            Ok(false) => return usage_error(&format!("unknown argument {a}")),
            Err(e) => return usage_error(&e),
        }
    }
    let (id, text, line) = match t.input() {
        Ok(x) => x,
        Err(e) => return usage_error(&e),
    };
    let input = Input {
        id: &id,
        text: &text,
        answer_line: &line,
    };
    let o = &t.options;
    let r = tool_probe::request(
        &tool_probe::first_messages(&input, o),
        &tool_probe::declaration(),
        o,
        o.budget,
    );
    println!("{}", serde_json::to_string(&r).expect("JSON"));
    ExitCode::SUCCESS
}

/// `einaf tool-probe tokens MODEL FILE...`: each file's length in the
/// model's tokens, the chat template's markers each one token, as a rendered
/// prompt is tokenised.
#[cfg(feature = "llama")]
fn tokens(args: &[String]) -> ExitCode {
    let Some((model, files)) = args.split_first() else {
        return usage_error("tool-probe tokens takes MODEL FILE...");
    };
    let vocab = match einaf::model::llama::Vocab::load(Path::new(model)) {
        Ok(v) => v,
        Err(f) => {
            eprintln!("error: {f}");
            return ExitCode::from(1);
        }
    };
    for f in files {
        match std::fs::read_to_string(f) {
            Ok(text) => println!(
                "{f}: {} bytes, {} tokens",
                text.len(),
                vocab.special_tokens(&text).len()
            ),
            Err(e) => {
                eprintln!("error: {f}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    ExitCode::SUCCESS
}

#[cfg(not(feature = "llama"))]
fn tokens(_: &[String]) -> ExitCode {
    eprintln!(
        "error: this einaf is built without the model's runtime; build it with `--features cuda` (or `llama`)"
    );
    ExitCode::from(2)
}
