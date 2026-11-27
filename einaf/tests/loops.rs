//! **The stop on a loop, held with no model** on the generations the gate
//! has: it ends each generation the budget cut in a loop, at the token
//! named, and no generation that ended by itself; what it ends is the
//! recorded generation, token for token, up to that token; and an output it
//! ends is read as the budget's cut is, the same forms kept.
//!
//! - **`fixtures/loops/loops.jsonl`**: the recorded generations, thinking
//!   off, that ran to their budget in a cycle the stop ends, each with its
//!   tokens up to the stop, the text before the cycle and the cycle's pieces
//!   (`einaf loops fixture`, with the model's vocabulary), and the record's
//!   digests of the whole generation's ids and of its text. The whole
//!   generation is rebuilt from them, the cycle repeated to the budget, and
//!   held to both digests: so a stop changes no token before it, and what it
//!   leaves out is the cycle again.
//! - **`fixtures/loops/ended.jsonl`**: the recorded generations that ended
//!   by themselves and come closest to the rule, a stretch repeated two
//!   times and a quarter at most; and every generation with its ids in the
//!   gate's other fixtures of the model.
//! - **A run reads a stop on a loop as a cut by the budget**: the forms
//!   written before it kept, and its step's `stop` the loop.

use std::path::PathBuf;

use serde::Deserialize;

use einaf::formalize::{self, Cut, Input, Options};
use einaf::model::{
    Cycle, Failure, Generation, LoopStop, Recorded, Request, Runtime, Stop, find_loop,
    first_fenced_block, sha256_hex, tokens_digest,
};
use einaf::prompts;

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(package().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// A line of `fixtures/loops/loops.jsonl`.
#[derive(Deserialize)]
struct Looped {
    from: String,
    stop: Stop,
    count: usize,
    tokens_sha256: String,
    answer_sha256: String,
    at: usize,
    cycle: Cycle,
    ids: Vec<i32>,
    before: String,
    pieces: Vec<String>,
}

impl Looped {
    fn piece(&self, i: usize) -> Vec<u8> {
        let hex = &self.pieces[(i - self.cycle.began_at) % self.cycle.period];
        (0..hex.len())
            .step_by(2)
            .map(|k| u8::from_str_radix(&hex[k..k + 2], 16).expect("hex"))
            .collect()
    }

    /// The generated text up to the `n`-th token: the text before the
    /// cycle, then the cycle's pieces in turn.
    fn text_to(&self, n: usize) -> String {
        let mut b = self.before.as_bytes().to_vec();
        for i in self.cycle.began_at..n {
            b.extend(self.piece(i));
        }
        String::from_utf8_lossy(&b).into_owned()
    }

    /// Every generated token's id, the cycle repeated to the budget.
    fn ids_to_budget(&self) -> Vec<i32> {
        let mut v = self.ids[..self.cycle.began_at].to_vec();
        for i in self.cycle.began_at..self.count {
            v.push(self.ids[self.cycle.began_at + (i - self.cycle.began_at) % self.cycle.period]);
        }
        v
    }
}

fn looped() -> Vec<Looped> {
    read("tests/fixtures/loops/loops.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("a fixture line"))
        .collect()
}

#[test]
fn the_stop_ends_each_recorded_loop_at_the_token_named_and_changes_none_before_it() {
    let all = looped();
    assert!(all.len() >= 9, "{} loops", all.len());
    for l in &all {
        assert_eq!(l.stop, Stop::MaxTokens, "{}", l.from);
        assert_eq!(
            find_loop(LoopStop::STAGE, &l.ids),
            Some((l.at, l.cycle)),
            "{}: the stop fires where the fixture says",
            l.from
        );
        assert_eq!(l.ids.len(), l.at, "{}", l.from);
        // The generation the budget cut is the tokens to the stop, then the
        // cycle again to the budget: the record's digest of its ids.
        let whole = l.ids_to_budget();
        assert_eq!(whole.len(), l.count);
        assert_eq!(
            tokens_digest(&whole),
            l.tokens_sha256,
            "{}: the ids to the stop and the cycle repeated are the recorded generation",
            l.from
        );
        // And its text, with thinking off the answer, is the record's.
        assert_eq!(
            sha256_hex(l.text_to(l.count).as_bytes()),
            l.answer_sha256,
            "{}: the text rebuilt is the recorded answer",
            l.from
        );
        // The stop saves the budget's rest.
        assert!(l.at < l.count, "{}", l.from);
    }
    let saved: usize = all.iter().map(|l| l.count - l.at).sum();
    let spent: usize = all.iter().map(|l| l.count).sum();
    println!(
        "{} loops stopped; {saved} of their {spent} tokens the stop does not generate",
        all.len()
    );
}

/// **The invariance of the readers**: read as the one shot reads an output
/// the budget cut (its first fenced block, the forms written before the cut,
/// repeats dropped), an output the stop ended keeps the forms the budget's
/// cut keeps.
#[test]
fn the_forms_kept_under_the_stop_are_the_forms_the_budgets_cut_keeps() {
    let read_as_cut = |answer: &str| {
        let block = first_fenced_block(answer).unwrap_or_else(|| answer.to_string());
        formalize::keep_forms(&block).0
    };
    for l in &looped() {
        let at_stop = read_as_cut(&l.text_to(l.at));
        let at_budget = read_as_cut(&l.text_to(l.count));
        assert_eq!(at_stop, at_budget, "{}", l.from);
    }
}

/// A line of `fixtures/loops/ended.jsonl`.
#[derive(Deserialize)]
struct Ended {
    from: String,
    stop: Stop,
    tokens_sha256: String,
    ids: Vec<i32>,
}

/// Every generation of a record, whole or under `recorded`.
fn recorded(rel: &str) -> Vec<Generation> {
    read(rel)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).expect("JSON");
            let call = v.get("recorded").cloned().unwrap_or(v);
            serde_json::from_value::<Recorded>(call)
                .ok()
                .and_then(|r| r.generation)
        })
        .collect()
}

