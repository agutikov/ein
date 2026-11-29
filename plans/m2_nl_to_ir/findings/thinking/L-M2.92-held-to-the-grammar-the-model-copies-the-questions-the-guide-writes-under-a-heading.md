# L-M2.92 — Held to the grammar, the model copies the question the guide writes under a heading

**Status:** open; the guide's second version is the repair the stage measured
**Found:** by [S2.2b.2](../../p2.2b_guided_thinking/s2.2b.2_step1_guided.md), 2026-11-29, in its condition `held`
**Owner:** [P2.2b](../../p2.2b_guided_thinking/README.md); [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md)

## What

Under the first guide (`einaf/prompts/thinking/guide.v1.md`), the questions are written as they are to be answered:
a heading, `## Sentences`, and under it the question. The scaffold begins the assistant's turn with the same heading,
and the thinking's grammar holds the thinking to the headings in order. **Greedy decoding then continues the heading
with the line the prompt shows after it**: the question, then the next heading and its question, all nine; the
backticks the grammar refuses dropped and each line cut at its 200 characters. The thinking is 569 tokens, **the same
text on all 16 items**, and answers nothing; step 1 follows it as thinking off writes it (29 of the 68 cells right,
off's 31).

**Under the second guide** (`guide.v2.md`, `--guide 2`: the questions as a numbered list, each by its name, and *write
under each heading your answers, never the question*), the same grammar holds an analysis of the questions' shape on
15 of 16 items, 172 to 1 095 tokens: `states: Bob has 5 apples.`, `Bob: "Bob"`, `(n z 5): "5 apples"`,
`goal: (has Bob ?n Apples)`.

The same copying begins the scaffolded thinking with no grammar: it copies the first question under the scaffold's
heading, then answers it, then loops (L-M2.91).

## Evidence

`step1/runs/held/ITEM/`: `python3 step1/table.py --thinking held youngest`, and the same text of every other item;
`step1/runs/held-guide2/ITEM/`. The phase's plan's amendment 1 (`step1/plan.tsv`) added `held-guide2` on reading this.

## What it costs

A scaffold and a grammar too close to the prompt's own text force a copy of it, as a grammar that leaves out the
fence forced the nearest example (L-M2.14): the prompt that guides a held thinking must not show, under a heading, any
text but an answer.
