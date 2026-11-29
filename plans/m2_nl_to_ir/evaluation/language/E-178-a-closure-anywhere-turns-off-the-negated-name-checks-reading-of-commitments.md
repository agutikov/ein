# E-178 — A closure anywhere turns off the negated-name check's reading of commitments, and the library now writes closures

**Kind:** gap
**Status:** open, narrowed by [S2.2g.4](../../p2.2g_names_across_an_import/s2.2g.4_selecting_words_without_labels.md): the library writes no
closure of its selecting words since the user's ruling of
[E-177](../../p2.2g_names_across_an_import/evaluation/language/E-177-a-rule-over-every-closure-reads-the-librarys-closures-of-its-selecting-words.md), so an import no longer
brings the skip into a program; the general case stays, a closure the program writes, which no corpus program meets
(§ [Since S2.2g.4](#since-s22g4))
**Filed:** by [S2.2g.3](../../p2.2g_names_across_an_import/s2.2g.3_the_ruling_made_true.md), 2026-11-29, on `f4d74f79`
**Owner:** none yet

## What

**The load's check of a conclusion `(not ?x)` whose variable can hold a name reads a commitment's facts only where
the program writes no closure at all.** `ein_ir::from_ir`'s `refuse_negated_names` counts the positions of a
declared relation the `(solve …)` lists leave among the hypotheses as holding a name, since a commitment states a fact
of one over the program's names; and it skips that reading wherever any `(__closed__ …)` is written, a fact's or a
rule's conclusion, whichever relation it closes (`closure_written`). Under
[Q-M2.82](../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md) the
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

## Since S2.2g.4

**The library writes no closure.** The words a theory is selected by are declared with no label and not closed
([S2.2g.4](../../p2.2g_names_across_an_import/s2.2g.4_selecting_words_without_labels.md)), so the spread the entry filed, every program that
imports one of the six modules, is gone. The library's one written closure left is `std.math.digits`' and
`std.math.bits`' of their tables, which they wrote before S2.2g.3 too.

**The general case stays: a closure the program writes, of any relation.** Banked as a probe,
[`probes/negated-name/`](../../p2.2g_names_across_an_import/probes/negated-name), run from that folder:

<!-- output -->
```text
$ ein show hyps open.ein
kb load error: open.ein:8:41: rule 'neg': its :assert writes (not ?x), and ?x can be a name: (q ?x) binds ?x where a commitment can hold a name, q being a declared relation the hypotheses are taken from — not takes a pattern (relation argument …) or a variable bound to a fact: it is the stored negation of one fact, and a name is no fact; negation as failure is (absent …)
$ ein show hyps closure.ein
note: closure.ein: H, from `blind`: 1 candidate
(q Ann)
```

`closure.ein` is `open.ein` with `(__closed__ r)`, a closure of a relation `neg` does not read; it loads, and `ein
solve closure.ein` describes R with a state from `{(q Ann)}`, where `neg` concludes `(not Ann)`, the negation of no
fact.

**No corpus program meets it.** A binary of S2.2g.4's tree with the skip taken out (the condition `!closure_written`
dropped from `refuse_negated_names`, built in a scratch copy) loads every one of the 962 corpus programs as the
stage's binary does, by `ein show hyps`: none is refused that loads today, so none loads only by the skip.
