//! **Guided thinking**: the model's thinking spent on deciding what a text is
//! made of, the parts an Ein program is written from, and not on solving it,
//! which is the kernel's ([the page](../../docs/einaf/14-thinking.md)).
//!
//! - **The questions** ([`Of`], [`headings`], [`questions_text`]): versioned
//!   files under `einaf/prompts/thinking/`, a heading each with what a line
//!   of its section is and what part of the program it decides; step 1's,
//!   step 2's and step 3's, and the one call's, all three.
//! - **The guide** ([`guide`]): what a step's user message ends with where
//!   its thinking is guided, the questions and the examples' thinking by
//!   hand; and **the scaffold** ([`scaffold`]), the text the assistant's
//!   turn is begun with.
//! - **An analysis read** ([`Analysis`]): a thinking cut into its sections by
//!   their headings, and each section's lines read as the questions ask them
//!   ([`Read1`], [`Selected`]).
//! - **An analysis held to a program** ([`compare1`], [`compare_selected`]):
//!   what the analysis lists that the program does not write, and what the
//!   program writes that the analysis does not list, part by part: things to
//!   names, kinds to memberships, relations with their places to
//!   declarations, sentences to facts by `:source`, numbers to numerals, the
//!   question to the answer query; a step 2's and a step 3's structure to the
//!   forms that select the theory, the rules after their markers, the
//!   mechanism.
//!
//! The grammar a thinking is held to is [`crate::grammar::thinking`]'s.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::kernel::{self, Tree};
use crate::prompts::{self, EXAMPLES, Template};

/// **Which questions a request's thinking answers**: a step's, or every
/// step's for the program written in one call. Step 2's second call, the
/// rules after a marker, answers step 3's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Of {
    Step1,
    Step2,
    Step3,
    Whole,
}

impl Of {
    /// The question files, in order.
    pub fn files(self) -> Vec<Template> {
        match self {
            Of::Step1 => vec![prompts::QUESTIONS1],
            Of::Step2 => vec![prompts::QUESTIONS2],
            Of::Step3 => vec![prompts::QUESTIONS3],
            Of::Whole => vec![
                prompts::QUESTIONS1,
                prompts::QUESTIONS2,
                prompts::QUESTIONS3,
            ],
        }
    }

    /// The indexes of the examples' thinking files the guide shows: `0` the
    /// thinking before step 1.
    fn thinking_index(self) -> Vec<usize> {
        match self {
            Of::Step1 => vec![0],
            Of::Step2 => vec![1],
            Of::Step3 => vec![2],
            Of::Whole => vec![0, 1, 2],
        }
    }

    /// What the step writes, in the guide's words.
    pub fn part(self) -> &'static str {
        match self {
            Of::Step1 => "step 1",
            Of::Step2 => "step 2",
            Of::Step3 => "step 3",
            Of::Whole => "the program",
        }
    }

    /// The questions of a step by its record's name: `1`, `2`, `2b`, `3`,
    /// `whole`.
    pub fn of_step(step: &str) -> Option<Of> {
        match step {
            "1" => Some(Of::Step1),
            "2" => Some(Of::Step2),
            "2b" | "3" => Some(Of::Step3),
            "whole" => Some(Of::Whole),
            _ => None,
        }
    }
}

/// The marker of a heading, at a line's start.
pub const HEADING: &str = "## ";

