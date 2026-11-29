//! **A parameter an activator binds to a fact finds the facts it stands in**,
//! as one bound to a name does: an activator binds its rule's parameters to
//! its arguments, a name or a fact alike, and a premise matches the facts in
//! which that value stands (Q-M1e2.18).
//!
//! The compiler writes such a parameter into a premise as a constant, and the
//! matcher narrows a premise's candidates by its first known place through the
//! participation index. The index keys no fact as a value of its own: an
//! argument that is a fact is keyed one level in, by its names and its
//! relation. So a constant that is a fact is probed as the nested pattern that
//! spells it; keyed on the fact itself, the bucket is empty and the premise
//! finds nothing. Where every place is known the premise is one lookup by
//! hash, and where its fact is the one that arrives it is matched as it
//! comes, so neither shape shows the difference: a premise of two places or
//! more, the fact beside a place still free, does.
//!
//! **Every claim is held against the same program with the fact renamed to a
//! name**, which binds as a name does: each case is written twice, `(key k1)`
//! and the name `key-k1`, and both must derive exactly the facts the case
//! states. The cases are a grid:
//!
//! - a premise of one, two and three places, the parameter at each place;
//! - every other place free, or bound by a premise before it;
//! - the fact written, or derived by one rule or by a chain of three, and the
//!   last premise of the match written, derived early or derived late, so the
//!   fact arrives before the other premises, after them, or with them;
//! - the fact's relation declared and not;
//! - the fact one deep, `(key k1)`, and two deep, `(key (part k1))`;
//! - the parameter at the place, or inside a pattern written there,
//!   `(wrap ?x)`.
//!
//! Each program holds the fact that matches and two that must not: another
//! fact of the key's relation at the place, and, where the premise has a
//! second place, the key at the next place. An `(absent …)` over the same
//! premise reads the same lookup, and is held on the same places: it fails
//! where the fact is held and holds where it is not.

use std::collections::BTreeSet;

use ein_core::Terms;
use ein_infer::events::sexpr;
use ein_infer::saturator::{Saturator, Session};
use ein_infer::{Events, SharedMemo};
use ein_ir::{Ast, parse};

/// How a place of the premise other than the parameter's is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// A variable only this premise binds.
    Free,
    /// A variable a premise before it binds.
    Bound,
}

/// When a fact arrives at root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrival {
    /// Written in the program.
    Written,
    /// Derived by one rule from a written fact.
    Early,
    /// Derived by a chain of three rules: after an early one.
    Late,
}

/// The premise's fact and the match's last premise, `(ready go)`: written
/// together, the fact first (written or early, the last premise late), or the
/// fact last (late, the last premise written or early).
const TIMINGS: [(Arrival, Arrival); 5] = [
    (Arrival::Written, Arrival::Written),
    (Arrival::Written, Arrival::Late),
    (Arrival::Early, Arrival::Late),
    (Arrival::Late, Arrival::Written),
    (Arrival::Late, Arrival::Early),
];

#[derive(Clone, Debug)]
struct Case {
    arity: usize,
    /// The parameter's place.
    at: usize,
    /// Every place's kind; the parameter's own is not read.
    places: Vec<Place>,
    fact: Arrival,
    ready: Arrival,
    declared: bool,
    /// 1: `(key k1)`; 2: `(key (part k1))`.
    depth: usize,
    wrapped: bool,
}

