# L-M2.80 — The rules' step 1 splits a sentence into facts that do not carry it

**Status:** closed by [S2.2f.2b](../../s2.2f.2b_one_fact_a_sentence.md), 2026-11-29: its rules write one fact a sentence and a described thing as a nested term, carrying every sentence over spaCy ([L-M2.81](../../../findings/text-analysis/L-M2.81-one-fact-a-sentence-carries-every-sentence-the-parse-read-right.md)); whether a theory completes it to the answer is [S2.2f.2c](../../s2.2f.2c_the_rules_step_1_to_the_answer.md)'s
**Found:** by the user's review of [S2.2f.2a](../../s2.2f.2a_parses_to_step1_by_rules.md)'s record, 2026-11-29
**Owner:** [S2.2f.2b](../../s2.2f.2b_one_fact_a_sentence.md)

## What

The user, reading the step-1 program `einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy` writes:
*"It looks like we 1 - should have one fact per sentence, because facts like `(live_in Chesterfields house :source
"The man who smokes Chesterfields lives in the house next to the man with the fox.") (next_to house man :source "The
man who smokes Chesterfields lives in the house next to the man with the fox.") (with man fox :source "The man who
smokes Chesterfields lives in the house next to the man with the fox.")` are either wrong or don't at least don't have
same information as NL text."*

The three facts come from S2.2f.2a's design (its default 5, `einaf/rules/spacy.v1.ein`'s head; the rules over AMR
do the same with their roles):

- **A relative clause is no statement, and it names its head by the clause's object**: *the man who smokes
  Chesterfields* is `Chesterfields`, and the program writes `(instance Chesterfields man)`, the brand a man. The
  clause's verb is dropped.
- **A noun's preposition is a statement of its own**: *the house next to the man with the fox* is `house`, with
  `(next_to house man)` and `(with man fox)` beside the sentence's statement.
- **A bare noun is called by its head word**: `house` and `man` are one name each for every house and man the text
  leaves unmodified, so the program joins them ([L-M2.48](../../../findings/text-analysis/L-M2.48-what-a-parse-alone-does-not-reach-is-what-needs-a-word-or-a-context.md)
  found the join; this is its cause in the rules' design). Sentence 12 gives `(be_smoked_in kool house)` and
  `(next_to house horse)` on the same `house`; sentence 1 gives `(instance house house)`.

What the sentence states, that the Chesterfields smoker's house is next to the fox owner's house, is in none of the
three facts nor in the three together: their arguments are not the sentence's things. The check's cells
(S2.2f.1's) did not see it, because no cell asks whether a sentence's facts together say what the sentence says.

## Evidence

The step-1 program above; `einaf/rules/spacy.v1.ein`'s head (*"A thing's preposition, or adverb with a preposition,
is a statement of its own. A thing is called by its modifiers' words (amod, compound) and its head word …; a thing
with none, described by a relative clause, by the clause's object"*); spaCy's parse of sentence 11,
`check/runs/spacy-en_core_web_trf/zebra.tsv` (`man` ← `relcl` `smokes` ← `dobj` `Chesterfields`; `house` ← `advmod`
`next` ← `prep` `to` ← `pobj` `man` ← `prep` `with` ← `pobj` `fox`).

## What it costs

A step 1 that does not carry its text cannot be completed to the text's answer by any theory: the theory reads the
facts, not the sentence. [Q-M2.53](../../open_questions/formalizer/Q-M2.53-is-a-sentence-one-fact-its-noun-phrases-descriptions.md)
rules the shape that carries it; S2.2f.2b rewrites the rules to it, and
[S2.2f.2c](../../s2.2f.2c_the_rules_step_1_to_the_answer.md) measures whether it is carried by completing the program
to the answer.
