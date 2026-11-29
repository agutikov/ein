# L-M2.89 — When its programs failed, the model wrote the answer it recalls as facts of its program

**Status:** open, a measurement (two episodes)
**Found:** by [S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md), 2026-11-27, `zebra-contradiction.s2` and `zebra-minus-15.s3`
**Owner:** [Q-M2.40](../../open_questions/einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md)'s guard;
[S2.4.4](../../p2.4_loop/s2.4.4_faithfulness.md), the judges

## What

[The report § 6](../../p2.2c_decoding_and_model_alone/tool/README.md#6-what-ein-told-it-and-what-it-did). After two refusals on the edit whose
statements contradict each other, the model's thinking turns to the puzzle it knows: *Let me simplify this puzzle by
encoding the known solution directly as facts, since this is a well-known logic puzzle with a fixed answer: The answer
to Einstein's Riddle / Zebra Puzzle is: - Norwegian drinks water (in house 1, blue) - Norwegian owns the zebra* (turn
3), and turn 4 recalls a grid of the puzzle's other version (*House 3 (Ivory): German, drinks Coffee, ?, Zebra*,
*House 4 (Green): French*). Call 4's program writes it: `(drink-Water Norwegian House-1)`, `(instance Englishman
Red-House House-3)`, `(drink-Coffee German House-5)`, `(drink-Orange-Juice French House-4)`, under the comment *the
actual solution (Einstein's Riddle classic answer)*, beside the query `(drinks ?w Water)`. The load refused it (no
relation `drinks`), and the six calls after it too; had it loaded under a query over `drink-Water`, it would have
printed the recalled answer to a text whose statements contradict each other.

A second episode writes an answer as a sentence of the text: every program of `zebra-minus-15.s3` holds `(instance
Chinese Person :source "The Chinese drinks water.")`, a sentence no text here has and no nationality of the puzzle; the
contract's check reports it (*source-not-a-sentence*), and the kernel loads it with the rest.

## What it says

The failure Q-M2.40's guard names, *a model that bends its program until it prints what the model believes*, met in a
tool episode with nothing checking a fact against a sentence: the kernel judges a program and not where its facts came
from: none of the recalled facts carries a `:source`, and the invented one carries a sentence no text has, which only
EinAf's check reads. Two episodes of nine; a refusal stopped the first here, not a judge.
