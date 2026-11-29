# Q-M2.48 — Where does guided thinking enter the formalizer and the arms?

**Status:** open, for the user: **the phase's verdict**
**Raised:** by [S2.2b.3](../../s2.2b.3_steps_and_verdict.md), 2026-11-30, from the phase's 235 runs
([S2.2b.2's report](../../step1/README.md), [S2.2b.3's](../../steps/README.md))
**Owner:** the user; then [P2.2d](../../../p2.2d_formalizer_corrected/README.md), which the user runs whole before
P2.3, [S2.5.2](../../../p2.5_harness/s2.5.2_baselines.md) (the arms) and [P2.6](../../../p2.6_ablations/README.md)
(*thinking before the program*)

## The question

The user asked whether the model's thinking can be guided to decompose a text into the parts of an Ein program rather
than solve it. The phase built the four ways (instructed, scaffolded, held to a grammar of the questions, budgeted),
and measured them on S2.2.4's sixteen texts, step 1 first, then the one shot in steps and in one call. Three things
are the user's to decide, as the phase's plan states them:

1. **Is guided thinking the formalizer's default in `einaf from-text`?**
2. **Does it enter the arms**: B2 to B5 with their thinking guided, or an arm of its own beside B1's chain of thought?
3. **Does P2.6's *thinking before the program* measure it** beside unguided thinking?

## What the runs say

- **Under greedy decoding a thinking that nothing holds loops before it closes**: alone, instructed and scaffolded, 48
  of 48 step-1 runs, no step 1 written (L-M2.91). Instructed and scaffolded thinkings do decompose, in the questions'
  order and often rightly, and loop on one decision.
- **Held to a grammar of the questions, a thinking closes**; under the first guide it copies the questions (L-M2.92),
  under the second it writes an analysis of their shape, short and shallow, which its step 1 follows loosely: 29 of the
  68 cells, off's 31 (L-M2.94). On steps 2 and 3 it loops inside a section on 15 of 20 calls (L-M2.95). In one call it
  plans the whole program, which follows it (the mechanism as said on 15 of 15), in the examples' shape (L-M2.96).
- **The budget alone writes the best step 1**: 43 of the 68 cells against off's 31 (L-M2.93); **and that step 1 does not
  reach a better answer** (L-M2.97).
- **The answers**: the one shot with thinking off is right on 4 of 16; every way of thinking on 1 or 0 (held in steps
  1, budget in steps 1, the budgeted step 1 with steps 2 and 3 off 1; in one call, off 1, held 1, budget 0); no
  condition answers the Zebra puzzle. The thinking solved its item, by hand, on 3 of 15 readable items left alone, 2
  instructed, none scaffolded or held: on step 1's prompt the thinking plans the program and seldom solves it.

## The options

1. **Thinking off stays the formalizer's default, and the arms' (B2 to B5); guided thinking enters no arm**; the four
   ways stay EinAf's request modes for experiments (the default, below).
2. **The budget on step 1 enters the formalizer** (`--request-mode thinking-alone --think-budget 2048` for step 1
   alone, steps 2 and 3 off): the better step 1, for P2.2d to build on; at 2 048 tokens a text and no better answer
   today.
3. **Held thinking in one call is an arm of its own** beside B1: the one place the program follows its analysis.
4. **Leave the arms and P2.6 as planned**, P2.6's *thinking before the program* measuring unguided thinking only.

## The default that stands

**Option 1, with P2.6 measuring two values of the ablation beside unguided thinking**: `einaf from-text` keeps thinking
off; B2 to B5 keep thinking off and no arm of guided thinking is added; P2.6's *thinking before the program* measures,
besides unguided thinking (which under greedy decoding writes nothing, L-M2.91), **the budget on step 1** (the one place
a thinking improved what the model wrote) and **held thinking in one call** (the one place the program followed its
analysis), each under the sampler Q-M2.27 settles; and P2.2d reads L-M2.93, L-M2.95 and L-M2.97: a step 1 that reads
better does not reach the answer while steps 2 and 3 are as they are.

## What bears on it

[Q-M2.27](../../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md):
every run here was greedy, and every loop greedy decoding's; under the model's own sampler (the card's chain) the
thinking might close where here it loops, which no run of this phase measured. [Q-M2.47](../../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md):
the rules' step 1 over a parse (56 of 68 cells) reads better than any thinking (43), and reaches the answer no better
either. [Q-M2.36](../../../open_questions/formalizer/Q-M2.36-how-are-the-three-steps-cut.md): the cut of the steps,
which decides what a step's questions are.
