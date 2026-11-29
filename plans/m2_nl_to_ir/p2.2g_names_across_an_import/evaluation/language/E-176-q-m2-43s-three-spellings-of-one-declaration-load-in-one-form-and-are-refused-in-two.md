# E-176 — Q-M2.43's three spellings of one declaration load in one form and are refused in two

**Kind:** bug
**Status:** fixed 2026-11-29 by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`): the three spellings are one more declaration of the module's relation each, and answer alike ([Q-M2.43](../../../../../docs/decisions/imports/Q-M2.43-a-files-declaration-of-a-modules-relation-is-one.md)); held by `import_invariance.rs`' `a_relation_declared_again_answers_alike_in_the_three_spellings` and `declared_counts.rs`' `a_relation_declared_again_under_an_import_is_the_modules_in_every_spelling`
**Filed:** by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md), 2026-11-27, on `563ba6d4` (the binary of
`87d5db47`)
**Owner:** [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), under the ruling of
[Q-M2.43](../../open_questions/kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md)

## What

**One program, written in the three import forms, loads in one and is refused in the other two.**
[Q-M1f.249](../../../../../docs/decisions/imports/Q-M1f.249-the-answer-does-not-depend-on-the-import-form.md) says
*a program one form refuses, the others refuse*, and `import_invariance.rs` rewrites a program into each form by
writing every name it takes from a module listed, in full, or under an alias. A program that declares the relation
it takes from m, rewritten so, is:

- listed: `(import m :symbols (likes …))` and `(relation likes …)`, **refused**, *'likes' is bound to two full
  names* ([Q-M1f.234](../../../../../docs/decisions/imports/Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md));
- in full: `(import m)` and `(relation m.likes …)`, **refused**, *the program declares 'm.likes', a full name of m*
  ([Q-M1f.239](../../../../../docs/decisions/imports/Q-M1f.239-a-program-declares-no-name-under-the-full-name.md));
- aliased: `(import m :as a)` and `(relation a.likes …)`, **loads**, and the declaration makes `a.likes` a relation
  of the program's own, which m's rule never reads (E-173's third way).

## Evidence

[`proposal/cases/`](../../proposal/cases/), each with `ein solve --no-search`:
[`c3-listed-declared.ein`](../../proposal/cases/c3-listed-declared.ein) exit 1,
[`c5-full-declared.ein`](../../proposal/cases/c5-full-declared.ein) exit 1,
[`c4-aliased-declared.ein`](../../proposal/cases/c4-aliased-declared.ein) exit 0 with `(a.mfan ?a)` → Cy alone.
No corpus program has the shape (`proposal/census_r.py`, its count A: 0), so the corpus sweep that holds Q-M1f.249
never meets it.

## What it costs the application

Nothing in the corpus. It is the one place where today's Ein is not consistent with a decision it holds. Either
answer of Q-M2.43 removes it: all three refused (the smallest change, the proposal's § 7), or all three a second
declaration of m's relation (the recommendation, its § 6).
