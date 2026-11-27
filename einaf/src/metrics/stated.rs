//! **The answer read for what it states**, the rule `stated/1`: whether an
//! answer states each value the gold sentence binds, in its place, and no
//! other value of the instance's there. The same rule for every arm; what
//! differs is only how an answer's values are found: **an arm with a program
//! is read off its rows**, each row's values as EinAf printed them, and no
//! sentence has to be read; **an answer in free text is read by recognition**,
//! a numeral or a name of the instance's domain being a value.
//!
//! **Words.** A text is read as tokens: runs of ASCII letters and digits,
//! case aside, a numeral keeping a sign before it and a `.` or a `/` between
//! its digits (`-3`, `2.5`, `1/2`). **A clause** is a stretch of an answer
//! between two of `;`, a new line, or a `.`, `!` or `?` that ends a sentence
//! (followed by a space or the end); a comma does not end one.
//!
//! **The gold.** A gold of values ([`crate::record::plan::Binding`]) is a
//! list of values, each with the words of its place, `of`; a value is a
//! **number** where it is one numeral, else a **name**. Where the plan gives
//! no values but the stand-in's claims (`Norwegian water|Japanese zebra`,
//! `Bob 3|Alice 6|9`), each claim is read as values: its numerals are its
//! values and its other words their place; a claim with no numeral has its
//! first word as its value and the rest as its place. An instance of no
//! single answer is held to its class's fixed text ([`crate::answer`]).
//!
//! **The rule.** A clause is *in the place* of a gold value where it holds
//! every word of the place (an empty place: every clause). The answer
//! **states** a gold value where a clause in its place has the value; it
//! **puts another value in its place** where a clause in its place has a value
//! of the same kind, a numeral for a number, a name of the domain (the gold's
//! names and the instance's `domain`) for a name, that is not the gold
//! value and not the gold value of another place the clause is also in. The
//! answer is **right** where it states every gold value and puts no other in
//! any of their places; a fixed text is right against the gold of its class
//! alone; an answer of values against a fixed text's gold, and a fixed text
//! against values, are wrong; a printed text that is no answer is
//! *no answer*.
//!
//! **Beside it**, two comparisons of the sentence a sceptical reader takes
//! first, neither of them the score: [`exact`], the normalised answer equal
//! to the normalised gold sentence, and [`contains`], the gold sentence a run
//! of whole tokens of a one-line answer that names no other member of the
//! instance's domain.

use serde::{Deserialize, Serialize};

use crate::answer::{Answer, CONTRADICT, Case, UNDETERMINED};
use crate::record::plan::Gold;

/// The rule's name, as `metrics.json` names it.
pub const RULE: &str = "stated/1";

/// **What an answer is held to.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Expected {
    /// The fixed text of an instance of no single answer.
    Fixed(String),
    /// Values, each by its place.
    Values(Vec<Value>),
}

/// A gold value and its place, as tokens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Value {
    pub of: Vec<String>,
    pub value: Vec<String>,
}

impl Value {
    fn is_number(&self) -> bool {
        self.value.len() == 1 && is_numeral(&self.value[0])
    }
}

/// **The gold an answer is read against**, from an instance's plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoldOf {
    pub expected: Expected,
    /// Where the values came from: `values`, the gold's own; `claims`, the
    /// stand-in's claims read as values; `class`, the class's fixed text.
    pub from: String,
    /// The gold sentence, where there is one: the plan's, or a fixed text.
    pub sentence: Option<String>,
    /// The names a place of a name ranges over, as tokens: every name the
    /// gold binds, and the instance's domain.
    pub names: Vec<Vec<String>>,
    /// The instance's domain alone, as tokens: what containment reads.
    pub domain: Vec<Vec<String>>,
}

