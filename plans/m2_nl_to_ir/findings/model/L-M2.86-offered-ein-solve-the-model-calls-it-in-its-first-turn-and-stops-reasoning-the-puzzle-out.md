# L-M2.86 — Offered `ein_solve`, the model calls it in its first turn in every episode and stops reasoning the puzzle out

**Status:** open, a measurement
**Found:** by [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md), 2026-11-27, nine episodes, the function offered with a
system sentence that says it is recommended and optional, on the three texts the model fails alone on
**Owner:** [S2.4.6](../../p2.4_loop/s2.4.6_ein_as_a_tool.md), the tool; [Q-M2.40](../../open_questions/einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md)

## What

[The report § 3](../../p2.2c_decoding_and_model_alone/tool/README.md#3-whether-the-model-calls). **The model calls `ein_solve` in its first turn in
9 of 9 episodes**, every call in its native form (72 calls, all read), **after 465 to 1 913 tokens of thinking**
(a median of 617); alone, on the same texts under the same chain, it thought 8 238 to 22 529 tokens before it
answered ([S2.2c.2](../../p2.2c_decoding_and_model_alone/alone/README.md#7-the-decodings)). The first thinking does not deduce: it lists the
statements, names the puzzle on the two edits (*This is the classic Einstein's Riddle / Zebra Puzzle. I need to write
an Ein program to solve this puzzle*), and plans relations. **No turn after it reasons the puzzle out**: 13 to 841
tokens of thinking (a median of 190), each about the last reply and the program to send next. No episode gave an
answer: each called again on every turn until the guard of 8 calls ended it (65 000 tokens were its budget; it spent
8 019 to 18 112).

## What it says

Offered a solver and told it is recommended, the model hands it the puzzle at once and leaves its own reasoning, the
reasoning that solved the unseen puzzle 4 of 5 and the Zebra text 5 of 5 alone. On these texts the arrangement is
not *the model reasons and calls Ein when it likes*: it is *the model formalizes*, as the filter asks, with nothing
holding the syntax and no answer of its own to fall back on. Whether a sentence that says *optional* only, or none,
changes that is not separated here: every episode had the same system message.
