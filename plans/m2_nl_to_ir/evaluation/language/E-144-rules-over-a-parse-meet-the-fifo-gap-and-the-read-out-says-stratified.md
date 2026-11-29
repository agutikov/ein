# E-144 — Rules over a parse meet the FIFO gap: a guard over a relation a guarded rule's conclusion leads to is judged before its producer, and the read-out says stratified and monotone

**Kind:** weakness as the application met it; the engine's documented order
([`08-monotonicity.md` § 8.3](../../../../docs/ein/reasoning/02-kb-evolution/08-monotonicity.md#83-the-fifo-gap)),
and an open wrong answer of the register, `W8/fifo-gap-root`
**Status:** open
**Filed:** by [S2.2f.2a](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md), 2026-11-27, on `9d24f0cc`'s engine with the
stage's EinAf
**Owner:** the register's `W8/fifo-gap-root` (owner S1n.2.1, [M1n](../../../m1n_non_monotone_programs/README.md):
admission in stratum order); this entry adds that an application writing rules meets it at once

## What

**A rule that chooses one reading where another is missing**, the natural way to say *a thing is called by its name,
else by its modifier, else by its concept*, is a guard over a relation other rules derive. Where that relation is
derived from a conclusion of another guarded rule, the boundary may admit the reader first: the first version of the
rules over AMR called `s4-z3` both `house` and `(phrase green house)`, the concept's name admitted before the
`amr-leaf` it waited on made the modifier's. The program was stratified (*Strata — stratified, 4 strata*) and
`ein solve` said *monotone*. The same on six lines:

```ein
(thing a) (thing b) (has a b)
(rule called-by-self () :match (and (thing ?x) (absent (named ?x ?n))) :assert (called ?x ?x) :why "…")
(rule leaf-of () :match (and (thing ?x) (absent (has ?x ?y))) :assert (leaf ?x) :why "…")
(rule by-leaf () :match (and (has ?x ?y) (leaf ?y)) :assert (named ?x ?y) :why "…")
(solve :no-search)
```

with the four relations declared: `ein saturate --dump` prints *Strata — stratified, 3 strata* and holds `(called a
a)` beside `(named a b)`, the guard `called a a` was derived under falsified by root's own fixpoint; `ein solve
--no-search` prints `lattice monotone (the static check)` and no warning. Written with `called-by-self` last, the
fixpoint holds no `(called a a)`.

## Evidence

The program above (the stage's probe, run on the gate profile's `ein` of `9d24f0cc`); the register's row
`W8/fifo-gap-root`, the same race at root; the stage's record. The rules as committed avoid it: every `absent`
reads a written fact or a relation the rules derive with no `absent`, by walks over a fixed order and macros of
nested `absent`s over the parse's own facts (`einaf/rules/amr.v1.ein`, `spacy.v1.ein`); `einaf/tests/by_rules.rs`
holds their programs to one name a thing.

## What it costs the application

A rule author has to know the admission order to write a priority, and the read-out does not tell when it decided
the fixpoint: the rules over AMR were rewritten from plain priorities into a walk over a role order with
three levels of nested `absent`. A model writing rules (step 3) meets the same with nothing to see it.
