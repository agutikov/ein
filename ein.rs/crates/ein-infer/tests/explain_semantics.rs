//! The justification graph and the saturator's own contract.
//!
//! The common subject is *what a derivation is*:
//!
//! - the AND/OR label search over recorded justifications;
//! - `std.closure`'s derived `(__closed__ R)` and its hand-off to hypgen;
//! - the fixpoint contract: idempotence, stalling, priority bands;
//! - a fork saturates to what the same program saturates to directly;
//! - the `:why` reference character class.
//!
//! **The alternative-justification table is private**, so what is asserted
//! here is the observable it exists to serve — [`Kb::justifications`], the
//! fact's OR-node, and what the search makes of it.
//!
//! **A fork means two different things.** `try_commitment_set` forks a
//! *saturated* root, and there ein.rs **resumes** the parent's saturation
//! instead of re-deriving its closure — so "the fork derived everything root
//! did" is deliberately false there, and the firing counts differ by design.
//! Every fork below is a fork of an **unsaturated** KB driven by a fresh
//! [`Saturator`], which is the shape where the two arms must agree
//! firing-for-firing. Nothing here resumes a snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ein_core::walks::{self, Justifications};
use ein_core::{FactId, Kb, Prov, ProvKind, Symbol, Terms, Value};
use ein_infer::events::{Buffer, Events, Level};
use ein_infer::explain::{
    CLOCK_EVERY, CoreStatus, Cut, Deadline, Explanation, ExplanationBudget,
    contradiction_frontier_by, explain, minimal_contradiction_frontier,
};
use ein_infer::hypgen::{HypGenStats, Skip};
use ein_infer::saturator::{Saturator, Session};
use ein_infer::{CLOSED, SharedMemo};
use ein_ir::{Ast, dump_canonical, parse};

// ── Fixtures ───────────────────────────────────────────────────────

/// Two facts, each derivable two ways, clashing.
///
/// The per-fact best picks are `X ← C` at size 1 and `Z ← {A,B}` (or `{D,E}`)
/// at size 2 — union 3 — but sharing `{A, B}` across **both** derivations
/// costs 2. The numbers are the point.
const SHARED_OPTIMUM: &str = r#"
(relation A T :why "A holds of {?3}") (relation B T :why "B holds of {?3}") (relation C T :why "C holds of {?3}") (relation D T :why "D holds of {?3}") (relation E T :why "E holds of {?3}")
(relation X T :why "X holds of {?3}") (relation Z T :why "Z holds of {?3}")
(rule x-join () :match (and (A ?o) (B ?o)) :assert (X ?o) :why "A and B hold of {?o}, so X holds of {?o}")
(rule x-chain () :match (C ?o) :assert (X ?o) :why "C holds of {?o}, so X holds of {?o}")
(rule z-join () :match (and (A ?o) (B ?o)) :assert (Z ?o) :why "A and B hold of {?o}, so Z holds of {?o}")
(rule z-pair () :match (and (D ?o) (E ?o)) :assert (Z ?o) :why "D and E hold of {?o}, so Z holds of {?o}")
(rule clash () :match (and (X ?o) (Z ?o)) :assert (false) :why "X and Z both hold of {?o}, which cannot be")
(A a :source "(A)") (B a :source "(B)") (C a :source "(C)")
(D a :source "(D)") (E a :source "(E)")
"#;

/// `mirror` derives its own premise's swap, so once `(P x y)` is itself
/// derived the two P-facts justify each other — a genuine 2-cycle in the
/// justification graph. A `:source` fact would not cycle: givens are frontier
/// terminals and take no alternatives.
const CYCLIC: &str = r#"
(relation S T T :why "S holds of {?3} and {?4}") (relation P T T :why "P holds of {?3} and {?4}") (relation Q T :why "Q holds of {?3}")
(rule seed () :match (S ?a ?b) :assert (P ?a ?b) :why "S holds of {?a} and {?b}, so P holds of {?a} and {?b}")
(rule mirror () :match (P ?a ?b) :assert (P ?b ?a) :why "P holds of {?a} and {?b}, so P holds of {?b} and {?a}")
(rule clash () :match (and (P y x) (Q x)) :assert (false) :why "P holds of y and x while Q holds of x, which cannot be")
(S x y :source "(S)") (Q x :source "(Q)")
"#;

const CONSISTENT: &str =
    "(relation R T T :why \"R holds of {?3} and {?4}\")\n(R x One :source \"(1)\")\n";

/// One symmetric activator over one edge — the smallest program with a
/// fixpoint worth reaching.
const MIRRORED_EDGE: &str = r#"
(rule sym (?rel) :match (?rel ?a ?b) :assert (?rel ?b ?a) :why "{?rel} is symmetric: it holds of {?a} and {?b}, so it holds of {?b} and {?a}")
(relation r T T :why "r holds of {?3} and {?4}") (sym r)
(r A B :source "(1)")
"#;

/// `(full ?r)` iff every cell of `?r` is blocked — a `forall`, i.e. a nested
/// `absent`, whose guard is non-monotone. That is the one shape whose
/// candidates park, get re-judged and are never retired, so it is the shape
/// that makes the NAF boundary's own state observable.
const FORALL: &str = r#"
(relation row T :why "{?3} is a row")
(relation cell T T :why "{?4} is a cell of row {?3}")
(relation blocked T :why "{?3} is blocked")
(relation full T :why "{?3} is full")
(relation done T :why "{?3} is done")
(rule all-blocked ()
  :match  (and (row ?r) (absent (and (cell ?r ?c) (absent (blocked ?c)))))
  :assert (full ?r) :why "every cell of {?r} is blocked")
(rule finish ()
  :match  (and (full ?r) (absent (done ?r)))
  :assert (done ?r) :why "{?r} is full and not yet done, so {?r} is done")
(row R1 :source "(1)") (row R2 :source "(2)")
(cell R1 C1 :source "(3)") (cell R1 C2 :source "(4)")
(cell R2 C3 :source "(5)")
(blocked C1 :source "(6)") (blocked C2 :source "(7)")
"#;

const IMPORT_CLOSURE: &str = "(import std.closure :symbols (infer-closure))\n";

// ── Harness ────────────────────────────────────────────────────────

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repo root")
}

/// The three arenas an engine call needs, kept together.
struct Fixture {
    ast: Ast,
    terms: Terms,
    kb: Kb,
}

/// A fixture from a checked-in file — for the two whose *point* is that they
/// are one `:priority` apart, so an inline copy of either would be a second
/// opinion about what the pair says.
fn load_path(rel: &str) -> Fixture {
    let path = repo_root().join(rel);
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    let kb = ein_ir::load_file(&mut ast, &mut terms, &path)
        .unwrap_or_else(|e| panic!("{rel} loads: {e:?}"));
    Fixture { ast, terms, kb }
}

fn load_text(text: &str) -> Fixture {
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    // A fixture that imports names what it writes.
    let text = &ein_corpus::listed(text);
    let forms = parse(&mut ast, text, Some("<fixture>")).expect("the fixture parses");
    let kb = ein_ir::load(&mut ast, &mut terms, &forms, None).expect("the fixture loads");
    Fixture { ast, terms, kb }
}