/// **The gold of an instance**, as the rule reads it; `None` where the plan
/// gives neither values, claims nor a class with a fixed text.
pub fn gold_of(g: &Gold) -> Option<GoldOf> {
    let fixed = |text: &str| Expected::Fixed(text.to_string());
    let (expected, from) = if let Some(values) = &g.values {
        (
            Expected::Values(
                values
                    .iter()
                    .map(|b| Value {
                        of: tokens(&b.of),
                        value: tokens(&b.value),
                    })
                    .collect(),
            ),
            "values",
        )
    } else {
        match g.answer.as_deref().map(str::trim) {
            Some("@undetermined") => (fixed(UNDETERMINED), "claims"),
            Some("@contradiction") => (fixed(CONTRADICT), "claims"),
            Some(claims) => (Expected::Values(claims_as_values(claims)), "claims"),
            None => match g.class.as_deref() {
                Some("ambiguous") => (fixed(UNDETERMINED), "class"),
                Some("unsatisfiable") => (fixed(CONTRADICT), "class"),
                _ => return None,
            },
        }
    };
    if let Expected::Values(v) = &expected
        && v.iter().any(|x| x.value.is_empty())
    {
        return None;
    }
    let domain: Vec<Vec<String>> = g
        .domain
        .iter()
        .flatten()
        .map(|d| tokens(d))
        .filter(|t| !t.is_empty())
        .collect();
    let mut names: Vec<Vec<String>> = match &expected {
        Expected::Values(v) => v
            .iter()
            .filter(|x| !x.is_number())
            .map(|x| x.value.clone())
            .collect(),
        Expected::Fixed(_) => Vec::new(),
    };
    names.extend(domain.iter().cloned());
    names.sort();
    names.dedup();
    let sentence = match (&g.sentence, &expected) {
        (Some(s), _) => Some(s.clone()),
        (None, Expected::Fixed(t)) => Some(t.clone()),
        (None, Expected::Values(_)) => None,
    };
    Some(GoldOf {
        expected,
        from: from.to_string(),
        sentence,
        names,
        domain,
    })
}

/// The stand-in's claims, read as values: a claim's numerals are its values
/// and its other words their place; a claim with no numeral has its first
/// word as its value.
fn claims_as_values(claims: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for claim in claims.split('|') {
        let t = tokens(claim);
        if t.is_empty() {
            continue;
        }
        let (numbers, words): (Vec<String>, Vec<String>) =
            t.iter().cloned().partition(|w| is_numeral(w));
        if numbers.is_empty() {
            out.push(Value {
                of: t[1..].to_vec(),
                value: vec![t[0].clone()],
            });
        } else {
            for n in numbers {
                out.push(Value {
                    of: words.clone(),
                    value: vec![n],
                });
            }
        }
    }
    out
}

/// **A text's tokens**: runs of ASCII letters and digits, lower case; a
/// numeral keeps a `-` before it and a `.` or `/` between its digits.
pub fn tokens(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts_signed = c == '-'
            && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())
            && (i == 0 || !chars[i - 1].is_ascii_alphanumeric());
        if !c.is_ascii_alphanumeric() && !starts_signed {
            i += 1;
            continue;
        }
        let mut t = String::new();
        if starts_signed {
            t.push('-');
            i += 1;
        }
        while i < chars.len() {
            let c = chars[i];
            if c.is_ascii_alphanumeric() {
                t.push(c.to_ascii_lowercase());
                i += 1;
            } else if (c == '.' || c == '/')
                && !t.is_empty()
                && t.trim_start_matches('-')
                    .bytes()
                    .all(|b| b.is_ascii_digit())
                && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())
            {
                t.push(c);
                i += 1;
            } else {
                break;
            }
        }
        out.push(t);
    }
    out
}

/// A numeral: an optional `-`, digits, and an optional `.` or `/` and
/// digits.
pub fn is_numeral(t: &str) -> bool {
    let t = t.strip_prefix('-').unwrap_or(t);
    let mut parts = t.splitn(2, ['.', '/']);
    let digits =
        |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let head = parts.next();
    match parts.next() {
        None => digits(head),
        tail => digits(head) && digits(tail),
    }
}

/// **A text's clauses**, each as tokens: split at `;`, a new line, and a
/// `.`, `!` or `?` followed by a space or the end.
pub fn clauses(text: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..=chars.len() {
        let end = i == chars.len()
            || matches!(chars[i], ';' | '\n')
            || (matches!(chars[i], '.' | '!' | '?')
                && chars.get(i + 1).is_none_or(|n| n.is_whitespace()));
        if end {
            let piece: String = chars[start..i].iter().collect();
            let t = tokens(&piece);
            if !t.is_empty() {
                out.push(t);
            }
            start = i + 1;
        }
    }
    out
}

/// Whether `run` occurs in `words` as a run of whole tokens.
fn holds_run(words: &[String], run: &[String]) -> bool {
    !run.is_empty() && words.windows(run.len()).any(|w| w == run)
}

/// Whether every word of `of` is among `words`.
fn holds_all(words: &[String], of: &[String]) -> bool {
    of.iter().all(|w| words.contains(w))
}

