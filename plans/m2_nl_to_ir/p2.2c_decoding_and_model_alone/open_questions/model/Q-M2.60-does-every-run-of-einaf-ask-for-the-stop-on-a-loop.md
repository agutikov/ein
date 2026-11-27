# Q-M2.60 — Does every run of EinAf ask for the stop on a loop?

**Status:** open

**Raised 2026-11-27 by [S2.2c.1](../../s2.2c.1_a_generation_that_ends.md)**, from its measurement of the stop
([L-M2.50](../../findings/einaf/L-M2.50-a-stop-on-a-loop-ends-every-recorded-loop-and-no-generation-that-ended-by-itself.md)).

**The question.** The stop on a loop is a field of a request, off where a request names none, so that P2.2's records
replay as made (the phase's default 1); `einaf steps run` and `einaf from-text` ask for it with `--loop-stop`, and the
phase's own greedy runs set it. Do EinAf's runs ask for it by default, the arms' included?

**The default taken: no.** A request asks for it only where its run says so; the arms' requests are
[S2.5.2](../../../p2.5_harness/s2.5.2_baselines.md)'s to fix, with their chain.

**What the measurement says.** Under greedy decoding the stop changes no token before it (the 13 calls that looped,
made again, wrote their recorded tokens up to the stop, every one), the forms the one shot keeps of an output it
stopped are those it keeps of the budget's cut (24 of 24), and each step's judgement is the budget's (17 of 17, the one that does not parse failing at the line its cut falls on); it
ends no generation of P2.2 that ended by itself (155) and every one the budget cut in a cycle (56), at 14.7 % of
their tokens. A call that loops then costs its loop's start and four cycles, not its budget: 259 s for the 13 calls
in place of 2 891 s. Under a sampler that draws, a cycle is rarer and the stop changes nothing until one comes.

**The alternatives.**

1. **Off unless a run asks** (the default): a record is as P2.2's were; a run that loops costs its budget.
2. **On in every run EinAf makes**, `LoopStop::STAGE`: a loop costs four cycles; every request's digest moves once,
   so a record made before replays only in order (L-M2.52).
3. **On for greedy decoding alone**, where a cycle once entered was left once in 56, and for another cycle; off
   under a chain that draws.

**What bears on it.** [S2.5.2](../../../p2.5_harness/s2.5.2_baselines.md), the arms' chain and budget;
[Q-M2.27](../../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md),
whose third alternative is the stop.

**What S2.2c.2 adds** (2026-11-27; the default stands): its 35 runs of the model alone all asked for the stop, under
greedy decoding and under the model's own chain. It ended the 5 greedy runs with thinking on (at 5 422 to 11 772
tokens, each its own cycle, where the budget was 65 000) and one greedy run with thinking off (at 9 547); under the
chain it ended none of 25 and changed nothing, every thinking ending by itself
([L-M2.59](../../findings/model/L-M2.59-greedy-thinking-loops-before-an-answer-on-every-text-and-the-model-s-own-chain-ends-every-thinking.md)).
