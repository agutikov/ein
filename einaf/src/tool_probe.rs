//! **The tool, probed**: Ein offered to the model as one function,
//! `ein_solve`, in a conversation the model leads, and nothing holding the
//! syntax. A probe of the arrangement, not the arrangement: one function, one
//! argument, the kernel's reply as `ein solve` prints it, cut to a stated
//! size; no level of a ladder, no fixed text, no judge.
//!
//! **An episode** ([`run`]) is one conversation on one context, kept by the
//! runtime between turns: the system message ([`SYSTEM`]), the function's
//! declaration ([`declaration`]) and the user's message, the text and its
//! answer line. **A turn** is one generation, thinking on as the request
//! says; where its answer holds calls of the function in the model's native
//! form ([`read_calls`]), each call's program goes through the bounded call
//! ([`reply`]) and its reply is the function's turn, and the model is asked
//! again on the same context; a turn with no call is the model's answer, and
//! ends the episode. It ends too at a guard on the calls, at the episode's
//! budget of generated tokens, at a stop that is not the end of a turn, and
//! at a failure of the runtime; an episode cut by any of them has no answer.
//!
//! **What a call is judged by**, for the record and never shown to the
//! model: its parse ([`kernel::parse`]); the question the reply asks, `ein
//! solve`'s description, its outcome among the seven over all of R; and the
//! contract's check on it as a complete program ([`check::check`]).
//!
//! [The tool, probed](../../docs/einaf/13-tool-probe.md) is this module's
//! page.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::catalogue::{self, Catalogue, Size};
use crate::check;
use crate::kernel::{self, Bounds, Printed, Question, Source};
use crate::model::{
    Failure, LoopStop, Message, Prompt, Recorded, Request, Runtime, Sampler, Stop, ToolDecl,
    ToolParam, sha256_hex,
};
use crate::prompts::{self, Shown, Template};

/// The episode's schema.
pub const SCHEMA: &str = "einaf-tool-episode/1";

/// The function's name.
pub const NAME: &str = "ein_solve";

/// Its one parameter.
pub const PARAM: &str = "program";

/// What the parameter is, as the declaration says it.
pub const PARAM_TEXT: &str = "the whole Ein program, as a file would hold it";

/// **The name a program's messages give it**: the file `ein solve` is run
/// on, as the description names it.
pub const FILE: &str = "program.ein";

/// The function's description: what it does, then the excerpt, the catalogue
/// and the examples, whole.
pub const DESCRIPTION: Template = Template {
    file: "tool/ein_solve.v1.md",
    text: include_str!("../prompts/tool/ein_solve.v1.md"),
};

/// The system message: the function offered, recommended and optional.
pub const SYSTEM: Template = Template {
    file: "tool/system.v1.md",
    text: include_str!("../prompts/tool/system.v1.md"),
};

/// **What the harness says of a call it could not read**, in words of its
/// own and none of the kernel's.
pub const UNREAD: &str = "EinAf could not read this call";

/// **How an episode runs.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Options {
    /// The guard on the calls: a call past it ends the episode, with no
    /// answer.
    pub max_calls: u32,
    /// The episode's budget of generated tokens, every turn's thinking
    /// included: each turn may generate what the turns before it left.
    pub budget: u32,
    /// **The reply's cap**, in characters: a longer reply keeps its first
    /// and its last half of the cap, whole lines, and a line between that
    /// says how many characters it left out.
    pub reply_chars: usize,
    /// The bounded call's clock, in seconds; its other bounds are the
    /// kernel's defaults.
    pub clock_s: f64,
    pub thinking: bool,
    pub sampler: Vec<Sampler>,
    pub seed: u32,
    pub loop_stop: Option<LoopStop>,
    /// Whether every turn continues the context the one before it kept.
    pub keep: bool,
    /// Whether the system message is given.
    pub system: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            max_calls: 8,
            budget: 65_000,
            reply_chars: 12_000,
            clock_s: 60.0,
            thinking: true,
            sampler: Sampler::model_default(),
            seed: 1,
            loop_stop: Some(LoopStop::STAGE),
            keep: true,
            system: true,
        }
    }
}

