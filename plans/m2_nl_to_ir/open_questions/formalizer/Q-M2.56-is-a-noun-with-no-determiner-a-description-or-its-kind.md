# Q-M2.56 — Is a noun with no determiner a description, or its kind?

**Status:** open

**Raised 2026-11-29 by [S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md)**, writing a bare noun as `(the HEAD)`
([Q-M2.53](../../p2.2f_text_analysis/open_questions/formalizer/Q-M2.53-is-a-sentence-one-fact-its-noun-phrases-descriptions.md), ruled: *"no two things share a name
because a noun is bare"*).

**The question.** The plan writes every common noun with no modifier and nothing describing it as a description,
`(the dog)`, never the atom other things share. The rules apply it to every such noun, so a noun the text writes with
no article is a description too: *Coffee is drunk in the green house* is `(be_drunk_in (the coffee) green_house)`,
*The Old Gold smoker owns snails* `(own Old_Gold_smoker (the snail))`, *Who drinks water?* `(drink ?x16 (the
water))`; spaCy's *Kools*, which it reads as a common noun, `(the kool)`; and AMR's pronouns, concepts no role tells
from a noun, `(the he)`, `(the they)`. A noun a number counts is the exception the stage took: the kind it counts, an
atom, `(be five house)`, `(have Bob (n z 5) apple)`, as the steps by hand write `Apple` a kind. English writes a
mass noun or a bare plural for a kind (*coffee*, *snails*) and *the* for one thing (*the dog*), and spaCy's parse
says which, by a determiner's `det` label and its feature `Definite=Def` (closed vocabulary, readable by a rule); AMR
does not.

**The default that stands**: every bare common noun a description, `(the coffee)` as `(the dog)`, and a counted noun
its kind; `the` is the reading's mark of a description, not the article.

**The alternatives.**

1. **The default.**
2. **No determiner, its kind; a definite one, a description** (spaCy only): `(be_drunk_in coffee green_house)`, `(own
   Old_Gold_smoker snail)`, `(own Spaniard (the dog))`; AMR keeps the default, or writes every concept with no
   determiner of its own as its kind.
3. **Every bare noun its kind, an atom** (S2.2f.2a's), with the descriptions alone as terms: the shared `house` of
   L-M2.80 comes back only where a house is bare, which on the six texts it never is (every Zebra house is modified or
   described).
4. **A pronoun its word, as a name** (`He`, as spaCy's `PRON` already is), where AMR's concept is one of a list of
   pronoun concepts: a list of English words, outside the user's condition (2026-11-27).
