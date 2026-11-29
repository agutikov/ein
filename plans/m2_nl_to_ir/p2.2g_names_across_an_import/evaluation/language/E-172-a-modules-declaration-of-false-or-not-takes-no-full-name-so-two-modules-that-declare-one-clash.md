# E-172 — A module's declaration of `false` or `not` takes no full name, so two modules that declare one clash

**Kind:** bug
**Status:** fixed 2026-11-29 by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`): a rule named `false` or `not` in two files is refused as one rule declared twice, the line naming both, and the exception to Q-M1f.231 is written ([Q-M2.80](../../../../../docs/decisions/imports/Q-M2.80-the-declarator-the-kernels-words-and-false-and.md)); held by `imports_full_names.rs`' `a_word_below_every_module_is_no_modules`
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** the user's ruling of [Q-M2.80](../../open_questions/kernel/Q-M2.80-is-the-declarator-with-the-kernels-words-and-false-and-not-below-every-module.md), which [S2.2g.2's proposal](../../proposal/README.md) asks with its options (§ 3.5); the fix, [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md)

## What

**A module's declaration of `false` or `not` takes no full name, so two modules that declare one clash.**
[Q-M1f.231](../../../../../docs/decisions/imports/Q-M1f.231-every-name-a-module-declares-has-a-full-name.md) says
*every name a module declares, a relation, a rule or a macro, has one full name*, and
[Q-M1f.557](../../../../../docs/decisions/stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md) lets
a relation, a rule and an alias bind the library's two names. The resolver renames no reserved name
(`ein-ir/src/imports.rs`, `File::full`), so a module's `(relation not Who What …)` is `(relation not Who What)` in
the program and its `(rule false …)` is the rule `false`, under every import shape. Two modules that each declare a
rule `false` are then one name with two bodies, refused; two modules that declare a rule of any other name are two
full names and load.

## Evidence

[`probes/table/n11-declared.ein`](../../probes/table/n11-declared.ein): `ein saturate --dump` lists the declarations
`(relation nd.p T) · (relation not Who What)` and the rules `false · std.core.inconsistent`.
[`n11-declared-twice.ein`](../../probes/table/n11-declared-twice.ein), importing `nd` and `nd2`, each with a rule
`false`: exit 1, `kb load error: conflicting definitions of 'false': same name, different body (at nd2.ein:2:7)`.
`ein-ir/tests/imports_semantics.rs`' `the_librarys_two_names_are_bound_by_a_relation_and_a_rule` holds the first
(*each under the name itself, which no import qualifies*); no test holds the second, and no decision states the
exception to Q-M1f.231.

## What it costs the application

Little today: no corpus program declares either name in a module. It is a cell of S2.2g.1's table where the
decision and the code say two things, for the design to settle.
