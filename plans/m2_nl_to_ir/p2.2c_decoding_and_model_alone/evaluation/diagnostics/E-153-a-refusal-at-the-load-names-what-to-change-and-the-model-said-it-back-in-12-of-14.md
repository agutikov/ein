# E-153 — A refusal at the load names what to change, and the model said it back in 12 of 14

**Kind:** strength
**Status:** standing (a strength), a measurement
**Filed:** by [S2.2c.3](../../s2.2c.3_the_tool_probed.md), 2026-11-27, on `d6212d6a`'s engine
**Owner:** —

## What

**14 of the model's 72 programs were refused at the load, and in 12 the model's next thinking names the cause in its
own words**: a query over a relation the program does not have (8: *The relation drinks is not declared*), a
declaration with no `:why` (3: *relations are declared with (relation NAME LABEL* :why "...")*), a conclusion no
premise binds (1: *the norwegian-drinks-milk rule where ?h is not bound by a premise*), a name an import lists and the
module does not provide (2: *next-to isn't a valid algebra symbol*). Each line names the form, the name and the rule
it breaks, in Ein's words, and none needed EinAf between them. The two misses: a turn of 13 tokens (*Let me fix all
the syntax errors and duplicates properly.*), and one that turned to writing the recalled answer
([L-M2.89](../../findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md)).

Naming the cause was not fixing it: the goal's refusal came back six times in a row in one episode, its cause named
each time ([L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)),
which is the model's. The import's line still ends *at None*
([E-73](../../../evaluation/diagnostics/E-73-a-refusal-about-a-top-level-form-has-no-place.md)); the model read past it.

## Evidence

<!-- output -->
```text
$ cd plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/tool
$ python3 judge.py --show zebra-minus-15.s3 --tail 4000 | grep -A1 -E '^-- call 4|^-- turn 5' | head -4
-- call 4: 97 forms; invalid (refused at the load (goal): program.ein:76:15: query: its :goal writes (drinks Water ?who), and the program names no relation drinks — a relation of the program is one it declares, states a fact of, or writes in a rule, so no state holds a fact of drinks); check —; reply 242 characters
-- the reply:
--
-- turn 5: prompt 22374 (22294 reused), thinking 597, answer 1675, end-of-turn, 43 s, 1 calls
```

The next turn's thinking begins *Ah, I see the issue. The relation `drinks` is not declared.*

## What it costs the application

Nothing; it is what the tool's reply gives a model at once, and what the filter's ladder can show unchanged.