/// What a saturation looks like from outside the saturator.
///
/// Everything here is either a public observable of [`Saturator`] or a field
/// of the `--events` protocol — deliberately, because a test that reached
/// into the saturator's parked set and park stamps would pin this build rather
/// than the language.
#[derive(Debug, Default, PartialEq, Eq)]
struct Run {
    /// `(rule, redundant, derived)` per firing, in order.
    firings: Vec<(Symbol, bool, Vec<FactId>)>,
    rounds: u32,
    admitted: u32,
    retired: u32,
    dropped: u32,
    /// Candidates still parked when the boundary last spoke — the `n_parked`
    /// field of the final `quiesce` event.
    parked: i64,
}

impl Run {
    fn productive(&self) -> impl Iterator<Item = &(Symbol, bool, Vec<FactId>)> {
        self.firings.iter().filter(|(_, redundant, _)| !redundant)
    }

    /// The rule names, resolved once the arena is no longer borrowed.
    fn productive_rules(&self, terms: &Terms) -> Vec<String> {
        self.productive()
            .map(|(rule, _, _)| terms.sym(*rule).to_string())
            .collect()
    }
}

/// Saturate `kb` to its fixpoint, recording the sequence and the boundary's
/// account of itself.
fn saturate_kb(ast: &Ast, terms: &mut Terms, kb: &mut Kb) -> Run {
    let buffer = Buffer::new();
    let mut events = Events::to(Box::new(buffer.clone()), Level::Normal);
    let mut firings = Vec::new();
    let (rounds, admitted, retired, dropped) = {
        let mut s = Session {
            kb,
            terms,
            ast,
            events: &mut events,
            memo: SharedMemo::default(),
        };
        let mut sat = Saturator::new(&mut s).expect("the fixture compiles");
        sat.saturate(&mut s, None, &mut |f| {
            firings.push((f.rule, f.redundant, f.derived.to_vec()));
        })
        .expect("the fixture saturates");
        (
            sat.naf_rounds,
            sat.naf_admitted,
            sat.naf_retired,
            sat.naf_dropped,
        )
    };
    Run {
        firings,
        rounds,
        admitted,
        retired,
        dropped,
        parked: last_quiesce_parked(&buffer.to_string_lossy()),
    }
}

/// `n_parked` from the last `quiesce` event, or -1 if the run never quiesced.
fn last_quiesce_parked(events: &str) -> i64 {
    events
        .lines()
        .filter(|l| l.contains("\"e\": \"quiesce\""))
        .filter_map(|l| {
            let at = l.find("\"n_parked\": ")? + "\"n_parked\": ".len();
            let rest = &l[at..];
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            rest[..end].parse::<i64>().ok()
        })
        .next_back()
        .unwrap_or(-1)
}

impl Fixture {
    fn saturate(&mut self) -> Run {
        saturate_kb(&self.ast, &mut self.terms, &mut self.kb)
    }

    fn sym(&self, name: &str) -> Symbol {
        self.terms
            .syms
            .get(name)
            .unwrap_or_else(|| panic!("{name} was never interned"))
    }

    /// The id of an already-believed fact, by its spelling.
    fn fact(&mut self, rel: &str, args: &[&str]) -> FactId {
        let id = self.intern(rel, args);
        assert!(
            self.kb.contains(id),
            "({rel} {}) is not in the KB",
            args.join(" ")
        );
        id
    }

    /// Intern a fact **without** believing it — the id exists, the KB does not
    /// hold it.
    fn intern(&mut self, rel: &str, args: &[&str]) -> FactId {
        let rel = self.terms.intern_text(rel).expect("room");
        let args: Vec<Value> = args
            .iter()
            .map(|a| self.terms.value_text(a).expect("room"))
            .collect();
        self.terms.intern_fact(rel, &args).expect("room")
    }

    /// The relation names of a fact set, as a multiset-free set.
    fn names(&self, facts: &[FactId]) -> BTreeSet<String> {
        facts
            .iter()
            .map(|&f| self.terms.sym(self.terms.fact(f).0).to_string())
            .collect()
    }

    /// Every recorded justification of `fact`, as `rule` names.
    fn rules_deriving(&self, fact: FactId) -> BTreeSet<String> {
        self.kb
            .justifications(fact)
            .iter()
            .filter_map(|&p| self.terms.provs.get(p).rule)
            .map(|r| self.terms.sym(r).to_string())
            .collect()
    }

    fn contradiction_witnesses(&self) -> Vec<FactId> {
        ein_infer::contradiction::detect(&self.kb, &self.terms)
            .iter()
            .filter_map(|c| c.witness(&self.terms))
            .collect()
    }

    fn explain_contradiction(&self, budget: &ExplanationBudget) -> Explanation {
        minimal_contradiction_frontier(&self.kb, &self.terms, None, budget)
    }
}

// ── The cap on recorded alternatives ──────────────────────────────────────

/// Every fact of a saturated KB, as sorted s-expressions — comparable across
/// two arenas, which two separate loads necessarily are.
fn fact_set(f: &Fixture) -> Vec<String> {
    let mut out: Vec<String> =
        f.kb.facts()
            .map(|id| ein_infer::events::sexpr(&f.terms, id))
            .collect();
    out.sort();
    out
}

/// **A full alternatives list does not decide which unsat core is
/// reported** (Q-M1e2.11).
///
/// `Kb::record_justification` retains by **premise count**, which is local,
/// and `explain` minimises **frontier size**, which is transitive, so a full
/// list alone would refuse the derivation with the smaller frontier. The two
/// files are one rule's written place apart, `mk-w3` after `mk-q` or before
/// it — same facts, same rules, same verdict:
///
/// | | `(false)`'s primary | core |
/// |---|---|---|
/// | `alt-cap-core.ein` | `narrow`, one premise three givens deep | **2** — `(w1 X) (w2 X)` |
/// | `alt-cap-core-reordered.ein` | `wide`, two premises over givens | 2 |
///
/// A fact keeps beside its list the arrival with the smallest closure, so
/// `wide`'s two-given derivation is offered to the search in the first file
/// too, and the core is the one an uncapped store reports
/// (`MAX_ALT_JUSTIFICATIONS = 1_000_000`), not the 3 —
/// `(p1 Y01) (p2 Y01) (p3 Y01)` — the full list holds. The list itself
/// holds 32 one-premise `narrow` entries.
#[test]
fn a_full_list_keeps_the_smallest_closure_and_the_pair_report_one_core() {
    let mut capped = load_path("examples/ein-bugs/alt-cap-core.ein");
    let mut reordered = load_path("examples/ein-bugs/alt-cap-core-reordered.ein");
    capped.saturate();
    reordered.saturate();

    // One program, two written orders: if the fact sets ever diverge the pair
    // is comparing two puzzles and says nothing about the cap.
    assert_eq!(
        fact_set(&capped),
        fact_set(&reordered),
        "the two fixtures saturate to different fact sets — they are supposed \
         to differ in one rule's written place and nothing else"
    );

    let budget = ExplanationBudget::default();
    let a = capped.explain_contradiction(&budget);
    let b = reordered.explain_contradiction(&budget);
    assert!(
        a.exhausted && b.exhausted,
        "a budget was hit, so neither core is a claim about the cap"
    );
    let pair = ["w1", "w2"].map(String::from).into_iter().collect();
    assert_eq!(capped.names(&a.frontier), pair, "alt-cap-core.ein");
    assert_eq!(reordered.names(&b.frontier), pair, "its twin");
    assert_eq!((a.len(), b.len()), (2, 2), "one core, whatever the order");

    // …and the mechanism, so a failure says which half moved. `(false)`'s
    // list is full in both, a primary and 32 alternatives; in the first file
    // `wide`'s arrival is refused by the list and kept beside it.
    let f_capped = capped.fact("false", &[]);
    let f_reordered = reordered.fact("false", &[]);
    assert_eq!(
        (
            capped.kb.alternatives(f_capped).len(),
            reordered.kb.alternatives(f_reordered).len()
        ),
        (32, 32),
        "MAX_ALT_JUSTIFICATIONS alternatives in each list"
    );
    let best = capped.kb.best(f_capped).expect("wide's arrival is kept");
    assert!(!capped.kb.alternatives(f_capped).contains(&best));
    assert_eq!(capped.kb.justifications(f_capped).len(), 34);
    assert_eq!(capped.kb.closure(f_capped), 2, "wide's two givens");
    assert_eq!(
        capped.rules_deriving(f_capped),
        ["narrow", "wide"].map(String::from).into_iter().collect(),
        "`wide` fired last, and its derivation is offered beside the full list"
    );
    assert_eq!(
        reordered.rules_deriving(f_reordered),
        ["narrow", "wide"].map(String::from).into_iter().collect(),
        "`wide` fired first here, so its derivation is the primary — and a \
         primary is never evicted"
    );
}

