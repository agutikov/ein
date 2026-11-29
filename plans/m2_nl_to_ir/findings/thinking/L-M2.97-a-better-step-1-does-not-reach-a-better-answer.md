# L-M2.97 — A better step 1 does not reach a better answer

**Status:** open
**Found:** by [S2.2b.3](../../p2.2b_guided_thinking/s2.2b.3_steps_and_verdict.md), 2026-11-30, in its condition `step1-budget` (the plan's
amendment 2)
**Owner:** [P2.2d](../../p2.2d_formalizer_corrected/README.md), beside P2.2f's
[L-M2.38](../text-analysis/L-M2.38-the-one-shot-under-each-arm.md);
[Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md)

## What

S2.2b.2's best step 1, the thinking left alone and closed at 2 048 tokens (43 of S2.2f.1's 68 cells right against
thinking off's 31), **given as step 1 itself**, with steps 2 and 3 written thinking off as the plain one shot writes
them: **right on 1 of the 11 items it covers** (the gold *undetermined* of `together`), wrong on 8, no answer on 2;
the plain one shot, its own step 1 off, is right on 4 of 16. The Zebra puzzle's program, its step 1 the one with 14 of
17 kinds right, is *incomplete*: steps 2 and 3 selected no theory that discharges what it owes. The same holds of the
budget on every step (1 right of 16) and of the held thinking (1 of 16).

The phase's risk *better step 1, same program* is its own result: what the thinking improves at step 1 does not
reach the answer, because the answer is the theory's, steps 2 and 3, which no way of thinking here writes better; as
P2.2f found of a step 1 read off a parse by rules (L-M2.38).

## Evidence

`steps/runs/step1-budget/ITEM/` (this host's), `python3 steps/table.py`; the step 1s given,
`step1/runs/budget-alone/ITEM/step1.out.ein`; their cells, `step1/cells.tsv`.

## What it costs

A formalizer that thinks before step 1 pays 2 048 thinking tokens a text for a step 1 the rest of the chain does not
turn into an answer; the work that moves the answer is steps 2 and 3's.
