# E-171 — The library reads a program's declarations through the one declarator

**Kind:** strength
**Status:** closed 2026-11-29: the strength stands, as the user ruled it (B2, [Q-M2.80](../../../../../docs/decisions/imports/Q-M2.80-the-declarator-the-kernels-words-and-false-and.md)); held by `declared_counts.rs`' `a_modules_rule_reads_the_programs_declarations_under_every_import_shape` ([S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), `f4d74f79`)
([Q-M2.43](../../open_questions/kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md))
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** the user's ruling of [Q-M2.80](../../open_questions/kernel/Q-M2.80-is-the-declarator-with-the-kernels-words-and-false-and-not-below-every-module.md), which [S2.2g.2's proposal](../../proposal/README.md) asks with its options (§ 3.2)

## What

**The library reads a program's declarations through the one declarator.** `relation` is the kernel's word in
every file and no import qualifies it (`ein_core::RESERVED`), so a module's rule that matches `(relation ?R ?A ?B)`
matches the program's declarations as its own, and a program's rule matches a module's. That is what makes
`(import std.contradiction)` the switch: its `clash-of-0` to `clash-of-6` activate a contradiction rule from every
declaration of the program
([Q-M1f.557](../../../../../docs/decisions/stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md)).
`std.algebra`'s `total`, `surjective`, their `-owed` obligations and `converse-illtyped-*`, `std.bijection`'s
eliminations and `typecheck-setup`, and `std.debts`' requirements read the declaration of the relation they are
activated for, the program's. The kernel reads a module's declarations as the program's too: the blind enumerator
guesses at them, and their labels are never guessed.

## Evidence

[S2.2g.1's census](../../census/census.py), § C2: 174 of 470 corpus programs with an import have a rule of one file
reading a declaration another file writes, 167 of them a module's rule reading the program's (`std.contradiction`
in 174, `std.algebra` in 121, `std.bijection` in 15, `std.debts` in 10), 15 a module's reading another module's,
none a program's rule reading a module's; 293 import a module that declares a relation. The probes, every import
shape of [`probes/table/`](../../probes/table/): `(mdecl ?R ?A ?B)` (the module's rule) and `(pdecl ?R ?A ?B)` (the
program's) both answer `m.likes Person Drink` and `pal Person Person`, the module's and the program's declarations.
`m.relation` and `a.relation` are refused, `'m.relation' names nothing: m declares no 'relation'`, and `:symbols
(relation)` is `not provided by the module: relation` ([`n9-full.ein`](../../probes/table/n9-full.ein),
[`n9-aliased.ein`](../../probes/table/n9-aliased.ein), [`n9-listed.ein`](../../probes/table/n9-listed.ein)).

## What it serves

A theory of relations (a contradiction, totality, a bijection) is written once and reads whatever a program
declares. Under a module-scoped declarator (the user's `m.relation`), `std.contradiction`'s rules would read only
`std.contradiction.relation`, the declarations of a module that declares nothing, unless the program reached that
declarator: the user's open *"how to import `m.relation`"*.
