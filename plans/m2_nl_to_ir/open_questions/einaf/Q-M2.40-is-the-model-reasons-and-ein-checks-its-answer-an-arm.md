# Q-M2.40 — Is *the model reasons, and Ein checks its answer* an arm?

**Status:** open

**Raised 2026-11-26 by [the analysis of P2.2](../../p2.2_formalizer/report/ANALYSIS.md#103-what-the-model-lacked-and-what-ein-gives-today)**
(its proposals 19 and 21), on the user's question whether Ein interferes with a reasoning that was right; filed
at the phase's close, 2026-11-27.

**The question.** The user's two arrangements are the tool and the filter
([Q-M2.13](Q-M2.13-who-calls-the-kernel.md)). The one shot of the filter switches the model's reasoning off and
asks for a translation, and loses to that reasoning where the reasoning works. What the model alone lacked was a
verdict on its grid, and Ein gives one today: the clues by hand with twenty cells of a grid added as facts and
`(solve :no-search)` are judged in 0.04 s, and a wrong grid's core names the clue it breaks and the two cells. Is
there a third arrangement, an arm of its own: the model reasons, fills a table under a grammar, the clues are
written once, and the kernel answers whether the table satisfies them and whether it is the only one?

**The default that stands**: no third arm; the tool ([S2.4.6](../../p2.4_loop/s2.4.6_ein_as_a_tool.md)) and the
filter, as ruled.

**The alternatives.**

1. **No arm of its own** (the default): the tool is where a model's answer meets Ein, and what it calls Ein with
   is its own choice.
2. **An arm between B1 and B6**: the table and the two questions, for problems whose answer is an assignment.
3. **A level of the ladder, not an arm**: *your program prints X; you concluded Y*, and the clause-by-clause
   check, in the filter's loop ([S2.4.3](../../p2.4_loop/s2.4.3_feedback_ladder.md)).

**The guard under 2 and 3.** A model that bends its program until it prints what the model believes is the
milestone's most dangerous failure with a new cause. So the grid tests a program and is never part of the one that
answers; the answer is the program's, run without it; a fact with no sentence behind it is still a generated
assumption; and the arm is measured on texts whose gold is *undetermined* or *contradictory*.

**What bears on it.** The reading of each clue stays the model's under any of the three
([L-M2.24](../../findings/model/L-M2.24-the-model-s-zebra-program-has-seven-defects-and-three-repairs-leave-r-empty.md),
defect 4); [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), which finds the texts the
model fails alone on, where help can be measured at all; [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md),
the tool probed on them.

**What [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md) adds** (2026-11-27; the default
stands): on the texts whose gold is *undetermined* or *contradictory*, the model alone answers in each of 14 runs
and sometimes has the evidence in its thinking: on `zebra-minus-15` one run found two solutions and chose *the standard
solution*, and on `zebra-contradiction` every run remarked on the added sentence, one deriving the contradiction
from the text and setting it aside as *an error*
([L-M2.57](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md)).
A check of the answer would there ask the question the model answered for itself: *is it the only one*, *does it
satisfy every clue*.

**What [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md) adds** (2026-11-27; the default
stands): offered Ein as a function, recommended and optional, on the same three texts, **the model did not reason and
then check**: in 9 of 9 episodes it called in its first turn, after 465 to 1 913 tokens of thinking where alone it
reasoned 8 238 to 22 529, handed Ein the whole puzzle, and gave no answer within eight calls
([L-M2.86](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.86-offered-ein-solve-the-model-calls-it-in-its-first-turn-and-stops-reasoning-the-puzzle-out.md),
[L-M2.87](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)).
So the arrangement the question names does not arise by itself from the tool: a model that reasons first and asks Ein
to check would have to be asked to, which is alternative 2 or 3. And the guard's failure was seen: when its programs
failed, the model wrote the answer it recalls as facts of its program
([L-M2.89](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md)).
