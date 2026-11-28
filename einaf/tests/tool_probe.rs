//! **The tool, probed, with no model**: the function's reply is what `ein
//! solve program.ein` prints, stdout and stderr byte for byte, against the
//! binary the gate built (`$EIN_BIN`, or `ein.rs/target/gate/ein`), on
//! programs of the corpus and on refused ones; an episode's turns, its calls
//! and its ends, under a runtime that answers each turn with a text of the
//! test's; and an episode of the model, recorded slim under
//! `tests/fixtures/tool_probe/`, replayed to the episode it recorded.

use std::path::{Path, PathBuf};
use std::process::Command;

use einaf::model::{Failure, Generation, Request, Runtime, Stop};
use einaf::tool_probe::{self, Ended, Input, Options};

fn repo() -> PathBuf {
    ein_corpus::repo_root()
}

fn ein_bin() -> PathBuf {
    let bin = std::env::var_os("EIN_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo().join("ein.rs/target/gate/ein"));
    assert!(
        bin.is_file(),
        "{}: no `ein` binary to compare with; the gate builds it with \
         `cargo test --manifest-path ein.rs/Cargo.toml --profile gate --workspace`, \
         or `cargo build --manifest-path ein.rs/Cargo.toml --profile gate -p ein-cli`, \
         and `$EIN_BIN` names another",
        bin.display()
    );
    bin
}

/// A directory of the test's own under the temporary directory, removed
/// when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let d =
            std::env::temp_dir().join(format!("einaf-tool-probe-{name}-{}", std::process::id()));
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

/// What `ein solve program.ein` prints, run in `dir`: stdout, then stderr.
fn ein_solve(dir: &Path) -> String {
    let out = Command::new(ein_bin())
        .args(["solve", tool_probe::FILE])
        .current_dir(dir)
        .output()
        .expect("ein runs");
    let mut s = String::from_utf8(out.stdout).expect("UTF-8");
    s.push_str(&String::from_utf8(out.stderr).expect("UTF-8"));
    s
}

#[test]
fn the_reply_is_what_ein_solve_prints() {
    let scratch = Scratch::new("reply");
    let corpus = |rel: &str| {
        std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    };
    let programs: Vec<(&str, String)> = vec![
        // One state, the answer query's class with its :goal-text.
        ("examples/zebra3.1.ein", corpus("examples/zebra3.1.ein")),
        // Root dead: R empty, its core.
        (
            "examples/ein-bugs/zebra2-bad.ein",
            corpus("examples/ein-bugs/zebra2-bad.ein"),
        ),
        // A parse error, its notes and repairs.
        (
            "a string where a name goes",
            "(relation likes :why \"{?3} likes\")\n(likes Ann Bob\n(likes \"x\" Bob)\n".to_string(),
        ),
        // A refusal at the load.
        (
            "a relation with no :why",
            "(relation likes)\n(likes Ann Bob)\n".to_string(),
        ),
    ];
    let options = Options {
        reply_chars: usize::MAX,
        ..Options::default()
    };
    for (what, program) in programs {
        std::fs::write(scratch.0.join(tool_probe::FILE), &program).expect("written");
        let binary = ein_solve(&scratch.0);
        let (reply, _) = tool_probe::reply(&program, &options);
        assert_eq!(reply.cut, None, "{what}");
        assert_eq!(
            reply.text, binary,
            "{what}: the reply is not what `ein solve program.ein` prints"
        );
        assert_eq!(reply.printed.text(), binary, "{what}");
    }
}

#[test]
fn a_reply_past_its_cap_keeps_the_read_outs_head_and_the_answer_querys_classes() {
    let program = std::fs::read_to_string(repo().join("examples/zebra3.1.ein")).unwrap();
    let options = Options {
        reply_chars: 3_000,
        ..Options::default()
    };
    let (reply, f) = tool_probe::reply(&program, &options);
    assert!(reply.cut.is_some_and(|c| c > 0));
    assert!(reply.text.chars().count() <= 3_000 + 80, "{}", reply.text);
    assert!(
        reply.text.starts_with("solve · program.ein\n"),
        "{}",
        reply.text
    );
    assert!(
        reply
            .text
            .contains("characters of the output are not shown here")
    );
    assert!(
        reply.text.contains("The Norwegian drinks water"),
        "the answer query's class is the read-out's tail: {}",
        reply.text
    );
    let all = f.outcome.unwrap();
    assert_eq!(all[0].outcome.word(), "one");
}

/// **A runtime that answers each turn with the next of its answers**, each a
/// generation that ended its turn, thinking first, in the envelope of a
/// generation written by the test.
struct Scripted {
    answers: Vec<&'static str>,
    requests: Vec<Request>,
}

impl Runtime for Scripted {
    fn generate(&mut self, request: &Request) -> Result<Generation, Failure> {
        self.requests.push(request.clone());
        let Some(answer) = self.answers.first().copied() else {
            return Err(Failure::NotRecorded {
                digest: request.digest(),
            });
        };
        self.answers.remove(0);
        let envelope = serde_json::json!({
            "schema": "einaf-generation/1",
            "model": {"sha256": "sha256:0", "architecture": "a", "size_label": "s", "quantization": "q",
                      "trained_context": 1, "layers": 1, "vocabulary": 1, "parameters": 1},
            "runtime": {"binding": "b", "binding_version": "0", "llama_cpp": "0", "backend": "CPU",
                        "device": "d", "gpu_layers": 0},
            "context": {"n_ctx": 1, "n_batch": 1, "n_ubatch": 1, "flash_attention": "auto",
                        "device_free_mib_at_load": null, "device_free_mib_loaded": null, "device_total_mib": null},
            "template": null,
            "prompt": {"text_sha256": "sha256:0", "tokens_sha256": "sha256:0", "tokens": 100, "reused": 0},
            "sampler": {"chain": [], "seed": 1},
            "grammar": null,
            "generation": {"tokens": [], "tokens_sha256": "sha256:0", "thinking": 10, "answer": 5,
                           "stop": "end-of-turn", "prompt_ms": 1.0, "generation_ms": 1.0}
        });
        Ok(Generation {
            thinking: "I think.".to_string(),
            answer: answer.to_string(),
            logprobs: None,
            envelope: serde_json::from_value(envelope).expect("an envelope"),
        })
    }
}

const CALL_ONE: &str = "Let me check.\n\n<tool_call>\n<function=ein_solve>\n<parameter=program>\n(relation likes A B :why \"{?3} likes {?4}\")\n(likes Ann Bob)\n(query :goal (likes ?a Bob) :goal-text \"{?a} likes Bob.\")\n(solve :no-search)\n</parameter>\n</function>\n</tool_call>";

const CALL_BROKEN: &str =
    "<tool_call>\n{\"name\": \"ein_solve\", \"arguments\": {\"program\": \"(p)\"}}\n</tool_call>";

#[test]
fn an_episode_runs_each_call_and_ends_at_an_answer() {
    let mut rt = Scripted {
        answers: vec![CALL_BROKEN, CALL_ONE, "Ann likes Bob."],
        requests: Vec::new(),
    };
    let input = Input {
        id: "likes",
        text: "Ann likes Bob.\nWho likes Bob?",
        answer_line: "The answer is one sentence.",
    };
    let mut recorded = Vec::new();
    let e = tool_probe::run(
        &mut rt,
        &input,
        &Options::default(),
        &mut recorded,
        &mut |_| {},
    );
    assert_eq!(e.ended, Ended::Answer);
    assert_eq!(e.answer.as_deref(), Some("Ann likes Bob."));
    assert_eq!(e.turns.len(), 3);
    assert_eq!(recorded.len(), 3);
    assert_eq!(e.calls.len(), 2);
    // The call the harness could not read: its own line, no kernel's.
    assert!(e.calls[0].read.error.is_some());
    assert!(
        e.calls[0].reply.starts_with(tool_probe::UNREAD),
        "{}",
        e.calls[0].reply
    );
    assert_eq!(e.calls[0].outcome, None);
    // The call read: parsed, one, the reply the read-out with its class.
    let c = &e.calls[1];
    assert_eq!(c.turn, 2);
    assert_eq!(c.parsed.as_ref().and_then(|p| p.forms), Some(4));
    assert_eq!(c.outcome.as_deref(), Some("one"));
    assert!(c.reply.contains("“Ann likes Bob.”"), "{}", c.reply);
    // Each turn's request is the conversation so far: the third holds both
    // replies as the function's turns, the model's turns before them with
    // their thinking, and every request keeps the context and declares the
    // one function.
    let einaf::model::Prompt::Chat { messages, tools } = &rt.requests[2].prompt else {
        panic!("a chat");
    };
    let roles: Vec<&str> = messages.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(
        roles,
        ["system", "user", "assistant", "tool", "assistant", "tool"]
    );
    assert_eq!(messages[2].reasoning_content.as_deref(), Some("I think."));
    assert_eq!(messages[5].content, c.reply);
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, tool_probe::NAME);
    assert!(rt.requests.iter().all(|r| r.keep == Some(1)));
    // Each turn may generate what the turns before it left of the budget.
    assert_eq!(rt.requests[1].max_tokens, 65_000 - 15);
    assert_eq!(e.generated, 45);
}

