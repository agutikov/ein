//! The acceptance gate — the zebra fixtures, solved and checked against the
//! published answer.
//!
//! These prove the answer is the **right** one. That distinction matters at
//! exactly one point: a self-golden can pin a wrong model, and the corpus
//! digest would be green. So these assert the Zebra puzzle's published answer,
//! read through each encoding's own vocabulary.
//!
//! Each is a few dozen saturations on the routes, so they run with the
//! ordinary suite; the seven encodings with a clue dropped, a hundred or so
//! each.
//!
//! **This is the whole acceptance gate.** It covers seven
//! questions:
//!
//! | what it asserts | here |
//! |---|---|
//! | the k = 1 / k ≥ 2 / k = 0 matrix | `the_three_readings_agree_with_the_input`, extended below with **exhaustion**, **distinctness** and the injected fact's **provenance** |
//! | the listing and the contradictions view are *readings of one result*, not second opinions | `the_listing_is_the_verdict_counted` / `the_contradictions_view_is_the_verdict_explained` |
//! | two encodings, one model | `the_generic_link_encoding_is_the_unique_solution`, `both_ontologies_reach_the_same_model` |
//! | the text's own words, four ways, one model | `one_relation_a_verb_is_the_unique_solution`, `descriptions_and_what_is_the_same_are_the_unique_solution`, `an_adjective_a_relation_of_one_argument_is_the_unique_solution`, `the_verb_as_an_argument_is_the_unique_solution` |
//! | the things named as the text names them, the order of the coloured houses searched, one model | `things_named_as_the_text_names_them_are_the_unique_solution` |
//! | the puzzle with sentence (15) dropped, seven encodings over two libraries, one answer | `without_sentence_15_every_encoding_answers_the_same_states` |
//! | the CLI prints the answer, `k`, `exhausted` | the CLI's surface, not the engine's — `ein-cli/tests/` |
//!
//! The second row is the guard against a verdict that tracks **the function
//! called** rather than the input: entry points that disagree about the same
//! program, one saying `Solution` while another fabricates a second model or a
//! large "core" for a satisfiable puzzle (Q-M1e2.32). These tests are the
//! reason the repo has something that is not a self-golden: they assert the
//! *answer*.
//!
//! **They ask the routes** ([`ein_infer::explore`]). *Unique* is `--single`'s
//! `Solution`,
//! which is decided only when R is exactly one state; a model is that state's
//! fixpoint, read through the node function every route uses
//! ([`ein_infer::region::Nodes`]); and the unsat case is an empty R whose root
//! is dead, with root's core. The three readings are still one engine's.

use ein_core::{FactId, Kb, Terms, Value};
use ein_infer::described::Described;
use ein_infer::explore::{self, Answer, Ask, Mode, Verdict, Which};
use ein_infer::read_out;
use ein_infer::region::Nodes;
use ein_ir::{Ast, load_file};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repo root")
}

fn load(rel: &str) -> (Ast, Terms, Kb) {
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    let kb = load_file(&mut ast, &mut terms, &repo_root().join(rel)).expect("loads");
    (ast, terms, kb)
}

/// What a question about one file answered, and the first state it lists,
/// read whole: `read` gets that state's fixpoint.
fn ask<R>(
    rel: &str,
    which: Which,
    q: Ask,
    read: impl FnOnce(&Answer, Option<(&Kb, &Terms)>) -> R,
) -> R {
    let (ast, mut terms, mut kb) = load(rel);
    let a = explore::run(
        &mut kb,
        &mut terms,
        &ast,
        &explore::Options::new(Mode { which, ask: q }),
    )
    .expect("solves");
    let Some(first) = a.states.first() else {
        return read(&a, None);
    };
    let facts: Vec<FactId> = first
        .set
        .iter()
        .map(|&b| a.candidates[b as usize].fact)
        .collect();
    let mut nodes = Nodes::new(&mut kb, &mut terms, &ast, &a.candidates).expect("prepares");
    let mut read = Some(read);
    nodes
        .with_fixpoint(&facts, |kb, terms| {
            (read.take().expect("once"))(&a, Some((kb, terms)))
        })
        .expect("saturates")
}