/// **A clause of an answer, with its values.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clause {
    pub words: Vec<String>,
    pub values: Vec<Vec<String>>,
}

/// **An answer's clauses, read off its rows**: each line of a program's
/// answer split into clauses, the values of a clause each value of the
/// line's row, as printed, that is a run of its tokens.
pub fn clauses_of_rows(answer: &Answer) -> Vec<Clause> {
    let mut out = Vec::new();
    for line in &answer.lines {
        let values: Vec<Vec<String>> = line
            .values
            .iter()
            .map(|v| tokens(&v.printed))
            .filter(|t| !t.is_empty())
            .collect();
        for words in clauses(&line.formatted) {
            let held = values
                .iter()
                .filter(|v| holds_run(&words, v))
                .cloned()
                .collect();
            out.push(Clause {
                words,
                values: held,
            });
        }
    }
    out
}

/// **A free text's clauses, read by recognition**: a clause's values are its
/// numerals and each name of `names` it holds as a run.
pub fn clauses_of_text(text: &str, names: &[Vec<String>]) -> Vec<Clause> {
    clauses(text)
        .into_iter()
        .map(|words| {
            let mut values: Vec<Vec<String>> = words
                .iter()
                .filter(|w| is_numeral(w))
                .map(|w| vec![w.clone()])
                .collect();
            values.extend(names.iter().filter(|n| holds_run(&words, n)).cloned());
            Clause { words, values }
        })
        .collect()
}

/// **The rule's verdict on one answer.**
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    /// `right`, `wrong`, or `no-answer` where what was printed is no answer.
    pub verdict: String,
    pub why: String,
    /// How the answer's values were found: `rows`, `text` or `fixed`.
    pub read: String,
}

fn verdict(v: &str, why: String, read: &str) -> Verdict {
    Verdict {
        verdict: v.to_string(),
        why,
        read: read.to_string(),
    }
}

/// Whether value `v`, of a clause, is the gold value `g`: equal tokens; a
/// name also where the gold name is a run of it.
fn is_value(v: &[String], g: &Value) -> bool {
    v == g.value.as_slice() || (!g.is_number() && holds_run(v, &g.value))
}

/// Whether value `v` is of `g`'s kind: one numeral for a number; for a
/// name, a value that holds a name of the domain.
fn same_kind(v: &[String], g: &Value, names: &[Vec<String>]) -> bool {
    if g.is_number() {
        v.len() == 1 && is_numeral(&v[0])
    } else {
        names.iter().any(|n| holds_run(v, n))
    }
}

/// **The rule over clauses**: every gold value stated in its place, and no
/// other value of its kind there.
pub fn read_values(
    clauses: &[Clause],
    gold: &[Value],
    names: &[Vec<String>],
    read: &str,
) -> Verdict {
    for g in gold {
        let place: Vec<&Clause> = clauses
            .iter()
            .filter(|c| holds_all(&c.words, &g.of))
            .collect();
        let stated = place
            .iter()
            .any(|c| c.values.iter().any(|v| is_value(v, g)));
        if !stated {
            return verdict(
                "wrong",
                format!(
                    "no clause states {} in the place of [{}]",
                    g.value.join(" "),
                    g.of.join(" ")
                ),
                read,
            );
        }
        for c in &place {
            for v in &c.values {
                if is_value(v, g) || !same_kind(v, g, names) {
                    continue;
                }
                let elsewhere = gold
                    .iter()
                    .any(|h| h != g && holds_all(&c.words, &h.of) && is_value(v, h));
                if !elsewhere {
                    return verdict(
                        "wrong",
                        format!(
                            "a clause puts {} in the place of [{}], whose value is {}",
                            v.join(" "),
                            g.of.join(" "),
                            g.value.join(" ")
                        ),
                        read,
                    );
                }
            }
        }
    }
    verdict(
        "right",
        "every value stated in its place, and no other there".to_string(),
        read,
    )
}

