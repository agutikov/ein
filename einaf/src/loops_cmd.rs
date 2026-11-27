//! `einaf loops`: **the stop on a loop held to recorded generations**, with
//! no model. `scan` runs the detector ([`einaf::model::Detector`]) over every
//! generation a record keeps with its token ids and says where it would have
//! stopped it; `fixture` writes, for each generation the budget cut in a loop
//! the stop ends, what a test needs to hold that with no vocabulary (its
//! tokens to the stop, the text before the cycle and the cycle's pieces, the
//! record's digests); `bound` reads each recorded generation under a step's
//! grammar through that grammar bounded to so many comment lines in a row,
//! and says at which token it refuses. The last two read the model's
//! vocabulary (the `llama` feature), and nothing of its weights.

use std::io::Read;
use std::process::ExitCode;

use serde::Serialize;

use einaf::model::{Cycle, Generation, LoopStop, Request, find_loop};

use crate::usage_error;

/// One generation of a record: where it is, its request where the record
/// keeps it, and what came back.
struct Read1 {
    record: String,
    line: usize,
    digest: String,
    #[cfg_attr(not(feature = "llama"), allow(dead_code))]
    request: Option<Request>,
    generation: Generation,
}

/// Every generation of a record's text: a call whole, under `recorded` (a
/// probe's line), or slim.
fn generations(record: &str, text: &str) -> Result<Vec<Read1>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("{record}:{}: {e}", i + 1))?;
        let call = v.get("recorded").cloned().unwrap_or(v);
        let Some(g) = call.get("generation").filter(|g| !g.is_null()) else {
            continue;
        };
        let generation: Generation =
            serde_json::from_value(g.clone()).map_err(|e| format!("{record}:{}: {e}", i + 1))?;
        let request = call
            .get("request")
            .map(|r| serde_json::from_value(r.clone()))
            .transpose()
            .map_err(|e| format!("{record}:{}: {e}", i + 1))?;
        out.push(Read1 {
            record: record.to_string(),
            line: i + 1,
            digest: call
                .get("digest")
                .and_then(|d| d.as_str())
                .unwrap_or_default()
                .to_string(),
            request,
            generation,
        });
    }
    Ok(out)
}

/// A record's text: a file, or stdin for `-`.
fn read_record(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut s = String::new();
        std::io::stdin()
            .read_to_string(&mut s)
            .map_err(|e| format!("stdin: {e}"))?;
        Ok(s)
    } else {
        std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
    }
}

/// The options every `loops` subcommand reads: the rule, a label for stdin,
/// the records.
struct Args {
    rule: LoopStop,
    name: Option<String>,
    vocab: Option<String>,
    comment_lines: Option<u32>,
    records: Vec<String>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        rule: LoopStop::STAGE,
        name: None,
        vocab: None,
        comment_lines: None,
        records: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let mut num = |name: &str| -> Result<u32, String> {
            let v = it.next().ok_or(format!("{name} takes a number"))?;
            v.parse().map_err(|_| format!("{name} {v}: not a number"))
        };
        match x.as_str() {
            "--repeats" => a.rule.repeats = num("--repeats")?,
            "--min-tokens" => a.rule.min_tokens = num("--min-tokens")?,
            "--max-period" => a.rule.max_period = num("--max-period")?,
            "--comment-lines" => a.comment_lines = Some(num("--comment-lines")?),
            "--name" => a.name = Some(it.next().ok_or("--name takes a label")?.clone()),
            "--vocab" => a.vocab = Some(it.next().ok_or("--vocab takes a path")?.clone()),
            "-" => a.records.push("-".to_string()),
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            s => a.records.push(s.to_string()),
        }
    }
    a.rule.check()?;
    if a.records.is_empty() {
        return Err("loops takes a RECORD (- for stdin)".to_string());
    }
    Ok(a)
}

