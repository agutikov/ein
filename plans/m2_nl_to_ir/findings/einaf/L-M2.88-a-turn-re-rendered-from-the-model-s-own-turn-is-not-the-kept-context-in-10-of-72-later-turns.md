# L-M2.88 — A turn re-rendered from the model's own turn is not the kept context's tokens in 10 of 72 later turns

**Status:** open, a measurement
**Found:** by [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md), 2026-11-27, every later turn of the nine episodes
**Owner:** [S2.4.6](../../p2.4_loop/s2.4.6_ein_as_a_tool.md), the tool's kept context; [L-M2.8](../model/L-M2.8-a-kept-context-and-a-whole-evaluation-of-one-prompt-part.md)

## What

Each turn of an episode asks to continue the context the turn before kept (`keep`), its prompt the conversation
rendered again through the template: the model's turn (its thinking and its answer, the call among it) and the
function's reply after it. **In 62 of the 72 later turns the kept tokens are the prompt's start** and only the reply
and the next turn's opening are evaluated (`prompt.reused`, 13 478 to 31 396 tokens). **In 10 the prompt does not
begin with them, and is evaluated whole** (`reused` 0): `renamed.s2` turns 2, 3, 6 and 7, `zebra-minus-15.s1` turns 2
and 3, `renamed.s3` turn 2, `zebra-contradiction.s1` turn 5, `zebra-contradiction.s3` turn 2, `zebra-minus-15.s3` turn
6. Every turn ends its thinking with the `</think>` token and `\n\n`, and opens its answer with the `<tool_call>`
token but one (`zebra-contradiction.s3`'s first, a sentence before its call); where the ten part from the tokens kept
is not located, a generated token the turn's text tokenises otherwise being the likely cause.

## What it costs

A turn evaluated whole is a prompt of 14 737 to 24 726 tokens evaluated again, seconds on this card, and an input
that differs in its last bits from the one kept (L-M2.8), so a turn's record says which it was (`reused`). A replay
answers by the request's digest and is the same either way.
