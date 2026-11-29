//! **The binding**: the model in EinAf's process, through `llama-cpp-2`, a
//! Rust binding to llama.cpp that builds a llama.cpp of its own. Behind the
//! `llama` feature (and `cuda` for the GPU); nothing else in EinAf names the
//! binding.
//!
//! One model and one context a process. A call renders its prompt through
//! the model's own template ([`super::template`]), tokenises it with the
//! special tokens parsed, evaluates what the context does not already hold,
//! and samples token by token: the model's logits, their log-probabilities
//! where asked, the grammar if any, then the request's chain. The grammar is
//! applied by itself before the chain, so a grammar that leaves no token is
//! seen as such ([`Failure::GrammarDeadEnd`]) and where a lazy grammar began
//! is read off the first token it constrained.

use std::fs::File;
use std::io::Read;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Instant;

use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::token::LlamaToken;
use sha2::{Digest, Sha256};

use llama_cpp_2::token::data::LlamaTokenData;
use llama_cpp_2::token::data_array::LlamaTokenDataArray;

use super::{
    ContextId, Detector, Failure, Generation, GenerationId, GrammarCheck, GrammarId, GrammarStart,
    ModelPin, Prompt, PromptId, Request, Runtime, RuntimeId, Sampler, SamplerId, Stop, TemplateId,
    TokenLogprob, template,
};
use super::{Envelope, SCHEMA, sha256_hex, split_thinking, tokens_digest};

/// The binding's crate and version, as the manifest pins it.
pub const BINDING: &str = "llama-cpp-2";
pub const BINDING_VERSION: &str = "0.1.161";

/// **The llama.cpp the binding builds**: `llama-cpp-sys-2` 0.1.161 vendors
/// llama.cpp as a submodule, at this commit (the crate's own commit,
/// `e7af607e`, names it). The crate carries no git metadata, so its build
/// cannot say it; the pin of the manifest does.
pub const LLAMA_CPP_COMMIT: &str = "d81235049384534c167caea52b85a694f6103d14";

/// The GBNF grammar llama.cpp's own conversion writes for a JSON schema.
pub fn json_schema_to_grammar(schema: &str) -> Result<String, String> {
    llama_cpp_2::json_schema_to_grammar(schema).map_err(|e| e.to_string())
}

/// How the binding is set up.
#[derive(Clone, Debug)]
pub struct Options {
    /// The model's file; never its identity, which is its SHA-256.
    pub model: PathBuf,
    /// The context's length in tokens.
    pub n_ctx: u32,
    pub n_batch: u32,
    pub n_ubatch: u32,
    /// Layers put on the device; more than the model has puts all of them.
    pub gpu_layers: u32,
    /// llama.cpp's own log on stderr.
    pub verbose: bool,
}

impl Options {
    pub fn new(model: impl Into<PathBuf>, n_ctx: u32) -> Self {
        Options {
            model: model.into(),
            n_ctx,
            n_batch: 2048,
            n_ubatch: 512,
            gpu_layers: 999,
            verbose: false,
        }
    }
}

/// **The runtime through the binding**: a model loaded, and one context.
pub struct Llama {
    model: &'static LlamaModel,
    ctx: LlamaContext<'static>,
    template: String,
    template_sha: String,
    pin: ModelPin,
    runtime: RuntimeId,
    context: ContextId,
    /// The kept context's name and the tokens it holds.
    kept: Option<(u32, Vec<i32>)>,
}

/// The device's free and total memory, in MiB, of the first device that is
/// not the CPU.
fn device_memory() -> Option<(u64, u64, String, String)> {
    llama_cpp_2::list_llama_ggml_backend_devices()
        .into_iter()
        .find(|d| d.backend != "CPU")
        .map(|d| {
            (
                (d.memory_free / (1024 * 1024)) as u64,
                (d.memory_total / (1024 * 1024)) as u64,
                d.name,
                d.description,
            )
        })
}

/// SHA-256 of a file, streamed.
fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    let mut s = String::from("sha256:");
    for b in h.finalize() {
        s.push_str(&format!("{b:02x}"));
    }
    Ok(s)
}