impl Options {
    /// The bounded call's bounds: the kernel's defaults, and the clock.
    pub fn bounds(&self) -> Bounds {
        Bounds {
            clock: Some(Duration::from_secs_f64(self.clock_s)),
            ..Bounds::default()
        }
    }
}

/// **The declaration of `ein_solve`**: its description rendered from
/// [`DESCRIPTION`] with the excerpt, the whole catalogue and the examples'
/// whole programs.
pub fn declaration() -> ToolDecl {
    let mut slots = BTreeMap::new();
    slots.insert(
        "excerpt",
        prompts::EXCERPT
            .render(&BTreeMap::new())
            .expect("the excerpt has no slot"),
    );
    slots.insert("catalogue", Catalogue::new(Size::Whole).text());
    slots.insert(
        "examples",
        prompts::examples_block(&prompts::EXAMPLES, Shown::Whole),
    );
    ToolDecl {
        name: NAME.to_string(),
        description: DESCRIPTION
            .render(&slots)
            .expect("the description renders")
            .trim_end()
            .to_string(),
        parameters: vec![ToolParam {
            name: PARAM.to_string(),
            description: PARAM_TEXT.to_string(),
        }],
    }
}

/// The system message, rendered.
pub fn system() -> String {
    SYSTEM
        .render(&BTreeMap::new())
        .expect("the system message has no slot")
        .trim_end()
        .to_string()
}

/// **A call as the model wrote it**, read out of a turn's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadCall {
    /// The call's text, `<tool_call>` to `</tool_call>` (or to the end).
    pub raw: String,
    /// The function it names, where it names one.
    pub function: Option<String>,
    /// The program, where the call is one of `ein_solve` with its argument.
    pub program: Option<String>,
    /// Why the harness could not read it as such a call.
    pub error: Option<String>,
}

/// **The calls an answer holds**, in the model's native form, as its chat
/// template asks for one:
///
/// ```text
/// <tool_call>
/// <function=ein_solve>
/// <parameter=program>
/// …
/// </parameter>
/// </function>
/// </tool_call>
/// ```
///
/// The argument is the text between `<parameter=program>` and the last
/// `</parameter>` of the call, one new line at either end left out, as
/// `llama-server` reads it. A call that names another function, has no such
/// parameter or is never closed is read with its `error`; a call written
/// inside the thinking is not read (the template asks for it after).
pub fn read_calls(answer: &str) -> Vec<ReadCall> {
    const OPEN: &str = "<tool_call>";
    const CLOSE: &str = "</tool_call>";
    let mut out = Vec::new();
    let mut rest = answer;
    while let Some(i) = rest.find(OPEN) {
        let after = &rest[i + OPEN.len()..];
        let (body, closed, next) = match after.find(CLOSE) {
            Some(j) => (&after[..j], true, &after[j + CLOSE.len()..]),
            None => (after, false, ""),
        };
        let raw = format!("{OPEN}{body}{}", if closed { CLOSE } else { "" });
        out.push(read_one(raw, body, closed));
        rest = next;
    }
    out
}

fn read_one(raw: String, body: &str, closed: bool) -> ReadCall {
    let mut call = ReadCall {
        raw,
        function: None,
        program: None,
        error: None,
    };
    let function = body.find("<function=").and_then(|i| {
        let after = &body[i + "<function=".len()..];
        after.find('>').map(|j| after[..j].trim().to_string())
    });
    call.function = function.clone();
    let open = format!("<parameter={PARAM}>");
    call.error = match (&function, closed) {
        (_, false) => Some("the call is not closed by </tool_call>".to_string()),
        (None, _) => Some("the call names no function as <function=NAME>".to_string()),
        (Some(f), _) if f != NAME => Some(format!(
            "the call names the function {f}, and the one function is {NAME}"
        )),
        (Some(_), _) => match body.find(&open) {
            None => Some(format!("the call has no <parameter={PARAM}>")),
            Some(i) => {
                let after = &body[i + open.len()..];
                match after.rfind("</parameter>") {
                    None => Some(format!("<parameter={PARAM}> is not closed by </parameter>")),
                    Some(j) => {
                        let v = &after[..j];
                        let v = v.strip_prefix('\n').unwrap_or(v);
                        let v = v.strip_suffix('\n').unwrap_or(v);
                        call.program = Some(v.to_string());
                        None
                    }
                }
            }
        },
    };
    call
}