/// **A saving between two facts, behind a full list, is still refused** —
/// `alt-cap-shared.ein`, the limit Q-M1e2.11 states.
///
/// `(x K)` has 33 one-given derivations and a 34th over `(a K)` `(b K)`, and
/// `(false)` needs `(z K)` too, whose only derivation is over the same two.
/// The smallest frontier over every derivation is `{(a K), (b K)}`, but the
/// 34th is `(x K)`'s per-fact worst, so its full list refuses it and the
/// smallest-closure arrival kept beside it is an `x-chain`: the core is three
/// facts. No bounded per-fact retention keeps it. Pinned as the promise's
/// one known gap: the day this reports two, the gap is closed.
#[test]
fn a_saving_between_two_facts_behind_a_full_list_is_still_refused() {
    let mut f = load_path("examples/ein-bugs/wrong-answers/alt-cap-shared.ein");
    f.saturate();
    let e = f.explain_contradiction(&ExplanationBudget::default());
    assert!(e.exhausted, "a budget was hit");
    assert_eq!(
        f.names(&e.frontier),
        ["a", "b", "c"].map(String::from).into_iter().collect(),
        "(a K) (b K) and one (c Cnn): the known gap's three-fact core"
    );
    let x = f.fact("x", &["K"]);
    assert_eq!(f.kb.alternatives(x).len(), 32, "(x K)'s list is full");
    assert_eq!(
        f.rules_deriving(x),
        ["x-chain"].map(String::from).into_iter().collect(),
        "x-join was refused and not kept: its closure, 2, is above x-chain's 1"
    );
}

// ── The label search ───────────────────────────────────────────────

/// **the-search-finds-a-shared-optimum-a-greedy-pick-would-miss.**
///
/// This is the whole reason `explain.rs` exists beside
/// [`walks::unsat_core`]. Both clashing facts have two derivations; picking
/// each fact's own smallest one gives `{C} ∪ {A,B}` = 3 facts, and no per-fact
/// walk can do better, because the saving is *between* the facts — `{A, B}`
/// derives both. Only a search over combinations of justifications sees it, so
/// a frontier of 2 is the assertion that the AND/OR label search is really
/// running.
#[test]
fn the_search_finds_a_shared_optimum_a_greedy_pick_would_miss() {
    let mut f = load_text(SHARED_OPTIMUM);
    f.saturate();

    // Both alternatives really were recorded — otherwise there is only one
    // combination and the search has nothing to choose between.
    let x = f.fact("X", &["a"]);
    let z = f.fact("Z", &["a"]);
    assert_eq!(
        f.rules_deriving(x),
        ["x-chain", "x-join"].map(String::from).into(),
        "X's OR-node lost a derivation"
    );
    assert_eq!(
        f.rules_deriving(z),
        ["z-join", "z-pair"].map(String::from).into(),
        "Z's OR-node lost a derivation"
    );

    let result = f.explain_contradiction(&ExplanationBudget::default());
    assert!(
        result.exhausted,
        "the search gave up on a five-fact program"
    );
    assert_eq!(
        f.names(&result.frontier),
        ["A", "B"].map(String::from).into()
    );
    assert_eq!(
        result.len(),
        2,
        "a greedy per-fact pick returns 3 ({{C}} ∪ {{A,B}}); this must be 2"
    );
}

/// **the-search-terminates-and-grounds-out-on-a-cyclic-justification-graph.**
///
/// Once re-derivations are recorded, `(P x y)` and `(P y x)` justify each
/// other through the symmetric mirror — an ordinary situation, not a corner
/// case. A search that walked premises until it hit a leaf would loop, and one
/// that broke the loop carelessly could label a fact with *itself*, reporting a
/// conclusion as its own reason. The label fixpoint cannot: at the moment a
/// fact's own label is still empty it contributes nothing, so only the givens
/// can enter a frontier.
#[test]
fn the_search_terminates_and_grounds_out_on_a_cyclic_justification_graph() {
    let mut f = load_text(CYCLIC);
    f.saturate();

    let pxy = f.fact("P", &["x", "y"]);
    let pyx = f.fact("P", &["y", "x"]);
    assert_eq!(
        f.rules_deriving(pxy),
        ["mirror", "seed"].map(String::from).into(),
        "the cycle is not there: (P x y) must also be re-derivable by mirror"
    );
    assert_eq!(f.rules_deriving(pyx), ["mirror"].map(String::from).into());

    let result = f.explain_contradiction(&ExplanationBudget::default());
    assert!(result.exhausted);
    assert_eq!(
        f.names(&result.frontier),
        ["Q", "S"].map(String::from).into()
    );
    for &fact in &result.frontier {
        let kind =
            f.kb.primary(fact)
                .map(|p| f.terms.provs.get(p).kind)
                .expect("a frontier fact has provenance");
        assert_eq!(
            kind,
            ProvKind::Source,
            "a derived fact reached the frontier"
        );
    }
}

/// **a-consistent-kb-and-an-underivable-target-explain-to-nothing.**
///
/// Two ways of asking for an explanation that does not exist, and neither may
/// invent one. A consistent KB has no witness at all, so the result carries no
/// target; an interned-but-unbelieved fact *is* a legal target, and the graph
/// grounds it out rather than treating the dangling id as an assumption — which
/// is the failure that would put a fact the KB never held into a user's core.
#[test]
fn a_consistent_kb_and_an_underivable_target_explain_to_nothing() {
    let mut f = load_text(CONSISTENT);
    f.saturate();

    let result = f.explain_contradiction(&ExplanationBudget::default());
    assert!(result.is_empty(), "a consistent KB explained something");
    assert_eq!(result.target, None);

    let orphan = f.intern("R", &["nope", "nope"]);
    assert!(
        !f.kb.contains(orphan),
        "the fixture believes its own orphan"
    );
    let result = explain(&f.kb, &f.terms, &[orphan], &ExplanationBudget::default());
    assert!(
        result.frontier.is_empty(),
        "an underivable target was given a frontier: {:?}",
        f.names(&result.frontier)
    );
}

