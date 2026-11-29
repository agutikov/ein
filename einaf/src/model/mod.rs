//! **The model's runtime**: one trait, [`Runtime`], through which EinAf asks
//! the model for a generation, and what every call returns, a [`Generation`]
//! with its [`Envelope`], or a typed [`Failure`].
//!
//! Two implementations: [`replay::Replay`], which answers from a record and
//! needs no model, and is what the offline tests use; and, behind the `llama`
//! feature, `llama::Llama`, the binding to llama.cpp, the model in EinAf's
//! process. (A third, over `llama-server`, was to be written only if no
//! binding served; one did.) The chat template the model's file carries
//! is rendered by EinAf ([`template`]), so a rendered prompt is the same
//! with the feature or without it.
//!
//! **A request is data**: its messages, whether the model thinks, the
//! grammar and where it begins, the sampler chain in order, the seed, the
//! budget of generated tokens. Its digest, [`Request::digest`], is what a
//! record is found by. **A generation keeps the thinking apart from the
//! answer**, and counts each; reaching the budget is a [`Stop`], not a
//! failure. There is no transport, so there is no retry.
//!
//! [The model's runtime](../../../docs/einaf/05-model.md) is this module's
//! page.

pub mod again;
pub mod replay;
pub mod template;

#[cfg(feature = "llama")]
pub mod llama;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The record's schema: a line a generation, its request beside its
/// generation or its failure. The number moves when a field changes its
/// meaning.
pub const SCHEMA: &str = "einaf-generation/1";

/// One message of a chat, as the template reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// `system`, `user`, `assistant` or `tool`.
    pub role: String,
    pub content: String,
    /// An assistant's thinking, which the template writes back inside
    /// `<think>` where the turn follows the last question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
}

impl Message {
    pub fn new(role: &str, content: impl Into<String>) -> Self {
        Message {
            role: role.to_string(),
            content: content.into(),
            reasoning_content: None,
        }
    }
}

/// A parameter of a declared function: a string, by its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolParam {
    pub name: String,
    pub description: String,
}

/// **A function declared to the model**: its name, what it does, and its
/// parameters, every one a string and every one required. The template
/// writes it as the chat API's `{"type": "function", "function": {…}}`, keys
/// in that order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDecl {
    pub name: String,
    pub description: String,
    pub parameters: Vec<ToolParam>,
}

/// What the model is given: a chat rendered through the model's own
/// template, or a text tokenised as it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Prompt {
    Chat {
        messages: Vec<Message>,
        #[serde(default)]
        tools: Vec<ToolDecl>,
    },
    Text {
        text: String,
    },
}

/// Where a grammar begins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "kebab-case")]
pub enum GrammarStart {
    /// At the first generated token: the grammar holds the whole output.
    First,
    /// **Lazily**, where the generated text first matches one of the
    /// patterns whole; the grammar is fed from the pattern's first group.
    /// llama.cpp matches the whole text generated so far against each
    /// pattern at every token.
    Patterns { patterns: Vec<String> },
    /// **Lazily, at a token**: where the model generates the one token
    /// `text` is (its special tokens parsed), the grammar begins, fed that
    /// token's text. No pattern is matched while it waits.
    Token { text: String },
}

/// A GBNF grammar: its text, its root, where it begins, and how a token is
/// held to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grammar {
    pub text: String,
    pub root: String,
    pub start: GrammarStart,
    /// How a generated token is held to the grammar; absent, every token.
    #[serde(default, skip_serializing_if = "GrammarCheck::is_every_token")]
    pub check: GrammarCheck,
}

/// **How a generated token is held to a grammar.** Under greedy decoding
/// the two choose the same tokens: the most likely token the grammar allows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GrammarCheck {
    /// The grammar is applied to every candidate, then the chain chooses:
    /// a grammar that leaves no token is seen at once.
    #[default]
    EveryToken,
    /// **The chain chooses first, and its choice alone is checked**; where
    /// the grammar refuses it, the grammar is applied to every candidate and
    /// the chain chooses again, as llama.cpp's own sampler of the server
    /// does. Every candidate is read only where the choice is refused, and
    /// while a lazy grammar has not begun.
    ChosenFirst,
}

