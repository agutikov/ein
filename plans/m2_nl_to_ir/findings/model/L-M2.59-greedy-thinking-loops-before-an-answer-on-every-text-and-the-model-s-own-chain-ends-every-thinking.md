# L-M2.59 — Greedy thinking loops before an answer on every text, three times over the answer line's wording, and the model's own chain ends every thinking by itself

**Status:** open, a measurement
**Found:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, 30 runs with thinking on (5 greedy with the
stop on a loop, 25 under `Sampler::model_default()`), a budget of 65 000 tokens each
**Owner:** [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md);
[Q-M2.60](../../open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md);
[S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), B1's chain and budget

## What

[The tables](../../p2.2c_decoding_and_model_alone/alone/tables.md):

| decoding | runs | an answer | the stop | tokens | generation |
|---|---:|---:|---|---|---:|
| greedy, the stop on a loop | 5 | 0 | `loop` 5: cycles of 12 to 196 tokens, begun at 5 122 to 11 561, ended at 5 422 to 11 772 | 49 247 | 779 s |
| the model's own chain | 25 | 25 | `end-of-turn` 25: thinking of 8 238 to 22 529 tokens, the answer 12 to 65 (one 2 055) | 378 170 | 6 304 s |

- **Greedy reaches an answer in its thinking and loops on what to write**: on the Zebra text and the unseen puzzle
  both answers are drafted (by about its 5 330th and 6 550th token) and the loop is over their wording (*Wait, I
  should check if I should use "The Norwegian drinks water" or "The Norwegian drinks water"*; *"Agnes works at the
  stall that sells wool." … This is safer. But "sells wool" is not in the text.*), the answer line's *in the text's
  own words*; on the contradiction, over its decision to set it aside; on `zebra-minus-15`, over a list of
  neighbours; on the renamed puzzle, mid-grid (*Let's place …*). No greedy run closed its thinking.
- **The chain looped in no run**: the stop fired on none of the 25, and the longest thinking was 22 529 tokens, a
  third of the budget. Every thinking reads the answer line too (*Wait, I need to be careful with "in the text's own
  words"*), and leaves it.
- **Thinking off**, greedy, with the stop: two answers in 14 tokens, two that reason in the answer and close a
  thinking themselves (7 268 and 15 279 tokens), one that loops in its answer at 9 547 (a cycle of 73 from 9 255).

## What it says

With thinking on, greedy decoding gives no answer on these texts: each run enters a cycle, which greedy decoding
left once in the 56 S2.2c.1 counted; the stop makes each cost 84 to 187 s instead of its budget, and the answer it
had in its thinking is not printed. The model's own chain gives an answer
every time, at a median of 14 300 tokens (238 s on this card).