#[test]
fn the_stop_ends_no_generation_that_ended_by_itself() {
    let mut n = 0;
    for l in read("tests/fixtures/loops/ended.jsonl")
        .lines()
        .filter(|l| !l.trim().is_empty())
    {
        let e: Ended = serde_json::from_str(l).expect("a fixture line");
        assert_eq!(e.stop, Stop::EndOfTurn, "{}", e.from);
        assert_eq!(tokens_digest(&e.ids), e.tokens_sha256, "{}", e.from);
        assert_eq!(find_loop(LoopStop::STAGE, &e.ids), None, "{}", e.from);
        n += 1;
    }
    for rel in [
        "tests/fixtures/model/calls.jsonl",
        "tests/fixtures/model/probe_lines.jsonl",
        "tests/fixtures/steps/bob1/calls.jsonl",
    ] {
        for g in recorded(rel) {
            let ids = &g.envelope.generation.tokens;
            assert!(!ids.is_empty(), "{rel}: a whole record keeps the ids");
            assert_eq!(g.envelope.generation.stop, Stop::EndOfTurn, "{rel}");
            assert_eq!(find_loop(LoopStop::STAGE, ids), None, "{rel}");
            n += 1;
        }
    }
    assert!(n >= 14, "{n} generations");
    println!("{n} generations that ended by themselves; the stop ends none");
}

/// A runtime that answers every request with one generation, and the
/// requests it was asked.
struct One {
    generation: Generation,
    asked: Vec<Request>,
}

impl Runtime for One {
    fn generate(&mut self, request: &Request) -> Result<Generation, Failure> {
        self.asked.push(request.clone());
        Ok(self.generation.clone())
    }
}

#[test]
fn a_run_asks_for_the_stop_and_reads_a_stop_on_a_loop_as_a_cut_by_the_budget() {
    let line = read("tests/fixtures/model/calls.jsonl")
        .lines()
        .next()
        .expect("a recorded call")
        .to_string();
    let mut g = serde_json::from_str::<Recorded>(&line)
        .expect("a record")
        .generation
        .expect("a generation");
    // Step 1 wrote two statements, then a fact again and again, and was
    // stopped inside its fifth time.
    g.answer = "```ein\n(older Ann Bob :source \"Ann is older than Bob.\")\n\
                (older Bob Cy :source \"Bob is older than Cy.\")\n"
        .to_string()
        + &"(older Bob Cy :source \"Bob is older than Cy.\")\n".repeat(4)
        + "(older Bob Cy :source";
    g.envelope.generation.stop = Stop::Loop;
    g.envelope.generation.cycle = Some(Cycle {
        began_at: 20,
        period: 12,
    });
    let input = Input {
        id: "loop".to_string(),
        text: "Ann is older than Bob. Bob is older than Cy. Who is the youngest?".to_string(),
        answer_line: prompts::answer_line("generic").expect("an answer line"),
    };
    let options = Options {
        cut: Cut::KeepForms,
        loop_stop: Some(LoopStop::STAGE),
        ..Options::default()
    };
    let mut rt = One {
        generation: g,
        asked: Vec::new(),
    };
    let mut calls = Vec::new();
    let run = formalize::run(&mut rt, &input, options, &mut calls);
    assert!(
        rt.asked
            .iter()
            .all(|r| r.loop_stop == Some(LoopStop::STAGE)),
        "every request asks for the stop"
    );
    let s1 = &run.steps[0];
    assert_eq!(s1.stop.as_deref(), Some("loop"));
    let cut = s1.cut.as_ref().expect("read as a cut");
    assert_eq!((cut.kept, cut.repeats), (2, 4));
    assert_eq!(
        s1.output.as_deref(),
        Some(
            "(older Ann Bob :source \"Ann is older than Bob.\")\n\
             (older Bob Cy :source \"Bob is older than Cy.\")\n"
        )
    );
    // With no stop asked, the requests are as they were.
    let mut rt = One {
        generation: rt.generation.clone(),
        asked: Vec::new(),
    };
    formalize::run(&mut rt, &input, Options::default(), &mut Vec::new());
    assert!(rt.asked.iter().all(|r| r.loop_stop.is_none()));
    assert!(
        rt.asked
            .iter()
            .all(|r| !serde_json::to_string(r).unwrap().contains("loop_stop"))
    );
}