impl GrammarCheck {
    pub fn is_every_token(&self) -> bool {
        *self == GrammarCheck::EveryToken
    }
}

/// **One sampler of the chain**, with its parameters, applied in the
/// chain's order after the grammar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "sampler", rename_all = "kebab-case")]
pub enum Sampler {
    /// The most likely token.
    Greedy,
    /// Repetition penalties over the last `last_n` tokens (`-1`, the
    /// context).
    Penalties {
        last_n: i32,
        repeat: f32,
        frequency: f32,
        presence: f32,
    },
    TopK {
        k: i32,
    },
    TopP {
        p: f32,
        min_keep: usize,
    },
    MinP {
        p: f32,
        min_keep: usize,
    },
    Temp {
        t: f32,
    },
    /// A draw from what is left, seeded by the request's seed.
    Dist,
    /// **DRY**, *don't repeat yourself*: a token that would extend a
    /// sequence the generation already wrote, longer than `allowed_length`,
    /// is penalised by `multiplier · base^(length − allowed_length)`; a
    /// sequence breaker ends the sequence matched. Over the last
    /// `penalty_last_n` generated tokens (`-1`, the context, which the
    /// binding gives llama.cpp as the context's length: the library reads a
    /// negative window as 0, DRY off). llama.cpp's
    /// own sampler against repetition, which the binding exposes beside
    /// [`Sampler::Penalties`]; it sees the generated tokens only, never the
    /// prompt's.
    Dry {
        multiplier: f32,
        base: f32,
        allowed_length: i32,
        penalty_last_n: i32,
        seq_breakers: Vec<String>,
    },
}

impl Sampler {
    /// **Greedy decoding**, this phase's own runs: one run is the whole
    /// distribution.
    pub fn greedy() -> Vec<Sampler> {
        vec![Sampler::Greedy]
    }

    /// **The model's own defaults**, as its card gives them: presence
    /// penalty 1.5, top-k 20, top-p 0.95, temperature 1, then a draw.
    pub fn model_default() -> Vec<Sampler> {
        vec![
            Sampler::Penalties {
                last_n: 64,
                repeat: 1.0,
                frequency: 0.0,
                presence: 1.5,
            },
            Sampler::TopK { k: 20 },
            Sampler::TopP {
                p: 0.95,
                min_keep: 1,
            },
            Sampler::Temp { t: 1.0 },
            Sampler::Dist,
        ]
    }

    /// **DRY ahead of greedy decoding**, at the values llama.cpp's server
    /// documents for it (its multiplier is 0 there, off): multiplier 0.8,
    /// base 1.75, an allowed length of 2, the whole context, and the
    /// server's sequence breakers, a line break, `:`, `"` and `*`. Still one
    /// run a request: nothing is drawn.
    pub fn dry_greedy() -> Vec<Sampler> {
        vec![
            Sampler::Dry {
                multiplier: 0.8,
                base: 1.75,
                allowed_length: 2,
                penalty_last_n: -1,
                seq_breakers: ["\n", ":", "\"", "*"].map(String::from).to_vec(),
            },
            Sampler::Greedy,
        ]
    }
}

/// **The stop on a loop**: what a request asks of the tokens it generates,
/// so that a generation whose tail repeats one cycle ends there, with the
/// stop [`Stop::Loop`], instead of at its budget. A cycle is the same
/// tokens, `period` of them, repeated: the tail of the generation is
/// `period`-periodic over at least `repeats` periods and at least
/// `min_tokens` tokens, for a period of at most `max_period`. The first
/// period that holds, the shortest, is the one named.
///
/// It is over tokens and nothing else: a list of facts of one relation
/// repeats a shape and not a cycle, and a block whose heading counts up is no
/// cycle either. [`LoopStop::STAGE`] is the rule set on P2.2's recorded
/// generations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoopStop {
    /// How many times the cycle stands in the tail, its first time included.
    pub repeats: u32,
    /// The fewest tokens the repeated tail spans.
    pub min_tokens: u32,
    /// The longest cycle looked for, in tokens.
    pub max_period: u32,
}

impl LoopStop {
    /// **The rule the records set**: a cycle four times over, over 64
    /// tokens or more, of at most 2 048 tokens. On every recorded
    /// generation of P2.2 it stops each one the budget cut in a loop, and
    /// none that ended by itself, whose tails repeat at most 2.25 times over
    /// 64 tokens or more.
    pub const STAGE: LoopStop = LoopStop {
        repeats: 4,
        min_tokens: 64,
        max_period: 2048,
    };