/// **a-given-explains-itself.**
///
/// A leaf is labelled `{{itself}}`, so explaining a clue returns the clue.
/// Nothing in the corpus digest reaches this: `explain_shape` only ever
/// targets rule-derived facts, so without a test the base case of the whole
/// fixpoint is unpinned — and the plausible wrong answers (an empty frontier,
/// or the fact's own re-derivation) are both silent.
#[test]
fn a_given_explains_itself() {
    let mut f = load_text(CONSISTENT);
    f.saturate();
    let given = f.fact("R", &["x", "One"]);
    let result = explain(&f.kb, &f.terms, &[given], &ExplanationBudget::default());
    assert_eq!(result.frontier, vec![given]);
    assert_eq!(result.target, Some(given));
}

/// **every-budget-cap-stays-sound-and-reports-itself.**
///
/// Minimum-cardinality over an AND/OR graph is exponential, so the search is
/// capped on four axes — and a cap that could return a *wrong* frontier would
/// be worse than one that returned none. Truncation only ever discards
/// environments, so each survivor is still a real set of derivation leaves:
/// the frontier stays inside the OR-aware premise closure under every cap.
/// The second half is the honesty requirement — `exhausted` is false whenever
/// the answer might not be the minimum, so the caller can tell "smallest" from
/// "smallest I got to".
#[test]
fn every_budget_cap_stays_sound_and_reports_itself() {
    let mut f = load_text(SHARED_OPTIMUM);
    f.saturate();

    let witnesses = f.contradiction_witnesses();
    let envelope: BTreeSet<FactId> =
        walks::unsat_core(&f.kb, &f.terms, &witnesses, Justifications::All)
            .into_iter()
            .collect();
    assert!(!envelope.is_empty(), "the fixture has no contradiction");

    let mut truncated_at_least_once = false;
    for budget in [
        ExplanationBudget {
            max_rounds: 1,
            ..ExplanationBudget::default()
        },
        ExplanationBudget {
            max_environments: 1,
            ..ExplanationBudget::default()
        },
        ExplanationBudget {
            max_facts: 2,
            ..ExplanationBudget::default()
        },
    ] {
        let result = f.explain_contradiction(&budget);
        for fact in &result.frontier {
            assert!(
                envelope.contains(fact),
                "{budget:?} returned {:?}, which no recorded derivation reaches",
                f.names(&result.frontier)
            );
        }
        assert!(
            !result.exhausted || result.len() == 2,
            "{budget:?} claimed a {}-fact frontier is the minimum",
            result.len()
        );
        truncated_at_least_once |= !result.exhausted;
    }
    assert!(
        truncated_at_least_once,
        "no cap actually truncated — the soundness claim would be vacuous"
    );
}

/// **Each cap a search stops at is named**.
///
/// `Explanation::exhausted` says only *some* cap was hit; `Explanation::cut`
/// says which, and a core's status ([`CoreStatus`]) carries it to every
/// surface: the corpus hits two of them, `zebra.ein` the rounds and the
/// `zebra2` family the environments. Each budget below hits its own cap and no
/// other, `exhausted` is `!cut.any()`, and the default budget hits the
/// environments on `core-search-cut.ein`, whose `(A k)` has 256, and none on
/// its five-pair twin, whose `(A k)` has 32.
#[test]
fn each_cap_a_search_stops_at_is_named() {
    let mut f = load_text(SHARED_OPTIMUM);
    f.saturate();
    for (budget, want) in [
        (
            ExplanationBudget {
                max_rounds: 1,
                ..ExplanationBudget::default()
            },
            Cut {
                rounds: true,
                ..Cut::default()
            },
        ),
        (
            ExplanationBudget {
                max_environments: 1,
                ..ExplanationBudget::default()
            },
            Cut {
                environments: true,
                ..Cut::default()
            },
        ),
        (
            ExplanationBudget {
                max_facts: 2,
                ..ExplanationBudget::default()
            },
            Cut {
                facts: true,
                ..Cut::default()
            },
        ),
        (ExplanationBudget::default(), Cut::default()),
    ] {
        let e = f.explain_contradiction(&budget);
        assert_eq!(e.cut, want, "{budget:?}");
        assert_eq!(e.exhausted, !e.cut.any(), "{budget:?}");
    }
    for (rel, want) in [
        (
            "examples/ein-bugs/wrong-answers/core-search-cut.ein",
            CoreStatus::Cut(Cut {
                environments: true,
                ..Cut::default()
            }),
        ),
        (
            "examples/ein-bugs/wrong-answers/core-search-cut-5.ein",
            CoreStatus::WithinBudget,
        ),
    ] {
        let mut f = load_path(rel);
        f.saturate();
        let e = f.explain_contradiction(&ExplanationBudget::default());
        assert_eq!(CoreStatus::of(&e), want, "{rel}");
    }
}

/// **A deadline stops a core's search, and one it does not reach moves
/// nothing** (`explain.rs`' § A search the run's clock stops). The clock is
/// read every [`CLOCK_EVERY`] units of the search's work, so a deadline
/// already past stops `zebra2-bad.ein`'s root core's search, which does more
/// than that, at its first read, and lets `SHARED_OPTIMUM`'s and
/// `core-search-cut.ein`'s, which do fewer, end as they end with none; a
/// deadline a day away is the search with none, explanation for explanation.
/// On `dead_link.ein`, whose root saturates to its fixpoint here, the search
/// alone runs far past a clock a fifth of a second away, and that clock stops
/// it.
#[test]
fn a_deadline_stops_a_core_search_and_one_not_reached_moves_nothing() {
    let budget = ExplanationBudget::default();
    let far = Instant::now() + ein_corpus::FAR;
    let by = |f: &Fixture, deadline: Option<Instant>| {
        let contradictions = ein_infer::contradiction::detect(&f.kb, &f.terms);
        contradiction_frontier_by(&f.kb, &f.terms, &contradictions, &budget, deadline)
    };
    let mut small = load_text(SHARED_OPTIMUM);
    small.saturate();
    let mut cut = load_path("examples/ein-bugs/wrong-answers/core-search-cut.ein");
    cut.saturate();
    let mut bad = load_path("examples/ein-bugs/zebra2-bad.ein");
    bad.saturate();
    for (name, f, read) in [
        ("SHARED_OPTIMUM", &small, false),
        ("core-search-cut.ein", &cut, false),
        ("zebra2-bad.ein", &bad, true),
    ] {
        let unbounded = f.explain_contradiction(&budget);
        assert!(!unbounded.is_empty(), "{name} is dead");
        assert_eq!(by(f, None), Ok(unbounded.clone()), "{name}, no deadline");
        assert_eq!(by(f, Some(far)), Ok(unbounded.clone()), "{name}, a far one");
        let past = by(f, Some(Instant::now()));
        if read {
            assert_eq!(past, Err(Deadline), "{name}: the clock read past it");
        } else {
            assert_eq!(past, Ok(unbounded), "{name}: the clock never read");
        }
    }
    dead_link_stopped_by_a_fifth_of_a_second();
    assert!(CLOCK_EVERY.is_power_of_two());
}

/// `dead_link.ein`'s root core's search under a clock a fifth of a second
/// away: it stops there, `Err(Deadline)`. Returns how long it took.
fn dead_link_stopped_by_a_fifth_of_a_second() -> Duration {
    let mut dead = load_path("ein.rs/crates/ein-cli/tests/bounded/dead_link.ein");
    dead.saturate();
    let contradictions = ein_infer::contradiction::detect(&dead.kb, &dead.terms);
    let t = Instant::now();
    assert_eq!(
        contradiction_frontier_by(
            &dead.kb,
            &dead.terms,
            &contradictions,
            &ExplanationBudget::default(),
            Some(Instant::now() + Duration::from_millis(200)),
        ),
        Err(Deadline)
    );
    t.elapsed()
}