/// **The headings of the questions**, in order, each as its line is written
/// (`## Sentences`).
pub fn headings(of: Of) -> Vec<String> {
    of.files()
        .iter()
        .flat_map(|t| {
            t.text
                .lines()
                .filter(|l| l.starts_with(HEADING))
                .map(|l| l.trim_end().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// **The questions as a prompt shows them**: each file rendered, its notes
/// dropped, one after the other.
pub fn questions_text(of: Of) -> String {
    of.files()
        .iter()
        .map(|t| {
            t.render(&BTreeMap::new())
                .expect("a question file has no slot")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// **The questions as a numbered list**, the guide's second version's: each
/// question's name, then its lines joined, never a heading line followed by
/// its question.
pub fn questions_list(of: Of) -> String {
    let mut s = String::new();
    let mut n = 0;
    for t in of.files() {
        let body = t
            .render(&BTreeMap::new())
            .expect("a question file has no slot");
        let mut current: Option<(String, Vec<String>)> = None;
        let flush = |c: Option<(String, Vec<String>)>, s: &mut String, n: &mut usize| {
            if let Some((name, lines)) = c {
                *n += 1;
                s.push_str(&format!("{n}. **{name}.** {}\n", lines.join(" ")));
            }
        };
        for line in body.lines() {
            if let Some(h) = line.strip_prefix(HEADING) {
                flush(current.take(), &mut s, &mut n);
                current = Some((h.trim().to_string(), Vec::new()));
            } else if !line.trim().is_empty()
                && let Some((_, lines)) = current.as_mut()
            {
                lines.push(line.trim().to_string());
            }
        }
        flush(current.take(), &mut s, &mut n);
    }
    s
}

/// **Which guide a request shows**: the first version, the questions under
/// their headings, or the second, the questions as a numbered list.
pub fn guide_template(version: u8) -> Template {
    if version >= 2 {
        prompts::GUIDE2
    } else {
        prompts::GUIDE
    }
}

/// **The examples' thinking**, by hand, as the guide shows it: each example's
/// thinking before the part asked, in a block of its own.
pub fn examples_text(of: Of) -> String {
    let mut s = String::new();
    for (i, e) in EXAMPLES.iter().enumerate() {
        let thinking: Vec<&str> = of
            .thinking_index()
            .into_iter()
            .map(|k| e.thinking[k].trim_end())
            .collect();
        s.push_str(&format!(
            "Example {}:\n```text\n{}\n```\n\n",
            i + 1,
            thinking.join("\n\n")
        ));
    }
    s
}

/// The files of the examples' thinking a guide quotes, from the package's
/// root.
pub fn quoted(of: Of) -> Vec<String> {
    EXAMPLES
        .iter()
        .flat_map(|e| {
            of.thinking_index()
                .into_iter()
                .map(move |k| format!("prompts/examples/{}/thinking{}.txt", e.id, k + 1))
        })
        .collect()
}

/// **The guide**: what a step's user message ends with where its thinking is
/// guided.
pub fn guide(of: Of) -> String {
    guide_of(of, 1)
}

/// **The guide of a version** ([`guide_template`]): the first's questions
/// under their headings, the second's as a numbered list.
pub fn guide_of(of: Of, version: u8) -> String {
    let questions = if version >= 2 {
        questions_list(of)
    } else {
        questions_text(of)
    };
    let slots: BTreeMap<&str, String> = [
        ("part", of.part().to_string()),
        ("questions", questions),
        ("examples", examples_text(of)),
    ]
    .into_iter()
    .collect();
    guide_template(version)
        .render(&slots)
        .expect("the guide renders")
}

/// **The scaffold**: the text the assistant's turn is begun with, ending
/// with the first heading of the questions and its line break.
pub fn scaffold(of: Of) -> String {
    let first = headings(of).into_iter().next().expect("a question");
    let slots: BTreeMap<&str, String> = [("heading", first)].into_iter().collect();
    prompts::SCAFFOLD
        .render(&slots)
        .expect("the scaffold renders")
}

/// **A step's part as a grammar a model writes under takes it**: a comment
/// line that quotes code in backticks emptied to `;;`, a marker kept, and
/// runs of blank lines made one, the most a step's layout allows.
pub fn as_written(part: &str) -> String {
    let mut body = part
        .trim()
        .lines()
        .map(|l| {
            if l.trim_start().starts_with(';') && !l.contains(crate::formalize::MARKER) {
                ";;".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    while body.contains("\n\n\n") {
        body = body.replace("\n\n\n", "\n\n");
    }
    body
}

/// **An analysis joined to its step's part**, as a held request's output is:
/// the analysis, `</think>`, a blank line, and the part in an `ein` fence.
pub fn joined_text(analysis: &str, part: &str) -> String {
    format!(
        "{}{}\n\n```ein\n{}\n```",
        analysis,
        crate::grammar::THINK_END,
        as_written(part)
    )
}

/// The digest of what a guided request's thinking was given: the questions,
/// the guide and the scaffold templates, a line each.
pub fn digest(of: Of) -> String {
    digest_of(of, 1)
}

/// The digest of what a guided request's thinking was given, its guide of
/// `version` among it.
pub fn digest_of(of: Of, version: u8) -> String {
    let mut s = String::new();
    for t in of.files() {
        s.push_str(&format!("{} {}\n", t.file, t.sha256()));
    }
    for t in [guide_template(version), prompts::SCAFFOLD] {
        s.push_str(&format!("{} {}\n", t.file, t.sha256()));
    }
    crate::model::sha256_hex(s.as_bytes())
}

// ── An analysis, read ──────────────────────────────────────────────

/// **A thinking, cut into its sections** by its headings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Analysis {
    /// The lines before the first heading.
    pub preamble: Vec<String>,
    /// Each section, in the order written.
    pub sections: Vec<Section>,
}

/// One section: its heading and its lines, blank lines dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub heading: String,
    pub lines: Vec<String>,
}

/// **Whether a thinking is of the questions' shape.**
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    /// Every heading of the questions is written, once, in their order, and
    /// no other.
    pub in_order: bool,
    /// The questions' headings the thinking does not write.
    pub missing: Vec<String>,
    /// The headings it writes that are no question's, or a question's again.
    pub extra: Vec<String>,
    /// The sections answered `none`, and the lines in all.
    pub none: usize,
    pub lines: usize,
}

impl Analysis {
    /// **Cut `text` at its headings**: a line that begins with `## `. A
    /// heading is read with its trailing spaces dropped and a line's
    /// leading `- `, `* ` and spaces too.
    pub fn parse(text: &str) -> Analysis {
        let mut a = Analysis::default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with(HEADING) {
                a.sections.push(Section {
                    heading: line.to_string(),
                    lines: Vec::new(),
                });
                continue;
            }
            let item = line
                .trim_start_matches(['-', '*', '•'])
                .trim_start()
                .to_string();
            match a.sections.last_mut() {
                Some(s) => s.lines.push(item),
                None => a.preamble.push(item),
            }
        }
        a
    }

    /// The lines of the section under `heading` (`## Things`), every one
    /// written under it; none where it is not written or answered `none`.
    pub fn lines(&self, heading: &str) -> Vec<&str> {
        self.sections
            .iter()
            .filter(|s| s.heading.eq_ignore_ascii_case(heading))
            .flat_map(|s| s.lines.iter().map(String::as_str))
            .filter(|l| !is_none(l))
            .collect()
    }

    /// **Its shape against the questions' headings.**
    pub fn shape(&self, headings: &[String]) -> Shape {
        let written: Vec<&str> = self.sections.iter().map(|s| s.heading.as_str()).collect();
        let missing: Vec<String> = headings
            .iter()
            .filter(|h| !written.iter().any(|w| w.eq_ignore_ascii_case(h)))
            .cloned()
            .collect();
        let mut seen = BTreeSet::new();
        let extra: Vec<String> = written
            .iter()
            .filter(|w| {
                !headings.iter().any(|h| h.eq_ignore_ascii_case(w))
                    || !seen.insert(w.to_ascii_lowercase())
            })
            .map(|w| w.to_string())
            .collect();
        let in_order = missing.is_empty()
            && extra.is_empty()
            && written
                .iter()
                .zip(headings)
                .all(|(w, h)| w.eq_ignore_ascii_case(h));
        Shape {
            in_order,
            missing,
            extra,
            none: self
                .sections
                .iter()
                .filter(|s| s.lines.iter().all(|l| is_none(l)))
                .count(),
            lines: self.sections.iter().map(|s| s.lines.len()).sum(),
        }
    }
}

/// A line that answers a section with nothing.
fn is_none(line: &str) -> bool {
    let l = line.trim().trim_end_matches('.').to_ascii_lowercase();
    l == "none" || l.starts_with("none:") || l.starts_with("none,") || l.starts_with("none ")
}

/// The text before a line's first `:` that stands outside a form's
/// parentheses, and the rest; `None` where there is none.
fn split_colon(line: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    for (i, c) in line.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ':' if depth == 0 => return Some((line[..i].trim(), line[i + 1..].trim())),
            '"' if depth == 0 => return None,
            _ => {}
        }
    }
    None
}

/// The quoted phrases of a text, each without its quotes.
fn quoted_phrases(text: &str) -> Vec<String> {
    text.split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, p)| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// Whether `s` is one name as a program writes it: a run of the name
/// characters a model writes.
fn is_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.*+=-".contains(c))
}

/// A sentence, normalised for comparison: its words, one space apart.
fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// **Step 1's analysis, read as the questions ask it.**
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Read1 {
    pub states: BTreeSet<String>,
    pub denies: BTreeSet<String>,
    pub asks: BTreeSet<String>,
    /// The things, and the moments of `## Changes`, by the names written.
    pub things: BTreeSet<String>,
    /// The text's words of each thing: which words name one thing.
    pub words: BTreeMap<String, Vec<String>>,
    /// The kinds, and each thing's kind.
    pub kinds: BTreeSet<String>,
    pub memberships: BTreeSet<(String, String)>,
    /// The relations and properties, each with its count of places.
    pub relations: BTreeSet<(String, usize)>,
    /// The numbers, by value.
    pub numbers: BTreeSet<u64>,
    /// The operations the question needs.
    pub operations: BTreeSet<String>,
    /// The relations the goal reads, and the names it holds.
    pub goal: BTreeSet<String>,
    pub goal_names: BTreeSet<String>,
    pub answer: Option<String>,
    /// The lines no reading took, by section.
    pub unread: Vec<String>,
}

/// **Read step 1's analysis.**
pub fn read1(a: &Analysis) -> Read1 {
    let mut r = Read1::default();
    for line in a.lines("## Sentences") {
        let (key, rest) = match split_colon(line) {
            Some(x) => x,
            None => {
                r.unread.push(format!("Sentences: {line}"));
                continue;
            }
        };
        let sentence = norm(rest.trim_matches('"'));
        match key.to_ascii_lowercase().as_str() {
            "states" => r.states.insert(sentence),
            "denies" => r.denies.insert(sentence),
            "asks" => r.asks.insert(sentence),
            _ => {
                r.unread.push(format!("Sentences: {line}"));
                false
            }
        };
    }
    for (heading, moments) in [("## Things", false), ("## Changes", true)] {
        for line in a.lines(heading) {
            match split_colon(line) {
                Some((name, rest)) if is_name(name) => {
                    r.things.insert(name.to_string());
                    if !moments {
                        r.words.insert(name.to_string(), quoted_phrases(rest));
                    }
                }
                _ => r.unread.push(format!("{}: {line}", &heading[3..])),
            }
        }
    }
    for line in a.lines("## Kinds") {
        match split_colon(line) {
            Some((kind, members)) if is_name(kind) => {
                r.kinds.insert(kind.to_string());
                for m in members
                    .split([',', ' '])
                    .map(str::trim)
                    .filter(|m| !m.is_empty() && *m != "and")
                {
                    let m = m.trim_end_matches('.');
                    if is_name(m) {
                        r.memberships.insert((m.to_string(), kind.to_string()));
                    }
                }
            }
            _ => r.unread.push(format!("Kinds: {line}")),
        }
    }
    for heading in ["## Relations", "## Properties"] {
        for line in a.lines(heading) {
            let head = split_colon(line).map(|(h, _)| h).unwrap_or(line);
            let words: Vec<&str> = head.split_whitespace().collect();
            match words.split_first() {
                Some((name, labels)) if is_name(name) && labels.iter().all(|l| is_name(l)) => {
                    r.relations.insert((name.to_string(), labels.len()));
                }
                _ => r.unread.push(format!("{}: {line}", &heading[3..])),
            }
        }
    }
    for line in a.lines("## Quantities") {
        if let Some((key, rest)) = split_colon(line)
            && key.eq_ignore_ascii_case("asks")
        {
            for op in rest
                .split([',', ' '])
                .map(str::trim)
                .filter(|o| !o.is_empty())
            {
                if op != "and" {
                    r.operations.insert(op.trim_end_matches('.').to_string());
                }
            }
            continue;
        }
        let head = split_colon(line).map(|(h, _)| h).unwrap_or(line);
        match number_of(head) {
            Some(v) => {
                r.numbers.insert(v);
            }
            None => r.unread.push(format!("Quantities: {line}")),
        }
    }
    for line in a.lines("## Question") {
        match split_colon(line) {
            Some((key, rest)) if key.eq_ignore_ascii_case("goal") => {
                let (reads, names) = goal_of(rest);
                r.goal.extend(reads);
                r.goal_names.extend(names);
            }
            Some((key, rest)) if key.eq_ignore_ascii_case("answer") => {
                r.answer = Some(rest.to_string());
            }
            _ => r.unread.push(format!("Question: {line}")),
        }
    }
    r
}

/// A number written as a numeral, `(n (n z 1) 2)`, or in digits.
fn number_of(text: &str) -> Option<u64> {
    let t = text.trim();
    if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
        return t.parse().ok();
    }
    let trees = kernel::trees(t, "number").ok()?;
    let [tree] = &trees[..] else { return None };
    numeral(tree)
}

/// The value of a numeral term `(n PREFIX DIGIT)`, `z` zero.
fn numeral(t: &Tree) -> Option<u64> {
    if let Some(name) = t.name() {
        return (name == "z" || name.ends_with(".z")).then_some(0);
    }
    let head = t.head()?;
    let short = head.rsplit('.').next().unwrap_or(head);
    if short != "n" {
        return None;
    }
    let [p, d] = t.args()[..] else {
        return None;
    };
    let digit: u64 = d.name()?.parse().ok().filter(|v| *v < 10)?;
    Some(numeral(p)? * 10 + digit)
}

/// The relations a goal reads and the names it holds, as written in a line.
fn goal_of(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut reads = BTreeSet::new();
    let mut names = BTreeSet::new();
    // A goal holds variables, which only a query's or a rule's form takes:
    // it is read as a query's.
    let query = format!("(query :goal {})", text.trim());
    if let Ok(trees) = kernel::trees(&query, "goal")
        && let Some(goal) = trees.first().and_then(|t| t.keyed("goal"))
    {
        goal_walk(goal, &mut reads, &mut names);
    }
    (reads, names)
}

fn goal_walk(t: &Tree, reads: &mut BTreeSet<String>, names: &mut BTreeSet<String>) {
    match t.head() {
        Some("and" | "or" | "not" | "absent" | "open") => {
            for a in t.args() {
                goal_walk(a, reads, names);
            }
        }
        Some("eq" | "neq") | None => {}
        Some(relation) => {
            reads.insert(relation.to_string());
            for a in t.args() {
                if a.head().is_some() && numeral(a).is_some() {
                    continue;
                }
                if let Some(n) = a.name() {
                    names.insert(n.to_string());
                }
            }
        }
    }
}

// ── A step-1 program, read ─────────────────────────────────────────

/// **A step-1 program, read for the comparison**: what its statements quote,
/// the names they write, the memberships, the declarations of what is not a
/// membership, the numerals, the answer query's goal.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program1 {
    pub states: BTreeSet<String>,
    pub denies: BTreeSet<String>,
    pub names: BTreeSet<String>,
    pub memberships: BTreeSet<(String, String)>,
    pub relations: BTreeSet<(String, usize)>,
    pub numbers: BTreeSet<u64>,
    pub goal: BTreeSet<String>,
    pub goal_names: BTreeSet<String>,
    pub query: bool,
    /// **The statements**, each fact a membership aside, as a text whose
    /// names are folded ([`fold`]) and whose numerals are their values, a
    /// stored negation under `not`: what two writers' facts are held by.
    pub facts: BTreeSet<String>,
}

/// The relation a membership is written in, `(instance THING KIND)`; a fact
/// of one place, `(person Ann)`, is a membership too, its relation the kind.
pub const INSTANCE: &str = "instance";

/// **Read a step-1 program**; `None` where it does not parse.
pub fn program1(text: &str) -> Option<Program1> {
    let trees = kernel::trees(text, "step 1").ok()?;
    let mut p = Program1::default();
    let mut declared: BTreeMap<String, usize> = BTreeMap::new();
    let mut membership_relations: BTreeSet<String> = BTreeSet::new();
    for t in &trees {
        let Some(head) = t.head() else {
            continue;
        };
        let args = t.args();
        match head {
            "relation" => {
                if let Some((name, labels)) = args.split_first()
                    && let Some(n) = name.name()
                {
                    declared.insert(n.to_string(), labels.len());
                }
            }
            "query" => {
                p.query = true;
                if let Some(goal) = t.keyed("goal") {
                    goal_walk(goal, &mut p.goal, &mut p.goal_names);
                }
            }
            "rule" | "import" | "solve" | "macro" | "config" | "trace" => {}
            _ => {
                let (negated, fact) = if head == "not" {
                    match args.first() {
                        Some(f) => (true, *f),
                        None => continue,
                    }
                } else {
                    (false, t)
                };
                let Some(relation) = fact.head() else {
                    continue;
                };
                let fargs = fact.args();
                if let Some(Tree::Text(src)) = t.keyed("source") {
                    let s = norm(src);
                    if !s.ends_with('?') {
                        if negated {
                            p.denies.insert(s);
                        } else {
                            p.states.insert(s);
                        }
                    }
                }
                let membership = !negated
                    && (relation == INSTANCE && fargs.len() == 2 || fargs.len() == 1)
                    && fargs.iter().all(|a| a.name().is_some());
                if membership {
                    let thing = fargs[0].name().unwrap_or("").to_string();
                    let kind = if fargs.len() == 2 {
                        fargs[1].name().unwrap_or("").to_string()
                    } else {
                        relation.to_string()
                    };
                    p.memberships.insert((thing.clone(), kind));
                    p.names.insert(thing);
                    membership_relations.insert(relation.to_string());
                    continue;
                }
                let fact_text = folded_fact(fact);
                p.facts.insert(if negated {
                    format!("(not {fact_text})")
                } else {
                    fact_text
                });
                for a in fargs {
                    collect_names(a, &mut p.names, &mut p.numbers);
                }
            }
        }
    }
    for (name, n) in declared {
        if !membership_relations.contains(&name) {
            p.relations.insert((name, n));
        }
    }
    p.names.extend(p.goal_names.iter().cloned());
    Some(p)
}

/// A fact's text, its names folded and its numerals their values, its
/// keyword pairs dropped.
fn folded_fact(t: &Tree) -> String {
    if t.head().is_some()
        && let Some(v) = numeral(t)
    {
        return v.to_string();
    }
    match t {
        Tree::Name(n) => fold(n),
        Tree::Var(v) => format!("?{}", fold(v)),
        Tree::Text(x) => format!("{x:?}"),
        Tree::Keyed { .. } => String::new(),
        Tree::Form { head, .. } => {
            let mut parts = vec![head.as_deref().map(fold).unwrap_or_default()];
            parts.extend(t.args().into_iter().map(folded_fact));
            format!("({})", parts.join(" "))
        }
    }
}

/// The names an argument writes, and the numerals' values; a numeral's own
/// names are not names of the text.
fn collect_names(t: &Tree, names: &mut BTreeSet<String>, numbers: &mut BTreeSet<u64>) {
    if t.head().is_some()
        && let Some(v) = numeral(t)
    {
        numbers.insert(v);
        return;
    }
    if let Some(n) = t.name() {
        names.insert(n.to_string());
        return;
    }
    for a in t.args() {
        collect_names(a, names, numbers);
    }
}

// ── The comparison ─────────────────────────────────────────────────

/// **One part of a comparison**: what both hold, what the analysis lists
/// that the program does not write, and what the program writes that the
/// analysis does not list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub part: String,
    pub both: usize,
    pub analysis_only: Vec<String>,
    pub program_only: Vec<String>,
}

