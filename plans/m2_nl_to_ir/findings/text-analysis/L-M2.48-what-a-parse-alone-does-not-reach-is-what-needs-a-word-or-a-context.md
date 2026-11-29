# L-M2.48 — What a parse alone does not reach by rules is what needs a word or a context, and naming by words joins two things a noun names

**Status:** open
**Found:** by [S2.2f.2a](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md), 2026-11-27
**Owner:** [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md)

## What

On the user's condition a rule names no English word; **a case that would need one is not written and is counted as
not reached**. On the six texts:

- **In the check's cells** (both parses N or W|R): a pronoun, *He* and *they* (a4, t4, t7): no sentence parse
  resolves one; an elided noun, *He gave 2* (a5, t5); *than whom* (m6), which no parse holds; and, over spaCy, a
  number written as a word, *three* and *five* (s2, z1), which a numeral needs the word for (AMR's parsers write the
  digit, so the rules over AMR write `(n z 5)`).
- **Outside the cells**, what the hand's step 1 writes and no rule can: the kinds as the hand groups them (`Drink`,
  `Pet`, `Color`, `Nationality`, `Cigarette`: the rules write each noun's own concept or lemma, `coffee`, `dog`); the
  five houses as five things named by their places (`First` … `Fifth`: the rules write one `house` and its count);
  the moments the word problems' changes imply (`Start`, `After`); a sentence that says the answer (the rules'
  `:goal-text` is the question with its variables).
- **Naming by the parse's words joins things a bare noun names**: *the house* of sentence 11 and *the house* of
  sentence 12 and the five *houses* of sentence 1 are one name, `house`, under both parses, so the step-1 program
  says one house is next to the man with the fox and to the horse's house. A description (a modifier, a relative
  clause) separates things; a bare noun does not. SPRING's sense `green-03` for *green* in sentence 6 parts *the green
  house* from sentence 4's (`green-03_house`, `green_house`), where spaCy keeps one name.

## Evidence

The step-1 programs, `einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spring|spacy`; the cells'
notes in `check/rules_cells.tsv`; [the stage's record](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md#record).

## What it costs

A step 2 after the rules' step 1 groups the kinds and resolves the pronouns the hand's step 1 did; a model given the
rules' program as a start inherits the joined `house`. Each is a word or a context, which is what the model brings.
