# L-M2.58 — The Zebra puzzle renamed defeats the model alone, 0 runs of 7, and a puzzle of its size it cannot have seen does not, 4 of 5 under its chain, though it asks as much search

**Status:** open, a measurement
**Found:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, on its two texts by hand,
[`renamed.txt`](../../p2.2c_decoding_and_model_alone/alone/texts/renamed.txt) (the Zebra puzzle, every noun replaced, the statements reordered) and
[`unseen.txt`](../../p2.2c_decoding_and_model_alone/alone/texts/unseen.txt) (five stalls, fourteen clues of the Zebra puzzle's sorts, one solution)
**Owner:** [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md);
[S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md)

## What

[The report § 5 and § 6](../../p2.2c_decoding_and_model_alone/alone/README.md#5-the-renamed-puzzle):

- **The renamed puzzle: no run right.** Under the chain the mead is the potter's in 3 of 5 answers and the llama the
  weaver's in none (*the baker … the potter*, *cannot be determined*, *the potter … the miller*, *the potter … the
  potter* twice); greedy loops at 5 422 tokens mid-grid; thinking off answers that the text states neither and loops
  deducing. **No run maps it to the Zebra puzzle**: no run writes a noun of the Zebra text, two name only the genre
  (*typical for these riddles like the Einstein/Zebra puzzle*), and three, their deduction stalled on the animals,
  look for the known puzzle's answer and find none (*Let's look at the answer key logic for this specific puzzle (it
  looks like a standard Einstein/Zebra puzzle)*; *Wait! I found a reference to this specific set of clues*).
- **The unseen puzzle: 4 of 5 under the chain**, the fifth half right (*Dora wears the turban*, a guess); thinking
  off right, after its own `</think>`, its first paragraph having had *Emil* for the wool; greedy has both answers in
  its thinking by about its 6 550th token and loops weighing their wording. Each run under the chain names the genre,
  none a puzzle; greedy names nothing.
- **It is not easier**: by the kernel, the least guess is 2 candidates where the Zebra puzzle's is 1 (`ein solve`,
  *minimal line*); by a solver that propagates ([`difficulty.py`](../../p2.2c_decoding_and_model_alone/alone/difficulty.py)), propagation alone
  fixes 3 of its 25 values where it fixes 7 of the Zebra puzzle's, and the search makes 3 guesses on the way to the
  solution where the Zebra puzzle's makes 2.

## What it says

The model solves the original by recall and fails it renamed, where recall finds nothing to map to; a new puzzle of
the same size and sorts, asking as much search, it reasons through four times of five. *Fails alone* is so far a
property of the renamed text and the edits, not of the Zebra puzzle's size.