/// `ein solve FILE --single`'s word.
fn single(rel: &str) -> Verdict {
    ask(rel, Which::All, Ask::Single, |a, _| {
        a.verdict.expect("--single decides on these fixtures")
    })
}

/// `ein solve FILE`: R described.
fn describe(rel: &str) -> Described {
    let (ast, mut terms, mut kb) = load(rel);
    let a = explore::run(
        &mut kb,
        &mut terms,
        &ast,
        &explore::Options::new(Mode {
            which: Which::All,
            ask: Ask::Describe,
        }),
    )
    .expect("solves");
    *a.described.expect("describe describes")
}

/// The three fixtures and the word each one is supposed to land on — the
/// matrix, as data. `--single` decides each: one state, two, or none.
const CLASSES: [(&str, Verdict); 3] = [
    ("examples/zebra2.ein", Verdict::Solution),
    ("examples/zebra2-minus-15.ein", Verdict::Ambiguity),
    ("examples/ein-bugs/zebra2-bad.ein", Verdict::Contradiction),
];

/// **The Zebra puzzle's published answer** — the Wikipedia grid, as the 25
/// `(house, values)` cells in the order Color, Nationality, Cigarette, Drink,
/// Pet. Vocabulary independent, which is the whole point of checking two
/// encodings against it.
const GRID: [(&str, [&str; 5]); 5] = [
    ("House-1", ["Yellow", "Norwegian", "Kools", "Water", "Fox"]),
    (
        "House-2",
        ["Blue", "Ukrainian", "Chesterfields", "Tea", "Horse"],
    ),
    (
        "House-3",
        ["Red", "Englishman", "Old_Gold", "Milk", "Snail"],
    ),
    (
        "House-4",
        ["Ivory", "Spaniard", "Lucky_Strike", "Juice", "Dog"],
    ),
    (
        "House-5",
        ["Green", "Japanese", "Parliament", "Coffee", "Zebra"],
    ),
];

/// `co-located` is symmetric, so either argument order counts.
fn co_located(kb: &Kb, terms: &Terms, a: &str, b: &str) -> bool {
    let rel = terms.syms.get("co-located").expect("declared");
    let (Some(a), Some(b)) = (terms.syms.get(a), terms.syms.get(b)) else {
        return false;
    };
    [[a, b], [b, a]].iter().any(|pair| {
        terms
            .probe_fact(rel, &pair.map(Value::sym))
            .is_some_and(|f| kb.contains(f))
    })
}

/// The `(attribute, house)` cells zebra2's five typed projections hold.
fn typed_cells(kb: &Kb, terms: &Terms) -> Vec<(String, String)> {
    let mut cells: Vec<(String, String)> = Vec::new();
    for rel in [
        "color-loc",
        "nation-loc",
        "drink-loc",
        "smoke-loc",
        "pet-loc",
    ] {
        let Some(rel) = terms.syms.get(rel) else {
            continue;
        };
        for f in kb.facts_of(rel) {
            let args = terms.facts.args(f);
            if args.len() == 2 {
                cells.push((terms.display(args[0]), terms.display(args[1])));
            }
        }
    }
    cells.sort();
    cells.dedup();
    cells
}

/// `zebra.ein` — one generic `co-located` equivalence — reaches the published
/// grid, and `--single` decided that R is that one state, so it is
/// *uniqueness* and not merely "a model".
#[test]
fn the_generic_link_encoding_is_the_unique_solution() {
    let missing = ask("examples/zebra.ein", Which::All, Ask::Single, |a, state| {
        assert_eq!(a.verdict, Some(Verdict::Solution), "R must be one state");
        assert!(a.exhausted, "uniqueness is a decided --single");
        let (kb, terms) = state.expect("the one state");
        GRID.iter()
            .flat_map(|(house, values)| values.iter().map(move |v| (*house, *v)))
            .filter(|(house, value)| !co_located(kb, terms, value, house))
            .map(|(house, value)| format!("{value} in {house}"))
            .collect::<Vec<String>>()
    });
    assert!(missing.is_empty(), "grid cells unplaced: {missing:?}");
}

