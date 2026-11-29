# Q-M2.83 — A module's label is a shared name, and no candidate is about it

A label a module's declaration writes, `Thing` in `(relation owns Person Thing …)`, is a shared name: one atom a
spelling, in every file ([Q-M2.45](../imports/Q-M2.45-a-module-owns-what-it-declares-and-imports-order.md)). The
blind enumerator proposes no candidate about a label, whichever file writes it
([Q-M1f.306](Q-M1f.306-the-guessable-atoms-are-the-programs-names-never.md)), so a program that writes `Thing` as an
object of its own and imports a module that writes it as a label guesses nothing about `Thing`:

<!-- output -->
```text
$ ein show hyps label-own.ein
note: label-own.ein: H, from `blind`: 1 candidate
(kind Thing)
$ ein show hyps label-hides.ein
note: label-hides.ein: H, from `blind`: no candidate
```

`label-hides.ein` is `label-own.ein` with an import of a module that declares `(relation owns Person Thing …)`. The
library's labels are such names too, `Number`, `Digit`, `Input` and the others its declarations write; a word a
theory is selected by is declared with no label
([Q-M2.82](../stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md)), so the roles of its places are
no label of the library's, and a program's object `R` or `Index` is a candidate as any object is.

**Why.** The user's ruling. A label is a name a declaration writes in a place, which the kernel reads as a type
role and never guesses; it is no module's own, since a module owns only the names it declares. Leaving out of H only
the labels the main file writes would grow H by every library label a program's blind enumerator meets, and R with
it.

**Held by.** `ein-cli/tests/declared_counts.rs`: `a_modules_label_is_no_candidate_of_the_program`;
`ein_infer::hypgen::candidate_objects`.