impl Part {
    fn of<T: Ord + Clone>(
        part: &str,
        analysis: &BTreeSet<T>,
        program: &BTreeSet<T>,
        show: impl Fn(&T) -> String,
    ) -> Part {
        Part {
            part: part.to_string(),
            both: analysis.intersection(program).count(),
            analysis_only: analysis.difference(program).map(&show).collect(),
            program_only: program.difference(analysis).map(&show).collect(),
        }
    }

    /// Both directions hold: nothing on either side alone.
    pub fn agrees(&self) -> bool {
        self.analysis_only.is_empty() && self.program_only.is_empty()
    }
}

/// **Step 1's analysis held to a step-1 program**, part by part: sentences
/// to facts by `:source` (`states`, `denies`), things to names, kinds to
/// memberships, relations with their places to declarations, numbers to
/// numerals, the question to the answer query's goal.
pub fn compare1(a: &Read1, p: &Program1) -> Vec<Part> {
    let same = |s: &String| s.clone();
    let pair = |(t, k): &(String, String)| format!("{t} {k}");
    let rel = |(r, n): &(String, usize)| format!("{r}/{n}");
    let num = |v: &u64| v.to_string();
    vec![
        Part::of("states", &a.states, &p.states, same),
        Part::of("denies", &a.denies, &p.denies, same),
        Part::of("things", &a.things, &p.names, same),
        Part::of("memberships", &a.memberships, &p.memberships, pair),
        Part::of("relations", &a.relations, &p.relations, rel),
        Part::of("numbers", &a.numbers, &p.numbers, num),
        Part::of("goal", &a.goal, &p.goal, same),
    ]
}