/// `zebra2.ein` — five typed projections — reaches the same 25 cells, read
/// through *its* vocabulary. The two encodings differ ontologically, not
/// semantically, and that is the only reason the second one is kept.
#[test]
fn both_ontologies_reach_the_same_model() {
    let cells = ask(
        "examples/zebra2.ein",
        Which::All,
        Ask::Find(1),
        |_, state| {
            let (kb, terms) = state.expect("a state");
            typed_cells(kb, terms)
        },
    );
    assert_eq!(cells.len(), 25, "zebra2's model must fill all 25 cells");
    let mut want: Vec<(String, String)> = GRID
        .iter()
        .flat_map(|(house, values)| {
            values
                .iter()
                .map(move |v| (v.to_string(), house.to_string()))
        })
        .collect();
    want.sort();
    assert_eq!(cells, want, "the two ontologies disagree");
}

/// One engine, three answers, selected by the **input** and never by which
/// function was called. The regression guard for the three separate entries
/// that used to disagree on the same puzzle.
#[test]
fn the_three_readings_agree_with_the_input() {
    for (rel, word) in CLASSES {
        assert_eq!(single(rel), word, "{rel} must read as {}", word.word());
    }
    // k = 0 — unsat, and the core names the culprit rather than the puzzle.
    let d = describe("examples/ein-bugs/zebra2-bad.ein");
    assert_eq!(d.k_s(), 0);
    assert!(
        d.root.core.iter().any(|c| c == "(color-loc Green House-1)"),
        "the core must name the injected fact, got {:?}",
        d.root.core
    );
}

// ── The rest of the acceptance gate ───────────────────────────────

/// **Uniqueness is a claim about the *search*, not only about `k`.**
///
/// `both_ontologies_reach_the_same_model` above asks `-n 1`, which finds *a*
/// state and says nothing about whether there is another. This asks
/// `--single`, whose `Solution` is decided only when R is exactly one state,
/// and that is the assertion that turns "one model was found" into "one model
/// exists".
#[test]
fn the_typed_encoding_is_unique_and_the_search_that_says_so_was_exhausted() {
    let held = ask(
        "examples/zebra2.ein",
        Which::All,
        Ask::Single,
        |a, state| {
            assert_eq!(a.verdict, Some(Verdict::Solution), "R must be one state");
            assert!(
                a.exhausted,
                "uniqueness requires a decided --single, not a satisfied -n"
            );
            let (kb, terms) = state.expect("the one state");
            // The four cells the puzzle is actually asked about, named rather than
            // counted: a model with 25 cells in the wrong places would pass a count.
            [
                ("drink-loc", "Water", "House-1"),
                ("pet-loc", "Zebra", "House-5"),
                ("nation-loc", "Norwegian", "House-1"),
                ("nation-loc", "Japanese", "House-5"),
            ]
            .iter()
            .map(|&(rel, a, b)| (rel, a, b, holds(kb, terms, rel, a, b)))
            .collect::<Vec<_>>()
        },
    );
    for (rel, a, b, ok) in held {
        assert!(ok, "the published answer has ({rel} {a} {b})");
    }
}

