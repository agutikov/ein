# L-M2.84 — What a step 2 must bring after the rules' step 1, counted: on the Zebra puzzle 79 forms over spaCy and 78 over SPRING, mostly kinds and the descriptions' readers; on the word problems a coreference and a moment

**Status:** open
**Found:** by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md), 2026-11-29
**Owner:** [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md),
[P2.2d](../../p2.2d_formalizer_corrected/README.md) (what step 2 is given)

## What

Each theory written after the rules' step 1 (`einaf/tests/fixtures/theories/`) is in sections; `einaf::by_rules::
theory::brings` counts its forms by section, and every section but `Theory` is what the step-1 program does not carry
and a step 2, by a model or by hand, must bring ([L-M2.48](L-M2.48-what-a-parse-alone-does-not-reach-is-what-needs-a-word-or-a-context.md)
listed them; here they are counted on programs that reach the answer):

| text | parse | kinds | count | row | names | coreference | verbs | descriptions | a step 2's, in all | the theory |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the Zebra puzzle | spaCy | 37 | 5 | 4 | 4 | 0 | 10 | 19 | **79** | 66 |
| the Zebra puzzle | SPRING | 35 | 5 | 4 | 2 | 1 | 10 | 21 | **78** | 66 |
| the seating | spaCy | 2 | 1 | 2 | 0 | 0 | 2 | 0 | **7** | 13 |
| the seating | SPRING | 2 | 1 | 2 | 0 | 0 | 1 | 0 | **6** | 13 |
| *apples* | both | 0 | 0 | 0 | 0 | 2 | 0 | 0 | **2**, and a moment no form can write | 6 |
| *together* | both | 0 | 0 | 0 | 0 | 4 | 0 | 0 | **4**, and a moment | 10 |
| *more*, *youngest* | both | 0 | 0 | 0 | 0 | 0 | 0 | 0 | **0** | 6, 4 |

- **Kinds, the most** (the Zebra puzzle's 29 memberships over spaCy and 27 over SPRING, and zebra4's 8 types): of the
  theory's 29 over spaCy the rules give the same kind to 7 (the five coloured houses, the two smokers), another to 9
  (a nationality `NORP`, a brand `PRODUCT` or `ORG`, `juice`, and a house named by its place `house`), none to 13
  (the ten bare nouns' descriptions, *Spaniard*, and Old Gold and Lucky Strike, which no sentence names alone); over
  SPRING 6, 10 (`person`, `gold`, `product`, `road`) and 11. **And the rules' `instance` cannot be the partition's
  membership on the Zebra puzzle**: it gives a house named by its place its head's kind, `(instance first_house
  house)`, which zebra4's partition reads as one of the five, and root dies, the core that membership
  ([Q-M2.58](../../open_questions/formalizer/Q-M2.58-is-a-membership-the-rules-write-a-kind-or-one-of-a-partitions-things.md));
  the theory's is `is-a`. On the seating and *youngest* the rules' kinds serve as they stand (`PERSON`, `chair`).
- **Count and row**: the five places *five houses* stands for and the third chair of *three chairs*, which the rules
  write as a word or a numeral, never as things; and the order the text speaks of and never states.
- **Names**: what a name built of other words says of its thing, `(stands-at first_house first)`, `(smokes
  Old_Gold_smoker Old_Gold)` (over SPRING the smokers are descriptions, read by a clause's reader instead).
- **Coreference**: *He* is Bob, *they* Bob and Alice (`He`, `(the he)`, `(the they)`), and SPRING's `green-03_house`
  the green house of `green_house`; the Zebra puzzle over spaCy needs none, a description written alike being one
  term (`(the kool)`).
- **Verbs**: each relation of the rules a relation of the theory, `(includes live_in lives-in)`, and back for the two
  relations the questions are asked in.
- **Descriptions**: one reader a clause relation, which knows the place the clause leaves out
  ([Q-M2.55](../../open_questions/formalizer/Q-M2.55-where-does-the-described-thing-stand-in-its-clause.md)'s
  default held): five over spaCy (`smoke`, `next_to`, `with`, `be_kept`, *the right* `of`) and five over SPRING
  (`smoke-02_ARG1`, `smoke-02_location`, `location_next-to`, `have-03_ARG1`, `keep-01_ARG1`), and a collector of the
  things a statement names, kept off a relation the theory derives (E-148).
- **A moment**: a word problem whose sentences change what is so is asked after the change; no fact of the step-1
  program says when, and a theory cannot say it of facts that do not
  ([Q-M2.59](../../open_questions/formalizer/Q-M2.59-does-step-1-carry-the-sentences-order-as-a-moment.md)).
- What the rules give and the theory does not need: the statements, one a sentence; the answer query; the numbers as
  numerals; and, on the small texts, the kinds.

## Evidence

`einaf rules run … --theory …`, the summary's line *it brings*; `einaf/tests/by_rules.rs`'
`the_rules_step_1_completed_by_a_theory_written_after_it`, which pins each run's sections, and
`what_the_zebra_puzzles_answer_rests_on`; `python3 plans/m2_nl_to_ir/p2.2f_text_analysis/check/theory_tally.py`
(the table, and the kinds the rules give).

## What it costs

Nothing today. It is what a step 2 after the rules' step 1 is asked to write; on the Zebra puzzle most of it is kinds
the hand groups, the one thing no rule over a parse's closed vocabulary can name.