/// **The rule on an answer of EinAf's**, a program's lines or a fixed text.
pub fn read(answer: &Answer, gold: &GoldOf) -> Verdict {
    if !answer.case.is_answer() {
        return verdict(
            "no-answer",
            format!("{} is no answer", answer.case.word()),
            "fixed",
        );
    }
    match (&gold.expected, &answer.fixed) {
        (Expected::Fixed(t), Some(f)) if t == f => {
            verdict("right", format!("the fixed text \"{t}\""), "fixed")
        }
        (Expected::Fixed(t), _) => verdict("wrong", format!("not the fixed text \"{t}\""), "fixed"),
        (Expected::Values(_), Some(f)) => verdict(
            "wrong",
            format!("the fixed text \"{f}\" against values"),
            "fixed",
        ),
        (Expected::Values(v), None) => {
            if answer.case == Case::Lines && answer.from == "program" {
                read_values(&clauses_of_rows(answer), v, &gold.names, "rows")
            } else {
                read_values(
                    &clauses_of_text(&answer.text(), &gold.names),
                    v,
                    &gold.names,
                    "text",
                )
            }
        }
    }
}

/// **The rule on a free text**, an arm's answer that no program printed: a
/// fixed text is stated where its words are a run of the answer's.
pub fn read_text(text: &str, gold: &GoldOf) -> Verdict {
    let t = tokens(text);
    if t.is_empty() {
        return verdict("no-answer", "the answer is empty".to_string(), "text");
    }
    let says = |fixed: &str| holds_run(&t, &tokens(fixed));
    match &gold.expected {
        Expected::Fixed(f) if says(f) => verdict("right", format!("states \"{f}\""), "text"),
        Expected::Fixed(f) => verdict("wrong", format!("does not state \"{f}\""), "text"),
        Expected::Values(_) if says(UNDETERMINED) || says(CONTRADICT) => {
            verdict("wrong", "a fixed text against values".to_string(), "text")
        }
        Expected::Values(v) => {
            read_values(&clauses_of_text(text, &gold.names), v, &gold.names, "text")
        }
    }
}

/// **Exact match**: the answer's tokens are the gold sentence's.
pub fn exact(answer_text: &str, sentence: &str) -> bool {
    let a = tokens(answer_text);
    !a.is_empty() && a == tokens(sentence)
}

