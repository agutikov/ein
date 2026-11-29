# E-179 — Fourteen of the library's eighteen declared selecting words have no described program

**Kind:** gap
**Status:** open
**Filed:** by [S2.2g.4](../../p2.2g_names_across_an_import/s2.2g.4_selecting_words_without_labels.md), 2026-11-29
**Owner:** none yet; the user's view of whether every word gets one. [S2.2d.3](../../p2.2d_formalizer_corrected/s2.2d.3_entries_described.md)
describes EinAf's nineteen catalogue entries, which are the described programs there are, and none of the fourteen

## What

**The roles of a selecting word's places are said by a described program for four of the eighteen words only.**
Under the user's ruling of
[E-177](../../p2.2g_names_across_an_import/evaluation/language/E-177-a-rule-over-every-closure-reads-the-librarys-closures-of-its-selecting-words.md)
(*"E-177 - No labels"*), a library module declares the words a theory is selected by with no label, and *"the
described programs carry"* the roles its labels named. The library has nineteen described programs, under
`stdlib/described/`, one an entry of EinAf's catalogue
([S2.2g.3](../../p2.2g_names_across_an_import/s2.2g.3_the_ruling_made_true.md)'s default 2). Of the eighteen relations six modules declare to be
selected by, four are written in one, and their `Write:` fields name every place:

| word | its described program |
|---|---|
| `std.slots`' `slot-partition` | `std.slots.slot-partition.ein`: `(slot-partition R isa sub Super Index)`, each of the five said |
| `std.slots`' `slot-spatial` | `std.slots.slot-spatial.ein`: `(slot-spatial R S isa Index)`, each of the four said |
| `std.algebra`'s `bijective`, `std.bijection`'s `bijection-hierarchy` | `std.bijection.bijective.ein`: `(bijective R)` and `(bijection-hierarchy isa)`, each said |

The other fourteen have none: `std.algebra`'s `join`; `std.bijection`'s `typecheck-hierarchy`; `std.elim`'s
`functional` and `total`; `std.typing`'s `type-hierarchy` and `reflexive`; and `std.debts`' eight, `debts-of-owed`,
`debt-due`, `debt-paid`, `debts-discharged`, `total-owed-of`, `surjective-owed-of`, `slot-owed-room-of` and
`slot-owed-fill-of`. Their places are said by their module's header (S2.2g.4 wrote the forms there, `(join R S U)`,
`(functional R From To)`, `(total R At)`, `(debt-due R J)`) and by the reference's pages under
`docs/ein/user/04-reference/04-stdlib/`, which no gate holds to the module.
[Q-M2.37](../../../../docs/decisions/stdlib/Q-M2.37-a-modules-public-face-is-described-by-programs.md) states a
module's public face as described *"one program a word"*; the words it is selected by are a part of that face, and so
are the requests and results, of which the library's described programs cover the decimal calculator's five.

## Evidence

`ls stdlib/described/` (nineteen files), and each file's `Write:` field; the six modules' declarations
(`grep -n '^(relation' stdlib/algebra.ein stdlib/slots.ein stdlib/bijection.ein stdlib/elim.ein stdlib/typing.ein
stdlib/debts.ein`).

## What it costs the application

Nothing measured. EinAf's catalogue shows its nineteen entries, so the model is shown none of the fourteen words
either way; a step grammar offers each at the count its module writes it at
([S2.2g.4](../../p2.2g_names_across_an_import/s2.2g.4_selecting_words_without_labels.md)'s default on EinAf's counts).
