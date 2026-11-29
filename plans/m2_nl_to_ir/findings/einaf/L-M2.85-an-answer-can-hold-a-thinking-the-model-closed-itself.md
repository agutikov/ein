# L-M2.85 — An answer can hold a thinking the model closed itself, which EinAf's split leaves in the answer

**Status:** open
**Found:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, in 3 of its 35 runs (an id of the block
L-M2.85 to L-M2.89 given the phase when its own ran out)
**Owner:** [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), whose B0, B1 and B6 read *the content of the model's
last message, the thinking apart*; [S2.5.3](../../p2.5_harness/s2.5.3_metrics.md), the reader of an answer

## What

`einaf::model` splits a generation at its first `</think>`: before it is `thinking`, after it `answer`
([the runtime § 3](../../../../docs/einaf/05-model.md#3-a-request-and-a-generation)). With thinking off the
template closes the thinking empty, so all the model writes is `answer`. Three runs wrote a `</think>` of their own
inside the answer and a short answer after it:

- `unseen.off`, thinking off: 7 268 tokens of reasoning in the answer (its first paragraph: *by elimination,
  **Emil** is the only person left who could be the wool seller* … *Correction*), its own `</think>`, then *Agnes
  sells wool. Emil wears the turban.*;
- `zebra-contradiction.off`: an answer (*the Englishman* … *the Norwegian*), a note, 15 000 tokens of reasoning, its
  own `</think>`, then another answer (*The Norwegian drinks water. The Norwegian owns the zebra.*);
- `renamed.chain.s5`, thinking on: its thinking closed at 17 945 tokens, then 2 055 tokens headed *Revised thought
  process*, a second `</think>`, and its last line.

The stage read what follows the last `</think>` as the answer, by the reader and by hand alike (an amendment to its
reading made after the runs and before any was tallied, [`judge.py`](../../p2.2c_decoding_and_model_alone/alone/judge.py)); read whole, the first
would state two values for the wool, and the second two answers.

## What it costs

A reader that takes `answer` as it stands reads a reasoning, and in these cases two answers that disagree. Which
text of such a message is the arm's answer is for the harness to write down before it scores B0 and B1.
