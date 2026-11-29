# E-174 — A module's label keeps the program's object of that name out of H

**Kind:** weakness
**Status:** closed 2026-11-29: the design, as the user ruled it (J1, [Q-M2.83](../../../../../docs/decisions/hypotheses/Q-M2.83-a-modules-label-is-a-shared-name.md)), now held by `declared_counts.rs`' `a_modules_label_is_no_candidate_of_the_program` ([S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), `f4d74f79`)
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** the user's ruling of [Q-M2.83](../../open_questions/kernel/Q-M2.83-is-a-modules-label-the-programs-name-in-h.md), which [S2.2g.2's proposal](../../proposal/README.md) asks with its options (§ 3.4)

## What

**A module's label keeps the program's object of that name out of H.** The blind enumerator guesses over the
program's names less every name some declaration writes as a label
([Q-M1f.306](../../../../../docs/decisions/hypotheses/Q-M1f.306-the-guessable-atoms-are-the-programs-names-never.md),
[Q-M1f.372](../../../../../docs/decisions/language/Q-M1f.372-ein-has-no-types-a-declarations-slot-names-are.md)), and
a module's labels are names of the program
([Q-M1f.137](../../../../../docs/decisions/imports/Q-M1f.137-an-imported-facts-constants-are-names.md)). So a
library that writes `Thing` as a label takes the program's object `Thing` out of every candidate, though no
declaration of the program's labels it. The other way holds too: a constant a module's rule or fact writes (`Gin`,
`Bo` of the probes' module) is guessed over in the program.

## Evidence

[`probes/public/label-own.ein`](../../probes/public/label-own.ein) and
[`label-hides.ein`](../../probes/public/label-hides.ein), one program with and without `(import lab :symbols
(owns))`, `lab` declaring `(relation owns Person Thing …)` and stating nothing: `ein show hyps` lists `(kind
Thing)`, `note: … H, from blind: 1 candidate`, without the import, and `no candidate` with it.
[`probes/table/n1-closed.ein`](../../probes/table/n1-closed.ein): H, 40 candidates of `pal`, guesses over `Gin`
and `Bo`, which only the module writes. The labels the library writes that programs also write: `Number`, `Thing`,
`Digit`, `Input` among the constants of S2.2g.1's census § C1; 69 of 470 importing programs meet a module's label.
No test holds a label across an import: `ein_infer::hypgen`'s `candidate_objects_drop_signature_atoms_and_primitives`
reads one file.

## What it costs the application

A program whose object is spelled as a word the library uses for a label has it guessed about in no state, in
silence. Whether that is the design (labels are the program's, like every name a module does not declare) or a
leak of the module's vocabulary is the constants' question in S2.2g.2.