    /// Whether the rule can fire at all: two repeats or more, a period of
    /// one token or more.
    pub fn check(&self) -> Result<(), String> {
        if self.repeats < 2 {
            return Err(format!(
                "a loop repeats twice or more, not {}",
                self.repeats
            ));
        }
        if self.max_period == 0 {
            return Err("a cycle is one token or more".to_string());
        }
        Ok(())
    }

    /// The matches of the period `p` the tail must run to: a cycle
    /// `repeats` times over and `min_tokens` tokens or more, its first
    /// occurrence the `p` tokens the matches follow.
    fn needed(&self, p: usize) -> usize {
        let by_repeats = (self.repeats as usize).saturating_sub(1) * p;
        let by_span = (self.min_tokens as usize).saturating_sub(p);
        by_repeats.max(by_span).max(1)
    }
}

/// **Where a loop was found**: the generated token at which the repeated
/// tail begins, by its index, and the cycle's length in tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cycle {
    pub began_at: usize,
    pub period: usize,
}

/// **The detector of a loop**, fed the generated tokens one by one. For
/// each period `p` up to the rule's longest it keeps how many tokens in a
/// row, ending at the last, equal the token `p` before: a run of `r` such
/// tokens is a tail of `r + p` tokens that repeats its first `p`. It reads
/// each new token against `max_period` earlier ones, and nothing else.
#[derive(Clone, Debug)]
pub struct Detector {
    rule: LoopStop,
    tokens: Vec<i32>,
    /// `run[p - 1]`: the matches at period `p` ending at the last token.
    run: Vec<usize>,
}

impl Detector {
    pub fn new(rule: LoopStop) -> Detector {
        Detector {
            rule,
            tokens: Vec::new(),
            run: vec![0; rule.max_period as usize],
        }
    }

    /// **The next generated token**: the cycle the tail now repeats, as the
    /// rule asks, its shortest period; `None` while it does not.
    pub fn push(&mut self, token: i32) -> Option<Cycle> {
        self.tokens.push(token);
        let n = self.tokens.len();
        let j = n - 1;
        let mut found = None;
        for p in 1..=self.run.len().min(j) {
            let r = &mut self.run[p - 1];
            *r = if self.tokens[j - p] == token {
                *r + 1
            } else {
                0
            };
            if found.is_none() && *r >= self.rule.needed(p) {
                found = Some(Cycle {
                    began_at: n - (*r + p),
                    period: p,
                });
            }
        }
        found
    }

    /// How many tokens it was fed.
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
}

/// **Where the stop on a loop would end `tokens`**: the count of tokens
/// generated when it fires (the token it fires at, by its index, plus one),
/// and the cycle; `None` where it never does.
pub fn find_loop(rule: LoopStop, tokens: &[i32]) -> Option<(usize, Cycle)> {
    let mut d = Detector::new(rule);
    tokens.iter().find_map(|&t| d.push(t).map(|c| (d.len(), c)))
}

/// **A request for one generation.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub prompt: Prompt,
    /// Whether the model thinks before it answers; a chat's template opens
    /// or closes the thinking block in the prompt.
    pub thinking: bool,
    pub grammar: Option<Grammar>,
    /// The chain, in order; the grammar, if any, comes first.
    pub sampler: Vec<Sampler>,
    pub seed: u32,
    /// The budget of generated tokens, the thinking included.
    pub max_tokens: u32,
    /// How many alternatives a token's log-probability is returned with;
    /// `None` for none.
    pub logprobs: Option<u32>,
    /// Continue the kept context of this name: the tokens it holds are not
    /// evaluated again where the prompt begins with them.
    pub keep: Option<u32>,
    /// **The stop on a loop**, where the request asks for it: a generation
    /// whose tail repeats one cycle as the rule says ends with
    /// [`Stop::Loop`]. Absent, the generation runs to its end of turn or its
    /// budget, and the request is as a request was before the field, its
    /// digest the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_stop: Option<LoopStop>,
    /// **The assistant's turn begun**: a text written after the chat
    /// template's own generation prompt (with thinking on, after its
    /// `<think>`), which the model continues as if it had written it. Its
    /// tokens are the prompt's, not the generation's. Absent, the prompt is
    /// the template's alone, and the request's digest is as before the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefill: Option<String>,
    /// **The thinking's budget**: with thinking on, where the thinking has
    /// not closed by this many generated tokens, the runtime writes the
    /// closing tag `</think>` itself as the next token, and the generation
    /// goes on after it, a grammar that waits for the tag beginning there.
    /// Absent, the thinking runs until the model closes it, and the request's
    /// digest is as before the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub think_budget: Option<u32>,
}

