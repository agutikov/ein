//! The register matcher —
//! [03-design/05-matcher.md](../../../../docs/ein/ein.rs/03-design/05-matcher.md).
//!
//! Variables live in a register file, binding is `regs[r] = v` plus a push
//! onto a **trail**, unification is a `u32` compare, and a match is handed to
//! a callback instead of being materialised — no allocation per bound
//! variable, per candidate fact or per level of the join.
//!
//! ### What must not change
//!
//! The *result sequence*. The matcher's signature is the firing order, and the
//! firing order is the trace, so this module owes three orders exactly:
//!
//! - **matches**, in the order the nested loops produce them — which is why
//!   join reordering is rejected outright ([03-design/05-matcher.md § 6](../../../../docs/ein/ein.rs/03-design/05-matcher.md#6-which-optimisations-are-legal));
//! - **bindings**, in the order the matcher first bound each variable, because
//!   `Provenance.bindings` is in that order and it is printed
//!   in the trace. The trail ([`Env::trail`](crate::Env::trail)) is that order,
//!   by construction;
//! - **premises**, in plan-step order — including through `run_seeded`, whose
//!   contract is that provenance from a semi-naive seed is *identical* to
//!   provenance from a full run. Writing `prems[ordinal]` puts the seeded fact
//!   at its step's position without a splice.
//!
//! ### Recursion, and why the cursor loop is not here
//!
//! An explicit cursor loop over a step index would avoid
//! a frame and a fresh step tuple per level; a recursive walk over a step
//! slice allocates neither — the candidate iterator is a stack value and the
//! step slice is borrowed. So
//! the recursion stays, the allocation claim is tested rather than argued
//! (`tests/match_alloc.rs`), and flattening the loop is left to
//! [03-design/05-matcher.md § 3.1](../../../../docs/ein/ein.rs/03-design/05-matcher.md#31-registers-trail-and-premise-slots) to *measure*
//! rather than assume. The register file, the trail and the callback — the
//! parts that were about the data model — are all here.

use std::ops::ControlFlow;

use ein_core::{FactId, Kb, SlotKey, Symbol, Tag, Terms, Value};
use ein_ir::Ast;

use crate::plan::{
    Disjunct, GuardArgKind, NafGuard, Plan, ProbeSrc, Reg, RelStep, Slot, Span, Step,
};
use crate::predicates::Pred;

/// One match, handed to the caller's callback.
///
/// Borrowed, not owned: the saturator's `enqueue_binding` runs *inside* the
/// callback, so a match that turns out to be a duplicate costs nothing beyond
/// the key hash.
pub struct Match<'a> {
    pub plan: &'a Plan,
    /// Which `(or …)` branch produced this — the index into `plan.disjuncts`.
    pub disjunct: usize,
    regs: &'a [Value],
    trail: &'a [Reg],
    premises: &'a [FactId],
}

impl<'a> Match<'a> {
    /// The bound variables **in bind order** — the order a firing's bindings
    /// are recorded in and the trace prints. Seed bindings come first, because
    /// the activator binding is pushed onto the trail before any step runs.
    pub fn bindings(&self) -> impl Iterator<Item = (Symbol, Value)> + '_ {
        self.trail
            .iter()
            .map(|&r| (self.plan.reg_names[r as usize], self.regs[r as usize]))
    }

    /// The facts the `Scan` / `Join` steps consumed, in step order.
    pub fn premises(&self) -> &'a [FactId] {
        self.premises
    }

    /// This disjunct's lifted `(absent …)` guards. Pairing them with the match
    /// is structural: a caller cannot see a match without seeing which guards
    /// must hold for it.
    pub fn guards(&self) -> &'a [NafGuard] {
        self.plan.guards(self.plan.disjuncts[self.disjunct].guards)
    }

    pub fn value(&self, reg: Reg) -> Value {
        self.regs[reg as usize]
    }

    pub fn regs(&self) -> &'a [Value] {
        self.regs
    }

    /// The bound registers, in bind order — the raw form of
    /// [`Match::bindings`], for a caller that snapshots rather than renders.
    pub fn trail(&self) -> &'a [Reg] {
        self.trail
    }
}

/// What a callback returns: `Break` stops the enumeration.
pub type Emit<'c> = &'c mut dyn FnMut(&Match<'_>) -> ControlFlow<()>;

/// Everything a walk reads and never writes. Bundled because it is constant
/// for the whole enumeration and threading four references through six
/// signatures says nothing the name does not.
#[derive(Clone, Copy)]
struct Ctx<'a> {
    kb: &'a Kb,
    terms: &'a Terms,
    ast: &'a Ast,
    plan: &'a Plan,
}

/// Where a walk is: the step sequence, the step, the premise slot, and which
/// step (if any) a semi-naive seed already bound.
#[derive(Clone, Copy)]
struct Walk {
    steps: Span,
    i: usize,
    ordinal: usize,
    skip: Option<usize>,
}

impl Walk {
    fn at(self, i: usize, ordinal: usize) -> Walk {
        Walk { i, ordinal, ..self }
    }

    /// A nested `(absent …)` query: its own step sequence, no seed, and the
    /// enclosing walk's premise slot — see [`crate::plan::Disjunct::n_slots`].
    fn nested(self, steps: Span) -> Walk {
        Walk {
            steps,
            i: 0,
            ordinal: self.ordinal,
            skip: None,
        }
    }
}

/// The register file, trail and premise slots — reused across runs.
///
/// One allocation apiece, grown to fit the widest plan the caller has run and
/// never shrunk, so the inner loop's only writes are indexed stores.
/// The widest premise the ground fast path resolves on the stack. Every
/// relation in the corpus is far inside it; a wider one takes the scan.
const GROUND_ARITY: usize = 8;

/// What [`Matcher::ground_args`] found: one exact tuple, a tuple that cannot
/// exist, or a premise still open to search.
enum GroundArgs {
    Closed([Value; GROUND_ARITY], usize),
    Absent,
    Open,
}

#[derive(Default, Debug)]
pub struct Matcher {
    regs: Vec<Value>,
    trail: Vec<Reg>,
    prems: Vec<FactId>,
    /// What the emit path reports, set by whichever entry point is running.
    n_premises: usize,
    disjunct: usize,
    /// Is the walk inside a guard sub-plan? Instrumentation only — it splits
    /// [`ein_core::Counters::scan_bucket_guard`] and its three siblings off
    /// the whole-run totals, so "does the boundary reach the index" is a
    /// measured question rather than an argued one.
    in_guard: bool,
    /// What [`Matcher::universal_support`] collects while it walks: the facts
    /// each holding nested `(absent …)` of the guard matched, `None` on every
    /// other walk.
    support: Option<Vec<FactId>>,
    /// How many nested `(absent …)` the walk is inside, so a universal's own
    /// body is read and not what a deeper one matched.
    absent_depth: u32,
    /// The premise ordinal the last completed walk reached: where a nested
    /// query's matched facts end in [`Matcher::prems`].
    last_ordinal: usize,
    /// Test-only: take every candidate from the relation's whole extent, as
    /// if no probe existed. The narrowing's whole claim is that this changes
    /// nothing observable, and `narrowing_never_changes_the_match_sequence`
    /// is that claim run against randomised insertion orders.
    #[cfg(test)]
    no_probe: bool,
}

