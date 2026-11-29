# L-M2.47 — Rules over a parse's closed vocabulary reach step 1 on as many of the check's cells as the parse itself, with no model

**Status:** open
**Found:** by [S2.2f.2a](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md), 2026-11-27
**Owner:** [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md) (whether the rules' program is given to the model as
step 1's start), [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md)

## What

The rules of `einaf/rules/` read each of the six texts' parses into a step-1 program with no model, naming no word:
**56 of S2.2f.1's 68 cells right over SPRING's graphs, 56 over spaCy's dependency parse (58 on the reading alone)**,
against the model's 41 (43) in S2.2.2's probe and 27 (28) in S2.2.4's steps, and the parsers' own 55 (SPRING) and 56
(spaCy). Wrong on 6 and 3 (1 on the reading), against the model's 22 and 23. **A rule set's program is right where
its parse is**, cell by cell, but for five cells: over SPRING it gains *Old Gold* one name (z10), since the rules call
a thing by its modifier and its concept and SPRING's `gold :mod old` comes out `old_gold`; over spaCy it gains the
two passives of *drink* (z5, z14), since the rules carry the sentence's words in its voice (`be_drunk_in`) and the
parser's adjective *drunk* never shows, and loses the two numbers spaCy reads as words (s2 *three*, z1 *five*), which
no rule may make a numeral of without naming the word. Every one of the 24 programs (six texts under SPRING, XFM,
IBM and spaCy) loads, is monotone, has one name a thing, and has no finding of the contract's check at step 1; the
program loaded again with EinAf's pass derives exactly the facts the step-1 program states.

## Evidence

`python3 plans/m2_nl_to_ir/p2.2f_text_analysis/check/rules_tally.py` (the table, from `cells.tsv` and
`rules_cells.tsv`); `einaf rules run einaf/tests/fixtures/analysis/<text>.json --parse spring|spacy`;
`einaf/tests/by_rules.rs`; [the stage's record](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md#record).

## What it costs

Nothing yet: it is a reading, not a formalization. A step-1 program by rules states no mechanism (H from the blind
enumerator, 13 054 to 14 242 candidates on the Zebra puzzle, as a step 1 by hand's 9 896), names its relations by
the parse's concepts and roles or by the sentence's words (`drink-01_ARG1_location`, `be_drunk_in`), and leaves the
kinds as the parse's nouns: steps 2 and 3 have the same work after it as after the hand's step 1, and more where a
kind must be grouped ([L-M2.48](L-M2.48-what-a-parse-alone-does-not-reach-is-what-needs-a-word-or-a-context.md)).
