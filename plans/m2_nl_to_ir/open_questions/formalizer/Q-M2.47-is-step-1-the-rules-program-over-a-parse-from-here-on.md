# Q-M2.47 — Is step 1 the rules' program over a parse from here on, the model writing steps 2 and 3, or does the model keep step 1?

**Status:** open, for the user
**Raised:** by [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md), 2026-11-29, from [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md)
**Owner:** the user; then [P2.2d](../../p2.2d_formalizer_corrected/README.md), which the user runs whole before P2.3,
and [S2.6.4](../../p2.6_ablations/s2.6.4_representation_ablations.md)

## The question

P2.2f asked whether a trained parser's analysis helps the formalizer, and found two answers that point apart:

- **An analysis in step 1's prompt does not help** the model's step 1: SPRING's AMR as text, as facts or with
  spaCy's entities, IBM's AMR, or the model's own, leave it at 29 to 34 of S2.2f.1's 68 cells against 31 with none
  (L-M2.35, L-M2.36).
- **The rules over a parse, with no model, write a step 1 right on 56 of the 68** (58 on the reading), and the
  model shown that step 1 as its start copies it (L-M2.37); completed by a theory written by hand it reaches the Zebra
  puzzle's published answer (L-M2.83). **What the model does not do is that theory**: in the one shot, steps 2 and 3
  after the rules' step 1 (`einaf from-text --step1`) reach no answer of the Zebra puzzle, and of the sixteen word
  problems and puzzles as many as without it ([S2.2f.3's record](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md#record)).

So step 1 by rules is the reading the formalizer lacked, and the model's part moves to steps 2 and 3, whose work is
the kinds, the descriptions' readers and the theory (L-M2.84). **Is that the formalizer from here on?** It changes
what P2.2d corrects (step 2 and 3's prompts and grammars over the rules' names and descriptions, not step 1's
reading), what S2.6.4 measures as its input-side arm, and it brings a Python environment and two parsers (spaCy on
the CPU is enough for the rules over its parse) into every run of the formalizer.

## The default that stands

**Nothing changes before the user rules.** The formalizer's step 1 stays the model's; `--step1` and `--start` are
options of EinAf, the rules' step 1 an arm, measured as S2.6.4's input-side arm when S2.6.4 runs, and P2.2d reads this
phase's verdict as an item, not a requirement.