/// **Containment**: the gold sentence is a run of whole tokens of the
/// answer, the answer is one line, and it names no member of the instance's
/// domain the gold sentence does not.
pub fn contains(answer_text: &str, gold: &GoldOf) -> bool {
    let Some(sentence) = &gold.sentence else {
        return false;
    };
    let a = tokens(answer_text);
    let s = tokens(sentence);
    if answer_text.trim().contains('\n') || !holds_run(&a, &s) {
        return false;
    }
    !gold
        .domain
        .iter()
        .any(|d| holds_run(&a, d) && !holds_run(&s, d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::{Line, ValueOf};
    use crate::kernel::Outcome;
    use crate::record::plan::Binding;

    fn gold(values: &[(&str, &str)], domain: &[&str]) -> GoldOf {
        gold_of(&Gold {
            values: Some(
                values
                    .iter()
                    .map(|(of, value)| Binding {
                        of: of.to_string(),
                        value: value.to_string(),
                    })
                    .collect(),
            ),
            domain: (!domain.is_empty()).then(|| domain.iter().map(|d| d.to_string()).collect()),
            ..Gold::default()
        })
        .unwrap()
    }

    /// A program's answer: a line a row, each row's values by variable.
    fn rows(template: &str, rows: &[&[(&str, &str)]]) -> Answer {
        let lines = rows
            .iter()
            .map(|row| {
                let mut text = template.to_string();
                for (k, v) in *row {
                    text = text.replace(&format!("{{?{k}}}"), v);
                }
                Line {
                    kernel: text.clone(),
                    formatted: text,
                    values: row
                        .iter()
                        .map(|(k, v)| ValueOf {
                            variable: k.to_string(),
                            written: v.to_string(),
                            printed: v.to_string(),
                            by: None,
                        })
                        .collect(),
                }
            })
            .collect();
        Answer {
            case: Case::Lines,
            question: None,
            outcome: Some(Outcome::One),
            goal_text: Some(template.to_string()),
            lines,
            fixed: None,
            from: "program".to_string(),
            alternatives: Vec::new(),
            alternatives_complete: false,
            beneath: Vec::new(),
            terms: 0,
            formatters: Vec::new(),
        }
    }

    #[test]
    fn tokens_keep_a_numeral_whole() {
        assert_eq!(
            tokens("House-1, 2.5 and -3; 1/2."),
            ["house", "1", "2.5", "and", "-3", "1/2"]
        );
        assert!(is_numeral("-3") && is_numeral("2.5") && is_numeral("12"));
        assert!(!is_numeral("t1") && !is_numeral("2.") && !is_numeral("-"));
        assert_eq!(
            clauses("Bob has 3 apples. Alice has 2.5; then\nCarol, 4"),
            [
                vec!["bob", "has", "3", "apples"],
                vec!["alice", "has", "2.5"],
                vec!["then"],
                vec!["carol", "4"],
            ]
        );
    }

    #[test]
    fn a_program_is_read_off_its_rows() {
        let g = gold(&[("water", "Norwegian"), ("zebra", "Japanese")], &[]);
        let right = rows(
            "The {?w} drinks water in {?h}; the {?z} owns the zebra.",
            &[&[("w", "Norwegian"), ("h", "House-1"), ("z", "Japanese")]],
        );
        assert_eq!(read(&right, &g).verdict, "right");
        assert_eq!(read(&right, &g).read, "rows");
        let swapped = rows(
            "The {?w} drinks water; the {?z} owns the zebra.",
            &[&[("w", "Japanese"), ("z", "Norwegian")]],
        );
        assert_eq!(read(&swapped, &g).verdict, "wrong");
        // One clause holds both places: each value is the gold of a place
        // the clause is in.
        let one = rows(
            "The {?w} drinks water and the {?z} owns the zebra",
            &[&[("w", "Norwegian"), ("z", "Japanese")]],
        );
        assert_eq!(read(&one, &g).verdict, "right");
        // A row a pass, each row a line: another number in the place.
        let n = gold(&[("", "3")], &[]);
        let passes = rows(
            "Bob has {?n} apples.",
            &[&[("n", "1")], &[("n", "3")], &[("n", "5")]],
        );
        assert_eq!(read(&passes, &n).verdict, "wrong");
        assert_eq!(
            read(&rows("Bob has {?n} apples.", &[&[("n", "3")]]), &n).verdict,
            "right"
        );
        // A number of the template is no value of the row's.
        let at = rows("Bob has {?n} apples at t1 in room 2.", &[&[("n", "3")]]);
        assert_eq!(read(&at, &n).verdict, "right");
        assert_eq!(
            read_text("Bob has 3 apples at t1 in room 2.", &n).verdict,
            "wrong"
        );
    }

    #[test]
    fn several_places_each_hold_their_value() {
        let g = gold(&[("Bob", "3"), ("Alice", "6"), ("together", "9")], &[]);
        let right = rows(
            "Bob has {?b} apples, Alice has {?a}; together they have {?t}.",
            &[&[("b", "3"), ("a", "6"), ("t", "9")]],
        );
        assert_eq!(read(&right, &g).verdict, "right");
        let wrong = rows(
            "Bob has {?b} apples, Alice has {?a}; together they have {?t}.",
            &[&[("b", "3"), ("a", "2"), ("t", "9")]],
        );
        assert_eq!(read(&wrong, &g).verdict, "wrong");
        assert!(
            read(&wrong, &g).why.contains("puts 2"),
            "{:?}",
            read(&wrong, &g)
        );
    }

    /// Where the two readers part: a line that holds a claim's words in
    /// two clauses, and a number of the `:goal-text`.
    #[test]
    fn the_stand_in_and_the_rule_part_where_a_line_is_not_a_clause() {
        let both = |a: &Answer, claims: &str| {
            let g = gold_of(&Gold {
                answer: Some(claims.to_string()),
                ..Gold::default()
            })
            .unwrap();
            (crate::answer::score(a, claims).verdict, read(a, &g).verdict)
        };
        let swapped = rows(
            "The {?w} drinks water; the {?z} owns the zebra.",
            &[&[("w", "Japanese"), ("z", "Norwegian")]],
        );
        assert_eq!(
            both(&swapped, "Norwegian water|Japanese zebra"),
            ("right".to_string(), "wrong".to_string())
        );
        let chairs = rows(
            "{?a} sits in the first chair; {?b} sits in the second chair.",
            &[&[("a", "Bob"), ("b", "Ann")]],
        );
        assert_eq!(
            both(&chairs, "Ann first"),
            ("right".to_string(), "wrong".to_string())
        );
        let at = rows("Bob has {?n} apples at t1 in room 2.", &[&[("n", "3")]]);
        assert_eq!(both(&at, "3"), ("wrong".to_string(), "right".to_string()));
        let passes = rows(
            "Bob has {?n} apples.",
            &[&[("n", "1")], &[("n", "3")], &[("n", "5")]],
        );
        assert_eq!(
            both(&passes, "3"),
            ("wrong".to_string(), "wrong".to_string())
        );
    }

    #[test]
    fn the_stand_ins_claims_read_as_values() {
        let g = gold_of(&Gold {
            answer: Some("Bob 3|Alice 6|9".to_string()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(g.from, "claims");
        assert_eq!(
            g.expected,
            Expected::Values(vec![
                Value {
                    of: vec!["bob".into()],
                    value: vec!["3".into()]
                },
                Value {
                    of: vec!["alice".into()],
                    value: vec!["6".into()]
                },
                Value {
                    of: vec![],
                    value: vec!["9".into()]
                },
            ])
        );
        let zebra = gold_of(&Gold {
            answer: Some("Norwegian water|Japanese zebra".to_string()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(
            zebra.expected,
            Expected::Values(vec![
                Value {
                    of: vec!["water".into()],
                    value: vec!["norwegian".into()]
                },
                Value {
                    of: vec!["zebra".into()],
                    value: vec!["japanese".into()]
                },
            ])
        );
        let fixed = gold_of(&Gold {
            answer: Some("@undetermined".to_string()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(fixed.expected, Expected::Fixed(UNDETERMINED.to_string()));
        assert_eq!(fixed.sentence.as_deref(), Some(UNDETERMINED));
        let class = gold_of(&Gold {
            class: Some("unsatisfiable".to_string()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(
            (class.from.as_str(), class.expected),
            ("class", Expected::Fixed(CONTRADICT.to_string()))
        );
        assert!(gold_of(&Gold::default()).is_none());
    }

    #[test]
    fn a_free_sentence_is_read_by_recognition() {
        let g = gold(
            &[("water", "Norwegian"), ("zebra", "Japanese")],
            &[
                "Englishman",
                "Spaniard",
                "Ukrainian",
                "Norwegian",
                "Japanese",
            ],
        );
        assert_eq!(
            read_text(
                "The Norwegian drinks water. The Japanese owns the zebra.",
                &g
            )
            .verdict,
            "right"
        );
        assert_eq!(
            read_text(
                "The Spaniard drinks water. The Japanese owns the zebra.",
                &g
            )
            .verdict,
            "wrong"
        );
        assert_eq!(
            read_text(
                "The Norwegian drinks water and the Japanese owns the zebra.",
                &g
            )
            .verdict,
            "right"
        );
        assert_eq!(read_text("I cannot tell.", &g).verdict, "wrong");
        assert_eq!(read_text("", &g).verdict, "no-answer");
        let u = gold_of(&Gold {
            class: Some("ambiguous".into()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(
            read_text("The statements do not determine the answer.", &u).verdict,
            "right"
        );
        assert_eq!(read_text("Bob has 3 apples.", &u).verdict, "wrong");
    }

    #[test]
    fn exact_match_and_containment_stand_beside_the_score() {
        let mut g = gold(
            &[("water", "Norwegian")],
            &["Norwegian", "Japanese", "Spaniard"],
        );
        g.sentence = Some("The Norwegian drinks water.".to_string());
        assert!(exact(
            "the norwegian  drinks water",
            "The Norwegian drinks water."
        ));
        assert!(!exact(
            "Water: the Norwegian.",
            "The Norwegian drinks water."
        ));
        assert!(contains("I think the Norwegian drinks water.", &g));
        assert!(!contains(
            "The Norwegian drinks water, or the Japanese does.",
            &g
        ));
        assert!(!contains(
            "The Norwegian drinks water.\nThe Spaniard too.",
            &g
        ));
    }

    #[test]
    fn a_fixed_text_is_right_against_its_class_alone() {
        let mut a = rows("x", &[]);
        a.case = Case::Several;
        a.fixed = Some(UNDETERMINED.to_string());
        let u = gold_of(&Gold {
            answer: Some("@undetermined".into()),
            ..Gold::default()
        })
        .unwrap();
        let c = gold_of(&Gold {
            answer: Some("@contradiction".into()),
            ..Gold::default()
        })
        .unwrap();
        assert_eq!(read(&a, &u).verdict, "right");
        assert_eq!(read(&a, &c).verdict, "wrong");
        assert_eq!(read(&a, &gold(&[("", "3")], &[])).verdict, "wrong");
        a.case = Case::NotDecided;
        a.fixed = Some(crate::answer::NOT_DECIDED.to_string());
        assert_eq!(read(&a, &u).verdict, "no-answer");
    }
}