/// The quantization a GGUF's `general.file_type` names.
fn quantization(file_type: &str) -> String {
    let name = match file_type {
        "0" => "F32",
        "1" => "F16",
        "2" => "Q4_0",
        "3" => "Q4_1",
        "7" => "Q8_0",
        "8" => "Q5_0",
        "9" => "Q5_1",
        "10" => "Q2_K",
        "11" => "Q3_K_S",
        "12" => "Q3_K_M",
        "13" => "Q3_K_L",
        "14" => "Q4_K_S",
        "15" => "Q4_K_M",
        "16" => "Q5_K_S",
        "17" => "Q5_K_M",
        "18" => "Q6_K",
        "32" => "BF16",
        other => return format!("file_type {other}"),
    };
    name.to_string()
}

impl Llama {
    /// **Load the model and make the context.** The file is hashed first, and
    /// the device's free memory read before the load and after the context.
    pub fn load(options: &Options) -> Result<Self, Failure> {
        let load_failure = |message: String| Failure::ModelLoad {
            path: options.model.display().to_string(),
            message,
        };
        let sha256 = file_sha256(&options.model).map_err(|e| load_failure(e.to_string()))?;
        let mut backend = LlamaBackend::init().map_err(|e| load_failure(e.to_string()))?;
        if !options.verbose {
            backend.void_logs();
        }
        // The backend lives as long as the process: a model and its context
        // are made once, and leaked, so that the context may borrow the
        // model for the life of the runtime.
        let backend: &'static LlamaBackend = Box::leak(Box::new(backend));
        let before = device_memory();
        let params = LlamaModelParams::default().with_n_gpu_layers(options.gpu_layers);
        let model = LlamaModel::load_from_file(backend, &options.model, &params)
            .map_err(|e| load_failure(e.to_string()))?;
        let model: &'static LlamaModel = Box::leak(Box::new(model));
        let template = model
            .chat_template(None)
            .map_err(|e| load_failure(format!("no chat template: {e}")))?
            .to_string()
            .map_err(|e| load_failure(format!("the chat template is no UTF-8: {e}")))?;
        let cparams = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(options.n_ctx))
            .with_n_batch(options.n_batch)
            .with_n_ubatch(options.n_ubatch)
            .with_n_seq_max(1);
        let ctx = model
            .new_context(backend, cparams)
            .map_err(|e| Failure::Engine {
                message: format!("the context of {} tokens: {e}", options.n_ctx),
            })?;
        let after = device_memory();
        let meta = |k: &str| model.meta_val_str(k).unwrap_or_default();
        let layers = model.n_layer();
        let pin = ModelPin {
            sha256,
            architecture: meta("general.architecture"),
            size_label: meta("general.size_label"),
            parameters: model.n_params(),
            quantization: quantization(&meta("general.file_type")),
            trained_context: model.n_ctx_train(),
            layers,
            vocabulary: model.n_vocab() as u32,
        };
        let (backend_name, device) = match &after {
            Some((_, _, name, desc)) if options.gpu_layers > 0 => (name.clone(), desc.clone()),
            _ => ("CPU".to_string(), "CPU".to_string()),
        };
        let runtime = RuntimeId {
            binding: BINDING.to_string(),
            binding_version: BINDING_VERSION.to_string(),
            llama_cpp: LLAMA_CPP_COMMIT.to_string(),
            backend: backend_name.clone(),
            device,
            gpu_layers: if backend_name == "CPU" {
                0
            } else {
                options.gpu_layers.min(layers)
            },
        };
        let context = ContextId {
            n_ctx: ctx.n_ctx(),
            n_batch: ctx.n_batch(),
            n_ubatch: ctx.n_ubatch(),
            flash_attention: "auto".to_string(),
            device_free_mib_at_load: before.as_ref().map(|d| d.0),
            device_free_mib_loaded: after.as_ref().map(|d| d.0),
            device_total_mib: after.as_ref().map(|d| d.1),
        };
        let template_sha = sha256_hex(template.as_bytes());
        Ok(Llama {
            model,
            ctx,
            template,
            template_sha,
            pin,
            runtime,
            context,
            kept: None,
        })
    }

    /// The model's pin.
    pub fn pin(&self) -> &ModelPin {
        &self.pin
    }

    pub fn runtime(&self) -> &RuntimeId {
        &self.runtime
    }

    pub fn context(&self) -> &ContextId {
        &self.context
    }

    /// The chat template's text, as the file carries it.
    pub fn template(&self) -> &str {
        &self.template
    }

    /// The prompt's text and its tokens, as a call renders and tokenises them.
    pub fn render(&self, request: &Request) -> Result<(String, Vec<i32>), Failure> {
        let text = template::render_request(&self.template, request)?;
        let tokens = self
            .model
            .vocab()
            .tokenize(text.as_bytes(), false, true)
            .into_iter()
            .map(|t| t.0)
            .collect();
        Ok((text, tokens))
    }

    /// A sampler of the chain, as llama.cpp makes it. **A window of `-1`
    /// tokens is the context's length**, as llama.cpp's server reads it
    /// before it makes the sampler: the library itself clamps a negative
    /// window to 0, which turns `penalties` and `dry` off.
    fn sampler(&self, s: &Sampler, seed: u32) -> LlamaSampler {
        let window = |n: i32| if n < 0 { self.context.n_ctx as i32 } else { n };
        match *s {
            Sampler::Greedy => LlamaSampler::greedy(),
            Sampler::Penalties {
                last_n,
                repeat,
                frequency,
                presence,
            } => LlamaSampler::penalties(
                self.model.n_vocab(),
                window(last_n),
                repeat,
                frequency,
                presence,
            ),
            Sampler::TopK { k } => LlamaSampler::top_k(k),
            Sampler::TopP { p, min_keep } => LlamaSampler::top_p(p, min_keep),
            Sampler::MinP { p, min_keep } => LlamaSampler::min_p(p, min_keep),
            Sampler::Temp { t } => LlamaSampler::temp(t),
            Sampler::Dist => LlamaSampler::dist(seed),
            Sampler::Dry {
                multiplier,
                base,
                allowed_length,
                penalty_last_n,
                ref seq_breakers,
            } => LlamaSampler::dry(
                self.model,
                multiplier,
                base,
                allowed_length,
                window(penalty_last_n),
                seq_breakers.iter().map(|s| s.as_bytes()),
            ),
        }
    }

    fn decode(&mut self, tokens: &[i32], from: usize, last_logits: bool) -> Result<(), Failure> {
        let engine = |m: String| Failure::Engine { message: m };
        let n_batch = self.context.n_batch as usize;
        let mut batch = LlamaBatch::new(n_batch, 1);
        let total = tokens.len();
        let mut pos = from;
        while pos < total {
            batch.clear();
            let end = (pos + n_batch).min(total);
            for (p, &t) in tokens.iter().enumerate().take(end).skip(pos) {
                let logits = last_logits && p == total - 1;
                batch
                    .add(LlamaToken(t), p as i32, &[0], logits)
                    .map_err(|e| engine(e.to_string()))?;
            }
            self.ctx
                .decode(&mut batch)
                .map_err(|e| engine(format!("decode at {pos}: {e}")))?;
            pos = end;
        }
        Ok(())
    }

    /// Evaluate one generated token at `pos`, its logits kept.
    fn decode_one(&mut self, token: i32, pos: usize) -> Result<(), Failure> {
        let mut batch = LlamaBatch::new(1, 1);
        batch
            .add(LlamaToken(token), pos as i32, &[0], true)
            .map_err(|e| Failure::Engine {
                message: e.to_string(),
            })?;
        self.ctx.decode(&mut batch).map_err(|e| Failure::Engine {
            message: format!("decode at {pos}: {e}"),
        })
    }
}