/// **The clock stops a core's search promptly**: the search reads it every
/// [`CLOCK_EVERY`] units of its work, so `dead_link.ein`'s, stopped a fifth
/// of a second in, ends far within thirty seconds. A timing check, which
/// [`a_deadline_stops_a_core_search_and_one_not_reached_moves_nothing`] is
/// without the clock.
#[test]
#[ignore = "a timing check: the dev host runs it, with --ignored"]
fn a_deadline_stops_a_core_search_promptly() {
    let took = dead_link_stopped_by_a_fifth_of_a_second();
    assert!(took < Duration::from_secs(30), "{took:?}");
}

/// **A core's status is one word, read back as written**:
/// `within-budget`, or `cut-` and the caps in [`Cut`]'s order, which every
/// JSON surface writes beside a core and `ein render region` reads back; and
/// the sentence a text surface prints names the caps with the default
/// budget's sizes, and is printed for a cut core alone. `not-kept` is no
/// word: every member of N is given its core (Q-M1f.26).
#[test]
fn a_core_status_is_one_word_read_back_as_written() {
    let mut words = Vec::new();
    for bits in 0u8..8 {
        let cut = Cut {
            environments: bits & 1 != 0,
            rounds: bits & 2 != 0,
            facts: bits & 4 != 0,
        };
        let status = if cut.any() {
            CoreStatus::Cut(cut)
        } else {
            CoreStatus::WithinBudget
        };
        let word = status.word();
        assert_eq!(CoreStatus::from_word(&word), Some(status), "{word}");
        assert_eq!(status.qualifier().is_some(), cut.any(), "{word}");
        words.push(word);
    }
    assert_eq!(
        words,
        [
            "within-budget",
            "cut-environments",
            "cut-rounds",
            "cut-environments-rounds",
            "cut-facts",
            "cut-environments-facts",
            "cut-rounds-facts",
            "cut-environments-rounds-facts",
        ]
    );
    for bad in ["cut", "cut-", "cut-rounds-environments", "smallest", ""] {
        assert_eq!(CoreStatus::from_word(bad), None, "{bad}");
    }
    assert_eq!(
        CoreStatus::Cut(Cut {
            rounds: true,
            facts: true,
            ..Cut::default()
        })
        .qualifier()
        .as_deref(),
        Some("cut at its budget of 64 rounds and 20 000 facts: a smaller core may exist")
    );
    // `not-kept` is no word: every member of N has its core, and the word
    // reads back as no status.
    for bad in ["not-kept", "not-taken", "not-kept-", "kept"] {
        assert_eq!(CoreStatus::from_word(bad), None, "{bad}");
    }
}

/// **max-env-size-turns-the-search-into-a-decision-question.**
///
/// The other caps trade completeness for time; this one changes the question.
/// At 2 the 2-fact explanation comes back; at 1 the answer is *empty*, and
/// that empty is a real answer — "there is no explanation of at most one
/// given" — not a truncated 2-fact one. A cap that silently returned a
/// 1-element prefix of the answer instead would be unsound in the worst way:
/// a frontier that does not force the target.
#[test]
fn max_env_size_turns_the_search_into_a_decision_question() {
    let mut f = load_text(SHARED_OPTIMUM);
    f.saturate();

    let at_two = f.explain_contradiction(&ExplanationBudget {
        max_env_size: Some(2),
        ..ExplanationBudget::default()
    });
    assert_eq!(at_two.len(), 2);
    assert_eq!(
        f.names(&at_two.frontier),
        ["A", "B"].map(String::from).into()
    );

    let at_one = f.explain_contradiction(&ExplanationBudget {
        max_env_size: Some(1),
        ..ExplanationBudget::default()
    });
    assert!(
        at_one.frontier.is_empty(),
        "no explanation of size <= 1 exists, but the search returned {:?}",
        f.names(&at_one.frontier)
    );
}

/// **a-rebuild-preserves-the-alternative-justifications.**
///
/// Every other index a KB holds is a projection of its fact list, so
/// `rebuild_indexes` recomputes them. The justification tables are not: they
/// record derivations the engine *attempted*, and the second derivation of a
/// fact leaves no trace in the fact set at all — re-deriving `(X a)` adds
/// nothing to `facts`. So a rebuild that recomputed them would silently drop
/// every alternative, the label search would fall back to one derivation per
/// fact, and the answer would get bigger without anything failing.
/// `incremental_indexing_and_a_rebuild_agree` cannot see this: it records no
/// alternative.
#[test]
fn a_rebuild_preserves_the_alternative_justifications() {
    let mut f = load_text(SHARED_OPTIMUM);
    f.saturate();

    let before: BTreeMap<FactId, Vec<String>> =
        f.kb.facts()
            .map(|id| {
                let rules: Vec<String> =
                    f.kb.justifications(id)
                        .iter()
                        .filter_map(|&p| f.terms.provs.get(p).rule)
                        .map(|r| f.terms.sym(r).to_string())
                        .collect();
                (id, rules)
            })
            .collect();
    assert!(
        f.kb.has_alternative_justifications(),
        "nothing recorded an alternative — the test would be vacuous"
    );
    let alternatives = before.values().filter(|r| r.len() > 1).count();
    assert_eq!(alternatives, 2, "X and Z are the two OR-nodes");

    f.kb.rebuild_indexes(&f.terms);

    let after: BTreeMap<FactId, Vec<String>> =
        f.kb.facts()
            .map(|id| {
                let rules: Vec<String> =
                    f.kb.justifications(id)
                        .iter()
                        .filter_map(|&p| f.terms.provs.get(p).rule)
                        .map(|r| f.terms.sym(r).to_string())
                        .collect();
                (id, rules)
            })
            .collect();
    assert_eq!(before, after, "a rebuild lost recorded derivations");

    // And the search still finds the shared optimum through them.
    let result = f.explain_contradiction(&ExplanationBudget::default());
    assert_eq!(
        f.names(&result.frontier),
        ["A", "B"].map(String::from).into()
    );
}

// ── `std.closure` ──────────────────────────────────────────────────

/// Does `r` carry `(__closed__ r)` after saturation?
fn closes(props: &str, imported: bool) -> bool {
    let src = format!(
        "{}(relation r A B :why \"r holds of {{?3}} and {{?4}}\")\n{props}\n",
        if imported { IMPORT_CLOSURE } else { "" }
    );
    let mut f = load_text(&src);
    f.saturate();
    let (Some(closed), Some(r)) = (f.terms.syms.get(CLOSED), f.terms.syms.get("r")) else {
        return false;
    };
    f.kb.facts_of(closed)
        .any(|id| f.terms.fact(id).1.first().and_then(|v| v.as_sym()) == Some(r))
}

/// **infer-closure-needs-functional-and-total.**
///
/// `functional ∧ total` is an *operational* witness — a total function's
/// extension is fixed by saturation, so speculating about it is wasted search.
/// Either marker alone is too weak and closing on it would prune branches the
/// answer depends on, which is a completeness bug that shows up as "no
/// solution" on a solvable puzzle. And the import is the only gate: there is no
/// config flag, so a program that never asked for the rule must never get it.
#[test]
fn infer_closure_needs_functional_and_total() {
    assert!(closes("(functional r) (total r)", true));
    assert!(!closes("(functional r)", true), "functional alone closed r");
    assert!(!closes("(total r)", true), "total alone closed r");
    assert!(
        !closes("(functional r) (total r)", false),
        "the rule fired without being imported — the import is the opt-in"
    );
}

