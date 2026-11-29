# L-M2.81 — One fact a sentence carries every sentence the parse read right, and the check's cells do not see the difference

**Status:** open
**Found:** by [S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md), 2026-11-29
**Owner:** [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md) (whether a theory completes it to the answer),
[S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md)

## What

Read sentence by sentence against what the sentence states (`check/sentences.tsv`, 34 sentences of the six texts):

| | over SPRING | over spaCy |
|---|---|---|
| S2.2f.2a's rules (v1): carried / lost / wrong | 27 / 2 / 5 | 32 / 0 / 2 |
| one fact a sentence (v2) | 30 / 2 / 2 | **34 / 0 / 0** |

- **Over spaCy every sentence is carried.** The two v1 lost were the Zebra puzzle's sentences 11 and 12, the user's
  example: their facts named the man by the brand he smokes and joined every bare `house` and `man`; v2 writes
  `(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))))` and `(be_smoked_in
  (the kool) (the house (next_to (the house (be_kept (the horse))))))`.
- **Over SPRING what is left is the parser's**: Ann dropped from *Ann sits next to Bob*, *by how many* not asked,
  *Chesterfields* a road where the smoking takes place, *Parliaments* the legislature. v2 carries sentences 7, 12 and
  13, where v1 named a smoker by his brand and lost the orange of the juice (`(the juice (source (the orange)))`).
- **Each sentence gives one fact** but seven conjunctions: *Ann, Bob and Cy sit in a row of three chairs* a fact a
  conjunct under every parse (four runs), and *Who has more apples, and by how many?* under the three AMR parsers,
  whose `and` joins two events, a question and a statement.
- **S2.2f.1's 68 cells read the same on v2 as on v1**: 56 / 6 / 6 over SPRING, 56 / 3 / 9 over spaCy (58 on the
  reading), no cell moved. The cells ask whether each hard place of a sentence is read (a voice, a name, a kind, an
  order between two things), not whether the sentence's facts together state it: v1's `(next_to house man)` read *next
  to* in its order and was right on z20. The sentence table is the measure that sees what L-M2.80 found.

## Evidence

`python3 plans/m2_nl_to_ir/p2.2f_text_analysis/check/rules_v2_tally.py` (both tables), `--sentences`, `--cells`;
`einaf rules run einaf/tests/fixtures/analysis/<text>.json --parse spring|spacy [--rules v1]`.

## What it costs

Nothing in the cells; what it changes is whether a theory reading only the facts can reach the text's answer, which
S2.2f.2c measures.