/// The log-probability of each candidate, from the raw logits, and the top
/// `n` of them.
fn logprobs_of(logits: &[f32], chosen: i32, n: u32) -> TokenLogprob {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let sum: f64 = logits.iter().map(|&l| ((l - max) as f64).exp()).sum();
    let lse = max as f64 + sum.ln();
    let lp = |i: usize| (logits[i] as f64 - lse) as f32;
    let mut idx: Vec<usize> = (0..logits.len()).collect();
    let n = (n as usize).min(idx.len());
    if n > 0 {
        idx.select_nth_unstable_by(n - 1, |&a, &b| logits[b].total_cmp(&logits[a]));
        idx.truncate(n);
        idx.sort_by(|&a, &b| logits[b].total_cmp(&logits[a]));
    } else {
        idx.clear();
    }
    TokenLogprob {
        token: chosen,
        logprob: lp(chosen as usize),
        top: idx.into_iter().map(|i| (i as i32, lp(i))).collect(),
    }
}

impl Runtime for Llama {
    fn generate(&mut self, req: &Request) -> Result<Generation, Failure> {
        let (text, tokens) = self.render(req)?;
        let n_ctx = self.context.n_ctx;
        if tokens.len() >= n_ctx as usize {
            return Err(Failure::PromptTooLong {
                prompt: tokens.len(),
                context: n_ctx,
            });
        }
        // **The kept context**: where the request continues the context kept
        // under its name and the prompt begins with every token it holds,
        // only the rest is evaluated. The model's recurrent layers cannot be
        // cut back, so any other prompt is evaluated whole.
        let reused = match (req.keep, &self.kept) {
            (Some(k), Some((name, held)))
                if k == *name && held.len() < tokens.len() && tokens.starts_with(held) =>
            {
                held.len()
            }
            _ => 0,
        };
        if reused == 0 {
            self.ctx.clear_kv_cache();
        }
        self.kept = None;
        let t0 = Instant::now();
        self.decode(&tokens, reused, true)?;
        let prompt_ms = t0.elapsed().as_secs_f64() * 1e3;

        let grammar_sha = req.grammar.as_ref().map(|g| sha256_hex(g.text.as_bytes()));
        let t_grammar = Instant::now();
        let mut grammar = match &req.grammar {
            None => None,
            Some(g) => {
                let made = match &g.start {
                    GrammarStart::First => LlamaSampler::grammar(self.model, &g.text, &g.root),
                    GrammarStart::Patterns { patterns } => LlamaSampler::grammar_lazy_patterns(
                        self.model,
                        &g.text,
                        &g.root,
                        patterns,
                        &[],
                    ),
                    GrammarStart::Token { text } => {
                        let toks = self.model.vocab().tokenize(text.as_bytes(), false, true);
                        let [tok] = toks[..] else {
                            return Err(Failure::Engine {
                                message: format!(
                                    "the grammar's trigger {text:?} is {} tokens, not one",
                                    toks.len()
                                ),
                            });
                        };
                        LlamaSampler::grammar_lazy(
                            self.model,
                            &g.text,
                            &g.root,
                            Vec::<&[u8]>::new(),
                            &[tok],
                        )
                    }
                };
                Some(made.map_err(|_| Failure::GrammarParse {
                    sha256: grammar_sha.clone().unwrap_or_default(),
                    root: g.root.clone(),
                })?)
            }
        };
        let grammar_ms = t_grammar.elapsed().as_secs_f64() * 1e3;
        let mut chain =
            LlamaSampler::chain_simple(req.sampler.iter().map(|s| self.sampler(s, req.seed)));

        let chosen_first = req
            .grammar
            .as_ref()
            .is_some_and(|g| g.check == GrammarCheck::ChosenFirst);
        let mut chosen_again = 0usize;
        let mut refused_first;
        let t1 = Instant::now();
        let mut out: Vec<i32> = Vec::new();
        let mut logprobs = Vec::new();
        let mut began_at = None;
        let mut pos = tokens.len();
        let mut logits_at: i32 =
            ((tokens.len() - reused - 1) % self.context.n_batch as usize) as i32;
        // **The stop on a loop**, where the request asks for it: each token
        // generated, evaluated, then read against the ones before it.
        if let Some(rule) = &req.loop_stop {
            rule.check()
                .map_err(|message| Failure::Engine { message })?;
        }
        let mut detector = req.loop_stop.map(Detector::new);
        let mut cycle = None;
        // **The thinking's budget**, where the request sets one: the closing
        // tag is one token of the model's, written by the runtime at the
        // budget where the model has not written it, and fed to the grammar
        // and the chain as a generated token is.
        let think_end_token = match req.think_budget.filter(|_| req.thinking) {
            Some(_) => {
                let toks =
                    self.model
                        .vocab()
                        .tokenize(crate::grammar::THINK_END.as_bytes(), false, true);
                let [tok] = toks[..] else {
                    return Err(Failure::Engine {
                        message: format!(
                            "the closing tag {:?} is {} tokens, not one",
                            crate::grammar::THINK_END,
                            toks.len()
                        ),
                    });
                };
                Some(tok)
            }
            None => None,
        };
        let mut think_closed = false;
        let mut closed_at = None;
        let stop = loop {
            if out.len() >= req.max_tokens as usize {
                break Stop::MaxTokens;
            }
            if pos >= n_ctx as usize {
                break Stop::ContextFull;
            }
            if let (Some(tok), Some(budget)) = (think_end_token, req.think_budget)
                && !think_closed
                && out.len() >= budget as usize
            {
                if let Some(g) = grammar.as_mut() {
                    g.try_accept(tok).map_err(|e| Failure::Engine {
                        message: format!(
                            "the grammar refused the closing tag the budget wrote: {e}"
                        ),
                    })?;
                }
                chain.accept(tok);
                if let Some(n) = req.logprobs {
                    let raw: Vec<f32> = self
                        .ctx
                        .token_data_array_ith(logits_at)
                        .data
                        .iter()
                        .map(|d| d.logit())
                        .collect();
                    logprobs.push(logprobs_of(&raw, tok.0, n));
                }
                closed_at = Some(out.len());
                think_closed = true;
                out.push(tok.0);
                self.decode_one(tok.0, pos)?;
                pos += 1;
                logits_at = 0;
                if let Some(c) = detector.as_mut().and_then(|d| d.push(tok.0)) {
                    cycle = Some(c);
                    break Stop::Loop;
                }
                continue;
            }
            let mut cands = self.ctx.token_data_array_ith(logits_at);
            let raw: Option<Vec<f32>> = req
                .logprobs
                .map(|_| cands.data.iter().map(|d| d.logit()).collect());
            // **The chain's choice first**: once the grammar has begun, the
            // chain chooses among every candidate and its choice alone is
            // offered to the grammar; where the grammar refuses it, the
            // candidates are read again and the grammar applied to all.
            if chosen_first
                && began_at.is_some()
                && let Some(g) = grammar.as_mut()
            {
                let mut first = self.ctx.token_data_array_ith(logits_at);
                first.apply_sampler(&mut chain);
                if let Some(t) = first.selected_token() {
                    let mut one =
                        LlamaTokenDataArray::new(vec![LlamaTokenData::new(t, 0.0, 0.0)], false);
                    one.apply_sampler(g);
                    if one.data[0].logit().is_finite() {
                        cands = first;
                        refused_first = false;
                    } else {
                        chosen_again += 1;
                        refused_first = true;
                    }
                } else {
                    refused_first = true;
                }
            } else {
                refused_first = true;
            }
            if let Some(g) = grammar.as_mut().filter(|_| refused_first) {
                let open_before = cands.data.iter().filter(|d| d.logit().is_finite()).count();
                cands.apply_sampler(g);
                let open = cands.data.iter().filter(|d| d.logit().is_finite()).count();
                if open == 0 {
                    return Err(Failure::GrammarDeadEnd {
                        sha256: grammar_sha.clone().unwrap_or_default(),
                        at: out.len(),
                    });
                }
                if began_at.is_none() && open < open_before {
                    began_at = Some(out.len());
                }
            }
            if refused_first {
                cands.apply_sampler(&mut chain);
            }
            let token = cands.selected_token().ok_or_else(|| Failure::Engine {
                message: format!("the chain selected no token at {}", out.len()),
            })?;
            if let Some(g) = grammar.as_mut() {
                g.try_accept(token).map_err(|e| Failure::Engine {
                    message: format!("the grammar refused its own token {}: {e}", token.0),
                })?;
            }
            chain.accept(token);
            if let (Some(n), Some(raw)) = (req.logprobs, raw) {
                logprobs.push(logprobs_of(&raw, token.0, n));
            }
            if self.model.vocab().is_eog(token) {
                break Stop::EndOfTurn;
            }
            if Some(token) == think_end_token {
                think_closed = true;
            }
            out.push(token.0);
            self.decode_one(token.0, pos)?;
            pos += 1;
            logits_at = 0;
            if let Some(c) = detector.as_mut().and_then(|d| d.push(token.0)) {
                cycle = Some(c);
                break Stop::Loop;
            }
        };
        let generation_ms = t1.elapsed().as_secs_f64() * 1e3;
        if let Some(k) = req.keep {
            let mut held = tokens.clone();
            held.extend_from_slice(&out);
            self.kept = Some((k, held));
        }

        let vocab = self.model.vocab();
        let mut bytes = Vec::new();
        let mut think_end = None;
        for (i, &t) in out.iter().enumerate() {
            let piece = vocab.token_to_piece(LlamaToken(t), true, None);
            bytes.extend_from_slice(&piece);
            // The closing tag ends in this token where the text's tail,
            // this token and a tag's length before it, holds it.
            let tail = &bytes[bytes.len().saturating_sub(piece.len() + 8)..];
            if think_end.is_none() && tail.windows(8).any(|w| w == b"</think>") {
                think_end = Some(i + 1);
            }
        }
        let generated = String::from_utf8_lossy(&bytes).into_owned();
        let (thinking, answer) = split_thinking(&generated, req.thinking);
        let n_thinking = if req.thinking {
            think_end.unwrap_or(out.len())
        } else {
            0
        };
        let template = match &req.prompt {
            Prompt::Chat { tools, .. } => Some(TemplateId {
                sha256: self.template_sha.clone(),
                renderer: template::RENDERER.to_string(),
                thinking: req.thinking,
                tools: tools.len(),
            }),
            Prompt::Text { .. } => None,
        };
        let envelope = Envelope {
            schema: SCHEMA.to_string(),
            model: self.pin.clone(),
            runtime: self.runtime.clone(),
            context: self.context.clone(),
            template,
            prompt: PromptId {
                text_sha256: sha256_hex(text.as_bytes()),
                tokens_sha256: tokens_digest(&tokens),
                tokens: tokens.len(),
                reused,
            },
            sampler: SamplerId {
                chain: req.sampler.clone(),
                seed: req.seed,
            },
            grammar: req.grammar.as_ref().map(|g| GrammarId {
                sha256: grammar_sha.clone().unwrap_or_default(),
                root: g.root.clone(),
                start: g.start.clone(),
                began_at,
                build_ms: Some(grammar_ms),
                check: g.check,
                chosen_again: chosen_first.then_some(chosen_again),
            }),
            generation: GenerationId {
                thinking: n_thinking,
                answer: out.len() - n_thinking,
                tokens: out,
                tokens_sha256: None,
                stop,
                cycle,
                closed_at,
                prompt_ms,
                generation_ms,
            },
        };
        Ok(Generation {
            thinking,
            answer,
            logprobs: req.logprobs.map(|_| logprobs),
            envelope,
        })
    }
}