/// A name folded for a comparison of two writers' spellings: its letters
/// and digits, lower case (`Old_Gold`, `old-gold` and `OldGold` are one).
pub fn fold(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn folded(set: &BTreeSet<String>) -> BTreeSet<String> {
    set.iter().map(|s| fold(s)).collect()
}

fn folded_pairs(set: &BTreeSet<(String, String)>) -> BTreeSet<String> {
    set.iter()
        .map(|(t, k)| format!("{} {}", fold(t), fold(k)))
        .collect()
}

fn folded_relations(set: &BTreeSet<(String, usize)>) -> BTreeSet<String> {
    set.iter()
        .map(|(r, n)| format!("{}/{n}", fold(r)))
        .collect()
}

/// **Two analyses of step 1 held to each other**, the model's (`a`) and the
/// hand's (`b`): the same parts as [`compare1`], names folded ([`fold`]),
/// and the words each thing is named by, a thing's phrases joined.
pub fn compare1_analyses(a: &Read1, b: &Read1) -> Vec<Part> {
    let same = |s: &String| s.clone();
    let num = |v: &u64| v.to_string();
    let words = |r: &Read1| -> BTreeSet<String> {
        r.words
            .iter()
            .filter(|(_, w)| w.len() > 1)
            .map(|(t, w)| {
                let mut w: Vec<String> = w.iter().map(|p| p.to_ascii_lowercase()).collect();
                w.sort();
                format!("{}: {}", fold(t), w.join(" | "))
            })
            .collect()
    };
    vec![
        Part::of("states", &a.states, &b.states, same),
        Part::of("denies", &a.denies, &b.denies, same),
        Part::of("asks", &a.asks, &b.asks, same),
        Part::of("things", &folded(&a.things), &folded(&b.things), same),
        Part::of("same-thing", &words(a), &words(b), same),
        Part::of("kinds", &folded(&a.kinds), &folded(&b.kinds), same),
        Part::of(
            "memberships",
            &folded_pairs(&a.memberships),
            &folded_pairs(&b.memberships),
            same,
        ),
        Part::of(
            "relations",
            &folded_relations(&a.relations),
            &folded_relations(&b.relations),
            same,
        ),
        Part::of("numbers", &a.numbers, &b.numbers, num),
        Part::of("goal", &folded(&a.goal), &folded(&b.goal), same),
    ]
}

/// **Two step-1 programs held to each other**, the model's (`a`) and the
/// hand's (`b`), names folded: what their statements quote, their names,
/// memberships, declarations, numerals and goals.
pub fn compare1_programs(a: &Program1, b: &Program1) -> Vec<Part> {
    let same = |s: &String| s.clone();
    let num = |v: &u64| v.to_string();
    vec![
        Part::of("states", &a.states, &b.states, same),
        Part::of("denies", &a.denies, &b.denies, same),
        Part::of("names", &folded(&a.names), &folded(&b.names), same),
        Part::of(
            "memberships",
            &folded_pairs(&a.memberships),
            &folded_pairs(&b.memberships),
            same,
        ),
        Part::of(
            "relations",
            &folded_relations(&a.relations),
            &folded_relations(&b.relations),
            same,
        ),
        Part::of("numbers", &a.numbers, &b.numbers, num),
        Part::of("goal", &folded(&a.goal), &folded(&b.goal), same),
        Part::of("facts", &a.facts, &b.facts, same),
    ]
}

/// **The forms a step's structure names**: a step 2's or a step 3's
/// analysis read for the forms its lines write at their start, by their
/// canonical text, the facts of a row among them; and the rules it says the
/// library does not have, by their markers and their names; and the
/// mechanism it says.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selected {
    /// The forms the lines write: imports and selecting facts, and a row's
    /// facts.
    pub forms: BTreeSet<String>,
    /// The markers' words, normalised, and the rules' names.
    pub markers: BTreeSet<String>,
    pub rules: BTreeSet<String>,
    /// `no-search`, `obligations`, `hypothesis-relations` or
    /// `hypothesis-rules`, where the thinking says one.
    pub mechanism: Option<String>,
}

