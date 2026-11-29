# Q-M2.81 — A short name an imported module declares is refused unless the file lists or declares it

A short name that a module the file imports declares is written only where the file lists it from an import, or
declares it. Written otherwise, the file cannot say which it means, the module's name or one of its own, and the
load refuses it, on every command, at the name:

<!-- output -->
```text
kb load error: unlisted.ein:3:2: 'likes' is a name drinks declares, which this file neither lists nor declares — list it, write drinks.likes, or declare it to make it the file's own
```

It holds of every name a module declares, a relation, a rule or a macro, in every place a file writes a name: a
fact's relation, an argument, an activator, a macro's call. It reads the imports the file writes: a module the file
reaches through another module's import is not one of them, and `std.core`, which every program gets with no import
line ([Q-M1f.551](../stdlib/Q-M1f.551-std-core-is-loaded-into-every-program.md)), is not counted; a file that imports
it by a line reads its names as it reads any module's. A bare import and an alias bind no short name, so a file
that imports `drinks` whole or as `d` writes `drinks.likes` or `d.likes`. **A file that declares the name owns it**:
`(relation likes …)` beside an import of `drinks` that does not list `likes` is the file's own relation, which
`drinks`' rules do not read, and that is how a file shadows a module's name. A function's name of `std.bool.gates`
is a name the module declares, so a program that imports the module writes each function it names listed, in full
or by an alias, as a relation and as a gate's argument alike.

**Why.** The user's ruling. A short name is local to the file that binds it, and one short name bound to two full
names in a file is refused ([Q-M1f.234](Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md)); a name a file
writes unbound, beside an import whose module declares it, is the same ambiguity, and read as the file's own it
gave a program that loads and answers something else, in silence: a theory's word written unlisted selected
nothing. Shadowing stays possible, and is said, by a declaration.

**Held by.** `ein_ir::imports`, the resolver's map of a file's names; `ein-ir/tests/imports_full_names.rs`:
`a_short_name_an_imported_module_declares_is_listed_declared_or_refused`; `ein-cli/tests/imports_by_full_name.rs`:
`a_programs_own_names_beside_the_calculator`; `ein-infer/tests/bool_theory.rs`; every corpus program, which loads
under it.