/// **The reply to a program**: what `ein solve program.ein` prints of it,
/// through the bounded call, cut to the options' size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    /// What the function returns.
    pub text: String,
    /// How many characters the cut left out; `None` where it cut nothing.
    pub cut: Option<usize>,
    /// What `ein solve` printed, whole.
    pub printed: Printed,
}

/// **Cut `text` to `cap` characters**: where it is longer, its first lines
/// that fit in half the cap, a line that says how many characters are not
/// shown, and its last lines that fit in the other half.
pub fn cut(text: &str, cap: usize) -> (String, Option<usize>) {
    let n = text.chars().count();
    if n <= cap {
        return (text.to_string(), None);
    }
    let half = cap / 2;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut head = String::new();
    let mut used = 0;
    let mut i = 0;
    while i < lines.len() && used + lines[i].chars().count() <= half {
        used += lines[i].chars().count();
        head.push_str(lines[i]);
        i += 1;
    }
    let mut tail: Vec<&str> = Vec::new();
    let mut tail_used = 0;
    let mut j = lines.len();
    while j > i && tail_used + lines[j - 1].chars().count() <= half {
        tail_used += lines[j - 1].chars().count();
        tail.push(lines[j - 1]);
        j -= 1;
    }
    tail.reverse();
    let left = n - used - tail_used;
    let mut s = head;
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }
    s.push_str(&format!(
        "[… {left} characters of the output are not shown here …]\n"
    ));
    for l in tail {
        s.push_str(l);
    }
    (s, Some(left))
}

/// **Run a program as the function does**: `ein solve`'s description through
/// the bounded call, under the options' bounds, and its print cut.
pub fn reply(program: &str, options: &Options) -> (Reply, kernel::Feedback) {
    let (f, printed) = kernel::solve(
        Source::Text {
            text: program,
            name: FILE,
            base_dir: None,
        },
        Question::Describe,
        options.bounds(),
    );
    let whole = match &f.fault {
        // The kernel failed at its boundary: no program's answer, and no
        // line of the kernel's to show.
        Some(fault) => format!(
            "EinAf: the kernel failed on this program: {}\n",
            fault.message
        ),
        None => printed.text(),
    };
    let (text, left) = cut(&whole, options.reply_chars);
    (
        Reply {
            text,
            cut: left,
            printed,
        },
        f,
    )
}

/// **A call, as the record keeps it.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call {
    /// The turn it was written in, from 1.
    pub turn: usize,
    /// Its number in the episode, from 1.
    pub n: usize,
    pub read: ReadCall,
    /// The parse: how many forms, or every error.
    pub parsed: Option<kernel::Parsed>,
    /// The outcome among the seven over all of R, under the description the
    /// reply asks, and what it was read from.
    pub outcome: Option<String>,
    pub why: Option<String>,
    /// The contract's check on the program as a complete one.
    pub check: Option<check::Checked>,
    /// What the function returned.
    pub reply: String,
    /// How many characters the reply's cut left out.
    pub cut: Option<usize>,
    /// The wall time of the reply, in milliseconds.
    pub kernel_ms: f64,
}

/// **A turn**, as the record keeps it: one generation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub n: usize,
    /// The request's digest, which its call in `calls.jsonl` is found by.
    pub digest: String,
    pub prompt_tokens: usize,
    /// The prompt's tokens the kept context held, not evaluated again.
    pub reused: usize,
    pub thinking_tokens: usize,
    pub answer_tokens: usize,
    pub stop: Option<Stop>,
    pub generation_ms: f64,
    pub thinking: String,
    pub answer: String,
    /// How many calls its answer holds.
    pub calls: usize,
    /// Whether its thinking holds the text of a call, which is not read.
    pub call_in_thinking: bool,
    /// The runtime's failure, where the call failed.
    pub failure: Option<Failure>,
}

