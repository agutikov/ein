# Q-M2.57 — Is a noun's own preposition under the verb's a description of it, or part of the key?

**Status:** open

**Raised 2026-11-29 by [S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md)**, rewriting the rules over spaCy's parse
to one fact a sentence.

**The question.** S2.2f.2a's rules folded a noun under the verb's preposition, and that noun's own preposition, into
the key: *The green house is immediately to the right of the ivory house* was `(be_immediately_to_right_of green_house
ivory_house)`, *Ann, Bob and Cy sit in a row of three chairs* `(sit_in_row_of Ann three chair)`. One fact a sentence
with a thing as the text names it makes the noun a thing a preposition describes: `(be_immediately_to green_house
(the right (of ivory_house)))`, `(sit_in Ann (the row (of three chair)))`. The rules cannot tell *the right of* (a
complex preposition, a relation) from *a row of* (a thing): both are a `pobj` with a `prep` of its own, and only the
word differs. The same question in AMR: *orange juice* is `juice :source orange`, which the stage reads as a clause,
`(the juice (source (the orange)))`, where spaCy's compound gives one thing, `orange_juice`
([Q-M2.54](../../p2.2f_text_analysis/open_questions/formalizer/Q-M2.54-is-a-modified-noun-one-thing-or-a-property-of-its-head.md)); S2.2f.2a's rules dropped `:source`.

**The default that stands**: a description, for both, uniformly: the noun is a thing the text names (*the right*, *a
row*), and the preposition a clause of it; AMR's `:source` a clause.

**The alternatives.**

1. **The default.**
2. **Part of the key, as before**: the relation keeps every word between its things, `be_immediately_to_right_of`,
   and *the row* is a word of the relation, not a thing; AMR's `:source` a modifier, `orange_juice`.
3. **A description where the noun has a determiner of its own and is no head of a further phrase**, part of the key
   otherwise: depends on the parse's labels alone, but *the right* has one too, so it parts nothing on these texts.