/// Candidate hypothesis facts, and the pre-candidate skip counters.
fn hypotheses(f: &mut Fixture) -> (Vec<FactId>, HypGenStats) {
    let mut events = Events::off();
    let mut stats = HypGenStats::new();
    let mut out = Vec::new();
    {
        let mut s = Session {
            kb: &mut f.kb,
            terms: &mut f.terms,
            ast: &f.ast,
            events: &mut events,
            memo: SharedMemo::default(),
        };
        ein_infer::hypgen::generate_config_free(&mut s, &mut stats, &mut |fid| {
            out.push(fid);
            ControlFlow::Continue(())
        })
        .expect("hypgen compiles");
    }
    (out, stats)
}

/// **a-derived-closure-marker-silences-hypgen.**
///
/// The hand-off is by *fact*, not by provenance: hypgen looks up
/// `(__closed__ R)` and does not care whether a human authored it or
/// `infer-closure` derived it during saturation.
/// That is what makes `std.closure` an ordinary rule rather than an engine
/// mode — and it is only checkable end to end, because the same program
/// *without* the import produces the candidates this one suppresses.
#[test]
fn a_derived_closure_marker_silences_hypgen() {
    let objects = "(relation r Thing Thing :why \"r holds of {?3} and {?4}\")\n(functional r) (total r)\n\
                   (is-a a Thing :source \"(1)\") (is-a b Thing :source \"(2)\")\n";

    let mut open = load_text(objects);
    open.saturate();
    let (candidates, _) = hypotheses(&mut open);
    let r = open.sym("r");
    let open_r = candidates
        .iter()
        .filter(|&&c| open.terms.fact(c).0 == r)
        .count();
    assert!(
        open_r > 0,
        "the blind enumerator proposes nothing about r even unclosed — \
         the closed arm below would prove nothing"
    );

    // `std.closure`'s rule as the module states it, written in the program:
    // an import of the module brings `std.algebra` whole (Q-M1f.247), whose
    // loaded obligation rules take the ladder to the obligations rung, which
    // proposes nothing here for its own reason, and the marker
    // would not be what silenced r.
    let text = ein_ir::stdlib::resolve_default()
        .read("closure.ein")
        .expect("the stdlib is resolvable from a test");
    let mut ast = Ast::new();
    let forms = parse(&mut ast, &text, Some("closure.ein")).expect("the stdlib parses");
    let rule: String = dump_canonical(&ast, &forms)
        .lines()
        .filter(|l| !l.starts_with("(import "))
        .map(|l| format!("{l}\n"))
        .collect();
    let mut closed = load_text(&format!("{rule}{objects}"));
    closed.saturate();
    let (candidates, stats) = hypotheses(&mut closed);
    let r = closed.sym("r");
    assert!(
        !candidates.iter().any(|&c| closed.terms.fact(c).0 == r),
        "a closed relation still yielded candidates"
    );
    assert!(
        stats.pre_candidate[Skip::ClosedRelation as usize] > 0,
        "r was skipped for some other reason than being closed: {:?}",
        stats.pre_candidate
    );
}

/// **a-file-s-own-declaration-is-its-own**: a short name a file declares is
/// its own, and one an import lists is the module's, so the two are one short
/// name bound to two full names, and refused whatever the two bodies
/// (Q-M1f.234). Not listed, the file's declaration
/// shadows the module's: two rules, `infer-closure` and
/// `std.closure.infer-closure`, each closing `r`, one fact.
#[test]
fn a_files_own_declaration_is_its_own() {
    let text = ein_ir::stdlib::resolve_default()
        .read("closure.ein")
        .expect("the stdlib is resolvable from a test");
    let mut ast = Ast::new();
    let forms = parse(&mut ast, &text, Some("closure.ein")).expect("the stdlib parses");
    let verbatim: String = dump_canonical(&ast, &forms)
        .lines()
        .filter(|l| !l.starts_with("(import "))
        .map(|l| format!("{l}\n"))
        .collect();

    // Listed and declared: refused, the bodies equal or not.
    for own in [
        verbatim.clone(),
        "(rule infer-closure () :match (functional ?R) :assert (__closed__ ?R) \
         :why \"{?R} is functional, so its extension is closed\")\n"
            .to_string(),
    ] {
        let mut ast = Ast::new();
        let mut terms = Terms::new();
        let forms = parse(
            &mut ast,
            &format!("{IMPORT_CLOSURE}{own}"),
            Some("<fixture>"),
        )
        .expect("parses");
        let err = ein_ir::load(&mut ast, &mut terms, &forms, None)
            .expect_err("one short name, two full names");
        assert!(
            err.to_string()
                .contains("'infer-closure' is bound to two full names in the program"),
            "unexpected error: {}",
            err
        );
    }

    // Declared and not listed: the file's own, beside the module's.
    let mut f = load_text(&format!(
        "(import std.closure)\n(import std.algebra :symbols (functional total))\n{verbatim}\
         (relation r A B :why \"r holds of {{?3}} and {{?4}}\")\n(functional r) (total r)\n"
    ));
    for name in ["infer-closure", "std.closure.infer-closure"] {
        let name = f.sym(name);
        assert!(f.kb.program().rules.get(name).is_some(), "{name:?}");
    }
    f.saturate();
    let closed = f.sym(CLOSED);
    // The one closure the two rules derive, `r`'s, beside the two std.algebra
    // writes of its selecting words, `bijective` and `join` (Q-M2.82).
    assert_eq!(f.kb.n_facts_of(closed), 3);
}

// ── The fixpoint contract ──────────────────────────────────────────

/// **saturation-is-idempotent.**
///
/// The fixpoint has to be a *fixpoint*: a second `saturate()` on a saturator
/// that already reached one does no work. It is the property every caller
/// above the saturator assumes — the fork loop calls it after writing a
/// commitment and expects to pay only for the delta — and the way to break it
/// is to leave a candidate in the queue whose dedup key was never recorded, so
/// it re-fires forever.
#[test]
fn saturation_is_idempotent() {
    let mut f = load_text(MIRRORED_EDGE);
    let mut events = Events::off();
    let mut s = Session {
        kb: &mut f.kb,
        terms: &mut f.terms,
        ast: &f.ast,
        events: &mut events,
        memo: SharedMemo::default(),
    };
    let mut sat = Saturator::new(&mut s).expect("compiles");
    let first = sat.saturate(&mut s, None, &mut |_| {}).expect("saturates");
    assert!(first > 0, "the first pass must do something");
    let second = sat.saturate(&mut s, None, &mut |_| {}).expect("saturates");
    assert_eq!(
        second, 0,
        "re-saturating a fixpoint produced {second} firings"
    );
}