/// **The listing is the verdict counted, not a second opinion.**
///
/// `--single` lists the states that decided it: one for `Solution`, two for
/// `Ambiguity`, none for `Contradiction`. The contract is that they are
/// *distinct* states, by `state_key`, because two records of the same model
/// reached by different commitments are one model and counting them twice
/// would report a second model the puzzle does not have.
#[test]
fn the_listing_is_the_verdict_counted() {
    for (rel, word) in CLASSES {
        let (ast, mut terms, mut kb) = load(rel);
        let a = explore::run(
            &mut kb,
            &mut terms,
            &ast,
            &explore::Options::new(Mode {
                which: Which::All,
                ask: Ask::Single,
            }),
        )
        .expect("solves");
        assert_eq!(a.verdict, Some(word), "{rel} must read as {}", word.word());
        let sets: Vec<Vec<FactId>> = a
            .states
            .iter()
            .map(|s| {
                s.set
                    .iter()
                    .map(|&b| a.candidates[b as usize].fact)
                    .collect()
            })
            .collect();
        let mut nodes = Nodes::new(&mut kb, &mut terms, &ast, &a.candidates).expect("prepares");
        let mut keys: Vec<Vec<u32>> = nodes
            .with_fixpoints(&sets, |kbs, _| {
                kbs.iter()
                    .map(|k| ein_infer::state_key(k).iter().map(|f| f.0).collect())
                    .collect()
            })
            .expect("saturates");
        keys.sort();
        let before = keys.len();
        keys.dedup();
        let want = match word {
            Verdict::Solution => 1,
            Verdict::Ambiguity => 2,
            _ => 0,
        };
        assert_eq!(
            (keys.len(), before),
            (want, want),
            "{rel}: --single listed {before} states, {} distinct, where {} decides {want}",
            keys.len(),
            word.word()
        );
    }
}

/// **The contradictions view is the verdict explained, not a second opinion.**
///
/// An unsat core is reported for a `Contradiction` and for nothing else — the
/// 81-fact "core" the removed `contradictions_solve` produced for a
/// *satisfiable* puzzle is what this forbids — and when there is one it names
/// the culprit rather than the puzzle. A core is root's, and only a dead root
/// has one, so on the two satisfiable fixtures root must be alive.
#[test]
fn the_contradictions_view_is_the_verdict_explained() {
    for (rel, word) in CLASSES {
        let root_dead = ask(rel, Which::All, Ask::Find(1), |a, _| a.root_dead);
        assert_eq!(
            root_dead,
            word == Verdict::Contradiction,
            "{rel}: root is dead exactly for a Contradiction"
        );
    }
    let rel = "examples/ein-bugs/zebra2-bad.ein";
    let d = describe(rel);
    assert!(
        d.exhausted,
        "{rel}: UNSAT requires R to be known, not a run stopped"
    );
    assert!(!d.root.alive && d.k_s() == 0 && !d.any_alive);
    assert!(
        d.root.core.iter().any(|c| c == "(color-loc Green House-1)"),
        "{rel}: the core must name the injected fact, got {:?}",
        d.root.core
    );
    // A refutation that names no rule is not one.
    assert!(
        !d.root.refuted_by.is_empty(),
        "{rel}: a contradiction must have been derived by some rule"
    );
}

/// **The injected clash carries the provenance that names it.**
///
/// `examples/ein-bugs/zebra2-bad.ein` is `zebra2` plus one line —
/// `(color-loc Green House-1 :source "injected contradiction")` — and the
/// point of the fixture is that the engine blames *that line*. A core naming
/// the right fact with the wrong provenance would still be useless to a
/// reader, which is why this asserts the `:source` and not only the fact.
#[test]
fn the_injected_clash_carries_the_source_that_names_it() {
    let d = describe("examples/ein-bugs/zebra2-bad.ein");
    assert!(
        d.root.core.iter().any(|c| c == "(color-loc Green House-1)"),
        "the core names the injected fact"
    );
    assert!(
        d.root.sources.iter().any(
            |s| s.contains("(color-loc Green House-1)") && s.contains("injected contradiction")
        ),
        "the injected fact must carry its `:source` in the report, got {:?}",
        d.root.sources
    );
    // Provenance for an *ingested* fact is written once, at load, into root,
    // so the loaded KB is where to ask, and asking it separately also proves
    // the fact is a stated one rather than something the search derived.
    let (_, root_terms, root) = load("examples/ein-bugs/zebra2-bad.ein");
    let same = root_terms
        .syms
        .get("color-loc")
        .and_then(|rel| {
            let (g, h) = (
                root_terms.syms.get("Green")?,
                root_terms.syms.get("House-1")?,
            );
            root_terms.probe_fact(rel, &[Value::sym(g), Value::sym(h)])
        })
        .expect("the injected fact exists in root");
    assert!(
        root.contains(same),
        "the injected fact is stated, not derived"
    );
    let prov = root_terms
        .provs
        .get(root.primary(same).expect("a stated fact has a record"));
    assert_eq!(
        prov.source
            .map(|s| root_terms.sym(s).to_string())
            .as_deref(),
        Some("injected contradiction"),
        "the injected fact must carry its `:source`"
    );
}