impl Request {
    /// A chat of one user message, greedy, with no grammar.
    pub fn chat(messages: Vec<Message>, thinking: bool, max_tokens: u32) -> Self {
        Request {
            prompt: Prompt::Chat {
                messages,
                tools: Vec::new(),
            },
            thinking,
            grammar: None,
            sampler: Sampler::greedy(),
            seed: 1,
            max_tokens,
            logprobs: None,
            keep: None,
            loop_stop: None,
            prefill: None,
            think_budget: None,
        }
    }

    /// **What a record is found by**: `sha256:` of the request as JSON.
    pub fn digest(&self) -> String {
        let json = serde_json::to_string(self).expect("a request is JSON");
        sha256_hex(json.as_bytes())
    }
}

/// Why a generation stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stop {
    /// The model ended its turn.
    EndOfTurn,
    /// The budget of generated tokens was spent.
    MaxTokens,
    /// The context was full.
    ContextFull,
    /// **The tail repeated one cycle**, as the request's
    /// [`Request::loop_stop`] asks: where the cycle began and its period are
    /// the envelope's [`GenerationId::cycle`].
    Loop,
}

/// A generated token's log-probability under the model, before the grammar
/// and the sampler chain, and its most likely alternatives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TokenLogprob {
    pub token: i32,
    pub logprob: f32,
    pub top: Vec<(i32, f32)>,
}

/// **What one call generated**, the thinking apart from the answer, and the
/// envelope.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Generation {
    /// What the model wrote before it closed its thinking; empty with
    /// thinking off.
    pub thinking: String,
    /// What it wrote after, its end of turn not included.
    pub answer: String,
    pub logprobs: Option<Vec<TokenLogprob>>,
    pub envelope: Envelope,
}

/// **The envelope**: what every call returns and every record keeps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    /// [`SCHEMA`].
    pub schema: String,
    pub model: ModelPin,
    pub runtime: RuntimeId,
    pub context: ContextId,
    /// `null` for a text prompt, which no template renders.
    pub template: Option<TemplateId>,
    pub prompt: PromptId,
    pub sampler: SamplerId,
    pub grammar: Option<GrammarId>,
    pub generation: GenerationId,
}

/// **The model, pinned**: its file's SHA-256, and what its header says.
/// The file's path is no part of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPin {
    /// `sha256:` and the hex digest of the file, as hashed when it was
    /// loaded.
    pub sha256: String,
    /// `general.architecture`.
    pub architecture: String,
    /// `general.size_label`.
    pub size_label: String,
    /// The count of parameters, as llama.cpp counts them.
    pub parameters: u64,
    /// The quantization, from `general.file_type`.
    pub quantization: String,
    /// The context length the model was trained with.
    pub trained_context: u32,
    pub layers: u32,
    pub vocabulary: u32,
}

/// **Which runtime answered.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeId {
    /// The binding's crate, `llama-cpp-2`, or `replay`.
    pub binding: String,
    pub binding_version: String,
    /// The commit of llama.cpp the binding built.
    pub llama_cpp: String,
    /// The backend the model's layers run on: `CUDA0`, `CPU`.
    pub backend: String,
    /// The device's description.
    pub device: String,
    /// The layers on the device, of the model's layers.
    pub gpu_layers: u32,
}

/// The context the generation ran in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextId {
    /// Its length in tokens.
    pub n_ctx: u32,
    pub n_batch: u32,
    pub n_ubatch: u32,
    pub flash_attention: String,
    /// The device's free memory before the model was loaded, in MiB.
    pub device_free_mib_at_load: Option<u64>,
    /// The device's free memory once the context was made, in MiB.
    pub device_free_mib_loaded: Option<u64>,
    pub device_total_mib: Option<u64>,
}

