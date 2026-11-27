# Q-M2.39 — What is the minimal goal's instance, if the model alone solves the Zebra text?

**Status:** open

**Raised 2026-11-26 by [the analysis of P2.2](../../p2.2_formalizer/report/ANALYSIS.md#104-further-steps)**
(its proposal 24), on the user's question whether Ein interferes with a reasoning that was right; filed at the
phase's close, 2026-11-27.

**The question.** The minimal goal ([Q-M2.17](Q-M2.17-what-is-the-milestones-minimal-goal.md)) is that the model,
*which does not solve the Zebra puzzle by reasoning in text*, solves it with Ein. The model alone reached the
right grid in its thinking and then looped under greedy decoding; it named the puzzle
([L-M2.29](../../findings/model/L-M2.29-the-model-alone-solves-the-zebra-puzzle-in-its-thinking-and-names-it.md)).
If under its own sampler it prints the answer, the goal as worded has no other side on this text. On what text is
the goal then read?

**The default that stands**: the Zebra text, as ruled, the model alone recorded with its context and budget
stated.

**What decides it.** [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md) runs the model
alone on the Zebra text, its two edits, the same puzzle with every noun renamed and the sentences reordered, and a
puzzle of the same size it cannot have seen; its report says on which the model fails alone.

**The proposal, once that is known**: the goal is read on a puzzle the model does not solve alone, chosen by that
stage's record, with the Zebra text kept beside it; this keeps the goal's sense where its premise failed.

**What bears on it.** [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), whose B1 is the model reasoning in text,
under the model's own chain by default; [Q-M2.27](../model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md);
the benchmark's attribute family, which would hold the chosen puzzle
([S2.3.1](../../p2.3_benchmark/s2.3.1_families_and_seed_set.md)).

**Measured by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md)** (2026-11-27), for the
user; the question is not ruled. The model alone, the text and its answer line as one message, nothing of Ein, 65 000
generated tokens at most, seven runs a text: thinking on under the model's own chain (seeds 1 to 5), greedy with the
stop on a loop, and thinking off ([the report](../../p2.2c_decoding_and_model_alone/alone/README.md)):

| text | the model's own chain | greedy, the stop | thinking off |
|---|---:|---:|---:|
| the Zebra text | **5 of 5** | 0 of 1 (the answer in its thinking, then a loop) | 0 of 1 |
| `zebra-minus-15` (not determined) | 0 of 5 | 0 of 1 | 0 of 1 |
| `zebra-contradiction` (contradictory) | 0 of 5 | 0 of 1 | 0 of 1 |
| the Zebra puzzle renamed, reordered | 0 of 5 | 0 of 1 | 0 of 1 |
| an unseen puzzle of its size | **4 of 5** | 0 of 1 (the answer in its thinking, then a loop) | 1 of 1 |

**The premise does not hold of the Zebra text under the model's own chain**: the model solves it every time, and
names it in its first 63 tokens every time
([L-M2.56](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.56-the-model-alone-solves-the-zebra-text-under-its-own-chain-and-names-it-first.md)).
It holds of greedy decoding and of thinking off. **The model fails alone on three texts**: the two edits, where it
never says *not determined* or *contradictory* and answers by the puzzle it knows
([L-M2.57](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md)),
and the renamed puzzle, where no run is right and the llama is never the weaver's; it solves a new puzzle of the same
size and sorts, which asks as much search, four times of five
([L-M2.58](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.58-the-renamed-zebra-puzzle-defeats-the-model-alone-and-an-unseen-puzzle-of-its-size-does-not.md)).
Under the proposal above, the goal would be read on the renamed puzzle (its program by hand,
[`renamed.ein`](../../p2.2c_decoding_and_model_alone/alone/programs/renamed.ein), answers *one*), with the two
edits beside it and the Zebra text kept for comparison; the unseen puzzle would not serve, the model solving it
alone. The kernel says what the model never says on the edits
([E-150](../../p2.2c_decoding_and_model_alone/evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md)).