/// **Why an episode ended.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ended {
    /// A turn with no call: the model's answer.
    Answer,
    /// A call past the guard.
    MaxCalls,
    /// The episode's budget of generated tokens was spent.
    Budget,
    /// A turn stopped otherwise than at its end: a loop, the context.
    Stopped,
    /// The runtime failed.
    Failure,
}

/// **An episode**, as the record keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Episode {
    /// [`SCHEMA`].
    pub schema: String,
    pub id: String,
    pub options: Options,
    /// The digests of what the prompt is made of: the description's
    /// template and the rendered declaration, the system message's
    /// template, the text and the answer line.
    pub digests: BTreeMap<String, String>,
    pub turns: Vec<Turn>,
    pub calls: Vec<Call>,
    pub ended: Ended,
    /// The model's answer, the last turn's when it holds no call; `None`
    /// where the episode ended otherwise.
    pub answer: Option<String>,
    /// Generated tokens, every turn's.
    pub generated: usize,
}

/// **What an episode is given**: an id, the problem's text, its answer
/// line.
pub struct Input<'a> {
    pub id: &'a str,
    pub text: &'a str,
    pub answer_line: &'a str,
}

/// The user's message: the text, a blank line, the answer line.
pub fn user_message(text: &str, answer_line: &str) -> String {
    format!("{}\n\n{}", text.trim_end(), answer_line.trim_end())
}

/// **The messages an episode begins with**: the system message where the
/// options give it, and the user's.
pub fn first_messages(input: &Input<'_>, options: &Options) -> Vec<Message> {
    let mut messages = Vec::new();
    if options.system {
        messages.push(Message::new("system", system()));
    }
    messages.push(Message::new(
        "user",
        user_message(input.text, input.answer_line),
    ));
    messages
}

/// **A turn's request**: the conversation so far, the function declared,
/// the options' decoding, and what the budget leaves.
pub fn request(
    messages: &[Message],
    decl: &ToolDecl,
    options: &Options,
    max_tokens: u32,
) -> Request {
    Request {
        prompt: Prompt::Chat {
            messages: messages.to_vec(),
            tools: vec![decl.clone()],
        },
        thinking: options.thinking,
        grammar: None,
        sampler: options.sampler.clone(),
        seed: options.seed,
        max_tokens,
        logprobs: None,
        keep: options.keep.then_some(1),
        loop_stop: options.loop_stop,
        prefill: None,
        think_budget: None,
    }
}

