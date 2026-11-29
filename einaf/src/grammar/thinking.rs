//! **The thinking's grammar**: a thinking held to the questions' shape, and
//! joined to a step's grammar ([the page § 3](../../../docs/einaf/14-thinking.md#3-the-thinkings-grammar)).
//!
//! The thinking is the questions' headings in their order, each followed by
//! one line or more, at most [`Bounds::lines`] of them, each line at most
//! [`Bounds::chars`] characters, and a blank line before a heading allowed.
//! A line's text is free but for the line break, the characters no grammar a
//! model writes under lets it write ([`super::EXCLUDED`]: `<`, `>`, `|` and the
//! backtick, so that no marker of the chat template is written in the
//! thinking) and a `#` at its start, which only a heading begins with. A
//! section answered with nothing is the line `none`. Then the closing tag
//! `</think>`, at most two line breaks, and the step's program in its fence.
//!
//! **The grammar begins at the first generated token**: with thinking on the
//! template's own `<think>` is the prompt's, and where the assistant's turn
//! is begun with the scaffold, which ends with the first heading, the grammar
//! begins with that heading's lines ([`Begun::AtFirstLines`]).

use super::{EXCLUDED, FENCED, Frame, THINK_END, request_grammar};
use crate::model::{Grammar, GrammarCheck, GrammarStart};

/// **The bounds of a section**: how many lines, and how long a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bounds {
    pub lines: u32,
    pub chars: u32,
}

impl Bounds {
    /// **The stage's bounds**: forty lines a section, two hundred characters
    /// a line. The analyses by hand of the contract's six texts and of the
    /// prompts' three examples are at most 30 lines a section (the Zebra
    /// puzzle's things) and 176 characters a line (a dependency of the ages
    /// example), which `einaf/tests/thinking.rs` holds.
    pub const STAGE: Bounds = Bounds {
        lines: 40,
        chars: 200,
    };
}

/// **Where the grammar begins** in the thinking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begun {
    /// At the first heading: the thinking is the grammar's whole.
    AtFirstHeading,
    /// At the first heading's lines: the scaffold wrote the heading.
    AtFirstLines,
}

/// The root of a grammar a guided thinking is held to.
pub const GUIDED: &str = "guided";

/// **The rules of the thinking**, `think-1` … `think-n` and their pieces,
/// and the rule `thinking` that holds them in order: GBNF text.
pub fn rules(headings: &[String], begun: Begun, b: Bounds) -> String {
    let excluded: String = EXCLUDED
        .iter()
        .map(|c| match c {
            '`' => "`".to_string(),
            c => c.to_string(),
        })
        .collect();
    let mut out = String::new();
    out.push_str("\n# The thinking: the questions' headings in order, each with its lines.\n");
    out.push_str(&format!(
        "think-first ::= [^#\\n\\r{excluded}]\nthink-char ::= [^\\n\\r{excluded}]\n"
    ));
    out.push_str(&format!(
        "think-line ::= think-first think-char{{0,{}}} \"\\n\"\n",
        b.chars.saturating_sub(1)
    ));
    out.push_str(&format!(
        "think-body ::= think-line{{1,{}}}\n",
        b.lines.max(1)
    ));
    let mut seq = Vec::new();
    for (i, h) in headings.iter().enumerate() {
        let name = format!("think-{}", i + 1);
        if i == 0 && begun == Begun::AtFirstLines {
            out.push_str(&format!("{name} ::= think-body\n"));
        } else {
            out.push_str(&format!(
                "{name} ::= \"\\n\"? \"{}\\n\" think-body\n",
                escape(h)
            ));
        }
        seq.push(name);
    }
    out.push_str(&format!("thinking ::= {}\n", seq.join(" ")));
    out
}

/// A literal of GBNF: `"` and `\` escaped.
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// **The grammar a guided request carries**: the step's grammar `text` at
/// `root` in its fence, the thinking's rules, and the root [`GUIDED`]: the
/// thinking, the closing tag, at most two line breaks, the fenced program;
/// from the first generated token, a token held to it by the chain's choice
/// first.
pub fn joined(text: &str, root: &str, headings: &[String], begun: Begun, b: Bounds) -> Grammar {
    let fenced = request_grammar(
        text,
        root,
        Frame {
            after_thinking: false,
            fence: true,
        },
    );
    let mut text = fenced.text;
    text.push_str(&rules(headings, begun, b));
    text.push_str(&format!(
        "{GUIDED} ::= thinking \"{THINK_END}\" \"\\n\"? \"\\n\"? {FENCED}\n"
    ));
    Grammar {
        text,
        root: GUIDED.to_string(),
        start: GrammarStart::First,
        check: GrammarCheck::ChosenFirst,
    }
}
