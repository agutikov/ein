# E-177 — A rule over every closure reads the library's closures of its selecting words

**Kind:** weakness
**Status:** open, for the user's view: the one corpus answer [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) moved,
restated as the right answer (`f4d74f79`)
**Filed:** by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), 2026-11-29, on `f4d74f79`
**Owner:** none yet; the user's view of whether a library's closure is a fact a program reads like another

## What

**A rule over every closure reads the library's closures of its selecting words.** Under
[Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md) each
library module that a program selects by a relation declares it and, by the stage's default, closes it with a written
`(__closed__ R)` fact, so that no search guesses a fact of it, as the calculator closes its relations. A closure is a
fact of the program: a rule that matches `(__closed__ ?R)` reads it. `tests/stdlib/closure/02_closed_and_satisfied.ein`
lifts every closure into `(closed-here ?R)` and claimed R's one state held `(closed-here r)` alone; with
`std.algebra` imported it now holds `(closed-here std.algebra.bijective)` and `(closed-here std.algebra.join)` too,
and its claim is restated so (its refused twin `examples/ein-bugs/closed-and-owing.ein` likewise).

## Evidence

`ein solve tests/stdlib/closure/02_closed_and_satisfied.ein` and `ein oracle` on it, before (`5b0d4878`'s binary on
its tree) and after: the query `(closed-here ?R)` answers `r` before, and `r`, `std.algebra.bijective`,
`std.algebra.join` after. Of every corpus file under `ein solve`, `ein show hyps` and `ein oracle`, it is the one
whose answer moved.

## What it costs the application

Nothing of EinAf's: no program of its reads a closure. A program that reads closures to say which of its own
relations are fixed now meets the library's too; the alternatives the stage weighed (a declaration of no argument,
or no closure) moved the read-out's `outside` row or the blind enumerator's candidates instead (the stage's record,
defaults).