/// **Read a step 2's or a step 3's analysis** (or the one call's): every line
/// of every section that begins with a form, the rules' lines and the
/// mechanism's.
pub fn read_selected(a: &Analysis) -> Selected {
    let mut s = Selected::default();
    for section in &a.sections {
        let rules = section.heading.eq_ignore_ascii_case("## Rules");
        let mechanism = section.heading.eq_ignore_ascii_case("## Mechanism");
        for line in &section.lines {
            if is_none(line) {
                continue;
            }
            if mechanism {
                let word = line
                    .split([' ', ':', ','])
                    .next()
                    .unwrap_or("")
                    .trim_matches('`')
                    .to_ascii_lowercase();
                s.mechanism = Some(word);
                continue;
            }
            if rules {
                let body = line.strip_prefix("missing:").map(str::trim).unwrap_or(line);
                match body.rsplit_once(':') {
                    Some((words, name)) if is_name(name.trim()) => {
                        s.markers.insert(norm(words));
                        s.rules.insert(name.trim().to_string());
                    }
                    _ => {
                        s.markers.insert(norm(body));
                    }
                }
                continue;
            }
            if let Some(form) = leading_form(line) {
                s.forms.insert(form);
            }
        }
    }
    s
}

/// The canonical text of the form a line begins with, where it begins with
/// one that parses.
fn leading_form(line: &str) -> Option<String> {
    let t = line.trim_start();
    if !t.starts_with('(') {
        return None;
    }
    let mut depth = 0i32;
    let mut end = None;
    for (i, c) in t.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let form = &t[..end?];
    let shapes = crate::kernel::shapes(form, "line").ok()?;
    let [f] = &shapes[..] else { return None };
    Some(f.canonical.clone())
}

