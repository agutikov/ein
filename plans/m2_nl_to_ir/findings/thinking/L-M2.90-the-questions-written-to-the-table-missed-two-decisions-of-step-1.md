# L-M2.90 — The questions written to the table missed two decisions of step 1, and two ask nothing step 1 writes

**Status:** open
**Found:** by [S2.2b.1](../../p2.2b_guided_thinking/s2.2b.1_questions_by_hand.md), 2026-11-29, writing the analyses by hand before the steps
by hand of the contract's six texts and the prompts' three examples
**Owner:** [P2.2b](../../p2.2b_guided_thinking/README.md), whose questions now ask the two; [P2.2d](../../p2.2d_formalizer_corrected/README.md),
whose cut of the steps ([Q-M2.36](../../open_questions/formalizer/Q-M2.36-how-are-the-three-steps-cut.md)) deals
them again

## What

The phase's table of [the questions](../../p2.2b_guided_thinking/README.md#the-questions) was written from the user's list before any
analysis by hand. Written to it, an analysis by hand could not determine its step 1 on four texts of the nine:

- **A sentence that denies.** The seating's *Cy does not sit in the first chair* is a stored negation in the hand's
  step 1; no row of the table asks a sentence's polarity, the decision [L-M2.18](../model/L-M2.18-a-sentence-s-polarity-and-a-thing-s-kind-go-wrong-in-silence.md)
  found going wrong in silence. `## Sentences` now asks `states:`, `denies:` or `asks:`.
- **The moments.** The hand's step 1 of `apples`, `together` and `more` writes `Start`, `After` and `Now` as arguments
  of its statements: *the sentences' order is their time*. The table deals *processes* to steps 2b and 3, as the rules
  that read a change; the moments themselves are step 1's. `## Changes` now asks them of step 1.

And two questions decide nothing step 1 writes as a form of its own:

- **Attributes** (*what does each thing have exactly one of*): its answer is the kinds of the values, which `## Kinds`
  already holds, and the one-to-one step 2 selects. Step 1 is not held to it.
- **The relation a membership is written in** is asked by none: the hand writes `(person Ann)` for `youngest` and
  `(instance Ann Person)` elsewhere. The comparison reads both; the analysis says the kind only.

Of steps 2 and 3: the step-2 ontology, the theory's own relations (`same-house`, `next-to`, the pairs a read-back
needs), the passives a converse needs and the kinds' place (`(type Color Attribute)`), is named by no question but in
the words of `## Groups` and `## Dependencies`; the comparison of steps 2 and 3 holds only the forms that select the
theory, the row's facts, the markers, the rules and the mechanism.

## Evidence

`einaf/contract/TEXT/thinking{1,2,3}.txt` and `einaf/prompts/examples/ID/thinking{1,2,3}.txt`;
`einaf/tests/thinking.rs`, `each_analysis_by_hand_determines_its_step_1_in_both_directions` and
`each_analysis_by_hand_names_what_its_steps_2_and_3_select`, which hold both directions with nothing left over once
the two moves are made.

## What it costs

Nothing for the runs: the questions the model is asked are the moved ones. A step-2 ontology the thinking does not
plan is the step's own to write, as it is with thinking off.