impl Matcher {
    pub fn new() -> Matcher {
        Matcher::default()
    }

    // ── Entry points ───────────────────────────────────────────────

    /// Every match of every disjunct, seeds merged in.
    ///
    /// A rule whose `:match` is a top-level `(or …)` carries its extra
    /// disjuncts in the same plan, and each runs from a fresh seed, so every
    /// caller sees all of them without any rule-split.
    pub fn run(&mut self, kb: &Kb, terms: &Terms, ast: &Ast, plan: &Plan, f: Emit<'_>) {
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        for i in 0..plan.disjuncts.len() {
            if self.run_disjunct(c, i, None, f).is_break() {
                return;
            }
        }
    }

    /// Every match of one disjunct — the unit `run_guarded`'s callers pair
    /// with that disjunct's guards.
    pub fn run_one(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        disjunct: usize,
        f: Emit<'_>,
    ) {
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        let _ = self.run_disjunct(c, disjunct, None, f);
    }

    /// Identical to [`Matcher::run`], and the callback can read
    /// [`Match::guards`]. Kept as a named entry point because the distinction
    /// is the *caller's* contract, not the matcher's.
    pub fn run_guarded(&mut self, kb: &Kb, terms: &Terms, ast: &Ast, plan: &Plan, f: Emit<'_>) {
        self.run(kb, terms, ast, plan, f)
    }

    /// The semi-naive delta match.
    ///
    /// Every match in which the newly-derived `fact` plays a *positive*
    /// premise. For each top-level `Scan`/`Join` on the fact's relation, that
    /// step is bound to the fact and the **remaining** steps run — seeding at
    /// *each* such step, since the fact may play either role in
    /// `(R ?a ?b) ∧ (R ?b ?c)`.
    ///
    /// The caller restricts this to plans where the relation is a positive
    /// premise; a plan that reads it only inside a guard must full-`run`,
    /// because seeding cannot observe an absent flipping.
    pub fn run_seeded(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        fact: FactId,
        f: Emit<'_>,
    ) {
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        let rel = terms.facts.rel(fact);
        for i in 0..plan.disjuncts.len() {
            let d = plan.disjuncts[i];
            for (at, step) in plan.steps(d.steps).iter().enumerate() {
                let Step::Rel(r) = step else { continue };
                if r.rel != rel {
                    continue;
                }
                if self.run_disjunct(c, i, Some((at, fact)), f).is_break() {
                    return;
                }
            }
        }
    }

    /// The one match of a plan whose match is a pair and nothing else
    /// ([`crate::contradiction::PairShape`]) over `premises`, in step order,
    /// which the caller found held by a probe: the match
    /// [`Matcher::run_seeded`] emits for either of them, with no walk. The
    /// registers are the seed's, then the held fact's variables, bound in
    /// slot order from it, which is the order unifying either premise binds
    /// them in; the premises are in step order. `held` is the held fact's
    /// step.
    pub fn run_pair(
        &mut self,
        terms: &Terms,
        plan: &Plan,
        held: usize,
        premises: [FactId; 2],
        f: Emit<'_>,
    ) {
        let d: Disjunct = plan.disjuncts[0];
        self.reset(plan.n_regs, d.n_slots as usize, d.n_premises as usize, 0);
        for (r, (_, value)) in plan.seed.iter().enumerate() {
            self.regs[r] = *value;
            self.trail.push(r as Reg);
        }
        let Step::Rel(step) = plan.steps(d.steps)[held] else {
            unreachable!("a pair's held fact is a relation step")
        };
        let bound = self.unify(terms, plan, step.slots, terms.facts.args(premises[held]));
        debug_assert!(
            bound,
            "the held fact is of the pattern's relation and count"
        );
        self.prems[..2].copy_from_slice(&premises);
        let m = Match {
            plan,
            disjunct: 0,
            regs: &self.regs,
            trail: &self.trail,
            premises: &self.prems[..self.n_premises],
        };
        let _ = f(&m);
    }

    /// [`Matcher::run_seeded`] for a guarded caller — see
    /// [`Matcher::run_guarded`].
    pub fn run_seeded_guarded(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        fact: FactId,
        f: Emit<'_>,
    ) {
        self.run_seeded(kb, terms, ast, plan, fact, f)
    }

    /// The boundary's `holds` query.
    ///
    /// Runs a guard's sub-plan in **its own** register space, seeded from the
    /// parent's registers through the guard's scope projection. Returns `true`
    /// iff some match exists, which is all `holds` asks.
    pub fn holds(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        guard: &NafGuard,
        parent: &[Value],
    ) -> bool {
        let mut found = false;
        self.reset(guard.n_regs, guard.n_slots as usize, 0, 0);
        // `world.project(bindings, scope)`, resolved at compile time to
        // register pairs. Projected registers are deliberately **not** trailed:
        // the trail is the bind order provenance reads, a guard produces no
        // provenance, and an untrailed register cannot be unwound by mistake.
        for (r, from) in guard.scope_of.iter().enumerate() {
            if let Some(p) = from {
                self.regs[r] = parent[*p as usize];
            }
        }
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        let w = Walk {
            steps: guard.sub,
            i: 0,
            ordinal: 0,
            skip: None,
        };
        self.in_guard = true;
        let _ = self.walk(c, w, &mut |_| {
            found = true;
            ControlFlow::Break(())
        });
        self.in_guard = false;
        found
    }