/// **A vocabulary for llama.cpp's grammar sampler alone**: the model's
/// file loaded with no weights and no context, its tokens and their pieces,
/// which is all the grammar sampler reads.
pub struct Vocab {
    model: &'static LlamaModel,
}

/// **What llama.cpp's grammar sampler made of a text**, fed its tokens one
/// by one as a generation feeds it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GrammarRead {
    /// The text's tokens.
    pub tokens: usize,
    /// Whether the tokens' pieces are the text, byte for byte.
    pub pieces_are_the_text: bool,
    /// The first token the sampler refused, by its index and the byte its
    /// piece begins at; `None` where it took every token.
    pub refused: Option<(usize, usize)>,
    /// The bytes of the refused token's piece.
    pub refused_len: usize,
    /// Where it took every token: whether it then allows the end of the
    /// generation.
    pub can_end: bool,
    /// The wall time of the sampler's making, the grammar parsed, in
    /// milliseconds.
    pub build_ms: f64,
    /// The wall time of the reading, in milliseconds.
    pub read_ms: f64,
}

impl Vocab {
    /// Load the vocabulary of the model's file.
    pub fn load(path: &Path) -> Result<Vocab, Failure> {
        let fail = |message: String| Failure::ModelLoad {
            path: path.display().to_string(),
            message,
        };
        let mut backend = LlamaBackend::init().map_err(|e| fail(e.to_string()))?;
        backend.void_logs();
        let backend: &'static LlamaBackend = Box::leak(Box::new(backend));
        let params = LlamaModelParams::default().with_vocab_only(true);
        let model =
            LlamaModel::load_from_file(backend, path, &params).map_err(|e| fail(e.to_string()))?;
        Ok(Vocab {
            model: Box::leak(Box::new(model)),
        })
    }

