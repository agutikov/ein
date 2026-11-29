# E-133 — Two declarations of one relation at one count, with other labels and another `:why`, are one relation: a step 1 that writes the passive in the active's relation loads in silence, and no rule can tell the two readings apart

**Kind:** cost as the application met it; designed ([Q-M1f.447](../../../../docs/decisions/language/Q-M1f.447-a-relation-is-overloaded-by-its-count-of.md):
a declaration holds no form to its count, a relation may be declared more than once at one count, Ein has no types)
**Status:** open, for the user: whether a check of EinAf's is wanted
**Filed:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29, on the engine of `8e4513b8`
**Owner:** EinAf's contract check, should the user want a finding; nothing of Ein

## What

Four of the stage's step-1 programs of the Zebra puzzle, written by the model given an analysis, declare one verb
twice at count 2 with the labels of both voices:

```ein
(relation smokes Person Product :why "a {?3} smokes a {?4}")
(relation smokes Product House :why "a {?4} is smoked in a {?3}'s house")
(smokes Japanese Parliaments :source "The Japanese smokes Parliaments.")
(smokes Kools Yellow-House :source "Kools are smoked in the yellow house.")
```

(`runs/step1/amr-text/zebra/step1.out.ein`; the same in `amr-facts`, `amr-ibm`, and in `model-amr` for `smokes` and
`drinks`.) The model read the passive (the second `:why` says so) and wrote it in the relation that holds the active:
`Kools` stands where `Japanese` stands. The program loads with no diagnostic, and the contract's check finds nothing:
both declarations are at the count the facts use. Every rule a later step writes over `smokes` reads both facts alike;
the labels and the `:why` are text, and which one a fact is "of" is nowhere.

## For the iteration of Ein

Nothing to change in Ein: Q-M1f.447 rules it, and the `:why` of a declaration reads the declaration only. What the
application would use is a finding of EinAf's check, *a relation declared twice at one count with other labels*, on
the step that declares it (step 1 here), which names the reading the step means to state in another relation.
