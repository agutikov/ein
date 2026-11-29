# E-177 — A rule over every closure reads the library's closures of its selecting words

**Kind:** weakness
**Status:** **closed 2026-11-29**, by the user's ruling, *"E-177 - No labels"*, and by
[S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md), which makes it true: a library module declares the words a
theory is selected by with no label, so that no search guesses one, and writes no closure of them. The library writes
no closure of its selecting words, `tests/stdlib/closure/02_closed_and_satisfied.ein` and its refused twin
`examples/ein-bugs/closed-and-owing.ein` state their claims as before [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md),
and the program answers them (§ [The ruling](#the-ruling-2026-11-29))
**Filed:** by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), 2026-11-29, on `f4d74f79`
**Owner:** the user's ruling; [S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md)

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

## The ruling, 2026-11-29

The user: *"E-177 - No labels"*, on the option put to them as *"declare the selecting words with no labels. A relation
with no labels is never guessed, so no closures are needed: no answer moves, E-178's spread from the library goes
away, and the labels R, Isa, Index, … don't keep a program's objects of those names out of H. The cost is that the
declaration no longer names the roles of its places; the described programs carry them."* The decision is
[Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md), rewritten
by [S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md); before against after over every corpus entry, no exit
code moved and the one answer that moved is this entry's, back to what it was before S2.2g.3 (the stage's record).
