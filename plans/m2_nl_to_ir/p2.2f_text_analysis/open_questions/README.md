# P2.2f — open questions: the phase's

The questions the phase raises for the user, for [the milestone's ledger](../../open_questions/README.md), kept as it
keeps its own: one file a question, `<topic>/<id>-<slug>.md`, its id the next free `Q-M2.<n>` of the milestone's one
sequence, which [the milestone's ledger](../../open_questions/README.md#questions-of-a-phase) names. The defaults the
plan took are in [its README](../README.md#defaults-taken-at-the-plan); the questions it reads, raised before it,
are the milestone's. **An answer about Ein is a file under `docs/decisions/`**, under the id of its question,
written with the change that makes it true.

**At the phase's close** what is open moves to [the milestone's `open_questions/`](../../open_questions/README.md),
under the same topic; what is ruled stays in the phase's folder.

## Index

Filed by S2.2f.1, S2.2f.2 and S2.2f.2a, 2026-11-27, from the user's review of S2.2f.2a, 2026-11-29, and by S2.2f.2b
the same day, and by S2.2f.2c the same day, from the phase's reserved block (Q-M2.50 to Q-M2.59, all taken; a later
stage takes the milestone's next free; S2.2f.4 took Q-M2.47, 2026-11-29).

| id | question | topic | status | default that stands |
|---|---|---|---|---|
| [Q-M2.50](formalizer/Q-M2.50-does-q11-reach-the-rule-based-parts-of-the-trained-tools.md) | Does Q11's ruling reach the rule-based parts of the trained tools, and WordNet? | `formalizer` | **ruled 2026-11-27**: no, *"those are external universal tools"* | none is a grammar of English; a tool whose vocabulary covers arbitrary text is evaluated by the check (S2.2f.2's forms show words only from a learned aligner; RBW's may be shown too) |
| [Q-M2.51](formalizer/Q-M2.51-does-every-fact-of-the-analysis-quote-its-sentence.md) | Does every fact of the analysis quote its sentence, or a sentence's facts once? | `formalizer` | **ruled 2026-11-27**: yes | every fact quotes it, as the plan asks |
| [Q-M2.52](../../open_questions/formalizer/Q-M2.52-are-rules-over-a-parses-labels-in-an-order-of-english-constructions-within-q11.md) | Are rules over a parse's labels, written in an order of English constructions, within the condition and Q11? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | within: they name only the parse's closed vocabulary, held by the check |
| [Q-M2.53](formalizer/Q-M2.53-is-a-sentence-one-fact-its-noun-phrases-descriptions.md) | Is a sentence one fact, its noun phrases descriptions? | `formalizer` | **ruled 2026-11-29**: yes, *"should have one fact per sentence"* | [S2.2f.2b](../s2.2f.2b_one_fact_a_sentence.md) writes it |
| [Q-M2.54](formalizer/Q-M2.54-is-a-modified-noun-one-thing-or-a-property-of-its-head.md) | Is a modified noun one thing, or a property of its head? | `formalizer` | **ruled 2026-11-29**: one thing, `red_house` as `orange_juice`; a colour the theory's (`examples/zebra4.ein`, *"3 - yes"*) | the rules already write it; S2.2f.2b keeps it, S2.2f.2c completes it with zebra4's theory |
| [Q-M2.55](../../open_questions/formalizer/Q-M2.55-where-does-the-described-thing-stand-in-its-clause.md) | Where does the described thing stand in its clause? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | left out, as the plan wrote it; the theory knows each clause relation's place |
| [Q-M2.56](../../open_questions/formalizer/Q-M2.56-is-a-noun-with-no-determiner-a-description-or-its-kind.md) | Is a noun with no determiner a description, or its kind? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | a description, `(the coffee)` as `(the dog)`; a noun a number counts its kind, `(be five house)` |
| [Q-M2.57](../../open_questions/formalizer/Q-M2.57-is-a-nouns-own-preposition-a-description-or-part-of-the-key.md) | Is a noun's own preposition under the verb's a description of it, or part of the key? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | a description, `(the right (of ivory_house))`, `(the row (of three chair))`; AMR's `:source` a clause |
| [Q-M2.58](../../open_questions/formalizer/Q-M2.58-is-a-membership-the-rules-write-a-kind-or-one-of-a-partitions-things.md) | Is a membership the rules write a thing's kind, or one of a partition's things? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | the rules write `instance` as now, a thing's kind; a theory that partitions keeps a membership of its own (`is-a`) |
| [Q-M2.59](../../open_questions/formalizer/Q-M2.59-does-step-1-carry-the-sentences-order-as-a-moment.md) | Does step 1 carry the sentences' order as a moment? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | no; a step 2 brings it, and a word problem whose sentences change what is so is not completed after the rules' step 1 |
| [Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md) | Is step 1 the rules' program over a parse from here on, the model writing steps 2 and 3, or does the model keep step 1? | `formalizer` | open; **moved to the milestone's at the phase's close** (2026-11-29) | nothing changes before the user rules: the formalizer's step 1 stays the model's; the rules' step 1 an arm S2.6.4 measures and an item P2.2d reads |
