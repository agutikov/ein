# Q-M2.54 — Is a modified noun one thing, or a property of its head?

**Status:** ruled by the user, 2026-11-29

**Ruled by the user, 2026-11-29**, on the same step 1: *"2nd - look at `orange_juice` and `red_house`, why we
decided to pick a house color as an Attribute, and orange juice as an atom? In other problem there could be 5
different juices that we mix into 5 coctails, or anything else - we probably can write new zebra4 variant where we
have 5 houses of different colors as obejcts `red_house`, `green_house`, also have `middle_house`, `first_house` and
program would search for order of colored houses and some equality relation between colored houses and positions of
houses."* To the proposal of `examples/zebra4.ein`: *"3 - yes"*.

**Where the asymmetry is.** The rules of [S2.2f.2a](../../s2.2f.2a_parses_to_step1_by_rules.md) treat the two alike:
a thing is called by its modifiers' words and its head (spaCy parses *red* as an adjective, `amod`, and *orange* as a
noun, `compound`; the rules read both), so the step-1 program has `red_house` and `orange_juice`, of kinds `house` and
`juice`. The hand's encodings do not: `zebra.ein` and `zebra2.ein` make a colour a value a house has (`color-loc
Red`) and a drink one value (`OrangeJuice`); `zebra3.1.ein` abbreviates *the green house* to `Green`
([Q-M2.38](../../../open_questions/formalizer/Q-M2.38-is-a-description-abbreviated-to-its-word-or-written-as-a-term.md),
whose default is that abbreviation); `zebra3.3.ein` makes the adjective a relation, `(green House)`. That split is
what the hand knows of the puzzle (five houses, a colour each), not what the text says.

**Read as** (which the user may correct):

- **A noun with its modifiers is one thing, named by their words**, `red_house` as `orange_juice`, of its head's kind,
  in what the rules write; nothing in step 1 makes a modifier a property of its head.
- **That a colour is what a house has, and the place of a house in the row, are the theory's**: `examples/zebra4.ein`
  is the encoding that says so, with the five coloured houses and the houses named by their places as things, the
  search the order of the coloured houses and an equality between a coloured house and a place's house. It is the
  hand's reference for what the rules write, and [S2.2f.2c](../../s2.2f.2c_the_rules_step_1_to_the_answer.md)
  completes the rules' step 1 with its theory.
- It bears on Q-M2.38, the milestone's, which stays open: `zebra4.ein` is a third form beside the abbreviation and
  the term, a thing named by the whole phrase.