/// The chat template, which is a file of the record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateId {
    /// `sha256:` of the template's text.
    pub sha256: String,
    /// What rendered it.
    pub renderer: String,
    pub thinking: bool,
    /// How many functions were declared.
    pub tools: usize,
}

/// The rendered prompt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptId {
    /// `sha256:` of the rendered text.
    pub text_sha256: String,
    /// `sha256:` of the token ids, written one a line in decimal.
    pub tokens_sha256: String,
    /// Their count.
    pub tokens: usize,
    /// How many of them a kept context already held, and were not
    /// evaluated again.
    pub reused: usize,
}

/// The sampler chain, and the seed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SamplerId {
    pub chain: Vec<Sampler>,
    pub seed: u32,
}

/// The grammar, where it was asked to begin, and where it began.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GrammarId {
    /// `sha256:` of its text.
    pub sha256: String,
    pub root: String,
    pub start: GrammarStart,
    /// The generated token at which it began constraining, by its index;
    /// `null` where a lazy grammar never began.
    pub began_at: Option<usize>,
    /// The wall time of the grammar's sampler made, its text parsed, in
    /// milliseconds; absent from a record made before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_ms: Option<f64>,
    /// How a token was held to it; absent, every token.
    #[serde(default, skip_serializing_if = "GrammarCheck::is_every_token")]
    pub check: GrammarCheck,
    /// Under [`GrammarCheck::ChosenFirst`], the tokens whose first choice
    /// the grammar refused, each chosen again; absent under every token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_again: Option<usize>,
}

/// What was generated, and the time it took.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenerationId {
    /// Every generated token's id, the thinking's included, the end of turn
    /// not; `[]` in a slim record ([`Slim`]), which keeps their digest.
    #[serde(default)]
    pub tokens: Vec<i32>,
    /// **The generated tokens' digest**, [`tokens_digest`], where the ids
    /// themselves are not kept: a slim record's. Absent where they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_sha256: Option<String>,
    /// The thinking's tokens, its closing tag included.
    pub thinking: usize,
    /// The answer's tokens.
    pub answer: usize,
    pub stop: Stop,
    /// Under [`Stop::Loop`], **where the cycle began**, by the generated
    /// token's index, **and its period**; absent under any other stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<Cycle>,
    /// **Where the runtime closed the thinking**, by the request's
    /// [`Request::think_budget`]: the index of the generated token
    /// `</think>` it wrote. Absent where the model closed it, or none was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<usize>,
    /// The wall time of the prompt's evaluation, in milliseconds.
    pub prompt_ms: f64,
    /// The wall time of the generation, in milliseconds.
    pub generation_ms: f64,
}

/// **A call that failed**, each a value. Reaching the budget is not one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "failure", rename_all = "kebab-case")]
pub enum Failure {
    /// The model's file does not load.
    ModelLoad { path: String, message: String },
    /// The template does not render the messages.
    Template { message: String },
    /// The prompt does not fit the context.
    PromptTooLong { prompt: usize, context: u32 },
    /// The grammar's text does not parse.
    GrammarParse { sha256: String, root: String },
    /// **The grammar leaves no token**: a bug of the grammar, never retried.
    GrammarDeadEnd { sha256: String, at: usize },
    /// No record answers the request.
    NotRecorded { digest: String },
    /// llama.cpp refused a step of the call.
    Engine { message: String },
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::ModelLoad { path, message } => {
                write!(f, "the model's file {path} does not load: {message}")
            }
            Failure::Template { message } => write!(f, "the template does not render: {message}"),
            Failure::PromptTooLong { prompt, context } => write!(
                f,
                "the prompt is {prompt} tokens, and the context {context}"
            ),
            Failure::GrammarParse { sha256, root } => {
                write!(
                    f,
                    "the grammar {sha256} does not parse from its root {root}"
                )
            }
            Failure::GrammarDeadEnd { sha256, at } => write!(
                f,
                "the grammar {sha256} leaves no token at the generated token {at}"
            ),
            Failure::NotRecorded { digest } => write!(f, "no record answers the request {digest}"),
            Failure::Engine { message } => write!(f, "llama.cpp: {message}"),
        }
    }
}

