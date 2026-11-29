# E-178 — A closure anywhere turns off the negated-name check's reading of commitments, and the library now writes closures

**Kind:** gap
**Status:** open
**Filed:** by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), 2026-11-29, on `f4d74f79`
**Owner:** none yet

## What

**The load's check of a conclusion `(not ?x)` whose variable can hold a name reads a commitment's facts only where
the program writes no closure at all.** `ein_ir::from_ir`'s `refuse_negated_names` counts the positions of a
declared relation the `(solve …)` lists leave among the hypotheses as holding a name, since a commitment states a fact
of one over the program's names; and it skips that reading wherever any `(__closed__ …)` is written, a fact's or a
rule's conclusion, whichever relation it closes (`closure_written`). Under
[Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md) the
library closes its selecting words with written facts, so every program that imports `std.algebra`, `std.slots`,
`std.bijection`, `std.elim`, `std.typing` or `std.debts` now has a closure, and the check reads no commitment there:
by the code, a program whose `(not ?x)` can hold a name only through a blind commitment would load where, before,
it was refused. No probe of that is banked: the entry is the code's reading, for whoever takes it up.

## Evidence

The check's code, `from_ir.rs` around `closure_written`. No corpus program moved: every exit code of the corpus's
3 421 cells is what it was (`corpus_exits.txt` gained the described programs' cells and changed none), so no program
of the corpus is refused today by that reading alone with one of those modules imported.

## What it costs the application

Nothing measured. The skip reads closures by presence, not by the relation they close; a check that left out only
the closed relations would keep the refusal where it was.
