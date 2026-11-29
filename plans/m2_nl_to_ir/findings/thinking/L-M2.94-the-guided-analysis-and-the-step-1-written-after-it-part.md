# L-M2.94 — The guided analysis and the step 1 written after it part

**Status:** open
**Found:** by [S2.2b.2](../../p2.2b_guided_thinking/s2.2b.2_step1_guided.md), 2026-11-29, in its condition `held-guide2`
**Owner:** [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md);
the phase's risk *better step 1, same program*, read the other way

## What

Held to the grammar under the second guide, the model writes an analysis of the questions' shape and then step 1; the
two, held to each other mechanically (`einaf thinking read`, `einaf::thinking::compare1`), part on every part:

| part | both | the analysis alone | step 1 alone |
|---|---:|---:|---:|
| sentences stated | 26 | 8 | 21 |
| sentences denied | 0 | 0 | 2 |
| things | 45 | 53 | 50 |
| memberships | 28 | 36 | 14 |
| relations | 21 | 12 | 12 |
| numbers | 29 | 2 | 1 |
| the goal's relations | 16 | 0 | 3 |

The analysis lists `He`, `5`, `2` and `Apples` as things; step 1 writes `Bob`, two numerals and `Apple`. It calls the
seating's two denials `states:`; step 1 writes both as stored negations. And the analysis is no better a reading than
off's program: against the hand's analysis, 11 of 53 things, 5 of 39 memberships, no relation of 20. Its step 1 is
right on 29 of the 68 cells, off's 31.

## Evidence

`step1/runs/held-guide2/ITEM/`, `python3 step1/table.py` (the agreement table); `einaf thinking read
step1/runs/held-guide2/seating --hand einaf/contract/seating`.

## What it costs

An analysis the program does not follow decides nothing: the hand-off from the thinking to the program is a gap as
the decomposition is. The analysis is the model's at greedy with the questions' shape forced; it is short (172 to
1 095 tokens) and shallow, the shape answered and little decided.
