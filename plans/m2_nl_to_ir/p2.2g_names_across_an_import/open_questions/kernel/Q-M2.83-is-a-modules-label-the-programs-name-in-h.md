# Q-M2.83 — Is a module's label, written by the program as an object, left out of H?

**Status:** open; P2.2g's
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