/// **What a step's own part selects**: its imports, and its facts with no
/// `:source`, a membership and a `type` aside, by canonical text: the facts
/// that select the theory and the facts of a row no sentence states; its
/// markers and its rules; the mechanism its own forms state (`(solve …)`,
/// `(open F)`).
pub fn part_selected(part: &str) -> Selected {
    let mut s = Selected::default();
    let Ok(forms) = crate::kernel::shapes(part, "part") else {
        return s;
    };
    for f in forms {
        match &f.shape {
            crate::kernel::Shape::Import { .. } => {
                s.forms.insert(f.canonical.clone());
            }
            crate::kernel::Shape::Rule { name } => {
                s.rules.insert(name.clone());
                if f.canonical.contains("(open ") {
                    s.mechanism = Some("hypothesis-rules".to_string());
                }
            }
            crate::kernel::Shape::Solve => {
                if f.canonical.contains(":no-search") {
                    s.mechanism = Some("no-search".to_string());
                } else if f.canonical.contains(":hypothesis-relations") {
                    s.mechanism = Some("hypothesis-relations".to_string());
                }
            }
            crate::kernel::Shape::Fact {
                relation,
                written,
                source,
            } => {
                if *written == crate::kernel::Written::Open {
                    s.mechanism = Some("hypothesis-rules".to_string());
                    continue;
                }
                if relation == INSTANCE || relation == "type" || source.is_some() {
                    continue;
                }
                s.forms.insert(f.canonical.clone());
            }
            _ => {}
        }
    }
    for m in crate::formalize::markers(part) {
        s.markers.insert(norm(&m));
    }
    s
}

