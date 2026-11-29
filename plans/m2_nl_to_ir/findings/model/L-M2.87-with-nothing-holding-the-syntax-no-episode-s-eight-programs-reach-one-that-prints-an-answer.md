# L-M2.87 — With nothing holding the syntax, no episode's eight programs reach one that prints an answer

**Status:** open, a measurement
**Found:** by [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md), 2026-11-27, 72 programs the model passed to `ein_solve`
**Owner:** [S2.4.6](../../p2.4_loop/s2.4.6_ein_as_a_tool.md); [Q-M2.61](../../open_questions/einaf/Q-M2.61-does-the-tool-s-argument-stay-free-of-a-grammar.md)

## What

[The report § 4](../../p2.2c_decoding_and_model_alone/tool/README.md#4-what-it-writes). Of the 72 programs, **44 are refused at the parse, 14 at the
load** (a query over a relation the program does not have 8, a declaration with no `:why` 3, an import listing a name
its module does not have 2, an unbound conclusion 1), and **14 load, every one answered *one* over R = {∅} with no
row for either query**: facts of the text's words and no theory that places a value (10 under `(solve :no-search)`),
so no reply printed a `:goal-text` sentence. Over the eight calls of an episode the model does not converge:

- **It rewrites the whole program on every call** (a call is stateless): 336 to 2 835 tokens of answer a turn, a
  median of 767, against a thinking of 190.
- **It sends the same refusal back**: of 38 calls refused at the parse and followed by another, 11 are followed by
  one that parses and 18 by one refused with the same first message; 6 calls are the program of the call before,
  unchanged (four in a row in `zebra-contradiction.s1`); one load refusal comes back six times in a row
  (`zebra-contradiction.s2`, *the program names no relation drinks*), its cause named in the thinking each time
  (*I still keep using drinks instead of drink*).
- **Its shapes are the excerpt's misread**: a fact beside a separate `(source "…")` form; `:why` on a fact, or a
  declaration written without `relation`; a written hypothesis or a `:hypothesis-relations` entry with a variable,
  `(open (mead-drunk ?who))`; a form with no opening parenthesis; `:assert` with nothing after it; a `:goal-text`
  never closed.
- **The theory is the example's, copied and not fed**: `std.slots` is imported in 35 programs and the example's
  selecting fact, `(slot-partition same-house instance type Attribute House)`, written in 16; in the three of them that
  load, no kind of the text's is a `type` of `Attribute`, so the partition owes nothing, proposes nothing, and R is
  {∅}. The contract's check finds an undeclared relation in all 14 programs that load, two answer queries in 12, and a
  selection that is not active in 3.

Every episode ended at the guard; none came near its budget, so what more calls would have reached is not measured.

## What it says

S2.2.2's probe found that the model writes Ein with no grammar given the excerpt and examples (13 of 14 parse, one
call each). Here, in a conversation that hands each refusal back, the same model, the same excerpt and examples (in
the function's description) reach no program that answers in eight tries on any of nine episodes: a refusal is read,
named, and written again. The replies say what is wrong; the model does not hold its program still while it fixes
one thing.
