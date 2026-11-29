# Q-M1f.239 — A program declares no name under the full name of a module it imports, but its relation again

The main file may not declare a name under the full name of a module the program imports, but a relation the module
declares: `(relation m.mine …)` beside an import of `m`, where `m` declares no relation `mine`, is refused at load, on
every command, and so is a rule or a macro under any of `m`'s names. A full name of `m` is one `m` declares.
`(relation m.likes …)`, where `m` declares the relation `likes`, is one more declaration of it
([Q-M2.43](Q-M2.43-a-files-declaration-of-a-modules-relation-is-one.md)). A dotted name whose prefix is no module of
the program and no alias of the file is a name like another.

**Why.** A full name names one declaration of one module wherever it is written; a program that could add to a
module's names would make a full name mean something the module never declared. Declaring the module's relation
again adds no name: the relation stays the module's.

**Held by.** `ein-ir/tests/imports_full_names.rs`: `the_refusals`, the declaration refused and a dotted name of
no module's prefix loaded; `a_files_declaration_of_a_modules_relation_is_one_more_declaration_of_it`.
