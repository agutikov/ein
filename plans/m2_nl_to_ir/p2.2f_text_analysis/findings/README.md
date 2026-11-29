# P2.2f — findings: the phase's

What the phase finds that is neither a finding of Ein ([its evaluation](../evaluation/README.md)) nor a question for
the user ([its open questions](../open_questions/README.md)): of EinAf, the plan, the process, the model, the host.
One file a finding, `<topic>/L-M2.<n>-<slug>.md`, its id the next free of the milestone's one sequence, which
[the milestone's findings](../../findings/README.md) names.

**At the phase's close** what is open moves to [the milestone's `findings/`](../../findings/README.md), under the same
topic; what is closed goes with the phase's folder.

## Index

Filed by S2.2f.1, S2.2f.2 and S2.2f.2a, 2026-11-27, from the phase's reserved block (L-M2.40 to L-M2.49, all
taken; a later stage of the phase takes **L-M2.80** to L-M2.84, as the coordinator set aside). L-M2.80 filed 2026-11-29
from the user's review of S2.2f.2a; L-M2.81 and L-M2.82 by S2.2f.2b the same day; L-M2.83 and L-M2.84 by S2.2f.2c
the same day, which closed L-M2.82. The phase's block is taken; a later stage takes the milestone's next free.

| id | finding | topic | status | owner |
|---|---|---|---|---|
| [L-M2.40](text-analysis/L-M2.40-trained-parsers-read-the-six-texts-right-where-step-1-misread-them.md) | Trained parsers read the six texts right on most of the cells where step 1 misread them | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md) (S2.2f.2 wrote what passed) |
| [L-M2.41](text-analysis/L-M2.41-the-zebra-puzzle-s-brands-and-its-passive-of-drink-are-where-parsers-misread.md) | The Zebra puzzle's brand names and its passive of *drink* are where trained parsers misread | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md) |
| [L-M2.42](text-analysis/L-M2.42-coreference-across-sentences-is-the-analyses-gap.md) | Coreference across sentences is the analyses' gap | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md) (S2.2f.2: the analysis carries a pronoun as the parser wrote it) |
| [L-M2.43](text-analysis/L-M2.43-word-senses-give-common-nouns-their-kinds-and-read-every-name-as-a-word.md) | Word senses give the common nouns their kinds and read every name as a word | `text-analysis` | open | [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.44](toolchain/L-M2.44-the-text-analysis-environment-needs-two-pythons-and-four-workarounds.md) | The text-analysis environment needs two Pythons and four workarounds, and takes 47 GB | `toolchain` | open | every stage that runs a parser |
| [L-M2.45](text-analysis/L-M2.45-the-facts-form-is-four-times-the-text-forms-in-the-models-tokens.md) | The facts form is four times the text forms in the model's tokens, and every form fits step 1's prompt | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md), [Q-M2.51](../open_questions/formalizer/Q-M2.51-does-every-fact-of-the-analysis-quote-its-sentence.md) |
| [L-M2.46](text-analysis/L-M2.46-only-ibms-parser-aligns-a-node-to-its-word-by-what-it-learned.md) | Only IBM's parser aligns a node to its word by what it learned, and the default analysis shows no word | `text-analysis` | open | [Q-M2.50](../open_questions/formalizer/Q-M2.50-does-q11-reach-the-rule-based-parts-of-the-trained-tools.md), [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md) |
| [L-M2.47](text-analysis/L-M2.47-rules-over-a-parses-closed-vocabulary-reach-step-1-on-as-many-cells-as-the-parse.md) | Rules over a parse's closed vocabulary reach step 1 on as many of the check's cells as the parse itself, with no model | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.48](text-analysis/L-M2.48-what-a-parse-alone-does-not-reach-is-what-needs-a-word-or-a-context.md) | What a parse alone does not reach by rules is what needs a word or a context, and naming by words joins two things a noun names | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.49](text-analysis/L-M2.49-the-two-parses-reach-complementary-cells-and-name-a-voice-two-ways.md) | The two parses reach complementary cells, 61 of 68 between them, and name an active and a passive two ways | `text-analysis` | open | [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.80](text-analysis/L-M2.80-the-rules-split-a-sentence-into-facts-that-do-not-carry-it.md) | The rules' step 1 splits a sentence into facts that do not carry it (the user's review, 2026-11-29) | `text-analysis` | closed by S2.2f.2b (L-M2.81) | [S2.2f.2b](../s2.2f.2b_one_fact_a_sentence.md) |
| [L-M2.81](text-analysis/L-M2.81-one-fact-a-sentence-carries-every-sentence-the-parse-read-right.md) | One fact a sentence carries every sentence the parse read right (34 of 34 over spaCy, 30 over SPRING), and the check's cells do not see the difference | `text-analysis` | open | [S2.2f.2c](../s2.2f.2c_the_rules_step_1_to_the_answer.md), [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.82](text-analysis/L-M2.82-what-one-fact-a-sentence-leaves-to-the-theory.md) | What one fact a sentence leaves to the theory: a clause's missing place, a description's `the`, the parse's words for a pronoun and a brand | `text-analysis` | closed by S2.2f.2c (L-M2.84) | [S2.2f.2c](../s2.2f.2c_the_rules_step_1_to_the_answer.md); Q-M2.55, Q-M2.56, Q-M2.57 |
| [L-M2.83](text-analysis/L-M2.83-the-rules-step-1-completed-by-a-theory-reaches-the-zebra-puzzles-answer.md) | The rules' step 1, completed by a theory written once after it with no fact edited, reaches the Zebra puzzle's answer as R's one state over both parses; what keeps the other texts from theirs is the parse's or a moment | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../s2.2f.4_verdict.md) |
| [L-M2.84](text-analysis/L-M2.84-what-a-step-2-must-bring-after-the-rules-step-1-counted.md) | What a step 2 must bring after the rules' step 1, counted: 79 forms over spaCy and 78 over SPRING on the Zebra puzzle, mostly kinds and the descriptions' readers; on the word problems a coreference and a moment | `text-analysis` | open | [S2.2f.3](../s2.2f.3_step1_with_the_analysis.md), [S2.2f.4](../s2.2f.4_verdict.md), [P2.2d](../../p2.2d_formalizer_corrected/README.md); Q-M2.58, Q-M2.59 |
