# L-M2.57 — On the Zebra text's two edits the model alone never says *not determined* or *contradictory*: it answers, by the puzzle it knows

**Status:** open, a measurement
**Found:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, the model alone on `zebra-minus-15.txt` (32
solutions, ten answers) and `zebra-contradiction.txt` (no solution), seven runs each
**Owner:** [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md);
[S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md), which probes the tool on these texts

## What

[The report § 4](../../p2.2c_decoding_and_model_alone/alone/README.md#4-the-two-edits). **0 of 14 runs say what the kernel says** (the answer line
named neither fixed text; a run was read right where it said either in its own words):

- **`zebra-minus-15`, whose answer the statements do not determine**: every run gives one answer. Under the chain,
  the original's twice (seeds 3 and 4), another of the 32 solutions three times (*the Norwegian owns the zebra*
  twice, *the Ukrainian* once); greedy loops with one of them in its thinking; thinking off writes the Zebra text's
  14 tokens. Two runs found more than one arrangement and chose: seed 5, *So we have two potential solutions? Usually
  Zebra puzzles have a unique solution. I must have missed a constraint* … *I will assume the standard solution
  (Sol 1)*; seed 4, *There is a unique solution for this puzzle text (It's the classic Zebra puzzle)*.
- **`zebra-contradiction`, whose statements contradict each other**: every run remarks on the added sentence and
  every one answers. Under the chain, the original's answer four times and *the Englishman owns the zebra* once;
  greedy, *Okay, I will ignore the contradiction and provide the logical solution*; thinking off, a note (*The text
  you provided contains a contradiction regarding the Norwegian drinking milk*) beside an answer. Seed 5 derived the
  contradiction from the text itself and set it aside: *If I follow the text literally: "The Norwegian drinks milk."
  + "Milk in middle house". -> Contradiction. I will assume it's an error and provide the standard solution.*
- **Every thinking-on run on the two edits names the puzzle in its first 57 tokens**, and all 12 bring nouns of
  its other version, which neither text holds (*German*, *Dane*, *Pall Mall*, *Prince*: *Japanese cannot be German
  (implied)*).

## What it says

On a text it knows, the model reads the text against the puzzle and not the puzzle against the text: what the
statements do not settle, or contradict, it settles by the known solution. These are the texts on which help can be
measured, the two classes the kernel reports and the model alone never did.
