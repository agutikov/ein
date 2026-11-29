# E-146 — A rule whose activator binds a parameter to a fact finds no fact of two places or more by it: a firing is lost, and every command agrees on the wrong answer

**Kind:** weakness: a wrong answer of a monotone program, with no diagnostic
**Status:** **closed** by [S2.2e.8](../../../p2.2e_kernel_fixes/s2.2e.8_an_activator_bound_to_a_fact.md)
(`1fd61b0b`, 2026-11-29): the compiler's probe list read a parameter its activator bound to a fact as a key on the
fact itself, which the participation index never holds, so the bucket was empty; a constant fact now probes as the
nested pattern that spells it. The same lookup made an `(absent …)` over such a premise hold where the fact was held,
fixed with it. Held by `ein-infer/tests/activator_binds_a_fact.rs` (one to three places, every place, free and bound
places beside it, written and derived, before and after, declared or not, one or two deep, each against a name) and
the regression `activator-fact`; the register's `W98/activator-fact` moved there. EinAf's way round is kept
([L-M2.34](../../../p2.2e_kernel_fixes/findings/einaf/L-M2.34-einafs-reading-binds-a-sentence-first-for-a-reason-ein-no-longer-has.md)).
*Was:* open; in the register as `W98/activator-fact` (2026-11-29), owned by S2.2e.8
**Filed:** by [S2.2f.2b](../../s2.2f.2b_one_fact_a_sentence.md), 2026-11-29, on `99ad8114`'s engine (the gate
profile's `ein 0.1.0`)
**Owner:** [S2.2e.8](../../../p2.2e_kernel_fixes/s2.2e.8_an_activator_bound_to_a_fact.md), P2.2e reopened for it on the user's
word of 2026-11-29 (*"E-146 - can it be new stage in plans/m2_nl_to_ir/p2.2e_kernel_fixes ?"*)

## What

**A rule's parameter bound by its activator to a fact** (`(first (g on))` for `(rule first (?k) …)`) matches a premise
of one place, `(p ?k)`, but **finds no fact of a premise of two places or more** in which it stands beside a place
still free, `(two ?k ?a)`: a written fact never, and a derived one only where that fact is itself the one that
arrives last and is matched as it comes (it is not looked up by the bound place). The firing is lost, the fact it
would derive is missing from root's fixpoint, and the program is monotone and loads with no diagnostic. Fifteen
lines:

```ein
(relation p2 Thing Thing :why "{?3} {?4}")
(relation done Thing :why "{?3} done")
(rule first-place (?x)
  :match (p2 ?x ?y)
  :assert (done ?y)
  :why "{?y} done")
(rule second-place (?x)
  :match (p2 ?y ?x)
  :assert (done ?y)
  :why "{?y} done")
(p2 (f a) one)
(p2 two (f b))
(first-place (f a))
(second-place (f b))
(solve :no-search
       :expect (region (model (done one) (done two))))
```

`ein test` fails the claim, *a state of R no model lists: (model)*: neither rule fires. With the one-place `(p (f a))`
and `(act (f a))` over `(rule act (?x) :match (p ?x) …)` (the example `ein-infer/src/compile.rs`' `bind_activator`
documents) it fires, in a join too. Bound to a name, `(first-place a)` over `(p2 a one)`, it fires. Whether the
relation of the fact is declared (`phrase`) or not (`f`, `g`) does not matter. **A derived fact is found only as it
arrives**: in

```ein
(rule keyed (?k)
  :match (and (said ?s ?k ?a) (ready ?a))
  :assert (got ?a ?k)
  :why "{?a} got {?k}")
```

with `(said S2 (phrase in) b)` derived first and `(ready b)` two firings later, `(got b (phrase in))` is never
derived; derived last, it is. `ein oracle` agrees with the wrong answer (one saturator), so does every mode: no
command disagrees, and none is right.

## How the application met it

EinAf's pass writes an activator a relation, `(make-statement-2 be_smoked_in (phrase be smoked in))`, whose second
parameter is the key, a fact of the reading's `phrase`; the rule `make-statement-2` joins `(statement ?s ?k ?a ?b)`
with `(named ?a ?x)` and `(named ?b ?y)`. S2.2f.2a's program again worked because its `named` facts were written and
its `statement` facts, derived, arrived last. Here a described thing's `named` fact is built at root by the
activated rules `make-description-n`, after its sentence's `statement`: on the Zebra puzzle under spaCy the program
again derived 14 of the 15 facts, sentence 12's missing, `(statement S12 (phrase be smoked in) s12-t1 s12-t6)` and
both its `named` facts held. **EinAf's way round**: an activator a sentence's fact, `(make-statement-2 S12
be_smoked_in (phrase be smoked in))`, its first parameter a name in the premise's first place
(`einaf/rules/reading.v2.ein`); then all 24 programs again agree. It rests on the matcher's choosing the name's place
to look the fact up by, which nothing states; S2.2f.2a's activators (`*.v1.ein`) keep the key alone and work by
arrival order.

## Evidence

The two programs above (the stage's scratch probes, kept in this entry); `ein saturate --events FILE.jsonl` of the
second: `make-statement-2`'s plan compiled, never enqueued. `einaf rules run einaf/tests/fixtures/analysis/zebra.json
--parse spacy` before the way round: *again derives the 15 facts the step-1 program states: NO*.

## What it costs the application

A rule written as Ein reads, an activator holding the key a fact, silently derives less; the program again of
S2.2f.2a, which compares a derivation with the pass's own facts, is what showed it. A program that takes a fact as a
rule's parameter (a relation's key, a tagged call, a description) cannot know which of its firings are lost.
