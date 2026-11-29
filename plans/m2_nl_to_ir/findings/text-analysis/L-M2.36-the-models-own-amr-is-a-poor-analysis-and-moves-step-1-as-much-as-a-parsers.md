# L-M2.36 — The model's own AMR is a poor analysis, right on 22 of the 68 cells where SPRING's is right on 55, and step 1 given it moves as many cells as step 1 given a parser's

**Status:** open
**Found:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md); then [P2.2b](../../p2.2b_guided_thinking/README.md), the same
question asked of the model's thinking

## What

The user's first question, *can the LLM do the analysis instead?*, asked of `qwen3.5:4b` as the parsers were asked:
each sentence alone, its AMR in PENMAN, thinking off, greedy, under a grammar of PENMAN from the first token
(`einaf analysis model`, [`docs/einaf/09-analysis.md` § 5](../../../../docs/einaf/09-analysis.md#5-the-models-own-analysis)),
34 calls for the six texts.

- **As an analysis, judged as S2.2f.1 judged a parser's graphs**: 22 right, 17 wrong, 29 not carried of the 68 cells;
  SPRING 55 / 7 / 6, spaCy 56 / 3 / 9, the model's own step 1 (S2.2.2's M1) 41 / 22 / 5. Voice 0 of 4, order 2 of 13,
  kind 9 of 26, number 2 of 8.
- **What it writes**: on 7 of the 34 sentences the prompt's own words as a graph (*Bob has 5 apples.* three times
  `(b / be-01 :ARG0 (n / name :op1 "A" :op2 "node" :op3 "is" …))`, from the paragraph on the notation; *He gave 2 to
  Alice.* twice `(n / node :ARG0 (v / verb :sense (d / drink-01)) :ARG1 (h / house))`; the Norwegian's sentence, and
  *Bob is older than Cy.*); the
  passives' roles swapped (`smoke-01 :ARG0 kool`, the milk's house drinking); the Ukrainian and the Japanese persons
  with no name; every node of one sentence the variable `h`; the example's `(house :location kitchen)` added to the
  Englishman's house. 33 calls end their turn in 19 to 337 tokens; one, *Bob is older than Cy.*, runs to its budget
  of 2 048 writing `:ARG9`, `:ARG10` … `:ARG92`, a loop whose cycle is never exact (as L-M2.51's), which the stop does
  not name.
- **Step 1 given it** (`model-amr`): 34 / 21 / 13, against the baseline's 31 / 24 / 13: five cells gained (m3, s4,
  s6, s8, t5) and two lost (t4, z17), **as many as SPRING's analysis moves** (six and five), though the graphs it read
  are wrong on most sentences. On the Zebra puzzle 8 / 16 / 10 against 9 / 15 / 10.

## Why it matters

At this size and decoding the model cannot write the analysis it would be given: its graphs are worse than its own
step 1 on the same cells. And the arm passes the plan's rule (*right on more cells and wrong on no more*) by three
cells of 68, from graphs that are mostly wrong: one greedy run an arm a text cannot tell an analysis's help from the
cells any change of the prompt moves, which every comparison of arms in this stage shares
([S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md) reads it so).