/// **The runtime**: a request in, a generation or a failure out.
pub trait Runtime {
    fn generate(&mut self, request: &Request) -> Result<Generation, Failure>;
}

/// **A call as a record keeps it**: the request, its digest, and what came
/// back. One JSON line a call.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recorded {
    /// [`SCHEMA`].
    pub schema: String,
    pub digest: String,
    pub request: Request,
    pub generation: Option<Generation>,
    pub failure: Option<Failure>,
}

impl GenerationId {
    /// How many tokens were generated, the thinking's included: the ids
    /// kept, or the thinking's and the answer's counts in a slim record.
    pub fn count(&self) -> usize {
        if self.tokens.is_empty() {
            self.thinking + self.answer
        } else {
            self.tokens.len()
        }
    }
}

impl Recorded {
    /// **The call as a committed record keeps it** ([`Slim`]): its request's
    /// digest and what came back, with no request body, the generated
    /// tokens' ids replaced by their digest. A generation that carries no
    /// ids and a digest already, one a slim record answered, keeps the digest
    /// it carries: a slim record replayed and written again is the record it
    /// replayed.
    pub fn slim(&self) -> Slim {
        let generation = self.generation.clone().map(|mut g| {
            let ids = std::mem::take(&mut g.envelope.generation.tokens);
            let carried = g.envelope.generation.tokens_sha256.take();
            g.envelope.generation.tokens_sha256 = match carried {
                Some(digest) if ids.is_empty() => Some(digest),
                _ => Some(tokens_digest(&ids)),
            };
            g
        });
        Slim {
            schema: SLIM_SCHEMA.to_string(),
            digest: self.digest.clone(),
            generation,
            failure: self.failure.clone(),
        }
    }

    pub fn new(request: &Request, result: &Result<Generation, Failure>) -> Self {
        Recorded {
            schema: SCHEMA.to_string(),
            digest: request.digest(),
            request: request.clone(),
            generation: result.as_ref().ok().cloned(),
            failure: result.as_ref().err().cloned(),
        }
    }

    /// What the call returned.
    pub fn result(&self) -> Result<Generation, Failure> {
        match (&self.generation, &self.failure) {
            (Some(g), _) => Ok(g.clone()),
            (None, Some(f)) => Err(f.clone()),
            (None, None) => Err(Failure::NotRecorded {
                digest: self.digest.clone(),
            }),
        }
    }
}

/// The schema of a slim call: [`Slim`].
pub const SLIM_SCHEMA: &str = "einaf-call/1";

/// **A call as a committed record keeps it**: the request's digest, which
/// replay finds the call by once the request is rendered again from the
/// versioned prompts, and the generation, its envelope whole but the
/// generated tokens' ids, which are their digest, `tokens_sha256` (the
/// prompt's tokens are the envelope's digest already); or the failure. No
/// request body: replay renders the request again and finds the call by its
/// digest. One JSON line a call.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slim {
    /// [`SLIM_SCHEMA`].
    pub schema: String,
    pub digest: String,
    pub generation: Option<Generation>,
    pub failure: Option<Failure>,
}

impl Slim {
    /// What the call returned.
    pub fn result(&self) -> Result<Generation, Failure> {
        match (&self.generation, &self.failure) {
            (Some(g), _) => Ok(g.clone()),
            (None, Some(f)) => Err(f.clone()),
            (None, None) => Err(Failure::NotRecorded {
                digest: self.digest.clone(),
            }),
        }
    }
}

/// SHA-256 of `bytes`, as `sha256:` and the hex digest.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// The digest of a list of token ids, as the envelope takes it: `sha256:` of
/// the ids, one a line in decimal.
pub fn tokens_digest(tokens: &[i32]) -> String {
    let mut s = String::with_capacity(tokens.len() * 7);
    for t in tokens {
        s.push_str(&t.to_string());
        s.push('\n');
    }
    sha256_hex(s.as_bytes())
}

/// **The thinking and the answer of a generated text**: with thinking on, the
/// text up to the first `</think>` is the thinking and the rest, white space
/// at its start removed, is the answer; a text that never closes its
/// thinking is all thinking. With thinking off, all is the answer.
pub fn split_thinking(text: &str, thinking: bool) -> (String, String) {
    if !thinking {
        return (String::new(), text.to_string());
    }
    match text.find("</think>") {
        Some(i) => (
            text[..i].trim().to_string(),
            text[i + "</think>".len()..].trim_start().to_string(),
        ),
        None => (text.trim().to_string(), String::new()),
    }
}