    /// What a top-level guard that **holds** rests on, where its sub-plan
    /// reads a nested `(absent …)`: `(absent (and G (absent B)))`, a
    /// `forall`'s shape. For each match of the steps around the nested query,
    /// the facts its body `B` matched, which exist because the guard holds:
    /// in the order the walk found them, each once. Empty for a guard with no
    /// nested query, which rests on an absence and on no fact.
    ///
    /// The saturator records these (Q-M1e2.15) on the
    /// firing ([`ein_core::Prov::universal`]), and the core search folds each
    /// in. The walk is [`Matcher::holds`]', run to the end instead of to the
    /// first match, with the nested query's matched facts read off the
    /// premise slots it wrote.
    #[allow(clippy::too_many_arguments)]
    pub fn universal_support(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        guard: &NafGuard,
        parent: &[Value],
    ) -> Vec<FactId> {
        self.reset(guard.n_regs, guard.n_slots as usize, 0, 0);
        // The scope projection, as `holds` does it.
        for (r, from) in guard.scope_of.iter().enumerate() {
            if let Some(p) = from {
                self.regs[r] = parent[*p as usize];
            }
        }
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        let w = Walk {
            steps: guard.sub,
            i: 0,
            ordinal: 0,
            skip: None,
        };
        self.in_guard = true;
        self.support = Some(Vec::new());
        self.absent_depth = 0;
        let _ = self.walk(c, w, &mut |_| ControlFlow::Continue(()));
        self.in_guard = false;
        let found = self.support.take().unwrap_or_default();
        let mut seen: rustc_hash::FxHashSet<FactId> = rustc_hash::FxHashSet::default();
        found.into_iter().filter(|f| seen.insert(*f)).collect()
    }

    /// A guard's sub-plan with one step **removed** — the obligation rung's
    /// candidate scan ([the facts that would pay a debt]).
    ///
    /// [`Matcher::holds`] asks whether the guard has a match. This asks what
    /// it would take to give it one: the witness step is *skipped* rather than
    /// unified, so the walk enumerates the rest of the sub-plan — the domain
    /// scan — and the caller reads the witness's slots off the register file.
    /// Those are the facts the obligation is owed, `{b : G(b)}` with the
    /// witness step's own slots resolved against each `b`.
    ///
    /// Skipping is not the same as satisfying: the step contributes no
    /// bindings, so a slot of it that no other step binds stays unbound and
    /// the caller yields no candidate for that match. The stdlib shapes bind
    /// every witness slot from the scan or from the parent, which is what
    /// [`ein_ir`]'s load-time projection check guarantees.
    ///
    /// [the facts that would pay a debt]: ../../../../docs/ein/reasoning/02-kb-evolution/04-hypothesis-generation.md#41-an-instance-and-the-facts-that-would-pay-it
    #[allow(clippy::too_many_arguments)]
    pub fn scan_without(
        &mut self,
        kb: &Kb,
        terms: &Terms,
        ast: &Ast,
        plan: &Plan,
        guard: &NafGuard,
        parent: &[Value],
        at: usize,
        f: &mut dyn FnMut(&[Value]) -> ControlFlow<()>,
    ) {
        self.reset(guard.n_regs, guard.n_slots as usize, 0, 0);
        // The scope projection, exactly as `holds` does it and untrailed for
        // the same reason: a guard produces no provenance.
        for (r, from) in guard.scope_of.iter().enumerate() {
            if let Some(p) = from {
                self.regs[r] = parent[*p as usize];
            }
        }
        let c = Ctx {
            kb,
            terms,
            ast,
            plan,
        };
        let w = Walk {
            steps: guard.sub,
            i: 0,
            ordinal: 0,
            skip: Some(at),
        };
        self.in_guard = true;
        let _ = self.walk(c, w, &mut |m| f(m.regs()));
        self.in_guard = false;
    }

    // ── The driver ─────────────────────────────────────────────────

    fn run_disjunct(
        &mut self,
        c: Ctx<'_>,
        index: usize,
        seed_at: Option<(usize, FactId)>,
        f: Emit<'_>,
    ) -> ControlFlow<()> {
        let (terms, plan) = (c.terms, c.plan);
        let d: Disjunct = plan.disjuncts[index];
        self.reset(
            plan.n_regs,
            d.n_slots as usize,
            d.n_premises as usize,
            index,
        );
        // The plan's seed bindings, inserted first, so they are the first
        // entries of every firing's bindings this plan produces.
        for (r, (_, value)) in plan.seed.iter().enumerate() {
            self.regs[r] = *value;
            self.trail.push(r as Reg);
        }
        let skip = match seed_at {
            None => None,
            Some((at, fact)) => {
                let Step::Rel(step) = plan.steps(d.steps)[at] else {
                    return ControlFlow::Continue(());
                };
                let mark = self.trail.len();
                let args = terms.facts.args(fact);
                if !self.unify(terms, plan, step.slots, args) {
                    // The one new fact does not fit that premise: no match.
                    self.unwind(mark);
                    return ControlFlow::Continue(());
                }
                // `prem_pos` — the seeded fact sits at *its* step's position,
                // so provenance from a seed reads identically to provenance
                // from a full run.
                self.prems[rel_ordinal(plan, d.steps, at)] = fact;
                Some(at)
            }
        };
        self.walk(
            c,
            Walk {
                steps: d.steps,
                i: 0,
                ordinal: 0,
                skip,
            },
            f,
        )
    }

    /// Walk `steps` from index `i`, with `ordinal` premise slots already
    /// written. `skip` is the seeded step, which is bound before the walk and
    /// still counts towards the ordinal.
    fn walk(&mut self, c: Ctx<'_>, w: Walk, f: Emit<'_>) -> ControlFlow<()> {
        ein_core::counters::bump(|c| c.walk += 1);
        let plan = c.plan;
        let (steps, i, ordinal, skip) = (w.steps, w.i, w.ordinal, w.skip);
        if i == steps.len() {
            self.last_ordinal = ordinal;
            let m = Match {
                plan,
                disjunct: self.disjunct,
                regs: &self.regs,
                trail: &self.trail,
                premises: &self.prems[..self.n_premises],
            };
            return f(&m);
        }
        if skip == Some(i) {
            return self.walk(c, w.at(i + 1, ordinal + 1), f);
        }
        match plan.steps(steps)[i] {
            Step::Rel(step) => self.rel_step(c, w, step, f),
            Step::Guard { pred, args } => self.guard(c, w.at(i + 1, ordinal), pred, args, f),
            Step::Absent { sub } => {
                // Negation as failure *inside a negative query* — a `forall`'s
                // `(absent (and G (absent B)))`. It runs in this same binding
                // environment and its own bindings do not escape, which the
                // trail mark enforces.
                let mark = self.trail.len();
                let mut any = false;
                self.absent_depth += 1;
                let _ = self.walk(c, w.nested(sub), &mut |_| {
                    any = true;
                    ControlFlow::Break(())
                });
                self.absent_depth -= 1;
                // [`Matcher::universal_support`]: the body matched, so the
                // facts it matched are what this domain value rests on.
                if any && self.absent_depth == 0 {
                    let (from, to) = (w.ordinal, self.last_ordinal);
                    if let Some(support) = self.support.as_mut() {
                        support.extend_from_slice(&self.prems[from..to]);
                    }
                }
                self.unwind(mark);
                if any {
                    ControlFlow::Continue(())
                } else {
                    self.walk(c, w.at(i + 1, ordinal), f)
                }
            }
        }
    }

