# E-149 — A description is a thing the partition places by its links alone, and the rules' step 1 with zebra4's theory searches as zebra4 does

**Kind:** strength
**Status:** standing (a strength)
**Filed:** by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md), 2026-11-29, on `b34faafb`'s engine (the
gate profile's `ein 0.1.0`) with the stage's EinAf
**Owner:** —

## What

The rules' step 1 of the Zebra puzzle names four things by descriptions with a clause, nested two deep (*the man who
smokes Chesterfields*, *the house next to the man with the fox*, *the house next to the house where the horse is
kept*, and over SPRING the two smokers and *orange juice*), and ten more by a bare noun's description, `(the dog)`.
`examples/zebra4.ein`'s theory, unchanged but for the name of its membership, completes it after the step-1 program
with no fact edited, and Ein takes a description as any other object:

- **A described thing needs no kind and owes nothing.** The theory gives the descriptions with a clause no membership;
  std.slots' obligations are owed by the things of a kind alone, and a described thing is placed in its house by the
  links the theory reads off its clause (`(smokes (the man (smoke Chesterfields)) Chesterfields)`, `(next-to (the house
  (next_to …)) (the man (with (the fox))))`), through `slot-locate` and the spatial rules, which read no kind of the
  thing they place. A bare noun's description is one of the five of its kind, `(is-a (the dog) pet)`, as a name is.
- **A description is one object wherever it is written** (Q-M1f.380): `(the kool)` of sentences 8 and 12 is one
  brand with no rule to join them, and a reader's conclusion writes the description it matched back as a term,
  `(smokes (the ?h (smoke ?x)) ?x)`.
- **The search is zebra4's**: describe takes 353 saturations over each parse, as `examples/zebra4.ein` does, with
  115 604 facts beyond root over spaCy and 114 990 over SPRING against zebra4's 102 857, and R is one state, the
  published solution whole (each man's house, place, drink, brand and pet, the first house the yellow one and the
  middle house the red one).

## Evidence

`ein solve` of the whole program (`einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy|spring
--theory einaf/tests/fixtures/theories/zebra.ein --theory einaf/tests/fixtures/theories/zebra.PARSE.ein --out DIR`,
`DIR/whole.ein`), its `work` row; `ein solve examples/zebra4.ein`'s; `einaf/tests/by_rules.rs`'
`the_rules_step_1_completed_by_a_theory_written_after_it`. The solution whole: the stage's record, a query of each
man's house, place, drink, brand and pet appended to the whole program in a scratch copy.
