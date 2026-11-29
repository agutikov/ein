# L-M2.83 — The rules' step 1, completed by a theory written once after it with no fact edited, reaches the Zebra puzzle's answer as R's one state over both parses; what keeps the other texts from theirs is the parse's or a moment

**Status:** open
**Found:** by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md), 2026-11-29
**Owner:** [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md)

## What

The rules' step-1 program of one fact a sentence ([S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md)), as `einaf
rules run` writes it, followed by a theory written once by hand over the names the rules write, which quotes no
sentence and asks nothing, and solved by Ein (`einaf rules run … --theory …`):

| text | over SPRING | over spaCy |
|---|---|---|
| the Zebra puzzle | **one state, the published answer**: `Norway_person` drinks water, `Japan_person` owns the zebra | **one state, the published answer**: `Norwegian`, `Japanese`; the whole solution, each man's house, place, drink, brand and pet, the first house the yellow one |
| *youngest* | one state: Cy | one state: Cy |
| the seating | three states, Ann (1) or Bob (2) in the first chair: **the parse's**, SPRING's graph of *Ann sits next to Bob* has no sitter, `(sit-01_ARG2_next-to Bob)` | one state: Bob |
| *more* | one state: Alice, **not by how many: the parse's**, SPRING's graph of the question asks only who has more | one state: Alice, by `(n z 7)` |
| *apples* | one state, three rows, 5, 3 and 1 | the same |
| *together* | one state, no row, as the steps by hand have none | the same |

- **The Zebra puzzle**: `examples/zebra4.ein`'s ontology and theory as they stand but for its statements and the name
  of its membership (`is-a`, not `instance`: L-M2.84), with each parse's kinds of its names and rules that read each
  clause of a description to its thing. Its statements are zebra4's sentence by sentence equal under a renaming on 11
  of 15 over spaCy and 10 over SPRING, and different on the rest for one reason each: a count (*five houses*, both),
  a description where zebra4 abbreviates (sentences 11 and 12, both; *the right of the ivory house* over spaCy; the
  two smokers and *orange juice* over SPRING); no statement is equal word for word
  ([`check/zebra4_statements.tsv`](../../p2.2f_text_analysis/check/zebra4_statements.tsv)).
- **SPRING's two misreadings of the Zebra puzzle do not block it**: *Chesterfields* a road where the man smokes
  (`smoke-02_location`) and *Parliaments* the legislature. The theory's kinds are its own (`(is-a Chesterfields
  cigarette)`, `(is-a (the parliament) cigarette)`), so the rules' `road` is not read, and it reads where a thing is
  smoked, a `:location`, as the same house, as zebra4 reads *are smoked in*. **That reading carries the clue**: with
  it taken out, R has two states (`what_the_zebra_puzzles_answer_rests_on`). The answer over SPRING rests on a reading
  as coarse as the misreading it absorbs.
- ***apples* is what no theory over the step-1 program completes**: the steps by hand read the sentences' order as
  time, `Start` and `After`, and ask the question after the giving; no fact of the step-1 program carries a moment, so
  `(have Bob ?x3 apple)` asks of every count Bob has, the giving takes 2 from every count it finds (5, then 3), and the
  stated 5 stays an answer. *together*'s answer, no row, is the hand's, and says nothing of the rules: an empty theory
  gives it too.

## Evidence

`einaf/tests/by_rules.rs`' `the_rules_step_1_completed_by_a_theory_written_after_it` (the twelve runs, each outcome,
state count and class pinned) and `what_the_zebra_puzzles_answer_rests_on`; `python3
plans/m2_nl_to_ir/p2.2f_text_analysis/check/theory_tally.py` (the comparison with zebra4, the twelve runs, the kinds);
the theories, `einaf/tests/fixtures/theories/`.

## What it costs

Nothing: it is the stage's answer to whether the rules' step 1 carries its text. It carries the Zebra puzzle and the
seating, *youngest* and *more* over spaCy; over SPRING the parse's two losses stay lost, and a moment is what a step 2
must bring to a word problem whose sentences change what is so.