    fn rel_step(&mut self, c: Ctx<'_>, w: Walk, step: RelStep, f: Emit<'_>) -> ControlFlow<()> {
        let plan = c.plan;
        // A premise every one of whose slots is already bound is not a search.
        // It asks whether **one** proposition is in the KB, and the fact store
        // interns propositions, so at most one fact can answer it and the
        // store can name that fact in a hash lookup. The scan below reaches
        // the same answer by fetching the whole participation bucket and
        // unifying every fact in it — 9.96 facts per guard premise on
        // `zebra -e`, of which 71.8 % of premises are ground
        // ([03-design/05-matcher.md § 5.1](../../../../docs/ein/ein.rs/03-design/05-matcher.md#51-a-ground-premise-one-lookup)).
        //
        // Identical by construction, not by test: the pattern denotes one
        // value tuple, `unify` accepts a fact iff its arguments *are* that
        // tuple, and no two facts share one. So the candidate sequence is the
        // same one-or-none sequence, with the same `FactId` in `prems`.
        #[cfg(test)]
        let ground = if self.no_probe {
            GroundArgs::Open
        } else {
            self.ground_args(c, plan, step.slots)
        };
        #[cfg(not(test))]
        let ground = self.ground_args(c, plan, step.slots);
        match ground {
            GroundArgs::Closed(args, n) => {
                let g = self.in_guard as u64;
                ein_core::counters::bump(|c| {
                    c.scan_ground += 1;
                    c.scan_ground_guard += g;
                });
                let hit = c
                    .terms
                    .facts
                    .probe(step.rel, &args[..n])
                    .filter(|&id| c.kb.contains(id));
                return match hit {
                    Some(fact) => {
                        ein_core::counters::bump(|c| {
                            c.candidates += 1;
                            c.cand_ground += 1;
                        });
                        self.prems[w.ordinal] = fact;
                        self.walk(c, w.at(w.i + 1, w.ordinal + 1), f)
                    }
                    None => ControlFlow::Continue(()),
                };
            }
            // A nested pattern naming a proposition nobody ever interned:
            // no fact holds it as an argument, so nothing can match.
            GroundArgs::Absent => {
                let g = self.in_guard as u64;
                ein_core::counters::bump(|c| {
                    c.scan_ground += 1;
                    c.scan_ground_guard += g;
                });
                return ControlFlow::Continue(());
            }
            GroundArgs::Open => {}
        }
        let key = self.probe(c.terms, plan, step);
        let g = self.in_guard as u64;
        match key {
            Some(key) => {
                ein_core::counters::bump(|c| {
                    c.scan_bucket += 1;
                    c.scan_bucket_guard += g;
                });
                for fact in c.kb.facts_with(key) {
                    ein_core::counters::bump(|c| {
                        c.cand_bucket += 1;
                        c.cand_bucket_guard += g;
                    });
                    self.try_candidate(c, w, step, fact, f)?
                }
            }
            None => {
                ein_core::counters::bump(|c| {
                    c.scan_extent += 1;
                    c.scan_extent_guard += g;
                });
                for fact in c.kb.facts_of(step.rel) {
                    ein_core::counters::bump(|c| {
                        c.cand_extent += 1;
                        c.cand_extent_guard += g;
                    });
                    self.try_candidate(c, w, step, fact, f)?
                }
            }
        }
        ControlFlow::Continue(())
    }

    fn try_candidate(
        &mut self,
        c: Ctx<'_>,
        w: Walk,
        step: RelStep,
        fact: FactId,
        f: Emit<'_>,
    ) -> ControlFlow<()> {
        ein_core::counters::bump(|c| c.candidates += 1);
        let (terms, plan) = (c.terms, c.plan);
        let mark = self.trail.len();
        // **Every** slot is re-checked, even the one the probe narrowed on.
        // That re-check is what makes the narrowing behaviour-preserving
        // rather than merely equivalent-if-the-index-agrees; dropping it is an
        // optimisation to measure before taking, not to assume
        // ([03-design/05-matcher.md § 6](../../../../docs/ein/ein.rs/03-design/05-matcher.md#6-which-optimisations-are-legal)).
        let ok = self.unify(terms, plan, step.slots, terms.facts.args(fact));
        let out = if ok {
            self.prems[w.ordinal] = fact;
            self.walk(c, w.at(w.i + 1, w.ordinal + 1), f)
        } else {
            ControlFlow::Continue(())
        };
        self.unwind(mark);
        out
    }

    // ── Unification ────────────────────────────────────────────────

    fn unify(&mut self, terms: &Terms, plan: &Plan, slots: Span, args: &[Value]) -> bool {
        ein_core::counters::bump(|c| c.unify += 1);
        // Both sides as slices, then one zip: on an exhaustive `zebra` a call
        // compares about one slot, so what this loop costs is its prologue
        // and its bounds checks, not its compares.
        let slots = &plan.slots[slots.range()];
        if slots.len() != args.len() {
            return false;
        }
        for (&slot, &arg) in slots.iter().zip(args) {
            if !self.unify_slot(terms, plan, slot, arg) {
                return false;
            }
        }
        true
    }

    fn unify_slot(&mut self, terms: &Terms, plan: &Plan, slot: Slot, arg: Value) -> bool {
        ein_core::counters::bump(|c| c.unify_slot += 1);
        match slot {
            Slot::Const(v) => v == arg,
            Slot::Reg(r) => {
                let cur = self.regs[r as usize];
                if cur.is_unbound() {
                    self.regs[r as usize] = arg;
                    self.trail.push(r);
                    true
                } else {
                    cur == arg
                }
            }
            Slot::Nested { rel, slots } => match arg.as_fact() {
                None => false,
                Some(id) => {
                    // One row read, then the relation, and the arguments only
                    // if it matched: most of an exhaustive `zebra2`'s
                    // candidates die on this comparison and never
                    // look at the arguments, while an exhaustive `zebra`'s
                    // almost all pass it and want them immediately. Reading
                    // the row once serves both; either half alone loses one of
                    // the two puzzles.
                    let row = terms.facts.row(id);
                    if row.rel != rel {
                        ein_core::counters::bump(|c| c.nested_rel_reject += 1);
                        return false;
                    }
                    ein_core::counters::bump(|c| c.nested_rel_hit += 1);
                    self.unify(terms, plan, slots, terms.facts.args_of(row))
                }
            },
            // An IR node compared to a name or a `Fact`: no IR node is equal
            // to either.
            Slot::Opaque(_) => false,
        }
    }

    // ── Guards ─────────────────────────────────────────────────────