/// **The hard soundness invariant: the classification never inverts.**
///
/// A satisfiable puzzle is never a `Contradiction` and an unsatisfiable one is
/// never a `Solution`. Weaker than the two tests above and deliberately kept
/// separate: it is the one that would still fail if the listing and the core
/// were dropped tomorrow, and it is the shape of a fabricated second model.
#[test]
fn a_satisfiable_puzzle_is_never_unsat_and_an_unsat_one_is_never_solved() {
    let (word, cells) = ask(
        "examples/zebra2.ein",
        Which::All,
        Ask::Single,
        |a, state| {
            let (kb, terms) = state.expect("a state");
            (a.verdict, typed_cells(kb, terms).len())
        },
    );
    assert_ne!(
        word,
        Some(Verdict::Contradiction),
        "zebra2 is satisfiable and must not read as a contradiction"
    );
    assert_eq!(word, Some(Verdict::Solution));
    assert_eq!(cells, 25, "a solution must fill all 25 grid cells");

    let unsat = single("examples/ein-bugs/zebra2-bad.ein");
    assert_eq!(
        unsat,
        Verdict::Contradiction,
        "an injected clash is unsat and must not read as a solution"
    );
}

// ── The text's own words ──────────────────────────────────────────

/// The houses as `zebra3.1`, `zebra3.2` and `zebra3.4` name them: by their
/// places in the row, the first and the middle as the puzzle's text does.
fn by_place(house: &str) -> &'static str {
    match house {
        "House-1" => "First",
        "House-2" => "Second",
        "House-3" => "Middle",
        "House-4" => "Fourth",
        "House-5" => "Fifth",
        other => panic!("the grid has no house {other}"),
    }
}

/// The grid's cells a literal encoding's one state does not hold, each read
/// by `cell(kb, terms, kind, value, house)`, `kind` the value's column in
/// [`GRID`]; and `--single` decided that R is that one state.
fn unplaced(rel: &str, cell: impl Fn(&Kb, &Terms, usize, &str, &str) -> bool) -> Vec<String> {
    ask(rel, Which::All, Ask::Single, |a, state| {
        assert_eq!(
            a.verdict,
            Some(Verdict::Solution),
            "{rel}: R must be one state"
        );
        assert!(a.exhausted, "{rel}: uniqueness is a decided --single");
        let (kb, terms) = state.expect("the one state");
        GRID.iter()
            .flat_map(|(house, values)| {
                values
                    .iter()
                    .enumerate()
                    .map(move |(kind, v)| (kind, *house, *v))
            })
            .filter(|&(kind, house, value)| !cell(kb, terms, kind, value, house))
            .map(|(_, house, value)| format!("{value} in {house}"))
            .collect()
    })
}

/// `(rel a b)` or `(rel b a)`: a symmetric relation, in either order.
fn linked(kb: &Kb, terms: &Terms, rel: &str, a: &str, b: &str) -> bool {
    holds(kb, terms, rel, a, b) || holds(kb, terms, rel, b, a)
}

/// Is `(rel a)` believed?
fn holds1(kb: &Kb, terms: &Terms, rel: &str, a: &str) -> bool {
    let (Some(rel), Some(a)) = (terms.syms.get(rel), terms.syms.get(a)) else {
        return false;
    };
    terms
        .probe_fact(rel, &[Value::sym(a)])
        .is_some_and(|f| kb.contains(f))
}

