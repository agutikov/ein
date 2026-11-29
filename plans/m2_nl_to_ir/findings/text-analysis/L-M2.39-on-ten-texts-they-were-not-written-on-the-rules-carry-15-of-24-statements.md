# L-M2.39 — On ten word problems they were not written on, the rules' step 1 loads every time and carries 15 of the 24 statements: a sentence of two clauses, a conjunct's number and an indirect object are where it fails

**Status:** open
**Found:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md); then whoever writes the rules again
([Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md)) and
[S2.6.4](../../p2.6_ablations/s2.6.4_representation_ablations.md)

## What

The rules of one fact a sentence (`einaf/rules/*.v2.ein`) were written on the six texts with steps by hand, where
over spaCy they carry 34 of 34 sentences (S2.2f.2b). S2.2f.3 parsed the ten word problems of S2.2.4 that no recorded
analysis held (`tools/more_texts.sh`, no model) and ran the same rules on them, unchanged
([`arms/sentences_ten.tsv`](../../p2.2f_text_analysis/arms/sentences_ten.tsv), each sentence with its facts and its reason):

- **Every program loads**, *not decided* at root, and none has a finding of the contract's check at step 1 or of a
  fact inside a fact at step 2.
- **Of the 24 sentences that state something: 15 carried, 4 lost, 5 wrong; of the 10 questions, 9 carried, 1 lost.**
- **Lost**: the first clause of a sentence of two joined by a comma (*Bob has 5 apples, Alice has 3 pears.*: only
  Alice's; three texts), *of pencils, 144 pencils in each*, and the second ask of *how many does each class get,
  and how many are left over?*
- **Wrong**: a conjunct's number replaced by the first's (*Bob has 5 apples and 2 pears.* is `(have Bob (n z 5) apple)
  (have Bob (n z 5) pear)`; *Carol has 9 apples and a box that holds 3* gives Carol nine boxes); an indirect object
  and an adverb written into the relation's name (`(give_Alice Bob (n z 2) apple)`, `(have_Now Bob (n z 5))`).

## Why it matters

The rules' 56 of 68 cells and 34 of 34 sentences were measured on the texts they were written on. On texts they were
not, they fail on constructions the six do not hold, quietly: each program loads and passes the check. The rules
close a vocabulary of the parse, not a grammar of English, as the user's condition asks (Q-M2.52's default), and so a
construction they do not walk is lost or misplaced rather than refused. Whether step 1 by rules carries a family is
measured on that family's texts, which is S2.6.4's question, not read off the six.
