# Q-M2.59 — Does step 1 carry the sentences' order as a moment?

**Status:** open

**Raised 2026-11-29 by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md)**, completing the rules' step 1
of *apples* and *together* with the theory of the steps by hand.

**The question.** *Bob has 5 apples. He gave 2 to Alice. How many apples does Bob have?* The steps by hand read the
sentences' order as time: `(has Bob (n z 5) Apple Start)`, `(gave Bob (n z 2) Apple Alice Start After)`, and the
question asked `After`. The rules' step 1 writes `(have Bob (n z 5) apple)`, `(give_to He (n z 2) Alice)` and the
question `(have Bob ?x3 apple)`, with no moment, and none can be added after it: a theory reads facts, and no fact
says which sentence it came from (only its `:source`, a string no rule reads). Completed by the hand's theory, the
giving takes 2 from every count Bob has and the question answers 5, 3 and 1. The parses carry a verb's tense (spaCy's
`Tense=Past`, AMR none) but not the order; EinAf's pass knows each statement's sentence.

**The default that stands**: step 1 carries no moment, as the rules write it; a step 2 brings it, and a word problem
whose sentences change what is so is not completed by a theory after the rules' step 1.

**The alternatives.**

1. **The default.**
2. **The pass writes each statement's sentence as a fact a theory reads**, `(said S1 (have Bob (n z 5) apple))`, or
   the sentence as a last place of every statement and question, from which a theory makes the moments; the
   question's moment is its own sentence, after every statement.
3. **The rules write a verb's tense** where the parse gives one (spaCy's `Tense`; AMR's `:time`), which says past and
   present but not the order of two pasts.
4. **Step 1 writes moments only where a sentence changes what another stated** (a giving, a coming, a leaving): a
   reading of the verb's meaning, which no rule over a closed vocabulary can make; the model's.