    /// An `eq` / `neq` guard: a relation whose facts are computed, never
    /// stored (Q-M1e2.26).
    ///
    /// With both sides bound it is a test. A side that is a variable nothing
    /// bound is **bound by the guard**, as a relation premise binds it:
    ///
    /// - `eq` binds it to the other side's value, and with both sides free
    ///   gives every name of the program paired with itself;
    /// - `neq` gives every name of the program but the other side's value, and
    ///   with both sides free every ordered pair of two different names.
    ///
    /// "The program's names" is [`crate::predicates::domain`]. The compiler
    /// puts a guard after the relation premise that binds its variable, where
    /// one does ([`crate::compile`]'s `Seq`), so a variable is free here only
    /// where nothing in the conjunction binds it. It is never a null: a null
    /// equal to another unbound one and to nothing else would pass
    /// `(eq ?a ?b)` on two unbound variables, hold `(neq w ?y)` with nothing
    /// bound, and never hold `(eq w ?y)`.
    fn guard(
        &mut self,
        c: Ctx<'_>,
        next: Walk,
        pred: Pred,
        args: Span,
        f: Emit<'_>,
    ) -> ControlFlow<()> {
        let plan = c.plan;
        let args = plan.guard_args(args);
        // **Unreachable by construction** — `Compiler::premise` refuses any
        // arity but [`Pred::arity`] before a `Step::Guard` is ever pushed, so
        // this span is exactly two wide. Kept as a `debug_assert!` rather than
        // deleted, because it is a claim about the compiler and not a check on
        // the program, which the compiler makes before any match runs.
        debug_assert_eq!(
            args.len(),
            pred.arity(),
            "`{}` reached the matcher at arity {}; the compiler must have refused it",
            pred.as_str(),
            args.len()
        );
        let side = |m: &Matcher, g: &crate::plan::GuardArg| -> Result<Value, Reg> {
            match g.kind {
                GuardArgKind::Const(v) => Ok(v),
                GuardArgKind::Reg(r) => {
                    let v = m.regs[r as usize];
                    if v.is_unbound() { Err(r) } else { Ok(v) }
                }
            }
        };
        let eq = pred == Pred::Eq;
        // One per value the guard is decided for; a free side ranged over
        // the program's names adds one per name, below.
        ein_core::counters::bump(|c| c.predicate_value += 1);
        match (side(self, &args[0]), side(self, &args[1])) {
            (Ok(x), Ok(y)) => {
                if (x == y) == eq {
                    self.walk(c, next, f)
                } else {
                    ControlFlow::Continue(())
                }
            }
            (Err(r), Ok(v)) | (Ok(v), Err(r)) => {
                if eq {
                    return self.bind_and_walk(c, next, &[r], v, f);
                }
                let domain = crate::predicates::domain(c.kb, c.terms, c.ast);
                ein_core::counters::bump(|c| c.predicate_value += domain.len() as u64);
                for &d in domain {
                    if d != v {
                        self.bind_and_walk(c, next, &[r], d, f)?;
                    }
                }
                ControlFlow::Continue(())
            }
            (Err(r), Err(q)) => {
                let domain = crate::predicates::domain(c.kb, c.terms, c.ast);
                ein_core::counters::bump(|c| c.predicate_value += domain.len() as u64);
                if eq || r == q {
                    // `(neq ?x ?x)` holds of no value.
                    if !eq {
                        return ControlFlow::Continue(());
                    }
                    for &d in domain {
                        self.bind_and_walk(c, next, &[r, q], d, f)?;
                    }
                    return ControlFlow::Continue(());
                }
                for &d in domain {
                    let mark = self.trail.len();
                    self.bind(r, d);
                    for &e in domain {
                        if e != d {
                            self.bind_and_walk(c, next, &[q], e, f)?;
                        }
                    }
                    self.unwind(mark);
                }
                ControlFlow::Continue(())
            }
        }
    }

    /// Bind every register of `regs` to `v`, walk on, and unbind them.
    fn bind_and_walk(
        &mut self,
        c: Ctx<'_>,
        next: Walk,
        regs: &[Reg],
        v: Value,
        f: Emit<'_>,
    ) -> ControlFlow<()> {
        let mark = self.trail.len();
        for &r in regs {
            if self.regs[r as usize].is_unbound() {
                self.bind(r, v);
            }
        }
        let out = self.walk(c, next, f);
        self.unwind(mark);
        out
    }

    /// One binding, on the trail as a relation premise's is.
    fn bind(&mut self, r: Reg, v: Value) {
        self.regs[r as usize] = v;
        self.trail.push(r);
    }

    // ── Candidates ─────────────────────────────────────────────────

    /// The participation-index bucket this step narrows on, or `None` for the
    /// full extent — [`crate::plan::Probe`].
    /// Resolve a premise's slots to the one argument tuple they denote, if
    /// they denote one — the test [`Matcher::rel_step`]'s fast path rests on.
    fn ground_args(&self, c: Ctx<'_>, plan: &Plan, slots: Span) -> GroundArgs {
        let ss = plan.slots(slots);
        if ss.is_empty() || ss.len() > GROUND_ARITY {
            return GroundArgs::Open;
        }
        let mut out = [Value::UNBOUND; GROUND_ARITY];
        for (i, &slot) in ss.iter().enumerate() {
            out[i] = match slot {
                Slot::Const(v) => v,
                Slot::Reg(r) => {
                    let v = self.regs[r as usize];
                    if v.is_unbound() {
                        return GroundArgs::Open;
                    }
                    v
                }
                Slot::Nested { rel, slots } => match self.ground_args(c, plan, slots) {
                    GroundArgs::Closed(inner, n) => match c.terms.facts.probe(rel, &inner[..n]) {
                        Some(id) => Value::fact(id),
                        None => return GroundArgs::Absent,
                    },
                    GroundArgs::Absent => return GroundArgs::Absent,
                    GroundArgs::Open => return GroundArgs::Open,
                },
                // Never unifies with anything, so it is not "ground" in any
                // useful sense — leave it to the scan, which will reject every
                // candidate exactly as it does today.
                Slot::Opaque(_) => return GroundArgs::Open,
            };
        }
        GroundArgs::Closed(out, ss.len())
    }

    fn probe(&self, terms: &Terms, plan: &Plan, step: RelStep) -> Option<SlotKey> {
        let key = self.probe_key(plan, step);
        debug_assert_eq!(
            key,
            candidates_scan(plan, terms, &self.regs, step),
            "the compiled probe list disagrees with a live `_candidates` scan"
        );
        // The differential harness (`narrowing_never_changes_the_match_sequence`
        // below) runs the same plans with the
        // narrowing off, and "off" has to mean *only* off: the mirror above
        // is checked either way.
        #[cfg(test)]
        if self.no_probe {
            return None;
        }
        key
    }