/// **is-stalled-reopens-after-a-write-outside-step.**
///
/// `is_stalled` is the primitive a fork loop consults to decide whether to keep
/// going, and the reason it cannot simply report "the queue is empty" is this
/// test's third phase: a hypothesis arrives as a *direct write* to the KB, not
/// as a firing, so nothing in the saturator's own flow knows a new match may
/// exist. It therefore forces an enqueue pass before answering — and a stalled
/// saturator that stayed stalled would silently stop the search one write short
/// of the answer.
#[test]
fn is_stalled_reopens_after_a_write_outside_step() {
    let mut f = load_text(MIRRORED_EDGE);
    let mut events = Events::off();
    let mut s = Session {
        kb: &mut f.kb,
        terms: &mut f.terms,
        ast: &f.ast,
        events: &mut events,
        memo: SharedMemo::default(),
    };
    let mut sat = Saturator::new(&mut s).expect("compiles");
    assert!(
        !sat.is_stalled(&mut s).expect("judges"),
        "work was available before the first step"
    );
    sat.saturate(&mut s, None, &mut |_| {}).expect("saturates");
    assert!(sat.is_stalled(&mut s).expect("judges"), "not at a fixpoint");

    // A fact written straight into the KB, the way a commitment arrives.
    let rel = s.terms.intern_text("r").expect("room");
    let args = [
        s.terms.value_text("X").expect("room"),
        s.terms.value_text("Y").expect("room"),
    ];
    let prov = s.terms.provs.push(Prov::from_hypothesis(1, None));
    s.kb.add_and_index_fact(s.terms, rel, &args, Some(prov))
        .expect("room");

    assert!(
        !sat.is_stalled(&mut s).expect("judges"),
        "a direct write left the saturator stalled — the mirror of (r X Y) \
         is derivable and nothing would derive it"
    );
}

/// **an-activator-with-an-empty-extent-saturates-to-nothing.**
///
/// A rule with a properly-instantiated activator and no facts to match is not
/// the same case as a rule with no activator: the first has a compiled plan and
/// an empty extent, the second has no plan at all. Both saturate to nothing, so
/// the only way to tell them apart is that this one reaches a stalled fixpoint
/// with a plan in hand — and a matcher that mishandled an empty relation would
/// show up here as a firing, a panic, or a saturation that never stalls.
#[test]
fn an_activator_with_an_empty_extent_saturates_to_nothing() {
    let mut f = load_text(
        "(rule s (?rel) :match (?rel ?a ?b) :assert (?rel ?b ?a) :why \"{?rel} is symmetric: it holds of {?a} and {?b}, so it holds of {?b} and {?a}\")\n\
         (relation r T T :why \"r holds of {?3} and {?4}\") (s r)\n",
    );
    let run = f.saturate();
    assert!(run.firings.is_empty(), "an empty extent produced firings");

    let mut events = Events::off();
    let mut s = Session {
        kb: &mut f.kb,
        terms: &mut f.terms,
        ast: &f.ast,
        events: &mut events,
        memo: SharedMemo::default(),
    };
    let mut sat = Saturator::new(&mut s).expect("compiles");
    assert!(
        sat.is_stalled(&mut s).expect("judges"),
        "a rule with nothing to match is stalled from the start"
    );
}

/// **The agenda is FIFO: the written and arrival order** (Q-M1f.313, within
/// each half of the agenda).
///
/// No rule has a priority: candidates fire in the order they were enqueued,
/// and a rule's first candidates are enqueued in the order the rules are
/// written. Four one-premise rules on one given fire in their written order,
/// whatever their names. A `:priority` written anyway is refused at the
/// parse, as any keyword a rule does not take (Q-M1e2.28), so the program
/// that wrote two orders nothing: it does not load.
#[test]
fn the_agenda_is_fifo_in_the_written_order() {
    let rules = |priority: &str, other: &str| {
        format!(
            "(relation a T :why \"a holds of {{?3}}\") (relation b T :why \"b holds of {{?3}}\") (relation c T :why \"c holds of {{?3}}\") (relation d T :why \"d holds of {{?3}}\") (relation e T :why \"e holds of {{?3}}\")\n\
             (a X)\n\
             (rule unbanded () :match (a ?x) :assert (d ?x) :why \"a holds of {{?x}}, so d holds of {{?x}}\")\n\
             (rule hi () :match (a ?x) :assert (e ?x) :why \"a holds of {{?x}}, so e holds of {{?x}}\"{priority})\n\
             (rule hyp () :match (a ?x) :assert (c ?x) :why \"a holds of {{?x}}, so c holds of {{?x}}\"{other})\n\
             (rule lo () :match (a ?x) :assert (b ?x) :why \"a holds of {{?x}}, so b holds of {{?x}}\")\n"
        )
    };
    let mut f = load_text(&rules("", ""));
    let run = f.saturate();
    assert_eq!(
        run.productive_rules(&f.terms),
        ["unbanded", "hi", "hyp", "lo"],
        "the four fire in the order they are written"
    );
    let written = rules(" :priority 1001", " :priority 900");
    let refused = ein_ir::parse(&mut Ast::new(), &written, Some("<fixture>"))
        .expect_err("a rule takes no :priority");
    let at: Vec<String> = refused
        .errors
        .iter()
        .map(|e| format!("{}:{}: {}", e.line, e.col, e.what))
        .collect();
    assert_eq!(
        at,
        [
            "4:85: unexpected `:priority`: a keyword this form does not take",
            "5:86: unexpected `:priority`: a keyword this form does not take"
        ],
        "{refused}"
    );
}

// ── Fork vs direct ─────────────────────────────────────────────────

/// **fork-and-direct-saturation-agree.**
///
/// The bug this pins was real and quiet: plan compilation asked the *rule* for
/// its activators, and a rule's activator list came from the KB it was loaded
/// into — the parent — so on a fork every rule whose activator fact is derived
/// at runtime lost its plan, and five `disjunctive-prune` firings plus one
/// cascade simply did not happen. Nothing failed; the fork just knew less.
/// zebra2 is the fixture because its `adjacent-via-fwd` / `disjunctive-prune`
/// activators are exactly that shape.
///
/// The fork here is of an **unsaturated** KB with a fresh saturator, so the
/// case of a fork *resuming* a saturated root's snapshot, where the
/// re-derivation is deliberately skipped, does not apply, and the firing
/// counts are required to match exactly.
#[test]
fn fork_and_direct_saturation_agree() {
    let path = repo_root().join("examples/zebra2.ein");
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    // One arena, so a `FactId` means the same thing in both arms.
    let mut direct = ein_ir::load_file(&mut ast, &mut terms, &path).expect("zebra2 loads");
    let mut parent = ein_ir::load_file(&mut ast, &mut terms, &path).expect("zebra2 loads");
    let mut forked = parent.fork();

    let a = saturate_kb(&ast, &mut terms, &mut direct);
    let b = saturate_kb(&ast, &mut terms, &mut forked);

    assert_eq!(
        a.firings.len(),
        b.firings.len(),
        "firing-count divergence: direct={}, fork={}",
        a.firings.len(),
        b.firings.len()
    );
    assert_eq!(
        counts_by_relation(&direct, &terms),
        counts_by_relation(&forked, &terms),
        "fact-count divergence by relation"
    );
    assert_eq!(
        ein_infer::state_key(&direct),
        ein_infer::state_key(&forked),
        "the two arms reached different states"
    );
    assert!(
        a.firings.len() > 100,
        "only {} firings — zebra2 stopped exercising this",
        a.firings.len()
    );
}

