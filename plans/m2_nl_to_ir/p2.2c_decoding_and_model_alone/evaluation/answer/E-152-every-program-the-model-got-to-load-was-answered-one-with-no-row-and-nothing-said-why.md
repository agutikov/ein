# E-152 — Every program the model got to load was answered *one* with no row, and nothing said why

**Kind:** weakness
**Status:** open, a measurement
**Filed:** by [S2.2c.3](../../s2.2c.3_the_tool_probed.md), 2026-11-27, on `d6212d6a`'s engine
**Owner:** [E-116](../../../evaluation/answer/E-116-a-query-with-no-row-does-not-say-which-of-its-premises-matched.md) and
[E-123](../../../evaluation/diagnostics/E-123-no-value-says-whether-a-selecting-fact-was-taken-up.md), which it measures with a model reading;
[E-14](../../../evaluation/answer/E-14-the-kernels-word-is-not-the-problems-class.md)

## What

**14 of the model's 72 programs loaded, and every one was answered over R = {∅}**: one state, root alive and owing
nothing, and *the goal has no row: undetermined here* for both queries; EinAf's outcome *one*. They are the text's
statements as facts of the program's own relations, under `(solve :no-search)` (10) or with nothing to guess, and no
theory places a value: in the three that select `std.slots` as the example does, no kind is a `type` of `Attribute`,
so the selection owes nothing. **The read-out says what R is, and not why the query has no row**: that no fact of the
query's relation is stated or derived (`drinks`, `owns`), that the selection was taken up by nothing. The model read
what it was given and no more:

> *The query returns "undetermined here" - which means there's no solution found. This is expected because I haven't
> fully modeled the problem.* — `zebra-minus-15.s2`, turn 5

> *I still have empty states. The issue is that I'm not properly using Ein's hypothesis mechanism.* — `zebra-minus-15.s1`,
> turn 6, after a reply whose state is `(model)`

and once read a row that said more: *the error messages say "universe no candidate: the program states :no-search, so
R is {∅} or empty". This suggests that with `:no-search`, Ein assumes there are no hypotheses at all* (`zebra-minus-15.s1`,
turn 9), past the guard. Three of the 14 replies also say, under `outside`, which relations no obligation owes (*drinks,
owns — no candidate … R holds of them only what the program states and saturation derives*), the nearest line to the
cause; no thinking reads it.

## Evidence

<!-- output -->
```text
$ cd plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/tool
$ python3 judge.py | grep -c '| one | one state |'
14
$ python3 judge.py --show renamed.s1 | sed -n '/^-- call 2/,/^-- turn 3/p' | grep -E 'states \(k_s\)|no row'
  states (k_s)      1
    class 1 of 1    1 state (1) — the goal has no row: undetermined here
    class 1 of 1    1 state (1) — the goal has no row: undetermined here
```

## What it costs the application

*One* is the outcome a loop counts as an answer's shape; here it is a program that answers nothing. A model told *one
state* and *undetermined here* has no line pointing at the query's relation, and its next program changes something
else.