/// **Run one episode**, each turn answered by `runtime`, every call appended
/// to `recorded`; `progress` is told each turn and each call as they end.
pub fn run(
    runtime: &mut dyn Runtime,
    input: &Input<'_>,
    options: &Options,
    recorded: &mut Vec<Recorded>,
    progress: &mut dyn FnMut(&str),
) -> Episode {
    let decl = declaration();
    let mut digests = BTreeMap::new();
    digests.insert("description_template".to_string(), DESCRIPTION.sha256());
    digests.insert(
        "declaration".to_string(),
        sha256_hex(serde_json::to_string(&decl).expect("JSON").as_bytes()),
    );
    digests.insert("system_template".to_string(), SYSTEM.sha256());
    digests.insert("text".to_string(), sha256_hex(input.text.as_bytes()));
    digests.insert(
        "answer_line".to_string(),
        sha256_hex(input.answer_line.as_bytes()),
    );
    let mut messages = first_messages(input, options);
    let catalogue = Catalogue::new(Size::Whole);
    let generated_rules = catalogue::generated();
    let mut episode = Episode {
        schema: SCHEMA.to_string(),
        id: input.id.to_string(),
        options: options.clone(),
        digests,
        turns: Vec::new(),
        calls: Vec::new(),
        ended: Ended::Answer,
        answer: None,
        generated: 0,
    };
    loop {
        let left = options.budget as usize - episode.generated.min(options.budget as usize);
        if left == 0 {
            episode.ended = Ended::Budget;
            break;
        }
        let request = request(&messages, &decl, options, left as u32);
        let result = runtime.generate(&request);
        recorded.push(Recorded::new(&request, &result));
        let n = episode.turns.len() + 1;
        let g = match result {
            Ok(g) => g,
            Err(failure) => {
                progress(&format!("turn {n}: {failure}"));
                episode.turns.push(Turn {
                    n,
                    digest: request.digest(),
                    prompt_tokens: 0,
                    reused: 0,
                    thinking_tokens: 0,
                    answer_tokens: 0,
                    stop: None,
                    generation_ms: 0.0,
                    thinking: String::new(),
                    answer: String::new(),
                    calls: 0,
                    call_in_thinking: false,
                    failure: Some(failure),
                });
                episode.ended = Ended::Failure;
                break;
            }
        };
        let e = &g.envelope;
        let count = e.generation.count();
        episode.generated += count;
        let calls = if e.generation.stop == Stop::EndOfTurn {
            read_calls(&g.answer)
        } else {
            Vec::new()
        };
        progress(&format!(
            "turn {n}: {} prompt tokens ({} reused), {} thinking, {} answer, {:?}, {:.1} s; {} call(s)",
            e.prompt.tokens,
            e.prompt.reused,
            e.generation.thinking,
            e.generation.answer,
            e.generation.stop,
            e.generation.generation_ms / 1e3,
            calls.len()
        ));
        episode.turns.push(Turn {
            n,
            digest: request.digest(),
            prompt_tokens: e.prompt.tokens,
            reused: e.prompt.reused,
            thinking_tokens: e.generation.thinking,
            answer_tokens: e.generation.answer,
            stop: Some(e.generation.stop),
            generation_ms: e.generation.generation_ms,
            thinking: g.thinking.clone(),
            answer: g.answer.clone(),
            calls: calls.len(),
            call_in_thinking: g.thinking.contains("<tool_call>"),
            failure: None,
        });
        if e.generation.stop != Stop::EndOfTurn {
            episode.ended = if e.generation.stop == Stop::MaxTokens {
                Ended::Budget
            } else {
                Ended::Stopped
            };
            break;
        }
        if calls.is_empty() {
            episode.answer = Some(g.answer.clone());
            episode.ended = Ended::Answer;
            break;
        }
        let mut replies = Vec::new();
        let mut past_guard = false;
        for read in calls {
            if episode.calls.len() as u32 >= options.max_calls {
                past_guard = true;
                break;
            }
            let call = judge_call(
                read,
                n,
                episode.calls.len() + 1,
                input.text,
                options,
                &catalogue,
                &generated_rules,
            );
            progress(&format!(
                "  call {}: {} in {:.1} s, {} characters back{}",
                call.n,
                call.outcome.as_deref().unwrap_or("not read"),
                call.kernel_ms / 1e3,
                call.reply.chars().count(),
                match call.cut {
                    Some(c) => format!(" ({c} cut)"),
                    None => String::new(),
                }
            ));
            replies.push(call.reply.clone());
            episode.calls.push(call);
        }
        if past_guard {
            episode.ended = Ended::MaxCalls;
            break;
        }
        messages.push(Message {
            role: "assistant".to_string(),
            content: g.answer.clone(),
            reasoning_content: options.thinking.then(|| g.thinking.clone()),
        });
        for r in replies {
            messages.push(Message::new("tool", r));
        }
    }
    episode
}