pub fn loops(args: &[String]) -> ExitCode {
    let (sub, rest) = match args.split_first() {
        Some((s, r)) => (s.as_str(), r),
        None => return usage_error("loops takes scan, fixture or bound"),
    };
    let a = match parse(rest) {
        Ok(a) => a,
        Err(e) => return usage_error(&e),
    };
    let r = match sub {
        "scan" => scan(&a),
        "fixture" => fixture(&a),
        "bound" => bound(&a),
        s => return usage_error(&format!("loops {s}: scan, fixture or bound")),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// Where the detector fired.
#[derive(Serialize)]
struct Fired {
    /// The tokens generated when it fired.
    at: usize,
    #[serde(flatten)]
    cycle: Cycle,
}

/// **`scan`**: a line a generation.
#[derive(Serialize)]
struct Scanned {
    record: String,
    line: usize,
    digest: String,
    stop: einaf::model::Stop,
    tokens: usize,
    thinking: usize,
    /// Whether the record keeps the generated tokens' ids: a slim call keeps
    /// their digest alone, and is not read.
    ids: bool,
    fired: Option<Fired>,
}

fn each(a: &Args, mut f: impl FnMut(Read1) -> Result<(), String>) -> Result<(), String> {
    for path in &a.records {
        let text = read_record(path)?;
        let label = match (path.as_str(), &a.name) {
            ("-", Some(n)) => n.clone(),
            _ => path.clone(),
        };
        for g in generations(&label, &text)? {
            f(g)?;
        }
    }
    Ok(())
}

fn scan(a: &Args) -> Result<(), String> {
    let (mut n, mut fired) = (0, 0);
    each(a, |g| {
        let made = &g.generation.envelope.generation;
        let hit = find_loop(a.rule, &made.tokens).map(|(at, cycle)| Fired { at, cycle });
        n += 1;
        fired += usize::from(hit.is_some());
        let line = Scanned {
            record: g.record,
            line: g.line,
            digest: g.digest,
            stop: made.stop,
            tokens: made.count(),
            thinking: made.thinking,
            ids: !made.tokens.is_empty(),
            fired: hit,
        };
        println!("{}", serde_json::to_string(&line).expect("a line is JSON"));
        Ok(())
    })?;
    eprintln!("einaf loops: {n} generations, the stop fires on {fired}");
    Ok(())
}

/// **A fixture line**: a generation the budget cut in a loop the stop ends,
/// and the cycle it repeated to the budget, so that a test rebuilds the whole
/// generation, its ids and its text, from its tokens to the stop and holds
/// both to the record's digests. A generation the stop ended gives the same
/// line, its count and digests its own, to the stop; set against a record of
/// the call the budget cut, which keeps its digests alone (a slim call), its
/// rebuilt tokens are that call's.
#[cfg_attr(not(feature = "llama"), allow(dead_code))]
#[derive(Serialize)]
struct Fixture {
    record: String,
    line: usize,
    /// The request's digest.
    digest: String,
    /// How the record says it stopped, and its tokens.
    stop: einaf::model::Stop,
    count: usize,
    /// The envelope's digest of every generated token's id.
    tokens_sha256: String,
    /// `sha256:` of the answer, which is the whole generated text with
    /// thinking off.
    answer_sha256: String,
    /// Where the stop fires, and the cycle.
    at: usize,
    cycle: Cycle,
    /// The generated tokens up to the stop.
    ids: Vec<i32>,
    /// The text of the tokens before the cycle.
    before: String,
    /// Each of the cycle's tokens' pieces, the bytes in hex.
    pieces: Vec<String>,
}

#[cfg(feature = "llama")]
fn fixture(a: &Args) -> Result<(), String> {
    use einaf::model::llama::Vocab;
    let vocab_path = a.vocab.as_ref().ok_or("fixture takes --vocab MODEL")?;
    let vocab = Vocab::load(std::path::Path::new(vocab_path)).map_err(|e| e.to_string())?;
    let (mut n, mut written) = (0, 0);
    each(a, |g| {
        let made = &g.generation.envelope.generation;
        let thinking = g
            .request
            .as_ref()
            .map(|r| r.thinking)
            .unwrap_or(made.thinking > 0);
        let stopped = matches!(
            made.stop,
            einaf::model::Stop::MaxTokens | einaf::model::Stop::Loop
        );
        if !stopped || made.tokens.is_empty() || thinking {
            return Ok(());
        }
        n += 1;
        let Some((at, cycle)) = find_loop(a.rule, &made.tokens) else {
            eprintln!("{}:{}: the stop does not fire", g.record, g.line);
            return Ok(());
        };
        // A generation the stop ended is its own fixture to the stop: the
        // rule fires at its last token, on the cycle its envelope names.
        if made.stop == einaf::model::Stop::Loop
            && (at != made.tokens.len() || made.cycle != Some(cycle))
        {
            return Err(format!(
                "{}:{}: the stop ended it at {} on {:?}, the rule fires at {at} on {cycle:?}",
                g.record,
                g.line,
                made.tokens.len(),
                made.cycle
            ));
        }
        let ids = &made.tokens;
        let p = cycle.period;
        if (cycle.began_at + p..ids.len()).any(|i| ids[i] != ids[i - p]) {
            eprintln!(
                "{}:{}: the cycle the stop found at {at} does not run to the budget",
                g.record, g.line
            );
            return Ok(());
        }
        let mut before = Vec::new();
        for &t in &ids[..cycle.began_at] {
            before.extend(vocab.piece_bytes(t));
        }
        let before = String::from_utf8(before).map_err(|_| {
            format!(
                "{}:{}: the text before the cycle is no UTF-8",
                g.record, g.line
            )
        })?;
        let hex = |b: Vec<u8>| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let pieces = ids[cycle.began_at..cycle.began_at + p]
            .iter()
            .map(|&t| hex(vocab.piece_bytes(t)))
            .collect();
        let f = Fixture {
            record: g.record,
            line: g.line,
            digest: g.digest,
            stop: made.stop,
            count: ids.len(),
            tokens_sha256: einaf::model::tokens_digest(ids),
            answer_sha256: einaf::model::sha256_hex(g.generation.answer.as_bytes()),
            at,
            cycle,
            ids: ids[..at].to_vec(),
            before,
            pieces,
        };
        written += 1;
        println!("{}", serde_json::to_string(&f).expect("a line is JSON"));
        Ok(())
    })?;
    eprintln!("einaf loops: {n} generations the budget cut with thinking off, {written} written");
    Ok(())
}

#[cfg(not(feature = "llama"))]
fn fixture(_: &Args) -> Result<(), String> {
    Err("loops fixture reads the model's vocabulary: build einaf with `--features llama`".into())
}

/// **`bound`**: where a step's grammar bounded to so many comment lines in a
/// row refuses a recorded generation.
#[cfg_attr(not(feature = "llama"), allow(dead_code))]
#[derive(Serialize)]
struct Bounded {
    record: String,
    line: usize,
    digest: String,
    stop: einaf::model::Stop,
    tokens: usize,
    comment_lines: u32,
    /// The first generated token the bounded grammar refuses, by its index,
    /// and the byte of the text its piece begins at; `null` where it takes
    /// every one.
    refused: Option<(usize, usize)>,
    /// The same of the grammar as the request carried it: `null` for every
    /// generation it held.
    refused_unbounded: Option<(usize, usize)>,
}

#[cfg(feature = "llama")]
fn bound(a: &Args) -> Result<(), String> {
    use einaf::model::GrammarStart;
    use einaf::model::llama::Vocab;
    let vocab_path = a.vocab.as_ref().ok_or("bound takes --vocab MODEL")?;
    let n = a.comment_lines.ok_or("bound takes --comment-lines N")?;
    let vocab = Vocab::load(std::path::Path::new(vocab_path)).map_err(|e| e.to_string())?;
    each(a, |g| {
        let made = &g.generation.envelope.generation;
        let Some(grammar) = g.request.as_ref().and_then(|r| r.grammar.clone()) else {
            return Ok(());
        };
        if grammar.start != GrammarStart::First || made.tokens.is_empty() {
            return Ok(());
        }
        let Ok(bounded) = einaf::grammar::steps::bound_comment_lines(&grammar.text, n) else {
            return Ok(());
        };
        let text = &g.generation.answer;
        let read = |t: &str| vocab.read_tokens(t, &grammar.root, text, &made.tokens);
        let b = read(&bounded)?;
        let u = read(&grammar.text)?;
        let line = Bounded {
            record: g.record,
            line: g.line,
            digest: g.digest,
            stop: made.stop,
            tokens: made.count(),
            comment_lines: n,
            refused: b.refused,
            refused_unbounded: u.refused,
        };
        println!("{}", serde_json::to_string(&line).expect("a line is JSON"));
        Ok(())
    })
}

#[cfg(not(feature = "llama"))]
fn bound(_: &Args) -> Result<(), String> {
    Err("loops bound reads the model's vocabulary: build einaf with `--features llama`".into())
}