/// `zebra3.1.ein` — a sentence one fact of its verb, the verbs parts of one
/// `same-house` — places all 25 cells, as the one state of R, and answers the
/// questions in the verbs they are asked in.
#[test]
fn one_relation_a_verb_is_the_unique_solution() {
    let rel = "examples/zebra3.1.ein";
    let missing = unplaced(rel, |kb, terms, _, value, house| {
        linked(kb, terms, "same-house", value, by_place(house))
    });
    assert!(
        missing.is_empty(),
        "{rel}: grid cells unplaced: {missing:?}"
    );
    let answered = ask(rel, Which::All, Ask::Single, |_, state| {
        let (kb, terms) = state.expect("the one state");
        holds(kb, terms, "drinks", "Norwegian", "Water")
            && holds(kb, terms, "owns", "Japanese", "Zebra")
    });
    assert!(
        answered,
        "{rel}: the Norwegian drinks water, the Japanese owns the zebra"
    );
}

/// `zebra3.2.ein` — a sentence two descriptions that are the same — places
/// all 25 cells through `same-house`, as the one state of R.
#[test]
fn descriptions_and_what_is_the_same_are_the_unique_solution() {
    let rel = "examples/zebra3.2.ein";
    let missing = unplaced(rel, |kb, terms, _, value, house| {
        linked(kb, terms, "same-house", value, by_place(house))
    });
    assert!(
        missing.is_empty(),
        "{rel}: grid cells unplaced: {missing:?}"
    );
}

/// `zebra3.3.ein` — an adjective of a house a relation of one argument —
/// holds a house's colour as a fact of the colour, `(red House-3)`, every
/// other cell through `same-house`, as the one state of R.
#[test]
fn an_adjective_a_relation_of_one_argument_is_the_unique_solution() {
    let rel = "examples/zebra3.3.ein";
    let missing = unplaced(rel, |kb, terms, kind, value, house| match kind {
        0 => holds1(kb, terms, &value.to_lowercase(), house),
        _ => linked(kb, terms, "same-house", value, house),
    });
    assert!(
        missing.is_empty(),
        "{rel}: grid cells unplaced: {missing:?}"
    );
    let answered = ask(rel, Which::All, Ask::Single, |_, state| {
        let (kb, terms) = state.expect("the one state");
        holds(kb, terms, "drinks", "Norwegian", "Water")
            && holds(kb, terms, "owns", "Japanese", "Zebra")
    });
    assert!(
        answered,
        "{rel}: the Norwegian drinks water, the Japanese owns the zebra"
    );
}

/// `zebra3.4.ein` — the verb as an argument, five verbs that put a value in a
/// house — places all 25 cells, each through the verb of its kind, as the one
/// state of R.
#[test]
fn the_verb_as_an_argument_is_the_unique_solution() {
    let rel = "examples/zebra3.4.ein";
    const VERBS: [&str; 5] = [
        "color-of",
        "lives-in",
        "are-smoked-in",
        "is-drunk-in",
        "is-kept-in",
    ];
    let missing = unplaced(rel, |kb, terms, kind, value, house| {
        holds(kb, terms, VERBS[kind], value, by_place(house))
    });
    assert!(
        missing.is_empty(),
        "{rel}: grid cells unplaced: {missing:?}"
    );
}

// ── The things named as the text names them ───────────────────────

/// A grid's value as `zebra4.ein` names it, by the words of the text's noun
/// phrase: a colour's house `red_house`, *orange juice* `orange_juice`, a
/// common noun in lower case, a nationality and a brand as written.
fn as_the_text_names(kind: usize, value: &str) -> String {
    match (kind, value) {
        (0, colour) => format!("{}_house", colour.to_lowercase()),
        (2, "Parliament") => "Parliaments".into(),
        (3, "Juice") => "orange_juice".into(),
        (1 | 2, name) => name.into(),
        (_, noun) => noun.to_lowercase(),
    }
}

