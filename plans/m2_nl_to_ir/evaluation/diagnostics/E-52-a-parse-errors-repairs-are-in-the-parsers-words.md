# E-52 — A parse error's repairs are in the parser's words

**Kind:** weakness
**Status:** open
**Filed:** by [the re-plan](../../README.md#the-plan-as-re-planned), 2026-11-25, on `458bf90b`, before any stage ran
**Owner:** none

## What

**A parse error's repairs are in the parser's words**: *Insert `(`, Shift `a`, Delete `:assert`*

## Evidence

`ein solve examples/broken/unclosed_paren.ein`

Measured by S2.2c.3, 2026-11-27, a model reading `ein solve`'s print of its own programs in a conversation: [E-151](../../p2.2c_decoding_and_model_alone/evaluation/diagnostics/E-151-a-model-takes-a-parse-error-s-repair-where-it-names-the-token-and-misreads-it-where-the-cause-is-elsewhere.md), the repair taken where it names the token to write and misread where the cause is a form's head word or an empty conclusion.

## What it costs the application

whether a model can act on them is the ladder's first measurement ([S2.4.3](../../p2.4_loop/s2.4.3_feedback_ladder.md))