    /// A text's tokens, no special token parsed.
    pub fn tokens(&self, text: &str) -> Vec<i32> {
        self.model
            .vocab()
            .tokenize(text.as_bytes(), false, false)
            .into_iter()
            .map(|t| t.0)
            .collect()
    }

    /// A text's tokens with the model's special tokens parsed: a marker of
    /// the chat template that is one token of the vocabulary (`</think>`) is
    /// that token, as the model generates it, not its characters.
    pub fn special_tokens(&self, text: &str) -> Vec<i32> {
        self.model
            .vocab()
            .tokenize(text.as_bytes(), false, true)
            .into_iter()
            .map(|t| t.0)
            .collect()
    }

    /// A token's piece, its bytes, as a generation's text is made of them
    /// (a special token's text written out): a piece may hold part of a
    /// character.
    pub fn piece_bytes(&self, id: i32) -> Vec<u8> {
        self.model
            .vocab()
            .token_to_piece(LlamaToken(id), true, None)
            .to_vec()
    }

    /// A token's piece as llama.cpp's grammar sampler reads it, a special
    /// token's text written out, and whether it is a special token (a
    /// control token or one the vocabulary's makers added).
    pub fn piece(&self, id: i32) -> (String, bool) {
        let vocab = self.model.vocab();
        let piece = vocab.token_to_piece(LlamaToken(id), true, None);
        let attr = vocab.attr(LlamaToken(id));
        let special = attr.contains(llama_cpp_2::token_type::LlamaTokenAttr::Control)
            || attr.contains(llama_cpp_2::token_type::LlamaTokenAttr::UserDefined);
        (String::from_utf8_lossy(&piece).into_owned(), special)
    }

