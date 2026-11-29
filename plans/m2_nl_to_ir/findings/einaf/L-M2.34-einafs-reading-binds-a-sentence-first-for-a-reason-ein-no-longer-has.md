# L-M2.34 — EinAf's reading binds a sentence's name first, for a reason Ein no longer has

**Status:** open, for the user or EinAf's next stage on its rules; nothing is wrong today. Moved to the milestone's
findings at P2.2e's second close, 2026-11-29
**Found:** by [S2.2e.8](../../p2.2e_kernel_fixes/s2.2e.8_an_activator_bound_to_a_fact.md), 2026-11-29, deciding whether to take EinAf's
way round of [E-146](../../p2.2f_text_analysis/evaluation/language/E-146-a-rule-whose-activator-binds-a-fact-finds-no-fact-of-two-places-by-it.md)
back once the matcher was fixed
**Owner:** none; the stage kept the way round (its Defaults 1), so the choice is open

## What

[S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md) met E-146 in its pass's activators and wrote
the reading's (`einaf/rules/reading.v2.ein`) so that each activator binds a sentence's name first, beside the key, a
fact: `(make-statement-2 S12 be_smoked_in (phrase be smoked in))` over `(rule make-statement-2 (?s ?r ?k) :match (and
(statement ?s ?k ?a ?b) …))`, where `*.v1.ein` writes `(make-statement-2 be_smoked_in (phrase be smoked in))`, one
activator a relation. `einaf::by_rules::write` says why, in a comment: *so that no rule finds a statement by its key
alone, a fact an activator binds*.

S2.2e.8 fixed the matcher (`ein-infer`'s `probes_for`): a parameter its activator binds to a fact finds the facts it
stands in, at any place. On the Zebra puzzle under spaCy, EinAf's program again (`einaf rules run
einaf/tests/fixtures/analysis/zebra.json --parse spacy --out DIR`) with the way round taken out by hand (its nine
rules' parameters `(?r ?k)` and its fifteen activators the key alone, the stage's scratch script) derives:

| binary | statements derived | missing |
|---|---|---|
| before the fix | 14 | sentence 12's, `(be_smoked_in (the kool) (the house …))` |
| after the fix | 15 | none |

and with the way round, 15 on both. So the way round is no longer needed, and the comment's reason is no longer
true; the activators are still right as they are, one plan a sentence where the key alone would make one a relation.

## What it costs

Nothing an answer shows. A reader of `einaf/src/by_rules/mod.rs` is told of a limit Ein does not have, and the
program again carries one activator a sentence (fifteen on the Zebra puzzle) where one a relation and key (nine) would
do.
Whether EinAf goes back to the key alone, keeps the sentence as the statement's own name, or only rewrites the
comment, is EinAf's choice; S2.2e.8 left EinAf's files alone because
[S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md) runs on them in another worktree.