    fn probe_key(&self, plan: &Plan, step: RelStep) -> Option<SlotKey> {
        for p in plan.probes(step.probe) {
            let value = match p.src {
                ProbeSrc::Const(v) => v,
                ProbeSrc::Reg(r) => {
                    let v = self.regs[r as usize];
                    // Unbound: nothing to key on yet. A nested fact: the index
                    // does not hold one, so the scan moves on.
                    if v.is_unbound() || v.tag() == Tag::Fact {
                        continue;
                    }
                    v
                }
            };
            return Some(SlotKey {
                rel: step.rel,
                slot: p.slot,
                inner: p.inner,
                value,
            });
        }
        None
    }

    // ── Register file ──────────────────────────────────────────────

    fn reset(&mut self, n_regs: u16, n_slots: usize, n_premises: usize, disjunct: usize) {
        // Every entry point — `run_disjunct`, `holds` — comes
        // through here exactly once, which is why `plan_run` is counted here
        // rather than at each public function, every one of which would need it.
        ein_core::counters::bump(|c| c.plan_run += 1);
        self.n_premises = n_premises;
        self.disjunct = disjunct;
        let n = n_regs as usize;
        if self.regs.len() < n {
            self.regs.resize(n, Value::UNBOUND);
        }
        self.regs[..n].fill(Value::UNBOUND);
        self.trail.clear();
        self.trail.reserve(n);
        // Written before read at every position the emit path looks at, so the
        // filler value is arbitrary; it exists to make the vector indexable.
        self.prems.clear();
        self.prems.resize(n_slots.max(1), FactId(0));
    }

    fn unwind(&mut self, mark: usize) {
        while self.trail.len() > mark {
            let r = self.trail.pop().expect("above the mark");
            self.regs[r as usize] = Value::UNBOUND;
        }
    }
}

/// The premise-slot index of the `Rel` step at `at` — the count of `Rel` steps
/// before it: the seeded fact's `prem_pos`.
fn rel_ordinal(plan: &Plan, steps: Span, at: usize) -> usize {
    plan.steps(steps)[..at]
        .iter()
        .filter(|s| matches!(s, Step::Rel(_)))
        .count()
}

/// `match._candidates`, evaluated from the raw slots — the reference the
/// compiled probe list is checked against in debug builds.
///
/// A value keys a bucket where it is a name: the index holds no fact as a
/// value of its own, so a bound register or a constant holding one keys
/// nothing, and a constant fact at the premise's top level, a parameter its
/// activator bound to a fact, is read as the nested pattern that spells it.
fn candidates_scan(plan: &Plan, terms: &Terms, regs: &[Value], step: RelStep) -> Option<SlotKey> {
    // Unbound: nothing to key on. A fact: the index does not hold one as a
    // value of its own.
    let name = |v: Value| (!v.is_unbound() && v.tag() != Tag::Fact).then_some(v);
    let usable = |slot: &Slot| -> Option<Value> {
        match *slot {
            Slot::Const(v) => name(v),
            Slot::Reg(r) => name(regs[r as usize]),
            Slot::Nested { .. } | Slot::Opaque(_) => None,
        }
    };
    let mut relation: Option<SlotKey> = None;
    for (slot, i) in plan.slots(step.slots).iter().zip(0u16..) {
        if let Slot::Const(v) = *slot
            && let Some(id) = v.as_fact()
        {
            let (of, args) = terms.facts.get(id);
            relation.get_or_insert(SlotKey::relation(step.rel, i, of));
            for (&deep, j) in args.iter().zip(0u16..) {
                if !SlotKey::keys_inner(j as usize) {
                    break;
                }
                if let Some(value) = name(deep) {
                    return Some(SlotKey {
                        rel: step.rel,
                        slot: i,
                        inner: j,
                        value,
                    });
                }
            }
            continue;
        }
        if let Slot::Nested { rel, slots } = *slot {
            relation.get_or_insert(SlotKey::relation(step.rel, i, rel));
            // The second level, in the same left-to-right order the
            // compiled list is built in.
            for (deep, j) in plan.slots(slots).iter().zip(0u16..) {
                if !SlotKey::keys_inner(j as usize) {
                    break;
                }
                if let Some(value) = usable(deep) {
                    return Some(SlotKey {
                        rel: step.rel,
                        slot: i,
                        inner: j,
                        value,
                    });
                }
            }
            continue;
        }
        if let Some(value) = usable(slot) {
            return Some(SlotKey::direct(step.rel, i, value));
        }
    }
    // No argument known: the relation of the first nested fact, which the
    // index keys as well.
    relation
}

#[cfg(test)]
mod tests {
    use super::*;
    use ein_core::Kb;
    use ein_ir::{from_ir::load, parse};

    /// Every rule of a source, compiled — the differential harness runs all of
    /// them rather than the first.
    fn setup_all(src: &str) -> (Ast, Terms, Kb, Vec<Plan>) {
        let mut ast = Ast::new();
        let mut terms = Terms::new();
        let forms = parse(&mut ast, src, Some("<test>")).expect("parses");
        let kb = load(&mut ast, &mut terms, &forms, None).expect("loads");
        let rules: Vec<_> = kb.program().rules.values().cloned().collect();
        let plans = rules
            .iter()
            .map(|r| crate::compile_rule(&ast, &mut terms, r, None).expect("compiles"))
            .collect();
        (ast, terms, kb, plans)
    }

    /// The emitted match sequence of every plan, rendered — bindings in bind
    /// order and premises in step order, which together are what provenance
    /// and the trace are built from.
    ///
    /// `later` is added through the *incremental* index (`index_fact`), which
    /// is the path a fork writes through; the source's own facts go through
    /// the batch one (`rebuild_layer`). Both have to key the same things.
    fn match_sequence(src: &str, later: &[(&str, &str, &str)], no_probe: bool) -> Vec<String> {
        let (ast, mut terms, mut kb, plans) = setup_all(src);
        for (kind, x, y) in later {
            let a = terms.value_text(x).expect("room");
            let b = terms.value_text(y).expect("room");
            let likes = terms.intern_text("likes").expect("room");
            let (rel, args) = match *kind {
                "pal" => (terms.intern_text("pal").expect("room"), vec![a, b]),
                "notpal" => {
                    let pal = terms.intern_text("pal").expect("room");
                    let inner = terms.value_fact(pal, &[a, b]).expect("room");
                    (terms.kernel.not, vec![inner])
                }
                _ => {
                    let inner = terms.value_fact(likes, &[a, b]).expect("room");
                    (terms.kernel.not, vec![inner])
                }
            };
            kb.add_and_index_fact(&mut terms, rel, &args, None)
                .expect("room");
        }
        let (terms, kb) = (terms, kb);
        let mut matcher = Matcher::new();
        matcher.no_probe = no_probe;
        let mut out: Vec<String> = Vec::new();
        for plan in &plans {
            matcher.run(&kb, &terms, &ast, plan, &mut |m| {
                let binds: Vec<String> = m
                    .bindings()
                    .map(|(n, v)| format!("{}={}", terms.sym(n), terms.display(v)))
                    .collect();
                out.push(format!(
                    "{} [{}] {:?}",
                    terms.sym(plan.rule),
                    binds.join(" "),
                    m.premises()
                ));
                ControlFlow::Continue(())
            });
        }
        out
    }