#[test]
fn an_episode_ends_at_its_guard_on_the_calls_with_no_answer() {
    let mut rt = Scripted {
        answers: vec![CALL_ONE, CALL_ONE, CALL_ONE],
        requests: Vec::new(),
    };
    let input = Input {
        id: "likes",
        text: "Ann likes Bob.",
        answer_line: "Who likes Bob?",
    };
    let options = Options {
        max_calls: 2,
        ..Options::default()
    };
    let e = tool_probe::run(&mut rt, &input, &options, &mut Vec::new(), &mut |_| {});
    assert_eq!(e.ended, Ended::MaxCalls);
    assert_eq!(e.answer, None);
    assert_eq!(e.calls.len(), 2);
    assert_eq!(e.turns.len(), 3);
    assert_eq!(e.turns[2].stop, Some(Stop::EndOfTurn));
}

/// The fixture's episode, every call's wall time left out: the one field a
/// replay takes again.
fn without_walls(mut e: tool_probe::Episode) -> tool_probe::Episode {
    for c in &mut e.calls {
        c.kernel_ms = 0.0;
    }
    e
}

#[test]
fn a_recorded_episode_replays_as_recorded() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tool_probe");
    let read = |name: &str| {
        std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    let input: serde_json::Value = serde_json::from_str(&read("input.json")).expect("JSON");
    let recorded: tool_probe::Episode =
        serde_json::from_str(&read("episode.json")).expect("an episode");
    let mut replay =
        einaf::model::replay::Replay::from_jsonl(&read("calls.slim.jsonl")).expect("a record");
    let text = input["text"].as_str().expect("a text");
    let line = input["answer_line"].as_str().expect("an answer line");
    // The episode's own options but its clock, a day: each call runs again
    // through the kernel, and the recorded 60 s is a bound no replay here
    // should depend on the machine to stay under. The options are put back
    // before the comparison, which the clock then does not enter.
    let mut options = recorded.options.clone();
    options.clock_s = ein_corpus::FAR.as_secs_f64();
    let mut e = tool_probe::run(
        &mut replay,
        &Input {
            id: &recorded.id,
            text,
            answer_line: line,
        },
        &options,
        &mut Vec::new(),
        &mut |_| {},
    );
    // Every turn answered by its recorded call, which only a request rendered
    // from the same replies finds: each call's program ran again through the
    // kernel and gave the reply it recorded.
    assert!(
        e.turns.iter().all(|t| t.failure.is_none()),
        "a turn's request is not the one recorded: {:?}",
        e.turns.iter().find_map(|t| t.failure.clone())
    );
    assert!(!recorded.calls.is_empty(), "the fixture's episode calls");
    e.options = recorded.options.clone();
    assert_eq!(without_walls(e), without_walls(recorded));
}
