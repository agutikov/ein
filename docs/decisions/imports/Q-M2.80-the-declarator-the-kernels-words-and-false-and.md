# Q-M2.80 — The declarator, the kernel's words and `false` and `not` are below every module

Below every module are the words no file owns: the kernel's, `relation`, `absent`, `open`, `eq`, `neq`, `and`, `or`
and `__closed__`, and the standard library's two, `false` and `not` (`ein_core::RESERVED`). Each is one atom in every
file. No import lists one and no prefix qualifies one: `m.relation`, `a.relation` under an alias, and `:symbols
(relation)` are refused, and so is the same of every other word below every module.

<!-- output -->
```text
kb load error: relation-prefixed.ein:3:2: 'drinks.relation' names nothing: relation is below every module, the word every file declares with; drinks' declarations are facts of it
```

**There is no `m.relation`.** A module's `relation` and a program's are one word: the module `drinks` declares
`(relation drinks.likes Person Drink)`, a fact of the same `relation` a program's declarations are facts of. So a
library rule that reads `(relation ?R …)` reads every file's declarations, which is how `std.contradiction` pairs a
fact with its stored negation for every relation a program declares
([Q-M1f.557](../stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md)). A module's `(false)` is the
fact `std.core`'s rule reads, and its `(not X)` the fact `std.contradiction`'s rules read beside `X`.

**A declaration of `false` or `not`, in any file, binds the shared atom and takes no full name**: a module's
`(relation not Who What …)` is the relation `not`, and its `(rule false …)` the rule `false`. So two files that each
declare a rule of one such name declare one rule twice, and the load refuses it, naming both:

<!-- output -->
```text
kb load error: nd2.ein:2:7: 'false' is declared as a rule by nd and by nd2 — false and not take no full name, so two modules' rules of one such name are one rule declared twice
```

`std.core`, the module every program gets, is the bottom of the order imports make
([Q-M2.45](Q-M2.45-a-module-owns-what-it-declares-and-imports-order.md)).

**Why.** The user's ruling. The kernel reads a declaration through one word of its own and reads no theory's name
([Q-M1f.436](../engine/Q-M1f.436-the-kernel-reads-no-theorys-name.md)): a declarator per module would give a
program's declarations to one module's rules and to no other's, so the library's theories of relations would each
need the program's declarations written again. A module's `(false)` spelled `m.false` would be no fact `std.core`'s
rule reads. The words were never a module's to export.

**Held by.** `ein_ir::imports`, the resolver's map and table of a file's names; `ein-ir/tests/imports_full_names.rs`:
`a_word_below_every_module_is_no_modules`; `ein-ir/tests/imports_semantics.rs`:
`reserved_names_are_reserved_through_every_import_route` and `a_selection_names_and_the_module_comes_whole`.