    /// **Feed `text`'s tokens to llama.cpp's grammar sampler** made from
    /// `grammar` at `root`: each token is offered alone and refused where
    /// the sampler sets its logit to minus infinity, else accepted; after the
    /// last, the end of turn is offered.
    pub fn read(&self, grammar: &str, root: &str, text: &str) -> Result<GrammarRead, String> {
        self.read_tokens(grammar, root, text, &self.tokens(text))
    }

    /// [`Vocab::read`], of `text` as these tokens: its own, or its
    /// [`Vocab::special_tokens`].
    pub fn read_tokens(
        &self,
        grammar: &str,
        root: &str,
        text: &str,
        tokens: &[i32],
    ) -> Result<GrammarRead, String> {
        let t0 = Instant::now();
        let mut g = LlamaSampler::grammar(self.model, grammar, root)
            .map_err(|e| format!("llama.cpp makes no sampler of the grammar: {e}"))?;
        let build_ms = t0.elapsed().as_secs_f64() * 1e3;
        let t1 = Instant::now();
        let vocab = self.model.vocab();
        let mut bytes = Vec::with_capacity(text.len());
        let mut refused = None;
        let mut refused_len = 0;
        for (i, &t) in tokens.iter().enumerate() {
            let piece = vocab.token_to_piece(LlamaToken(t), true, None);
            let mut one =
                LlamaTokenDataArray::new(vec![LlamaTokenData::new(LlamaToken(t), 0.0, 0.0)], false);
            one.apply_sampler(&mut g);
            let open = one.data[0].logit().is_finite() && g.try_accept(LlamaToken(t)).is_ok();
            if !open {
                refused = Some((i, bytes.len()));
                refused_len = piece.len();
                break;
            }
            bytes.extend_from_slice(&piece);
        }
        let mut can_end = false;
        if refused.is_none() {
            let eot = vocab.eot();
            let mut one = LlamaTokenDataArray::new(vec![LlamaTokenData::new(eot, 0.0, 0.0)], false);
            one.apply_sampler(&mut g);
            can_end = one.data[0].logit().is_finite();
        }
        let pieces_are_the_text = refused.is_some() || bytes == text.as_bytes();
        Ok(GrammarRead {
            tokens: tokens.len(),
            pieces_are_the_text,
            refused,
            refused_len,
            can_end,
            build_ms,
            read_ms: t1.elapsed().as_secs_f64() * 1e3,
        })
    }
}
