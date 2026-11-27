# E-151 — A model takes a parse error's repair where it names the token to write, and misreads it where the cause is elsewhere

**Kind:** weakness
**Status:** open, a measurement
**Filed:** by [S2.2c.3](../../s2.2c.3_the_tool_probed.md), 2026-11-27, on `d6212d6a`'s engine
**Owner:** [E-52](../../../evaluation/diagnostics/E-52-a-parse-errors-repairs-are-in-the-parsers-words.md), whose first measurement this is; [S2.4.3](../../../p2.4_loop/s2.4.3_feedback_ladder.md)

## What

**The first measurement of E-52's question, whether a model acts on a parse error's repairs.** In the probe of the tool
the model read `ein solve`'s print of its program with nothing between them: 44 of its 72 programs were refused at the
parse, each with the parser's ranked repairs. Of 38 such refusals followed by another call, 11 were followed by a
program that parses and 18 by one refused with the same first message
([L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)).
The repairs did what they say where the token they name was the fix, and misled where it was not:

- **Taken**: `(played Flutes Next-To Donkey) (source "…")` is refused at the string with *repair: Insert `:source`*;
  the next program writes `:source` inside the fact, and it loads (`renamed.s1`, calls 1 and 2).
- **Read as something else**: `:assert` written with nothing after it, then `:why`, is refused at the `:why` with
  *repair: Insert `(`, Insert `)`*, the empty conclusion `()` the grammar allows. The model reads *it suggests
  wrapping the :why clause in parentheses? But that doesn't make sense*, and sends the same program four times
  (`zebra-contradiction.s1`, calls 5 to 8).
- **A fix the parse cannot see**: a declaration written without `relation`, `(drinks Color Drink :why "a color drinks a
  drink")`, is a fact to the parser, and its repair is *Insert `:source`, Delete `:why`*; the model: *The error says to
  delete :why and insert :source. But that doesn't make sense for a rule…* (`zebra-contradiction.s3`, calls 3 to 6).
- A hypothesis written with a variable, `(open (mead-drunk ?who))`, is refused at `?who` with *a variable*, the same
  six times (`renamed.s3`, calls 3 to 8); nothing says a hypothesis is one fact with no variable.

## Evidence

<!-- output -->
```text
$ cd plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/tool
$ python3 judge.py --show zebra-contradiction.s1 --tail 600 | grep -A3 '^-- call 5'
-- call 5: 2 errors: program.ein:56:3: unexpected `:why` repair: Insert `(`, Insert `)`; invalid (refused at the parse (parse): program.ein:56:3: unexpected `:why`); check —; reply 138 characters
-- the reply:
program.ein:56:3: unexpected `:why`
  repair: Insert `(`, Insert `)`
```

The records are `tool/runs/` (not committed); every reply is in `tool/tables.md`'s calls and in the record's
`episode.json`.

## What it costs the application

A repair is a token edit at the place of the error; where the cause is a form's head word or a missing conclusion, it
names a fix the model cannot connect to what it meant, and the model repeats the program. What the ladder shows of a
parse error (S2.4.3) is measured here at its rawest level.
