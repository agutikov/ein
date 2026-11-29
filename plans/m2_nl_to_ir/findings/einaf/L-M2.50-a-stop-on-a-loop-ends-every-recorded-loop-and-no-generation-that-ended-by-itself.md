# L-M2.50 — A stop on a loop ends every loop P2.2 recorded and no generation that ended by itself, and changes no token before it

**Status:** open, a measurement
**Found:** by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md), 2026-11-27 (`3f224bca`, the stop; the reruns on
`fa3122b5`'s binary)
**Owner:** [Q-M2.60](../../open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md), whether a
run asks for it by default; [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md),
the thinking runs

## What

**The rule the records set**, `LoopStop::STAGE`: a generation ends where its tail is one cycle of tokens four times
over, over 64 tokens or more, the cycle 2 048 tokens at most. On every generation P2.2 recorded with its token ids
(483 lines, 252 distinct generations, 395 lines with their ids; [the loop tables](../../p2.2c_decoding_and_model_alone/loops/tables.md)):

- **it ends every one the budget cut in a loop**, 56 distinct (a tail one cycle eight times or more across 512 tokens
  or more): the probe's 35 thinking runs that looped and its six with thinking off, S2.2.3's five, the lazy grammar's
  run of spaces, S2.2.4's seven steps under their grammars and its two whole programs. It generates 14.7 % of their
  tokens (125 919 of 859 328);
- **it ends none of the 155 that ended by themselves**: the closest repeats a stretch of 64 tokens or more 2.25
  times, where the rule asks for 4;
- **EinAf's detector and an independent count** (numpy, `loops/analyse.py`) agree on all 395: the token it fires at,
  where the cycle began and its period, or that it never fires;
- **one fires before the tail the budget cut began**: the probe's line 20 repeats a cycle of 64 tokens four times from
  token 4 159, then falls into one of 22 from 4 465, which it keeps to the budget;
- **one loop it does not end**: [L-M2.51](../model/L-M2.51-a-block-whose-heading-counts-up-is-a-loop-no-exact-cycle-names.md).

**It changes no token before it.** The 13 calls the stage made again under the stop alone (`again/`), greedy as
recorded, wrote the recorded tokens up to their stop, every one: their ids to the stop, the cycle repeated to the
budget, give the record's digest of its 12 288 ids, the four the one shot recorded slim among them, whose ids no record
kept ([the again tables](../../p2.2c_decoding_and_model_alone/again/tables.md)). EinAf's gate step holds the same of 24 generations with no model
(`einaf/tests/loops.rs`).

**What it returns is every token up to the stop** (T2.2c.1.3): read as the one shot reads a cut output, the forms kept
up to the stop are the budget's cut's on all 24 the gate holds (`loops/invariance.py`: 20 of 20 of the fixtures before the reruns);
up to the end of the cycle's first occurrence, on 12 of 20, a form the cycle closes only on its second pass lost. Each
of the 17 judgements of the calls made again under the stop alone is the budget's, step for step: its forms, its
outcome at root, its writer of H, its findings; the Zebra puzzle in one call, read as it stands, does not parse either
way, its error at the line the cut falls on.

## What it costs and saves

The 13 calls took 2 891 s of generation to their budgets (159 744 tokens) and 259 s to their stops (14 845 tokens).
A call that loops costs its loop's start and four cycles. The rule is over the same tokens and nothing else: a list of
facts of one relation is no cycle, and a loop whose text changes each time round is not stopped.
