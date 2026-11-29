# L-M2.82 — What one fact a sentence leaves to the theory: a clause's missing place, a description's `the`, the parse's words for a pronoun and a brand

**Status:** closed by [S2.2f.2c](../../s2.2f.2c_the_rules_step_1_to_the_answer.md), 2026-11-29: a theory written
once after the step-1 program reads each of them, one rule a clause relation, a bare noun's description a thing of
its kind, a pronoun by a coreference, the three descriptions written alike one term, and *the right of* by one rule
([L-M2.84](../../../findings/text-analysis/L-M2.84-what-a-step-2-must-bring-after-the-rules-step-1-counted.md) counts it); the questions it raised
stay open on their defaults, which held
**Found:** by [S2.2f.2b](../../s2.2f.2b_one_fact_a_sentence.md), 2026-11-29
**Owner:** [S2.2f.2c](../../s2.2f.2c_the_rules_step_1_to_the_answer.md), and the questions it raised
([Q-M2.55](../../../open_questions/formalizer/Q-M2.55-where-does-the-described-thing-stand-in-its-clause.md),
[Q-M2.56](../../../open_questions/formalizer/Q-M2.56-is-a-noun-with-no-determiner-a-description-or-its-kind.md),
[Q-M2.57](../../../open_questions/formalizer/Q-M2.57-is-a-nouns-own-preposition-a-description-or-part-of-the-key.md))

## What

The shape carries each sentence (L-M2.81); what it does not say, a theory that reads it must:

- **Where the described thing stands in its clause.** The clause leaves its place out: `(the man (smoke
  Chesterfields))` is the man who is the subject of *smoke*, `(the house (be_kept (the horse)))` the house that is
  the place of *is kept*, `(the person (smoke-02_ARG1 old_gold))` AMR's ARG0. A theory needs one rule a clause's
  relation and count to put the thing back (Q-M2.55). The six texts' clauses: 6 over spaCy's Zebra puzzle (2 relative
  clauses, 4 prepositions), 8 over SPRING's, 1 in the seating.
- **`the` is the reading's mark of a description, not the article.** A noun the text writes with no article is
  described too, `(the coffee)`, `(the tea)`, `(the snail)` for *snails*; a noun a number counts is the kind it counts,
  an atom, `(be five house)` (Q-M2.56). 40 things on the 24 runs are called by such a kind.
- **The parse's words come through.** AMR writes a pronoun as a concept, which no role tells from a common noun, so
  the rules describe it, `(the he)`, `(the they)` (apples, together); spaCy reads *Kools* as a common noun, `(the
  kool)`, once each in sentences 8 and 12, one term by its identity (E-147); SPRING's `parliament` and its road named
  Chesterfields are carried.
- **Descriptions written alike are one term, and only three are**: `(the kool)` (spaCy, XFM), a right join, and IBM's
  two bare houses, a wrong one from its misparse. No other two things of the 24 programs share a written form.
- **A noun's own preposition under the verb's is a description now** (Q-M2.57): *to the right of the ivory house* is
  `(be_immediately_to green_house (the right (of ivory_house)))` where S2.2f.2a's key read `be_immediately_to_right_of`;
  *a row of three chairs* is `(the row (of three chair))`. AMR's `:source` is a clause, `(the juice (source (the
  orange)))`, where spaCy's compound gives `orange_juice`.

## Evidence

The step-1 programs, `einaf rules run … --parse spring|spacy`; `einaf/tests/by_rules.rs`'
`a_thing_is_written_as_the_text_names_it` (no thing a clause describes is called; no thing the bare atom of a common
noun but the 40 a number counts).

## What it costs

Each is a rule of the theory S2.2f.2c writes after step 1, or a change of the rules on the user's answer to the
question it raised.
