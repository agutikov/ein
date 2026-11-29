# L-M2.51 — A block whose heading counts up is a loop no exact cycle names

**Status:** open
**Found:** by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md), 2026-11-27, scanning P2.2's records with the stop on
a loop
**Owner:** [P2.2b](../../p2.2b_guided_thinking/README.md), whose thinking runs meet it; none in this phase

## What

**One of the probe's 36 thinking runs loops without a cycle of tokens**: its line 32 (S2.2.2's probe, thinking on,
16 384 tokens) writes the same five lines again and again, each time under a heading whose number goes up by one
(*161. **One more detail**:*, *162. …*, to the budget). The model's tokens are digits one by one, so each pass differs
from the one before in a token or two, and no tail of it is one cycle repeated: the stop on a loop
([L-M2.50](../einaf/L-M2.50-a-stop-on-a-loop-ends-every-recorded-loop-and-no-generation-that-ended-by-itself.md)) does
not end it, and it runs to its budget as before. A rule that allowed a token or two to differ a pass would end it,
and would end a list of facts of one relation as well (`(house H1)`, `(house H2)`, …), which differ by as much: the
stage kept the rule exact.

## Evidence

[The loop tables](../../p2.2c_decoding_and_model_alone/loops/tables.md), the generations the budget cut not in a loop; S2.2.2's
`model_runtime/probe.jsonl.gz`, line 32.
