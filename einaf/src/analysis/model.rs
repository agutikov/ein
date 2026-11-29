//! **The model's own analysis**: the language model asked for each
//! sentence's AMR graph, in PENMAN, the markup the trained parsers write, so
//! that step 1 can be given the model's analysis where it is given a
//! parser's ([`super::Given`]), and the two compared.
//!
//! **A call a sentence**: the prompt [`super::MODEL_AMR`], the sentence
//! alone in its slot, as a parser reads it; thinking off, greedy, the seed
//! recorded; **under a grammar of PENMAN from the first token** ([`grammar`]),
//! so that the answer is one graph and nothing else, in the characters a
//! model writes under any of EinAf's grammars (no `<`, `>`, `|` or backtick).
//! The graphs are written into a recorded analysis as one more parser,
//! [`PARSER`], beside the trained parsers', with no aligner: a node's words
//! are shown in no form. Nothing here reads an English word.

use serde_json::json;

use super::{Aligner, Analysis, GraphOf, Parse};
use crate::model::{
    self, Grammar, GrammarCheck, GrammarStart, LoopStop, Message, Recorded, Request, Runtime,
    Sampler, sha256_hex,
};

/// The parser's short name the model's graphs are written under.
pub const PARSER: &str = "model";

/// **The grammar of a graph**: one PENMAN graph, `(variable / concept :role
/// target …)`, a target a graph, a symbol (a variable met again, a number,
/// `-`, a word) or a string; a separator one space, or a line break and an
/// indentation of up to 64 spaces, as the parsers print a graph. A symbol,
/// a role and a string hold none of `<`, `>`, `|` and the backtick, and no
/// string holds a line break, so that no marker of the chat template and no
/// fence can be written.
pub fn grammar() -> String {
    GRAMMAR.to_string()
}

const GRAMMAR: &str = r#"# One AMR graph in PENMAN notation, EinAf's grammar of the model's own analysis.
root ::= node
node ::= "(" var " / " concept edge* ")"
edge ::= sep role " " target
sep ::= " " | "\n" " "{1,64}
target ::= node | symbol | string
var ::= [a-z] [a-z0-9]{0,4}
concept ::= [A-Za-z0-9] [A-Za-z0-9_.-]{0,48}
symbol ::= [A-Za-z0-9+-] [A-Za-z0-9_.+-]{0,48}
role ::= ":" [A-Za-z] [A-Za-z0-9-]{0,24}
string ::= "\"" [^"\\\n<>|`]{1,64} "\""
"#;

/// **What the model's analysis is run with.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// The budget of generated tokens of one graph.
    pub max_tokens: u32,
    /// The seed every request records; greedy decoding draws nothing.
    pub seed: u32,
    /// The stop on a loop, asked of every request.
    pub loop_stop: Option<LoopStop>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            max_tokens: 2048,
            seed: 1,
            loop_stop: Some(LoopStop::STAGE),
        }
    }
}

/// **The request of one sentence's graph.**
pub fn request(sentence: &str, options: Options) -> Request {
    let user = super::MODEL_AMR
        .render(&[("sentence", sentence.to_string())].into_iter().collect())
        .expect("the model's analysis prompt renders");
    Request {
        prompt: model::Prompt::Chat {
            messages: vec![Message::new("user", user.trim_end().to_string())],
            tools: Vec::new(),
        },
        thinking: false,
        grammar: Some(Grammar {
            text: grammar(),
            root: "root".to_string(),
            start: GrammarStart::First,
            check: GrammarCheck::ChosenFirst,
        }),
        sampler: Sampler::greedy(),
        seed: options.seed,
        max_tokens: options.max_tokens,
        logprobs: None,
        keep: None,
        loop_stop: options.loop_stop,
        prefill: None,
        think_budget: None,
    }
}

/// **The model's graphs of an analysis's sentences**, a call each, every
/// call appended to `calls`: a parse of name [`PARSER`], its tool the prompt,
/// the grammar, the decoding and the model as the first call's envelope pins
/// it. A sentence whose call failed, or whose answer is empty, has no graph;
/// a graph the budget or the stop on a loop cut is kept as written, and its
/// note says how it stopped.
pub fn parse(
    runtime: &mut dyn Runtime,
    analysis: &Analysis,
    options: Options,
    calls: &mut Vec<Recorded>,
) -> Parse {
    let mut graphs = Vec::new();
    let mut pin = None;
    for (i, sentence) in analysis.sentences.iter().enumerate() {
        let req = request(sentence, options);
        let result = runtime.generate(&req);
        calls.push(Recorded::new(&req, &result));
        let mut notes = Vec::new();
        let penman = match result {
            Ok(g) => {
                if pin.is_none() {
                    pin = Some(json!(g.envelope.model));
                }
                let stop = g.envelope.generation.stop;
                if stop != model::Stop::EndOfTurn {
                    notes.push(format!(
                        "stop: {}",
                        serde_json::to_value(stop)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_string))
                            .unwrap_or_default()
                    ));
                }
                let a = g.answer.trim().to_string();
                (!a.is_empty()).then_some(a)
            }
            Err(f) => {
                notes.push(format!("failure: {f}"));
                None
            }
        };
        graphs.push(GraphOf {
            n: i + 1,
            tokens: Vec::new(),
            penman,
            notes,
        });
    }
    Parse {
        parser: PARSER.to_string(),
        tool: json!({
            "tool": "einaf analysis model",
            "model": pin,
            "prompt": super::MODEL_AMR.file,
            "prompt_sha256": super::MODEL_AMR.sha256(),
            "grammar_sha256": sha256_hex(GRAMMAR.as_bytes()),
            "decoding": "greedy, thinking off, the grammar from the first token",
            "seed": options.seed,
            "max_tokens": options.max_tokens,
            "loop_stop": options.loop_stop,
        }),
        aligner: Aligner {
            name: "none".to_string(),
            kind: "none".to_string(),
            markers: None,
        },
        graphs,
    }
}

/// **The analysis with the model's parse in it**: a parse of the same name
/// replaced, or the parse added after the others.
pub fn with_parse(mut analysis: Analysis, parse: Parse) -> Analysis {
    match analysis.amr.iter_mut().find(|p| p.parser == parse.parser) {
        Some(p) => *p = parse,
        None => analysis.amr.push(parse),
    }
    analysis
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar::gbnf::Compiled;

    #[test]
    fn the_grammar_reads_and_takes_a_graph_as_the_parsers_print_one() {
        let g = Compiled::parse(GRAMMAR).expect("the grammar reads");
        for ok in [
            "(w / want-01\n      :ARG0 (b / boy)\n      :ARG1 (g / go-02\n            :ARG0 b))",
            "(b / break-01 :polarity - :ARG0 (p / person :name (n / name :op1 \"Mary\" :op2 \"Smith\")))",
            "(c / cat :quant 3)",
        ] {
            assert!(g.accepts("root", ok).expect("accepts").accepted(), "{ok}");
        }
        for no in [
            "(w / want-01) and more",
            "(w / want-01 :ARG0 \"<tool_call>\")",
            "(w / want-01 :ARG0 a|b)",
            "w / want-01",
        ] {
            assert!(!g.accepts("root", no).expect("accepts").accepted(), "{no}");
        }
    }
}
