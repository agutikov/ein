# E-145 — A relation made of a parse's words reaches Ein through an activator an outside pass writes, and the program again derives exactly what the pass states

**Kind:** strength
**Status:** standing (a strength)
**Filed:** by [S2.2f.2a](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md), 2026-11-27, on `9d24f0cc`'s engine with the
stage's EinAf
**Owner:** —

## What

**No rule writes a name the program lacks** (the alive-set invariant), so a relation named by a sentence's words
(`be_drunk_in`) cannot be a rule's conclusion; the rules conclude a request instead, `(defrel (phrase be drunk in))`,
with the key as a fact of the program's own names, as the user proposed. An outside pass (EinAf's) spells the name and
writes the declaration and **an activator**, `(make-statement-2 be_drunk_in (phrase be drunk in))`; one rule with
the relation as its parameter, `(rule make-statement-2 (?r ?k) :match (and (statement ?s ?k ?a ?b) (named ?a ?x)
(named ?b ?y)) :assert (?r ?x ?y))`, then writes every statement under its relation at root. On the six texts under
four parses (24 programs, 2 to 18 statements and up to 2 denials each, a stored negation by `make-denial-n`), the
program loaded again derives under the new relations exactly the facts the pass's step-1 program states. A key is a
nested fact of data (`(phrase drink-01 ARG1 (via location next-to))`), which a pattern matches through an activator
as an atom. The programs, a parse's facts (32 to 1 184), the reading's vocabulary and its 17 rules, and the parse's 63 (AMR) or 78 (spaCy), load and
saturate at root in 20 to 62 ms (EinAf's bounded call), monotone, with no diagnostic.

## Evidence

`einaf/tests/by_rules.rs`' `the_rules_read_every_text_under_every_parse_into_a_step_1_program` (`Run::agrees` on the
24); `einaf rules run … --out DIR`, `again.ein` and `ein saturate --dump DIR/again.ein`; the stage's record, its cost
table.

## What it costs the application

Nothing past the pass: the relation exists in Ein's sense (declared, read by the loader's readers, a query, the
blind enumerator), and the facts under it are a rule's, with their derivation.