/// The places of `zebra4.ein`'s row, by which the coloured houses are
/// ordered.
fn place(house: &str) -> &'static str {
    match house {
        "House-1" => "first",
        "House-2" => "second",
        "House-3" => "third",
        "House-4" => "fourth",
        "House-5" => "fifth",
        other => panic!("the grid has no house {other}"),
    }
}

/// `zebra4.ein` — a noun and its modifiers one thing, the five coloured houses
/// ordered over five places — places all 25 cells, each coloured house at its
/// place and every other value in its coloured house by the verb of its kind,
/// as the one state of R. It holds each house named by its place to the one
/// coloured house it is, each man named by his brand to the one man he is, and
/// the answer in the questions' verbs.
#[test]
fn things_named_as_the_text_names_them_are_the_unique_solution() {
    let rel = "examples/zebra4.ein";
    const VERBS: [&str; 5] = [
        "stands-at",
        "lives-in",
        "are-smoked-in",
        "is-drunk-in",
        "is-kept-in",
    ];
    let coloured = |house: &str| {
        let (_, values) = GRID
            .iter()
            .find(|(h, _)| *h == house)
            .expect("a house of the grid");
        as_the_text_names(0, values[0])
    };
    let missing = unplaced(rel, |kb, terms, kind, value, house| {
        let thing = as_the_text_names(kind, value);
        match kind {
            0 => holds(kb, terms, VERBS[0], &thing, place(house)),
            _ => holds(kb, terms, VERBS[kind], &thing, &coloured(house)),
        }
    });
    assert!(
        missing.is_empty(),
        "{rel}: grid cells unplaced: {missing:?}"
    );
    // Each name of one of the five, and the one it is: `is` relates it to
    // that one of its kind and to no other.
    const NAMED: [(&str, usize, &str); 4] = [
        ("first_house", 0, "yellow_house"),
        ("middle_house", 0, "red_house"),
        ("Old_Gold_smoker", 1, "Englishman"),
        ("Lucky_Strike_smoker", 1, "Spaniard"),
    ];
    let wrong = ask(rel, Which::All, Ask::Single, |_, state| {
        let (kb, terms) = state.expect("the one state");
        let mut wrong = Vec::new();
        for (named, kind, one) in NAMED {
            for (_, values) in &GRID {
                let candidate = as_the_text_names(kind, values[kind]);
                if holds(kb, terms, "is", named, &candidate) != (candidate == one) {
                    wrong.push(format!("(is {named} {candidate})"));
                }
            }
        }
        for (r, a, b) in [
            ("drinks", "Norwegian", "water"),
            ("owns", "Japanese", "zebra"),
        ] {
            if !holds(kb, terms, r, a, b) {
                wrong.push(format!("({r} {a} {b}) not held"));
            }
        }
        wrong
    });
    assert!(
        wrong.is_empty(),
        "{rel}: the names of one thing and the answer: {wrong:?}"
    );
}

// ── Sentence (15) dropped ─────────────────────────────────────────

/// Each encoding, and its sentence (15), *the Norwegian lives next to the
/// blue house*, as the file writes it: five over `std.slots`
/// (`slot-spatial` reads `next-to`), `zebra2.ein` over `std.bijection`, and
/// `zebra3.4.ein` over `std.bijection` and rules of its own.
const SENTENCE_15: [(&str, &str); 7] = [
    (
        "examples/zebra2.ein",
        "(adjacent-via next-to  nation-loc Norwegian   color-loc Blue    :source \"condition (15)\")",
    ),
    (
        "examples/zebra3.4.ein",
        "(house-next-to Norwegian lives-in Blue color-of\n  :source \"The Norwegian lives next to the blue house.\")",
    ),
    (
        "examples/zebra.ein",
        "(next-to    Norwegian Blue       :source \"condition (15)\")",
    ),
    (
        "examples/zebra3.1.ein",
        "(lives-next-to Norwegian Blue       :source \"The Norwegian lives next to the blue house.\")",
    ),
    (
        "examples/zebra3.2.ein",
        "(next-to (the Norwegian (lives in) House) (the Blue House)\n  :source \"The Norwegian lives next to the blue house.\")",
    ),
    (
        "examples/zebra3.3.ein",
        "(lives-next-to Norwegian (blue House)  :source \"The Norwegian lives next to the blue house.\")",
    ),
    (
        "examples/zebra4.ein",
        "(lives-next-to Norwegian blue_house  :source \"The Norwegian lives next to the blue house.\")",
    ),
];

