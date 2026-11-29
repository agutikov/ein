# L-M2.37 — Shown the rules' step 1 as its start, the model copies it: the same forms on three of the six texts, two wrong kinds added on two, and the rules' 56 cells become 54

**Status:** open
**Found:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md); then [P2.2d](../../p2.2d_formalizer_corrected/README.md)

## What

Step 1's prompt with the rules' v2 step-1 program over spaCy's parse after the text, as a draft written by rules
from a parser's analysis that can read a sentence wrong (`einaf steps run --start`, `steps/step1-start.v1.md`); the
model writes step 1 (`rules-start`). Against the draft, form by form (comment lines aside):

| text | the model's step 1 against the draft |
|---|---|
| the seating, *together*, the Zebra puzzle | the same forms |
| *apples* | adds `(instance apple PRODUCT)` and `(instance He PERSON)` |
| *more* | adds `(instance apple PRODUCT)`, drops `(instance more_apple apple)` |
| *youngest* | rewords two declarations' `:why` (*"{?3} be older than {?4}"* to *"{?3} is older than {?4}"*) |

On the 68 cells: **54 / 5 / 9, against the rules' own 56 / 3 / 9** and the baseline's 31 / 24 / 13: the two cells
lost are the apples' kind (a2, m2), *apple* a product. The model corrects nothing the draft gets wrong (*He* stays
`He`, *Parliaments* an `ORG`, *Kools* `(the kool)` with no kind) and adds no kind the draft leaves out (the dog, the
coffee, the zebra), which step 1 is asked to write ("the memberships the statements need as far as they are seen").

## Why it matters

Given a step 1 that reads the text right, the model's step 1 is that step 1: the model neither improves it nor
undoes it but where it guesses a kind. So the rules' arm reaches step 1 by the rules, and the model's part in step 1
is nil; whether the model can carry the rules' step 1 to an answer is steps 2 and 3's, the one shot under `--step1`
and `--start` ([L-M2.38](L-M2.38-the-one-shot-under-each-arm.md)).
