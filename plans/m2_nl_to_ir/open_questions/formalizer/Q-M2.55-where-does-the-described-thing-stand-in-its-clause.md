# Q-M2.55 — Where does the described thing stand in its clause?

**Status:** open

**Raised 2026-11-29 by [S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md)**, writing a described noun phrase as a
nested term ([Q-M2.53](../../p2.2f_text_analysis/open_questions/formalizer/Q-M2.53-is-a-sentence-one-fact-its-noun-phrases-descriptions.md), ruled).

**The question.** A clause describes a thing by a fact of the clause's other things, *the head's own place left out*
(the plan's shape): *the man who smokes Chesterfields* is `(the man (smoke Chesterfields))`, *the house where the
horse is kept* is `(the house (be_kept (the horse)))`. The man is the subject of *smoke*, the house the place of *is
kept*; nothing in the term says which. In the six texts every relative clause's thing is its subject (spaCy's `who`,
AMR's `:ARG0-of`) but one, sentence 12's *where* (`:location-of`); a clause whose thing is its object (*the dog the
Spaniard owns*) would be written `(the dog (own Spaniard))`, as a clause whose thing is its subject and its object
the Spaniard would. A theory reading a description to its thing ([S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md))
needs the place, so it must know it for each clause relation, one rule each, or the term must say it.

**The default that stands**: left out, as the plan wrote it; the theory knows each clause relation's place, one rule
a relation and count (the six texts have 6 clause relations and counts over spaCy, 7 over SPRING).

**The alternatives.**

1. **The default.**
2. **The place marked by a name of EinAf's in it**: `(the man (smoke it Chesterfields))`, `(the house (be_kept (the
   horse) it))`, where the parse marks it (spaCy's relative pronoun's label and position, AMR's inverse role); a clause
   relation then has the statement's count and places, `smoke` at two, and one theory rule reads every clause. A
   relative clause with no pronoun (*the dog the Spaniard owns*) is marked by its missing label (spaCy) or its role
   (AMR). `_` is refused by Ein, so the name is a word of EinAf's vocabulary.
3. **The place in the key**: `(the man (smoke_subject Chesterfields))`, the place spelled from the parse's label or
   role (`nsubj`, `ARG0`), a relation a clause and place.
4. **The passive for the object**, as `examples/zebra3.2.ein` writes `(the Chesterfields (is smoked by) Man)`: needs
   the verb's other voice, which no rule can make from a word.