/// **fork-and-direct-agree-at-the-naf-boundary.**
///
/// The fact set is not all a saturation carries: there is a
/// second phase with state of its own — the parked candidates, their watch
/// stamps, and the round counters — and a fork that agreed about the facts
/// while disagreeing about *those* would diverge on the next write, not on this
/// one. The fixture is a `forall`, because a nested `absent` is the one guard
/// shape that can flip fail→pass: its candidates park, get re-judged, and are
/// never retired. The non-vacuity assertions are load-bearing — on a fixture
/// that never reaches the boundary, this test passes while asserting nothing.
#[test]
fn fork_and_direct_agree_at_the_naf_boundary() {
    let mut ast = Ast::new();
    let mut terms = Terms::new();
    let forms = parse(&mut ast, FORALL, Some("<forall>")).expect("parses");
    let mut direct = ein_ir::load(&mut ast, &mut terms, &forms, None).expect("loads");
    let mut parent = ein_ir::load(&mut ast, &mut terms, &forms, None).expect("loads");
    let mut forked = parent.fork();

    let a = saturate_kb(&ast, &mut terms, &mut direct);
    let b = saturate_kb(&ast, &mut terms, &mut forked);
    assert_eq!(a, b, "fork and direct disagree about the boundary");
    assert_eq!(ein_infer::state_key(&direct), ein_infer::state_key(&forked));

    assert!(
        a.rounds > 1,
        "the boundary spoke once — nothing was re-judged"
    );
    assert!(a.admitted > 0, "no candidate was ever admitted");
    assert!(
        a.parked > 0,
        "nothing stayed parked: R2 must remain a standing question"
    );
    let full = terms.syms.get("full").expect("interned");
    let derived: Vec<String> = direct
        .facts_of(full)
        .map(|f| ein_infer::events::sexpr(&terms, f))
        .collect();
    assert_eq!(derived, ["(full R1)"], "the forall itself is wrong");
}

/// **a-runtime-derived-activator-gets-a-plan-on-a-fork.**
///
/// The minimal reproducer of the same bug, and the sharper statement of it: the
/// `target` rule's activator `(target X)` does not exist when saturation
/// starts — `meta-derive` concludes it — so the rule has to be compiled
/// *during* the run, from the KB the run is over. Read the parent's activator
/// map instead and `(done X)` is never derived; nothing else about the fork
/// looks wrong.
#[test]
fn a_runtime_derived_activator_gets_a_plan_on_a_fork() {
    let mut f = load_text(
        "(rule meta-derive ()\n\
         \x20 :match  (trigger ?x)\n\
         \x20 :assert (target ?x)\n\
         \x20 :why    \"{?x} is a trigger, so rule target is switched on for {?x}\"\n\
         \x20)\n\
         (rule target (?x)\n\
         \x20 :match  (trigger ?y)\n\
         \x20 :assert (done ?y)\n\
         \x20 :why    \"{?y} is a trigger, so {?y} is done\"\n\
         \x20)\n\
         (relation trigger T :why \"{?3} is a trigger\")\n(relation done T :why \"{?3} is done\")\n(relation target T :why \"rule target is switched on for {?3}\")\n\
         (trigger X :source \"(1)\")\n",
    );
    let mut forked = f.kb.fork();
    saturate_kb(&f.ast, &mut f.terms, &mut forked);

    let done = f.terms.syms.get("done").expect("interned");
    let facts: Vec<String> = forked
        .facts_of(done)
        .map(|id| ein_infer::events::sexpr(&f.terms, id))
        .collect();
    assert_eq!(
        facts,
        ["(done X)"],
        "the runtime-derived activator (target X) never got a plan on the fork"
    );
}

// ── `:why` references ──────────────────────────────────────────────

/// **why-reference-names-admit-hyphens-and-underscores.**
///
/// `{?some-var}` has to reach the renderer as a *reference*, and two separate
/// things have to admit the hyphen for that: the IR's VAR production
/// (`\?[A-Za-z][A-Za-z0-9_*-]*`) and the binding key the firing records, which
/// is what the substitution looks the name up in. This asserts the half
/// `ein-infer` owns — a hyphenated and an underscored variable bind, and their
/// provenance entries are spelled exactly as the template spells them. If the
/// lexer stopped at the `-`, `?some` and `-var` would not even parse as one
/// token; if the binding were normalised, `{?some-var}` would render as
/// literal text and the trace would silently show template source to a user.
/// The substitution itself lives in `ein-render::why`, which `ein-infer` does
/// not depend on.
#[test]
fn a_why_reference_name_may_carry_hyphens_and_underscores() {
    let mut f = load_text(
        "(relation p T :why \"p holds of {?3}\")\n(relation q T :why \"q holds of {?3}\")\n\
         (rule r () :match (p ?some-var) :assert (q ?some-var)\n\
         \x20 :why \"{?some-var} and {?some_var2}\")\n\
         (p A :source \"(1)\")\n",
    );
    f.saturate();

    let derived = f.fact("q", &["A"]);
    let prov =
        f.kb.primary(derived)
            .expect("derived facts have provenance");
    let bindings =
        ein_infer::firing::rendered_bindings(&f.terms, &f.terms.provs.get(prov).bindings);
    assert_eq!(
        bindings,
        vec![("some-var".to_string(), "A".to_string())],
        "the binding key is not spelled the way the template references it"
    );

    // And the template survived the loader with its references intact.
    let rule = f.sym("r");
    let why =
        f.kb.program()
            .rules
            .get(rule)
            .and_then(|r| r.why)
            .map(|w| f.terms.sym(w).to_string())
            .expect("the rule has a :why");
    assert!(
        why.contains("{?some-var}"),
        "the template was rewritten: {why}"
    );
}

// ── Shared helpers ─────────────────────────────────────────────────

fn counts_by_relation(kb: &Kb, terms: &Terms) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for f in kb.facts() {
        *out.entry(terms.sym(terms.fact(f).0).to_string())
            .or_default() += 1;
    }
    out
}

/// **`zebra2-bad`'s witness count and its union, measured rather than quoted.**
///
/// A number a doc comment quotes has no owner and drifts; this test is the
/// one place the pair is stated, measured.
///
/// The pair is what the argument for `source_frontier_core` rests on — *do not
/// union the frontiers, because when one cause propagates it fans out* — so it
/// is worth a test rather than a date: the claim is that the union is an order
/// of magnitude larger than the smallest single witness, and it stops being an
/// argument if the two ever converge.
///
/// A derivation through a `forall` rests on the facts its universal read
/// (Q-M1e2.15), and `zebra2-bad`'s witnesses are concluded through the
/// stdlib's eliminations, so a single witness's frontier takes them in; the
/// smallest is 1.
#[test]
fn the_injected_contradiction_fans_out_and_the_union_overstates_it() {
    let mut f = load_path("examples/ein-bugs/zebra2-bad.ein");
    f.saturate();
    let witnesses: Vec<FactId> = ein_infer::detect(&f.kb, &f.terms)
        .iter()
        .filter_map(|c| c.witness(&f.terms))
        .collect();
    let budget = ExplanationBudget::default();
    let one =
        |w: FactId| minimal_contradiction_frontier(&f.kb, &f.terms, Some(&[w]), &budget).frontier;
    let union: BTreeSet<FactId> = witnesses.iter().flat_map(|&w| one(w)).collect();
    let smallest = witnesses
        .iter()
        .map(|&w| one(w).len())
        .min()
        .expect("a witness");
    let largest = witnesses
        .iter()
        .map(|&w| one(w).len())
        .max()
        .expect("a witness");
    assert_eq!(
        (witnesses.len(), union.len(), smallest, largest),
        (10, 15, 1, 9),
        "witnesses / union / smallest / largest single frontier"
    );
}