impl Case {
    /// Every case of the grid.
    fn all() -> Vec<Case> {
        let mut out = Vec::new();
        for arity in 1..=3 {
            for at in 0..arity {
                for kinds in 0..(1usize << (arity - 1)) {
                    let mut others = (0..arity - 1).map(|b| {
                        if kinds >> b & 1 == 1 {
                            Place::Bound
                        } else {
                            Place::Free
                        }
                    });
                    let places: Vec<Place> = (0..arity)
                        .map(|i| {
                            if i == at {
                                Place::Free
                            } else {
                                others.next().expect("one kind a place")
                            }
                        })
                        .collect();
                    for (fact, ready) in TIMINGS {
                        for declared in [false, true] {
                            for depth in [1, 2] {
                                for wrapped in [false, true] {
                                    out.push(Case {
                                        arity,
                                        at,
                                        places: places.clone(),
                                        fact,
                                        ready,
                                        declared,
                                        depth,
                                        wrapped,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// The key the activator binds, a fact or the name that stands for it.
    fn key(&self, which: &str, as_fact: bool) -> String {
        let inner = match (self.depth, as_fact) {
            (1, true) => format!("(key {which})"),
            (_, true) => format!("(key (part {which}))"),
            (1, false) => format!("key-{which}"),
            (_, false) => format!("key-part-{which}"),
        };
        if self.wrapped {
            format!("(wrap {inner})")
        } else {
            inner
        }
    }

    /// The bare key the activator writes (no `wrap`: the pattern writes it).
    fn activator_key(&self, as_fact: bool) -> String {
        match (self.depth, as_fact) {
            (1, true) => "(key k1)".into(),
            (_, true) => "(key (part k1))".into(),
            (1, false) => "key-k1".into(),
            (_, false) => "key-part-k1".into(),
        }
    }

    /// The premise's pattern: the parameter at its place, `?o<i>` elsewhere.
    fn pattern(&self) -> String {
        let places: Vec<String> = (0..self.arity)
            .map(|i| {
                if i == self.at {
                    if self.wrapped {
                        "(wrap ?x)".into()
                    } else {
                        "?x".into()
                    }
                } else {
                    format!("?o{i}")
                }
            })
            .collect();
        format!("(p {})", places.join(" "))
    }

    /// One fact of the premise's relation: `key` at the parameter's place
    /// (or at `key_at`), `n<i>` at every other.
    fn tuple(&self, key_at: usize, key: &str, name_at: &str) -> Vec<String> {
        (0..self.arity)
            .map(|i| {
                if i == key_at {
                    key.to_string()
                } else if i == self.at {
                    name_at.to_string()
                } else {
                    format!("n{i}")
                }
            })
            .collect()
    }

    /// The facts of the premise's relation: the one that matches, then the
    /// two that must not.
    fn data(&self, as_fact: bool, with_match: bool) -> Vec<Vec<String>> {
        let mut out = Vec::new();
        if with_match {
            out.push(self.tuple(self.at, &self.key("k1", as_fact), "-"));
        }
        out.push(self.tuple(self.at, &self.key("k2", as_fact), "-"));
        if self.arity > 1 {
            let next = (self.at + 1) % self.arity;
            out.push(self.tuple(next, &self.key("k1", as_fact), "m"));
        }
        out
    }

    /// The bound places' premises and their facts, one relation a place:
    /// the value the matching fact holds there and, where `decoy`, one no
    /// fact of the premise holds (under an `absent` it would hold of that
    /// one, so the `absent`'s programs write none).
    fn given(&self, decoy: bool) -> (Vec<String>, Vec<String>) {
        let mut premises = Vec::new();
        let mut facts = Vec::new();
        for (i, &kind) in self.places.iter().enumerate() {
            if i != self.at && kind == Place::Bound {
                premises.push(format!("(given{i} ?o{i})"));
                facts.push(format!("(given{i} n{i})"));
                if decoy {
                    facts.push(format!("(given{i} zz)"));
                }
            }
        }
        (premises, facts)
    }

    /// The declarations every program shares, and the key's where declared.
    fn declarations(&self) -> String {
        let ts = |n: usize| vec!["T"; n].join(" ");
        let mut out = vec![
            format!(r#"(relation p {} :why "p holds")"#, ts(self.arity)),
            format!(r#"(relation w {} :why "w holds")"#, ts(self.arity)),
            format!(r#"(relation w1 {} :why "w1 holds")"#, ts(self.arity)),
            format!(r#"(relation w2 {} :why "w2 holds")"#, ts(self.arity)),
            r#"(relation ready T :why "{?3} is ready")"#.into(),
            r#"(relation r0 T :why "r0 holds")"#.into(),
            r#"(relation r1 T :why "r1 holds")"#.into(),
            r#"(relation r2 T :why "r2 holds")"#.into(),
        ];
        for i in 0..self.arity {
            out.push(format!(r#"(relation given{i} T :why "given{i} holds")"#));
        }
        if self.declared {
            out.push(r#"(relation key T :why "key holds")"#.into());
            out.push(r#"(relation part T :why "part holds")"#.into());
            out.push(r#"(relation wrap T :why "wrap holds")"#.into());
        }
        out.join("\n")
    }

    /// Where the premise's facts come from: written as `p`, or as `w` with
    /// one rule or three to `p`.
    fn sources(&self, rows: &[Vec<String>]) -> String {
        let vars: Vec<String> = (0..self.arity).map(|i| format!("?a{i}")).collect();
        let vars = vars.join(" ");
        let copy = |from: &str, to: &str| {
            format!(
                r#"(rule mk-{to} () :match ({from} {vars}) :assert ({to} {vars}) :why "copied")"#
            )
        };
        let (head, rules) = match self.fact {
            Arrival::Written => ("p", vec![]),
            Arrival::Early => ("w", vec![copy("w", "p")]),
            Arrival::Late => (
                "w",
                vec![copy("w", "w1"), copy("w1", "w2"), copy("w2", "p")],
            ),
        };
        let facts: Vec<String> = rows
            .iter()
            .map(|r| format!("({head} {})", r.join(" ")))
            .collect();
        format!("{}\n{}", rules.join("\n"), facts.join("\n"))
    }

    /// Where `(ready go)` comes from.
    fn ready_source(&self) -> String {
        let copy = |from: &str, to: &str| {
            format!(r#"(rule mk-{to} () :match ({from} ?g) :assert ({to} ?g) :why "copied")"#)
        };
        match self.ready {
            Arrival::Written => "(ready go)".into(),
            Arrival::Early => format!("{}\n(r0 go)", copy("r0", "ready")),
            Arrival::Late => format!(
                "{}\n{}\n{}\n(r0 go)",
                copy("r0", "r1"),
                copy("r1", "r2"),
                copy("r2", "ready")
            ),
        }
    }

    /// The conclusion: the other places' values, or `yes` where there are
    /// none.
    fn conclusion(&self, values: bool) -> String {
        let others: Vec<String> = (0..self.arity)
            .filter(|&i| i != self.at)
            .map(|i| {
                if values {
                    format!("n{i}")
                } else {
                    format!("?o{i}")
                }
            })
            .collect();
        if others.is_empty() {
            "(done yes)".into()
        } else {
            format!("(done {})", others.join(" "))
        }
    }

    /// The program whose rule `hit` joins the bound places' premises, the
    /// premise and `(ready go)`, activated with the key.
    fn program(&self, as_fact: bool) -> String {
        let (given, given_facts) = self.given(true);
        let done_count = (self.arity - 1).max(1);
        let mut premises = given;
        premises.push(self.pattern());
        premises.push("(ready go)".into());
        format!(
            r#"{decl}
(relation done {ts} :why "done")
(rule hit (?x)
  :match (and {premises})
  :assert {conclusion}
  :why "the key's facts are found")
{sources}
{ready}
{given_facts}
(hit {key})
"#,
            decl = self.declarations(),
            ts = vec!["T"; done_count].join(" "),
            premises = premises.join(" "),
            conclusion = self.conclusion(false),
            sources = self.sources(&self.data(as_fact, true)),
            ready = self.ready_source(),
            given_facts = given_facts.join(" "),
            key = self.activator_key(as_fact),
        )
    }

    /// The program whose rule `lone` concludes `(lonely yes)` where no fact of
    /// the premise holds the key: the premise under an `absent`, written
    /// facts only.
    fn absent_program(&self, as_fact: bool, with_match: bool) -> String {
        let (given, given_facts) = self.given(false);
        let mut premises = given;
        premises.push("(ready go)".into());
        premises.push(format!("(absent {})", self.pattern()));
        let rows: Vec<String> = self
            .data(as_fact, with_match)
            .iter()
            .map(|r| format!("(p {})", r.join(" ")))
            .collect();
        format!(
            r#"{decl}
(relation lonely T :why "lonely")
(rule lone (?x)
  :match (and {premises})
  :assert (lonely yes)
  :why "no fact holds the key")
(ready go)
{rows}
{given_facts}
(lone {key})
"#,
            decl = self.declarations(),
            premises = premises.join(" "),
            rows = rows.join("\n"),
            given_facts = given_facts.join(" "),
            key = self.activator_key(as_fact),
        )
    }
}

/// The facts of `rel` a program's root derives, as the trace prints them.
fn derived_of(text: &str, rel: &str) -> BTreeSet<String> {
    let mut ast = Ast::new();
    let forms =
        parse(&mut ast, text, Some("<case>")).unwrap_or_else(|e| panic!("{e}\n---\n{text}"));
    let mut terms = Terms::new();
    let mut kb = ein_ir::load(&mut ast, &mut terms, &forms, None)
        .unwrap_or_else(|e| panic!("{e}\n---\n{text}"));
    let mut derived = BTreeSet::new();
    let mut events = Events::off();
    let mut s = Session {
        kb: &mut kb,
        terms: &mut terms,
        ast: &ast,
        events: &mut events,
        memo: SharedMemo::default(),
    };
    let mut sat = Saturator::new(&mut s).unwrap_or_else(|e| panic!("{e}\n---\n{text}"));
    let mut firings = Vec::new();
    // A budget, not a limit: each program is a handful of facts.
    sat.saturate(&mut s, Some(2_000), &mut |f| firings.push(f.clone()))
        .unwrap_or_else(|e| panic!("{e}\n---\n{text}"));
    let prefix = format!("({rel} ");
    for f in firings.iter().filter(|f| !f.redundant) {
        for &d in &f.derived {
            let fact = sexpr(&terms, d);
            if fact.starts_with(&prefix) {
                derived.insert(fact);
            }
        }
    }
    derived
}

/// Every case whose program does not derive `want`, by the fact and by the
/// name, as `what: derived …` lines.
fn misses(
    cases: &[Case],
    program: impl Fn(&Case, bool) -> String,
    rel: &str,
    want: impl Fn(&Case) -> BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let (mut by_fact, mut by_name) = (Vec::new(), Vec::new());
    for case in cases {
        let want = want(case);
        for (as_fact, out) in [(true, &mut by_fact), (false, &mut by_name)] {
            let got = derived_of(&program(case, as_fact), rel);
            if got != want {
                out.push(format!(
                    "{case:?}: derived {got:?}, the case states {want:?}"
                ));
            }
        }
    }
    (by_fact, by_name)
}

fn report(what: &str, n: usize, by_fact: &[String], by_name: &[String]) {
    let shown = |v: &[String]| v.iter().take(12).cloned().collect::<Vec<_>>().join("\n  ");
    assert!(
        by_name.is_empty(),
        "{what}: {} of {n} cases bound to a name answer otherwise than the case states, \
         so the case is wrong, not the binding:\n  {}",
        by_name.len(),
        shown(by_name)
    );
    assert!(
        by_fact.is_empty(),
        "{what}: {} of {n} cases bound to a fact answer otherwise than the same case bound \
         to a name:\n  {}",
        by_fact.len(),
        shown(by_fact)
    );
}

/// **A premise finds the facts its fact-bound parameter stands in**, at every
/// place of a premise of one, two and three places, beside free and bound
/// places, the fact written or derived, before or after the match's other
/// premises, its relation declared or not, one or two deep, at the place or
/// inside a pattern: exactly the match, as the same rule bound to a name.
#[test]
fn a_parameter_bound_to_a_fact_finds_the_facts_it_stands_in() {
    let cases = Case::all();
    let (by_fact, by_name) = misses(
        &cases,
        |c, as_fact| c.program(as_fact),
        "done",
        |c| BTreeSet::from([c.conclusion(true)]),
    );
    report("a premise", cases.len(), &by_fact, &by_name);
}

/// **An `(absent …)` over a parameter bound to a fact reads the facts it
/// stands in**: it fails where the premise's fact is held, and holds where
/// only the two facts that must not match are, on every place and shape of
/// the grid, the facts written.
#[test]
fn an_absent_over_a_parameter_bound_to_a_fact_reads_the_facts_it_stands_in() {
    let cases: Vec<Case> = Case::all()
        .into_iter()
        .filter(|c| c.fact == Arrival::Written && c.ready == Arrival::Written)
        .collect();
    for with_match in [true, false] {
        let (by_fact, by_name) = misses(
            &cases,
            |c, as_fact| c.absent_program(as_fact, with_match),
            "lonely",
            |_| {
                if with_match {
                    BTreeSet::new()
                } else {
                    BTreeSet::from(["(lonely yes)".to_string()])
                }
            },
        );
        let what = if with_match {
            "an absent over a held fact"
        } else {
            "an absent over no such fact"
        };
        report(what, cases.len(), &by_fact, &by_name);
    }
}