/// **The first fenced block of an answer**: the lines between the first line
/// that opens a fence (three backticks, any info string after them) and the
/// next line that closes one; `None` where the answer has none. A block
/// never closed runs to the end.
pub fn first_fenced_block(answer: &str) -> Option<String> {
    let mut lines = answer.lines();
    lines.by_ref().find(|l| l.trim_start().starts_with("```"))?;
    let mut block = Vec::new();
    for l in lines {
        if l.trim_start().starts_with("```") {
            break;
        }
        block.push(l);
    }
    let mut s = block.join("\n");
    s.push('\n');
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thinking_is_cut_at_its_first_closing_tag() {
        assert_eq!(
            split_thinking("a\nb\n</think>\n\n(p a)", true),
            ("a\nb".to_string(), "(p a)".to_string())
        );
        assert_eq!(
            split_thinking("never closed", true),
            ("never closed".to_string(), String::new())
        );
        assert_eq!(
            split_thinking("(p a)", false),
            (String::new(), "(p a)".to_string())
        );
    }

    #[test]
    fn a_tail_that_repeats_one_cycle_is_a_loop() {
        let rule = LoopStop {
            repeats: 3,
            min_tokens: 8,
            max_period: 16,
        };
        // Five tokens, then a cycle of three: three times over is nine
        // tokens, over the eight the rule asks, so it fires at the
        // fourteenth token, the cycle begun at the sixth.
        let mut t = vec![9, 8, 7, 6, 5];
        t.extend([1, 2, 3].repeat(5));
        assert_eq!(
            find_loop(rule, &t),
            Some((
                14,
                Cycle {
                    began_at: 5,
                    period: 3
                }
            ))
        );
        // A run of one token: a period of one, eight tokens long.
        let mut d = Detector::new(rule);
        let fired: Vec<_> = (0..10).map(|_| d.push(4)).collect();
        assert!(fired[..7].iter().all(Option::is_none));
        assert_eq!(
            fired[7],
            Some(Cycle {
                began_at: 0,
                period: 1
            })
        );
        // Twice over is not three times over, and a list of facts of one
        // relation repeats a shape, not a cycle.
        assert_eq!(find_loop(rule, &[1, 2, 3, 4, 1, 2, 3, 4, 5]), None);
        let list: Vec<i32> = (0..40).flat_map(|i| [100, 101, 200 + i, 102]).collect();
        assert_eq!(find_loop(rule, &list), None);
        // A cycle longer than the rule looks for is none.
        let long: Vec<i32> = (0..20).collect::<Vec<_>>().repeat(4);
        assert_eq!(find_loop(rule, &long), None);
        assert!(LoopStop::STAGE.check().is_ok());
        assert!(LoopStop { repeats: 1, ..rule }.check().is_err());
    }

    #[test]
    fn a_request_with_no_stop_on_a_loop_keeps_its_digest() {
        let r = Request::chat(vec![Message::new("user", "hi")], false, 8);
        let json = serde_json::to_string(&r).unwrap();
        assert!(!json.contains("loop_stop"), "{json}");
        let mut asked = r.clone();
        asked.loop_stop = Some(LoopStop::STAGE);
        assert_ne!(asked.digest(), r.digest());
        let back: Request = serde_json::from_str(&serde_json::to_string(&asked).unwrap()).unwrap();
        assert_eq!(back, asked);
        assert_eq!(serde_json::to_string(&Stop::Loop).unwrap(), "\"loop\"");
    }

    #[test]
    fn the_first_fenced_block_is_read() {
        let a = "Here:\n```ein\n(p a)\n(q b)\n```\nand\n```\n(r)\n```\n";
        assert_eq!(first_fenced_block(a).as_deref(), Some("(p a)\n(q b)\n"));
        assert_eq!(first_fenced_block("(p a)"), None);
        assert_eq!(
            first_fenced_block("```lisp\n(p a)").as_deref(),
            Some("(p a)\n")
        );
    }
}