/// `rel` with its sentence (15) taken out, asked `--maximal`: how many states
/// the maximal line holds, and how many of them answer each pair of the
/// questions, *who drinks water* and *who owns the zebra*, read off the
/// answer query's classes by the two variables every encoding names them by.
fn without_sentence_15(rel: &str, form: &str) -> (usize, BTreeMap<(String, String), usize>) {
    let path = repo_root().join(rel);
    let text = std::fs::read_to_string(&path).expect("reads");
    assert_eq!(
        text.matches(form).count(),
        1,
        "{rel}: sentence (15) is written once, as given"
    );
    let text = text.replace(form, "");
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    let forms = ein_ir::parse(&mut ast, &text, Some(rel)).expect("parses");
    let mut kb = ein_ir::load(&mut ast, &mut terms, &forms, path.parent()).expect("loads");
    let out = read_out::run(
        &mut kb,
        &mut terms,
        &ast,
        &explore::Options::new(Mode {
            which: Which::Maximal,
            ask: Ask::Describe,
        }),
    )
    .expect("solves");
    assert!(out.answer.exhausted, "{rel}: the maximal line is all found");
    let [query] = &out.queries[..] else {
        panic!("{rel}: one answer query");
    };
    let mut answers = BTreeMap::new();
    for class in &query.classes {
        let [row] = &class.rows[..] else {
            panic!("{rel}: one row a class, the two answers");
        };
        let of = |var: &str| {
            row.iter()
                .find(|(v, _)| v.trim_start_matches('?') == var)
                .map(|(_, value)| value.clone())
                .unwrap_or_else(|| panic!("{rel}: the query binds ?{var}"))
        };
        *answers
            .entry((of("who_water"), of("who_zebra")))
            .or_default() += class.states.len();
    }
    (out.listed().count(), answers)
}

/// **With sentence (15) dropped, the puzzle is under-determined, and every
/// encoding answers the same states.** Over `std.slots` that rests on the
/// pruning rules excluding the partner of a placed value from its own house:
/// `next-to` relates no house to itself, so `slot-spatial`'s statement,
/// S(a, b) ⟺ S(slot(a), slot(b)), puts two values it relates in two houses.
/// A rule that let them share one adds states where the Chesterfields smoker
/// keeps the fox, or the Kools are smoked where the horse is kept, which no
/// encoding over `std.bijection` admits.
#[test]
fn without_sentence_15_every_encoding_answers_the_same_states() {
    let [(first, form), rest @ ..] = &SENTENCE_15;
    let want = without_sentence_15(first, form);
    assert!(want.0 > 1, "{first}: under-determined, more than one state");
    assert_eq!(
        want.0,
        want.1.values().sum::<usize>(),
        "{first}: every state answers the two questions once"
    );
    for (rel, form) in rest {
        assert_eq!(
            without_sentence_15(rel, form),
            want,
            "{rel} answers what {first} does: the maximal line's states, and the answers' classes"
        );
    }
}

// ── helpers ────────────────────────────────────────────────────────

/// Is `(rel a b)` believed? By name, so a test reads as the puzzle does.
fn holds(kb: &Kb, terms: &Terms, rel: &str, a: &str, b: &str) -> bool {
    let (Some(rel), Some(a), Some(b)) = (terms.syms.get(rel), terms.syms.get(a), terms.syms.get(b))
    else {
        return false;
    };
    terms
        .probe_fact(rel, &[Value::sym(a), Value::sym(b)])
        .is_some_and(|f| kb.contains(f))
}
