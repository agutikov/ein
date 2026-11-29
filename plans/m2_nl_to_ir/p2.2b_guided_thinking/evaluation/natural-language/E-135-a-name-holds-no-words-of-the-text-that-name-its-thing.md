# E-135 — A name holds no words of the text that name its thing

**Kind:** gap
**Status:** open
**Filed:** by [S2.2b.1](../../s2.2b.1_questions_by_hand.md), 2026-11-29, on `f8f5ac21`
**Owner:** none; [E-23](../../../evaluation/natural-language/E-23-a-value-has-no-text-of-its-own.md) is its other side,
and [Q-M2.25](../../../open_questions/answer/Q-M2.25-is-a-clause-of-a-sentence-a-source-or-only-the-whole.md) its
nearest question

## What is missing

**The words a thing is named by have no form in Ein.** A thinking guided by the questions decides, under `## Things`,
which phrases of the text name one thing: *the man who smokes Chesterfields* and *Chesterfields* are `Chesterfields`,
*He* is `Bob`, *the house where the horse is kept* is `Horse`. A name is an atom; a string stands only after `:why`,
`:source` and `:goal-text`; and a membership's `:source` quotes the whole sentence, not the phrase. So the decision
leaves the analysis and reaches no program, and nothing a program holds says which words of a sentence its name
stands for.

## Evidence

`einaf/contract/zebra/thinking1.txt`, its `## Things`; `einaf/contract/zebra/step1.ein`, whose header comment says
the same decisions in prose, and whose forms cannot.

## What it costs the application

The coreference a step 1 makes is checked by no reader of the program: the contract's check reads a fact's
`:source` against the text, not a name against the words it replaces; S2.4.4's faithfulness and P1p's sentences of a
fact read the name alone.