/// **A step's structure held to what its part selects**: the forms (imports,
/// selecting facts, a row's facts), the markers, the rules by name, and the
/// mechanism, where the analysis says one: the one the part states, or
/// `obligations` where it states none and the program selects an
/// obligation, read off `writer`, the writer of H the kernel reports.
pub fn compare_selected(a: &Selected, p: &Selected, writer: Option<&str>) -> Vec<Part> {
    let same = |s: &String| s.clone();
    let mut parts = vec![
        Part::of("forms", &a.forms, &p.forms, same),
        Part::of("markers", &a.markers, &p.markers, same),
        Part::of("rules", &a.rules, &p.rules, same),
    ];
    if let Some(said) = &a.mechanism {
        let program = p.mechanism.clone().or_else(|| match writer {
            Some("obligations" | "union" | "stuck" | "declined") => Some("obligations".to_string()),
            Some("no-search") => Some("no-search".to_string()),
            Some("hypothesis-rules") => Some("hypothesis-rules".to_string()),
            Some("blind") => Some("blind".to_string()),
            _ => None,
        });
        let one = |m: &Option<String>| -> BTreeSet<String> { m.iter().cloned().collect() };
        parts.push(Part::of(
            "mechanism",
            &one(&Some(said.clone())),
            &one(&program),
            same,
        ));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_analysis_is_cut_at_its_headings_and_read() {
        let a = Analysis::parse(
            "I decide.\n\n## Sentences\nstates: Bob has 5 apples.\n- asks: How many?\n\n## Things\nBob: \"Bob\", \"He\"\n## Kinds\nnone\n",
        );
        assert_eq!(a.preamble, vec!["I decide."]);
        assert_eq!(a.sections.len(), 3);
        assert_eq!(a.lines("## Sentences").len(), 2);
        assert!(a.lines("## Kinds").is_empty());
        let shape = a.shape(&[
            "## Sentences".to_string(),
            "## Things".to_string(),
            "## Kinds".to_string(),
        ]);
        assert!(shape.in_order, "{shape:?}");
        assert_eq!(shape.none, 1);
        let r = read1(&a);
        assert!(r.states.contains("Bob has 5 apples."));
        assert!(r.asks.contains("How many?"));
        assert_eq!(r.words["Bob"], vec!["Bob", "He"]);
    }

    #[test]
    fn a_number_is_read_as_a_numeral_or_in_digits() {
        assert_eq!(number_of("(n (n z 1) 2)"), Some(12));
        assert_eq!(number_of("(n z 5)"), Some(5));
        assert_eq!(number_of("144"), Some(144));
        assert_eq!(number_of("five"), None);
    }

    #[test]
    fn a_line_split_at_its_colon_keeps_a_forms_colons() {
        assert_eq!(
            split_colon("(import m :symbols (a b)): the parts"),
            Some(("(import m :symbols (a b))", "the parts"))
        );
        assert_eq!(
            split_colon("states: Bob has 5."),
            Some(("states", "Bob has 5."))
        );
    }
}
