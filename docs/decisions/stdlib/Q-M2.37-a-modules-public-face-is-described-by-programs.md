# Q-M2.37 — A module's public face is described by programs in the library's tree

A module's public face, the words it is selected by, the requests it answers and the results it writes
([Q-M2.45](../imports/Q-M2.45-a-module-owns-what-it-declares-and-imports-order.md)), is described by programs in
the library's own tree, `stdlib/described/`, one program a word. Each is named by the full name it describes,
`std.algebra.symmetric.ein`, `std.slots.slot-partition.ein`, `std.math.decimal-arith.add.ein`; the name holds a
dot, and a module's name `std.x.y` is the file `x/y.ein`, so no import reaches a described program and none is a
module. Its header says, field by field:

```lisp
;;; std.algebra · symmetric
;;;
;;; For:     R is symmetric: R a b gives R b a, and a stored negation is mirrored too.
;;; Write:   `(symmetric R)`; R a relation of two places the program declares, `symmetric` listed
;;;          from std.algebra.
;;; Gives:   for every held (R a b), the fact (R b a); …
;;; Gives H: nothing.
;;; Needs:   nothing else; with no held fact of R the rule fires on none.
```

what the word is for, how a program writes it and the role of each argument, what it gives in facts and in H, and
what it needs, with what the kernel shows where a need is unmet. Then the program, which runs with a claim: the gate
runs every described program as a corpus entry and holds every claim it states, so the description and the theory
it describes cannot part. A library given by `$EIN_STDLIB` carries its own under the same folder, and its manifest
lists them beside its modules.

**Everything else of a module is its circuit**, the relations its rules write and read on the way to a result: no
described program offers it.

**Why.** The user's ruling, on the user's words *"Probably stdlib, or other lib the LLM can import, should carry NL
description/documentation of existing rules when it selects what to use."* A description kept apart from the
library drifts from it; one that is a program the gate runs does not. A keyword beside `:why` would be a change of
the syntax, which a description in a program's comments does not need.

**Held by.** `stdlib/described/`; `ein-cli/tests/stdlib_described.rs`:
`every_described_program_says_what_it_describes_and_holds_its_claims`; `ein_ir::stdlib::DESCRIBED` and
`Source::modules`, which lists no described program; every described program's corpus entry, its `test` run held
by `ein-cli/tests/corpus_cli.rs`.
