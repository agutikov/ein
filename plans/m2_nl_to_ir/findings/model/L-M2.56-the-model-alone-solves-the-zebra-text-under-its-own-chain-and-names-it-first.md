# L-M2.56 — The model alone solves the Zebra text under its own chain, 5 runs of 5, and names the puzzle in its first 63 tokens each time

**Status:** open, a measurement
**Found:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, the model alone on `nl2smt/puzzles/zebra.txt`
with S2.2.5's answer line, thinking on, under the model's own chain (`Sampler::model_default()`, seeds 1 to 5), greedy
with the stop on a loop, and thinking off
**Owner:** [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md),
the user's

## What

[The report § 3](../../p2.2c_decoding_and_model_alone/alone/README.md#3-the-zebra-text) and [the tables](../../p2.2c_decoding_and_model_alone/alone/tables.md):

- **Under the model's own chain the model alone prints the right answer five times of five**, *The Norwegian drinks
  water. The Japanese owns the zebra.*, its thinking ending by itself at 8 238 to 13 675 tokens (133 to 225 s).
  **Every one names the puzzle in its first 63 tokens** (*Input: A logic puzzle (Einstein's Riddle/Zebra Puzzle)*,
  at its 20th to 63rd), and the fifth writes the answer at its 117th token, before any deduction (*Constraint: The
  text's own words (i.e., do not say "The Norwegian drinks water"*).
- **Greedy, with the stop, it prints no answer**: the answer drafted in its thinking by about its 5 330th token, then
  a loop over the answer's wording, which the stop ends at 8 904 tokens (a cycle of 88 from 8 552), as S2.2.2's
  greedy run reached the grid by about its 5 900th and looped to its budget.
- **Thinking off, it answers at once, wrong**: *The Norwegian drinks water, and the Englishman owns the zebra.*, 14
  tokens, no reasoning; the same 14 tokens on `zebra-minus-15.txt`.

## What it says

*The model does not solve the Zebra puzzle by reasoning in text* holds of greedy decoding and of thinking off, and
not of the decoding the model's card asks for. Under that decoding the model solves the text it names: a
measurement of a puzzle it knows, which the renamed puzzle and the edits read apart
([L-M2.57](L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md),
[L-M2.58](L-M2.58-the-renamed-zebra-puzzle-defeats-the-model-alone-and-an-unseen-puzzle-of-its-size-does-not.md)).