    /// The narrowing argument, executed rather than argued.
    ///
    /// A probe replaces "every fact of the relation" with "every fact in a
    /// bucket", and that is sound iff two things hold: the bucket **contains
    /// every fact that would have unified** (the index keys exactly what the
    /// probe asks about, and the matcher re-checks every slot anyway), and it
    /// **yields them in extent order** (buckets are appended in insertion
    /// order and read oldest layer first, like the extent itself). Then the
    /// subsequence that survives unification is the same subsequence, so the
    /// emitted matches — bindings in bind order, premises in step order — are
    /// identical and only the number of *rejected* candidates differs.
    ///
    /// The interesting case is the second level: a `(not (likes …))` premise
    /// has no key of its own, one per inner slot, and one of its relation,
    /// which the negations of `pal` beside those of `likes` narrow. The
    /// insertion order is randomised because "in extent order" is the half of
    /// the argument that a single fixed order cannot test.
    #[test]
    fn narrowing_never_changes_the_match_sequence() {
        let decls = "(relation likes T T :why \"{?3} likes {?4}\")\n(relation pal T T :why \"{?3} is a pal of {?4}\")\n\
                     (rule r ()\n  \
                     :match (and (pal ?a ?b) (not (likes ?b ?c)))\n  \
                     :assert (likes ?a ?c) :why \"{?a} is a pal of {?b} and {?b} does not like {?c}, so {?a} likes {?c}\")\n\
                     (rule s ()\n  \
                     :match (and (not (likes ?x ?y)) (pal ?y ?z))\n  \
                     :assert (pal ?x ?z) :why \"{?x} does not like {?y} and {?y} is a pal of {?z}, so {?x} is a pal of {?z}\")\n";
        let names = ["Alice", "Bob", "Carol", "Dave"];
        let mut facts: Vec<String> = Vec::new();
        for (i, a) in names.iter().enumerate() {
            for (j, b) in names.iter().enumerate() {
                if i != j {
                    facts.push(format!("(pal {a} {b})"));
                }
                if (i + j) % 3 != 0 {
                    facts.push(format!("(not (likes {a} {b}))"));
                }
                if (i * j) % 2 == 1 {
                    facts.push(format!("(not (pal {a} {b}))"));
                }
            }
        }
        // Some of the facts arrive through the incremental index instead, the
        // way a fork's derivations do.
        let later: &[(&str, &str, &str)] = &[
            ("pal", "Erin", "Alice"),
            ("not", "Alice", "Erin"),
            ("notpal", "Alice", "Erin"),
            ("not", "Erin", "Bob"),
            ("pal", "Bob", "Erin"),
        ];
        for seed in 0..16 {
            let mut shuffled = facts.clone();
            crate::mt19937::Mt19937::seeded(seed).shuffle(&mut shuffled);
            let src = format!("{decls}{}\n", shuffled.join("\n"));
            for extra in [&[][..], later] {
                let narrowed = match_sequence(&src, extra, false);
                let scanned = match_sequence(&src, extra, true);
                assert_eq!(
                    narrowed, scanned,
                    "seed {seed}: narrowing changed the match sequence"
                );
                assert!(
                    !narrowed.is_empty(),
                    "seed {seed}: the fixture still matches something"
                );
            }
        }
    }

    /// **A parameter its activator bound to a fact narrows as the pattern
    /// that spells the fact.** The plan holds it as a constant, and the index
    /// keys no fact as a value of its own: probed by the fact itself the
    /// bucket is empty and the premise finds nothing. Probed one level in, by
    /// the fact's first name, or by its relation where it holds none, the
    /// sequence is the scan's, and it is the matches the case writes: the
    /// fact one and two deep, and inside a pattern, where a fact two levels
    /// in keys nothing.
    #[test]
    fn a_constant_fact_narrows_as_the_pattern_that_spells_it() {
        let src = "(relation p T T T :why \"p holds\")\n\
                   (rule r (?x) :match (p ?a ?x ?b) :assert (p ?a ?a ?b) :why \"r\")\n\
                   (rule s (?x) :match (p ?a (w ?x) ?b) :assert (p ?a ?a ?b) :why \"s\")\n\
                   (r (k one)) (r (k (j one))) (s (k one))\n\
                   (p a (k one) b) (p c (k two) d) (p (k one) a b) (p e (k (j one)) f)\n\
                   (p g (w (k one)) h) (p i (k one) j) (p l (w (k two)) m)\n";
        let mut ast = Ast::new();
        let mut terms = Terms::new();
        let forms = parse(&mut ast, src, Some("<test>")).expect("parses");
        let kb = load(&mut ast, &mut terms, &forms, None).expect("loads");
        let rules: Vec<_> = kb.program().rules.values().cloned().collect();
        let mut plans = Vec::new();
        for rule in &rules {
            let activators: Vec<FactId> = kb
                .facts()
                .filter(|&f| terms.facts.rel(f) == rule.name)
                .collect();
            for a in activators {
                plans.push(crate::compile_rule(&ast, &mut terms, rule, Some(a)).expect("compiles"));
            }
        }
        let mut counts = Vec::new();
        for plan in &plans {
            let mut seqs = Vec::new();
            for no_probe in [false, true] {
                let mut matcher = Matcher::new();
                matcher.no_probe = no_probe;
                let mut out: Vec<String> = Vec::new();
                matcher.run(&kb, &terms, &ast, plan, &mut |m| {
                    let premises: Vec<String> = m
                        .premises()
                        .iter()
                        .map(|&f| crate::events::sexpr(&terms, f))
                        .collect();
                    out.push(premises.join(" "));
                    ControlFlow::Continue(())
                });
                seqs.push(out);
            }
            let activator = crate::events::sexpr_value(&terms, plan.seed[0].1);
            assert_eq!(
                seqs[0],
                seqs[1],
                "{} {activator}: narrowing changed the match sequence",
                terms.sym(plan.rule)
            );
            counts.push((terms.sym(plan.rule).to_string(), activator, seqs[0].clone()));
        }
        let want = [
            ("r", "(k one)", vec!["(p a (k one) b)", "(p i (k one) j)"]),
            ("r", "(k (j one))", vec!["(p e (k (j one)) f)"]),
            ("s", "(k one)", vec!["(p g (w (k one)) h)"]),
        ];
        let want: Vec<(String, String, Vec<String>)> = want
            .iter()
            .map(|(r, a, m)| {
                (
                    r.to_string(),
                    a.to_string(),
                    m.iter().map(|s| s.to_string()).collect(),
                )
            })
            .collect();
        assert_eq!(counts, want);
    }

