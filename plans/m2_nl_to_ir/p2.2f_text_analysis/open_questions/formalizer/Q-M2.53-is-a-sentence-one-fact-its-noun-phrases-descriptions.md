# Q-M2.53 — Is a sentence one fact, its noun phrases descriptions?

**Status:** ruled by the user, 2026-11-29

**Ruled by the user, 2026-11-29**, on the rules' step 1 for the Zebra puzzle
([L-M2.80](../../findings/text-analysis/L-M2.80-the-rules-split-a-sentence-into-facts-that-do-not-carry-it.md)):
*"It looks like we 1 - should have one fact per sentence, because facts like … are either wrong or don't at least
don't have same information as NL text."* Then, to the proposal of one fact a sentence with each noun phrase a
nested description built from the parse: *"1 - yes, write points into p2.2f next stage, plan one or more several
stages for improvement of einaf/rules. 2 - yes"*, the second item being the stage that rewrites the rules over spaCy
and over AMR to it.

**Read as** (which the user may correct):

- **A sentence of the text is one fact of step 1**: its statement, its denial or its question, quoting the sentence,
  as each `zebra3.x` encoding writes a sentence. No rule of the reading makes a second fact of a sentence's
  preposition, adverb or relative clause.
- **A thing of the sentence is written as the text names it**: a name as a name; a head with its modifiers as one
  thing ([Q-M2.54](Q-M2.54-is-a-modified-noun-one-thing-or-a-property-of-its-head.md)); and a noun phrase the text
  describes by a clause or a preposition as a **description**, a nested term built from the parse:
  *the man who smokes Chesterfields lives in the house next to the man with the fox* is one fact,

  ```text
  (live_in (the man (smoke Chesterfields))
           (the house (next_to (the man (with fox))))
           :source "The man who smokes Chesterfields lives in the house next to the man with the fox.")
  ```

  in the shape `zebra3.2.ein` writes a description, `(the Coffee (is drunk in) House)`. The term's exact form is
  [S2.2f.2b](../../s2.2f.2b_one_fact_a_sentence.md)'s to settle within that.
- **Which descriptions name the same thing is the theory's**, as in `zebra3.2.ein`, not a side effect of naming: no
  thing is named by its clause's object, and no two things share a name because a noun is bare.
- It holds for both rule sets, over spaCy's parse and over AMR, and for what the rules write, not for the analysis
  the parse is read from.
