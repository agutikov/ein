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

Filed by S2.2f.1, S2.2f.2 and S2.2f.2a, 2026-11-27, and from the user's review of S2.2f.2a, 2026-11-29, from the
phase's reserved block (Q-M2.50 to Q-M2.59; the next free is **Q-M2.55**).

| id | question | topic | status | default that stands |
|---|---|---|---|---|
| [Q-M2.50](formalizer/Q-M2.50-does-q11-reach-the-rule-based-parts-of-the-trained-tools.md) | Does Q11's ruling reach the rule-based parts of the trained tools, and WordNet? | `formalizer` | **ruled 2026-11-27**: no, *"those are external universal tools"* | none is a grammar of English; a tool whose vocabulary covers arbitrary text is evaluated by the check (S2.2f.2's forms show words only from a learned aligner; RBW's may be shown too) |
| [Q-M2.51](formalizer/Q-M2.51-does-every-fact-of-the-analysis-quote-its-sentence.md) | Does every fact of the analysis quote its sentence, or a sentence's facts once? | `formalizer` | **ruled 2026-11-27**: yes | every fact quotes it, as the plan asks |
| [Q-M2.52](formalizer/Q-M2.52-are-rules-over-a-parses-labels-in-an-order-of-english-constructions-within-q11.md) | Are rules over a parse's labels, written in an order of English constructions, within the condition and Q11? | `formalizer` | open | within: they name only the parse's closed vocabulary, held by the check |
| [Q-M2.53](formalizer/Q-M2.53-is-a-sentence-one-fact-its-noun-phrases-descriptions.md) | Is a sentence one fact, its noun phrases descriptions? | `formalizer` | **ruled 2026-11-29**: yes, *"should have one fact per sentence"* | [S2.2f.2b](../s2.2f.2b_one_fact_a_sentence.md) writes it |
| [Q-M2.54](formalizer/Q-M2.54-is-a-modified-noun-one-thing-or-a-property-of-its-head.md) | Is a modified noun one thing, or a property of its head? | `formalizer` | **ruled 2026-11-29**: one thing, `red_house` as `orange_juice`; a colour the theory's (`examples/zebra4.ein`, *"3 - yes"*) | the rules already write it; S2.2f.2b keeps it, S2.2f.2c completes it with zebra4's theory |
