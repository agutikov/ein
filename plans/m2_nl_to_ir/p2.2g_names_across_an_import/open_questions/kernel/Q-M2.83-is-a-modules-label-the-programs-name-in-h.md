# Q-M2.83 — Is a module's label, written by the program as an object, left out of H?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; P2.2g's
**Raised 2026-11-27 by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md)**, its proposal's
[§ 3.4](../../proposal/README.md#34-constants-and-labels-e-170-e-174), from
[E-174](../../evaluation/language/E-174-a-modules-label-keeps-the-programs-object-of-that-name-out-of-h.md)

## The question

The blind enumerator guesses over the program's names less every name a declaration writes as a label
([Q-M1f.306](../../../../../docs/decisions/hypotheses/Q-M1f.306-the-guessable-atoms-are-the-programs-names-never.md)),
and a module's labels are names of the program
([Q-M1f.137](../../../../../docs/decisions/imports/Q-M1f.137-an-imported-facts-constants-are-names.md)). So a module
that writes `Thing` as a label keeps the program's object `Thing` out of H: S2.2g.1's `probes/public/label-own.ein`
has `(kind Thing)`, 1 candidate, and `label-hides.ein`, importing such a module, `no candidate`. Is that the design,
or is H narrowed to the labels the program itself writes?

## The options

- **J1** today: kept as the design, labels being shared names and no candidate being about a label; pinned by a
  test across an import, which none holds today (E-175).
- **J2**: only the labels the main file writes leave H; every label of the library a program's blind enumerator
  meets (`Number`, `Digit`, `Input`, …) becomes guessable where the blind enumerator writes.
- **J3**: the user's reading, the label the module's (`lab.Thing`), so no question: the stand-in
  `proposal/standins/user/u-label.ein` guesses `(kind Thing)` (STAND-IN, written by hand in today's Ein).

## The default

**J1**, untested: nothing changes until the user rules.

## The proposal's recommendation

**J1, with the test.** J2 widens H for every program that imports a library with labels; J3 comes only with the
user's reading of constants, at its cost (the proposal's § 3.1).

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: J1, now tested: a module's label is a shared name, and no candidate is about it. The answer about Ein is the decision [Q-M2.83](../../../../../docs/decisions/hypotheses/Q-M2.83-a-modules-label-is-a-shared-name.md), written by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md).
