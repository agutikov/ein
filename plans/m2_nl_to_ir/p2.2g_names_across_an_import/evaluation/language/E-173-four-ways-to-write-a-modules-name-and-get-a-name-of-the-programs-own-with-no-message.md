# E-173 — Four ways to write a module's name and get a name of the program's own, with no message

**Kind:** weakness
**Status:** fixed 2026-11-29 by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`): the first and second ways are refused at load ([Q-M2.81](../../../../../docs/decisions/imports/Q-M2.81-a-short-name-an-imported-module-declares.md)), the third is one more declaration of the module's relation ([Q-M2.43](../../../../../docs/decisions/imports/Q-M2.43-a-files-declaration-of-a-modules-relation-is-one.md)), and the fourth, a dotted name under another file's alias, stays the main file's own, as the design keeps it, held by `imports_full_names.rs`' `the_import_tables_other_cells`
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** the user's ruling of [Q-M2.81](../../open_questions/kernel/Q-M2.81-is-a-short-name-a-module-the-file-imports-declares-refused-unless-listed-or-declared.md) and Q-M2.43, which [S2.2g.2's proposal](../../proposal/README.md) asks with its options (§ 3.7); the fix, [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md)

## What

**Four ways to write a module's name and get a name of the program's own, with no message.** Each loads, answers,
and leaves the module's rule and the program's fact apart:

1. **A short name not listed**: `likes` beside `(import m :symbols (tag))` is the program's own relation
   (Q-M1f.236,
   which says *nothing warns*; [E-11](../../../evaluation/stdlib/E-11-a-theory-selected-under-a-name-the-file-does-not-list-is.md)
   for a theory's activator).
2. **A macro's call not listed**: `(fond ?a ?b)` beside `(import m)`, whose macro is `m.fond`, is a premise over a
   relation `fond` nothing states; the guard against an unimported macro reads `std.macro`'s names alone.
3. **A declaration under an alias**: `(relation a.likes …)` beside `(import m :as a)` makes `a.likes` the program's
   own relation ([Q-M2.43](../../open_questions/kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md);
   no decision says it).
4. **Another file's alias**: `inner.likes`, where a module the program imports writes `(import m :as inner)`, is a
   dotted name of no module and no alias of the program's, so a name of its own
   ([Q-M1f.239](../../../../../docs/decisions/imports/Q-M1f.239-a-program-declares-no-name-under-the-full-name.md):
   *a dotted name whose prefix is no module of the program is a name like another*).

Every other wrong spelling of a module's name is refused with a line: a prefix that names nothing the module
declares (Q-M1f.251), a full name of a module no import brings (Q-M1f.238), a listed name the module does not
provide (Q-M1f.250), a declaration under a module's full name (Q-M1f.239).

## Evidence

The probes of [`probes/table/`](../../probes/table/), each with `ein solve`:
[`n1-unlisted-undeclared.ein`](../../probes/table/n1-unlisted-undeclared.ein) `(fan ?a)` → Cy alone, the program's
`(likes Ann Tea)` unread; [`n3-macro-unlisted.ein`](../../probes/table/n3-macro-unlisted.ein) `(pfond ?a)` → no
row; [`n1-aliased-declared.ein`](../../probes/table/n1-aliased-declared.ein) `(fan ?a)` → Cy, `(a.likes ?a ?b)` →
Ann Tea; [`n15-inner-alias.ein`](../../probes/table/n15-inner-alias.ein) `(inner.likes ?a ?b)` → Ann Tea,
`(m.likes ?a ?b)` → Cy Milk, Kim Tea, `(fan ?a)` → Cy, Kim. Exit 0, nothing on stderr, each.

## What it costs the application

A model that writes a theory's name in a way the file does not bind gets a program that loads and answers something
else, as E-11 found of the commonest case. The design of S2.2g.2 decides, for each, whether it stays a name of the
program's own, is refused, or reaches the module.
