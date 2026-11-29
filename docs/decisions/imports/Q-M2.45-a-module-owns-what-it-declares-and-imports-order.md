# Q-M2.45 — A module owns what it declares, and imports order the modules above `std.core`

**What a module owns.** An import brings its module whole into one knowledge base
([Q-M1f.247](Q-M1f.247-every-import-brings-its-module-whole.md)), and a rule matches every fact whose atoms it
names, whichever file wrote the fact. What a design of names decides is, for each name a file writes, the atom it
denotes, and a name is of one of three kinds:

| kind | the names | the atom it denotes |
|---|---|---|
| below every module | `relation` `absent` `open` `eq` `neq` `and` `or` `__closed__`, and the library's `false` `not` | one atom in every file, which no file owns and no import qualifies ([Q-M2.80](Q-M2.80-the-declarator-the-kernels-words-and-false-and.md)) |
| declared | a relation, a rule or a macro a file declares | the declaring file's: a module's has a full name, the module's name, a dot and the name ([Q-M1f.231](Q-M1f.231-every-name-a-module-declares-has-a-full-name.md)); the main file's keep their names |
| shared | every other name: an object, a label, a relation no file declares | one atom a spelling, in every file ([Q-M1f.137](Q-M1f.137-an-imported-facts-constants-are-names.md)) |

So a module owns the names it declares, and its facts and rules are the program's. Values are shared across files:
the calculator computes with the digits a program writes, and the library's rules read labels through variables.

**The order imports make.** Imports form a partial order, with `std.core` at the bottom: a cycle is refused, and so
is a module or a program that imports itself (`import cycle: c1.ein -> c2.ein -> c1.ein`). `std.core` is below every
file, loaded into every program once, last, with no import line
([Q-M1f.551](../stdlib/Q-M1f.551-std-core-is-loaded-into-every-program.md)). A program's load is the set of modules
below its imports, closed downward, each module read once; these loads form a lattice under union and intersection.
The modules themselves need not: two modules may have no module above both and none below both, and Ein requires
no lattice of modules.

**What is public.** A module's public face is the words it is selected by
([Q-M2.82](../stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md)), the requests it answers and the
results it writes, each described by a program in the library's tree
([Q-M2.37](../stdlib/Q-M2.37-a-modules-public-face-is-described-by-programs.md)). Everything else of a module is its
circuit, the relations its rules write and read on the way to a result: a program may write a circuit's name by its
full name, and every state shows its facts, but no page, description or described program offers it. Nothing is
enforced: a module has no export list ([Q-M1f.232](Q-M1f.232-a-module-has-no-export-list.md)), reserves no relation
([Q-M1f.319](Q-M1f.319-no-module-reserves-its-names.md)) and re-exports nothing.

**Why.** The user's ruling, on the user's questions *"every module has it's atoms, facts and rules; modules form a
lattice with import (are they?); what and where we want to be feasible/exposed/public and what hidden/private"*. A
module system scopes bindings, what a file defines; scoping values would make `7` in two files two numbers, and the
library rests on values shared across files. A name is a handle on facts every rule can match, so hiding one would
protect nothing a description does not say; what a program needs from a module is to know which words are for it.

**Held by.** `ein_ir::imports` (`Resolver`'s walk, which refuses a cycle, and `CORE`); `ein-ir/tests/imports_full_names.rs`:
`the_users_dependency_graph`, `the_import_tables_other_cells`; `ein-ir/tests/imports_semantics.rs`;
`ein-cli/tests/import_facts.rs`, a module written in place answering as its import; the described programs under
`stdlib/described/`, which `ein-cli/tests/stdlib_described.rs` holds.