/// A call read, run and judged.
fn judge_call(
    read: ReadCall,
    turn: usize,
    n: usize,
    text: &str,
    options: &Options,
    catalogue: &Catalogue,
    generated: &catalogue::Generated,
) -> Call {
    let t = Instant::now();
    let Some(program) = read.program.clone() else {
        let reply = format!(
            "{UNREAD}: {}. Write the call as the format above says, the whole program as the parameter {PARAM}.\n",
            read.error.as_deref().unwrap_or("no program")
        );
        return Call {
            turn,
            n,
            read,
            parsed: None,
            outcome: None,
            why: None,
            check: None,
            reply,
            cut: None,
            kernel_ms: t.elapsed().as_secs_f64() * 1e3,
        };
    };
    let (r, f) = reply(&program, options);
    let kernel_ms = t.elapsed().as_secs_f64() * 1e3;
    let parsed = kernel::parse(&program, FILE);
    let all = f
        .outcome
        .as_ref()
        .and_then(|o| o.iter().find(|r| r.part == kernel::Part::All));
    let source = Source::Text {
        text: &program,
        name: FILE,
        base_dir: None,
    };
    let root = kernel::root(source, options.bounds());
    let checked = check::check(&check::Input {
        program: &program,
        name: FILE,
        step: 3,
        text,
        catalogue,
        generated,
        step1: None,
        root: &root,
    });
    Call {
        turn,
        n,
        read,
        parsed: Some(parsed),
        outcome: all.map(|r| r.outcome.word().to_string()),
        why: all.map(|r| r.why.clone()),
        check: Some(checked),
        reply: r.text,
        cut: r.cut,
        kernel_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_native_call_is_read_and_its_program_kept_whole() {
        let a = "Let me check.\n\n<tool_call>\n<function=ein_solve>\n<parameter=program>\n(relation p A :why \"a {?3}\")\n(p \"x\")\n</parameter>\n</function>\n</tool_call>";
        let c = read_calls(a);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].function.as_deref(), Some("ein_solve"));
        assert_eq!(
            c[0].program.as_deref(),
            Some("(relation p A :why \"a {?3}\")\n(p \"x\")")
        );
        assert_eq!(c[0].error, None);
        assert!(c[0].raw.starts_with("<tool_call>") && c[0].raw.ends_with("</tool_call>"));
    }

    #[test]
    fn a_call_the_harness_cannot_read_says_why() {
        let other = read_calls(
            "<tool_call>\n<function=solve>\n<parameter=program>\nx\n</parameter>\n</function>\n</tool_call>",
        );
        assert!(
            other[0]
                .error
                .as_deref()
                .unwrap()
                .contains("the function solve")
        );
        let json = read_calls(
            "<tool_call>\n{\"name\": \"ein_solve\", \"arguments\": {\"program\": \"(p)\"}}\n</tool_call>",
        );
        assert!(
            json[0]
                .error
                .as_deref()
                .unwrap()
                .contains("names no function")
        );
        let open = read_calls("<tool_call>\n<function=ein_solve>\n<parameter=program>\n(p)");
        assert!(open[0].error.as_deref().unwrap().contains("not closed"));
        let two = read_calls(
            "<tool_call>\n<function=ein_solve>\n<parameter=program>\n(p)\n</parameter>\n</function>\n</tool_call>\n<tool_call>\n<function=ein_solve>\n<parameter=program>\n(q)\n</parameter>\n</function>\n</tool_call>",
        );
        assert_eq!(
            two.iter()
                .map(|c| c.program.clone().unwrap())
                .collect::<Vec<_>>(),
            ["(p)", "(q)"]
        );
        assert!(read_calls("no call here").is_empty());
    }

    #[test]
    fn a_long_reply_keeps_its_head_and_its_tail() {
        let text: String = (0..100).map(|i| format!("line {i:03}\n")).collect();
        let (short, none) = cut(&text, 10_000);
        assert_eq!((short.as_str(), none), (text.as_str(), None));
        let (s, left) = cut(&text, 200);
        assert!(s.starts_with("line 000\n"), "{s}");
        assert!(s.ends_with("line 099\n"), "{s}");
        assert!(s.contains("characters of the output are not shown here"));
        // Eleven lines of nine characters fit in each half of 200.
        assert_eq!(left, Some(900 - 22 * 9));
    }

    #[test]
    fn the_declaration_carries_the_excerpt_the_catalogue_and_the_examples() {
        let d = declaration();
        assert_eq!(d.name, NAME);
        assert_eq!(d.parameters.len(), 1);
        assert!(d.description.contains("# Ein: what a program is, in brief"));
        assert!(
            d.description
                .contains("# The catalogue: the theories of the standard library")
        );
        assert!(d.description.contains("There are three stalls in a row."));
        assert!(!d.description.contains("{{"));
        assert!(!system().contains("%%"));
    }
}
