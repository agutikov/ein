# L-M2.93 — A thinking closed at its budget writes the best step 1 of the conditions, and derails where the close cuts a sentence

**Status:** open
**Found:** by [S2.2b.2](../../p2.2b_guided_thinking/s2.2b.2_step1_guided.md), 2026-11-29, in its condition `budget-alone`
**Owner:** [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md);
[S2.2b.3](../../p2.2b_guided_thinking/s2.2b.3_steps_and_verdict.md), which runs it on steps 2 and 3

## What

**The budget on its own**, the thinking left alone and closed by the runtime at 2 048 generated tokens
(`--think-budget 2048`), is the condition whose step 1 reads the texts best: **43 of S2.2f.1's 68 cells right and 14
wrong**, against thinking off's 31 and 24, held-guide2's 29 and 26, and P2.2f's analyses in the prompt, 29 to 34 right.
On the five texts it wrote a step 1 of it gains 20 cells and loses 3: 11 of the 26 kinds more (a membership for
nearly every name, with sound kinds: the Zebra puzzle's 14 of 17), both denials as stored negations, *they* as Bob and
Alice, the middle house the third of five, twelve written `(n (n z 1) 2)`. The thinking it writes is the unguided one,
planning step 1 from the prompt's examples; nothing in it answers the questions.

**It writes a step 1 on 11 of 16 items**: two thinkings loop before the budget (apples at 1 570, boxes13 at 783), and
three step 1s derail after a close in the middle of a sentence: `(10000000000…` on bystander and kinds, and on unused
the model writing its thinking into the program, `(No wait I am thinking in the thought block now I need to output the
final response …`.

## Evidence

`step1/cells.tsv`, `python3 step1/tally.py`; `step1/runs/budget-alone/ITEM/` (`python3 step1/table.py --runs`), each
envelope's `generation.closed_at`, 2048.

## What it costs

The best step 1 of the phase comes from the way of guiding that guides nothing but the thinking's length; what the
thinking plans in its first 2 048 tokens carries into the program. A close in mid-sentence loses a step 1 one time in
five (3 of 14 closed).
