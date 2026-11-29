# L-M2.91 — Greedy thinking on step 1 loops before it closes, guided or not

**Status:** open
**Found:** by [S2.2b.2](../../p2.2b_guided_thinking/s2.2b.2_step1_guided.md), 2026-11-29, in its runs of step 1 on S2.2.4's sixteen texts
([`step1/README.md`](../../p2.2b_guided_thinking/step1/README.md))
**Owner:** [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md),
greedy decoding with thinking on; [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md),
the phase's verdict

## What

With thinking on and greedy decoding, **every thinking on step 1's prompt that nothing holds to a shape loops before
it closes**, and the step's grammar, begun at `</think>`, never begins: no step 1 is written. 48 of 48 runs:

| condition | loops | where the loop began (generated token) | period (tokens) |
|---|---:|---|---|
| alone (nothing guiding it) | 16 of 16 | 783 to 4 738, median 3 060 | 25 to 614 |
| instructed (the guide's questions after the prompt) | 16 of 16 | 812 to 3 966 | 10 to 155 |
| scaffolded (and the turn begun at the first heading) | 16 of 16 | 391 to 4 528 | 12 to 1 460 |

**A thinking given the questions loops as one left alone does**: the instructed and scaffolded thinkings answer the
questions in order, rightly on the sentences' kinds (*"Cy does not sit in the first chair." -> denies*), and loop on
one decision, *"So `has` takes Person, Number, Thing. Wait, "5 apples" is a quantity."*, *"So the chairs are First,
Middle, Third. Wait, "Third" is not in the text."* The stop on a loop ends each (Q-M2.60's default), so the cost is the
loop's onset and four periods, 391 to 10 368 tokens a run, and not the budget of 16 384.

**What closes a thinking**: a grammar over it (held: 31 of 32 closed, under either guide), or the budget (14 of 16
under budget-alone, 4 of 16 under budget-scaffolded, the others looping first).

## Evidence

`step1/runs/{alone,instructed,scaffolded}/ITEM/` (this host's), `python3 step1/table.py --runs`; each loop's
`generation.cycle` in `calls.jsonl`.

## What it costs

Thinking on, with no grammar and no budget, gives the formalizer no step 1 at all under greedy decoding. P2.2's
finding that greedy thinking loops (S2.2.2: 36 of 36) holds of a thinking given a shape by its prompt and its first
heading; only a grammar or a budget ends it.