    fn setup(src: &str) -> (Ast, Terms, Kb, Plan) {
        let mut ast = Ast::new();
        let mut terms = Terms::new();
        let forms = parse(&mut ast, src, Some("<test>")).expect("parses");
        let kb = load(&mut ast, &mut terms, &forms, None).expect("loads");
        let rule = kb.program().rules.values().next().expect("a rule").clone();
        let plan = crate::compile_rule(&ast, &mut terms, &rule, None).expect("compiles");
        (ast, terms, kb, plan)
    }

    /// Which x's guard passes, for the two premise orders — the guard's scope
    /// contract, executed rather than inspected.
    ///
    /// `(and (a ?x) (absent (block ?x)))` asks "is there no block for *this*
    /// x?", so it passes for the unblocked one and fails for the blocked one.
    /// `(and (absent (block ?x)) (a ?x))` asks "is there no block at all?", so
    /// with one block in the KB it fails for **every** x. Lifting a guard to
    /// the boundary must not turn the first into the second.
    fn passing(src: &str) -> Vec<String> {
        let (ast, terms, kb, plan) = setup(src);
        let mut matcher = Matcher::new();
        let mut envs: Vec<(Vec<Value>, String)> = Vec::new();
        matcher.run(&kb, &terms, &ast, &plan, &mut |m| {
            let x = m
                .bindings()
                .find(|(n, _)| terms.sym(*n) == "x")
                .expect("?x is bound");
            envs.push((m.regs().to_vec(), terms.display(x.1)));
            ControlFlow::Continue(())
        });
        let guard = &plan.guards[0];
        envs.into_iter()
            .filter(|(regs, _)| !matcher.holds(&kb, &terms, &ast, &plan, guard, regs))
            .map(|(_, name)| name)
            .collect()
    }

    #[test]
    fn a_lifted_guard_keeps_asking_its_own_question() {
        let facts = "(a free)\n(a taken)\n(block taken)\n";
        let decls = "(relation a Thing :why \"a holds of {?3}\")\n(relation block Thing :why \"there is a block for {?3}\")\n";
        assert_eq!(
            passing(&format!(
                "{decls}(rule r ()\n  :match (and (a ?x) (absent (block ?x)))\n  \
                 :assert (a ?x) :why \"a holds of {{?x}} and there is no block for {{?x}}, so a holds of {{?x}}\")\n{facts}"
            )),
            ["free"],
            "scope {{x}} — the query is about this x"
        );
        assert_eq!(
            passing(&format!(
                "{decls}(rule r ()\n  :match (and (absent (block ?x)) (a ?x))\n  \
                 :assert (a ?x) :why \"a holds of {{?x}} and there is no block at all, so a holds of {{?x}}\")\n{facts}"
            )),
            Vec::<String>::new(),
            "empty scope — the query is about every block, and one exists"
        );
    }

    /// **A `neq` on two variables nothing binds ranges over the program's
    /// names** (Q-M1e2.26):
    /// every ordered pair of two different names, `Thing`, `a` and `one` here,
    /// so six matches of the one `(a ?x)`. A direct caller of `compile_rule`
    /// that binds no parameter reaches it: `?p` and `?q` are parameters, which
    /// the loader takes as bound, and the plan is compiled with no activator.
    #[test]
    fn two_free_guard_arguments_range_over_the_programs_names() {
        let (ast, terms, kb, plan) = setup(
            "(relation a Thing :why \"a holds of {?3}\")\n\
             (rule r (?p ?q)\n  :match (and (a ?x) (neq ?p ?q))\n  :assert (a ?x) :why \"a holds of {?x} and {?p} differs from {?q}, so a holds of {?x}\")\n\
             (a one)\n",
        );
        let mut matcher = Matcher::new();
        let mut pairs: Vec<(String, String)> = Vec::new();
        matcher.run(&kb, &terms, &ast, &plan, &mut |m| {
            let b: Vec<(Symbol, Value)> = m.bindings().collect();
            let get = |n: &str| {
                b.iter()
                    .find(|(k, _)| terms.sym(*k) == n)
                    .map(|(_, v)| terms.display(*v))
                    .expect("bound")
            };
            pairs.push((get("p"), get("q")));
            ControlFlow::Continue(())
        });
        pairs.sort();
        let want: Vec<(String, String)> = [
            ("Thing", "a"),
            ("Thing", "one"),
            ("a", "Thing"),
            ("a", "one"),
            ("one", "Thing"),
            ("one", "a"),
        ]
        .iter()
        .map(|&(p, q)| (p.to_string(), q.to_string()))
        .collect();
        assert_eq!(pairs, want, "every ordered pair of two different names");
    }

    /// `run_seeded` puts the seeded fact at *its* step's position, so a
    /// semi-naive match's provenance reads identically to a full run's — the
    /// contract `rel_ordinal` exists for.
    #[test]
    fn a_seeded_match_reports_the_same_premise_order() {
        let src = "(relation edge A B :why \"there is an edge from {?3} to {?4}\")\n(relation path A B :why \"there is a path from {?3} to {?4}\")\n\
                   (rule walk ()\n  :match (and (edge ?a ?b) (edge ?b ?c))\n  \
                   :assert (path ?a ?c) :why \"there are edges from {?a} to {?b} and from {?b} to {?c}, so there is a path from {?a} to {?c}\")\n\
                   (edge n1 n2)\n(edge n2 n3)\n";
        let (ast, terms, kb, plan) = setup(src);
        let mut matcher = Matcher::new();
        let mut full: Vec<Vec<FactId>> = Vec::new();
        matcher.run(&kb, &terms, &ast, &plan, &mut |m| {
            full.push(m.premises().to_vec());
            ControlFlow::Continue(())
        });
        assert_eq!(full.len(), 1);

        // Seeding at each fact in turn finds the same match twice — once with
        // the fact in the first premise position, once in the second — and
        // both report the premises in plan order.
        let mut seeded: Vec<Vec<FactId>> = Vec::new();
        for fact in kb.facts().collect::<Vec<_>>() {
            matcher.run_seeded(&kb, &terms, &ast, &plan, fact, &mut |m| {
                seeded.push(m.premises().to_vec());
                ControlFlow::Continue(())
            });
        }
        assert_eq!(seeded.len(), 2, "each edge seeds the join at its own step");
        assert!(
            seeded.iter().all(|p| *p == full[0]),
            "a seeded match reordered its premises: {seeded:?} vs {:?}",
            full[0]
        );
    }
}
