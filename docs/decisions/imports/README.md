# Decisions: imports

How a program uses a module: full names and short names, what an import brings, where a module is found, and how a
name prints.

- [Q-M1f.91](Q-M1f.91-an-imported-module-is-ein-text-and-a-einb.md) — An imported module is Ein text, and a `.einb` container is refused as one
- [Q-M1f.137](Q-M1f.137-an-imported-facts-constants-are-names.md) — An imported fact's constants are names of the program
- [Q-M1f.138](Q-M1f.138-an-imported-fact-keeps-its-own-provenance.md) — An imported fact keeps its own provenance
- [Q-M1f.139](Q-M1f.139-a-fact-stated-twice-keeps-its-first-statement.md) — A fact stated twice keeps its first statement
- [Q-M1f.143](Q-M1f.143-a-modules-fact-arrives-once-however-many-imports.md) — A module's fact arrives once, however many imports reach it
- [Q-M1f.215](Q-M1f.215-no-import-brings-a-modules-query-solve-config.md) — No import brings a module's query, solve, config or trace
- [Q-M1f.231](Q-M1f.231-every-name-a-module-declares-has-a-full-name.md) — Every name a module declares has a full name, and a file lists the short names it writes
- [Q-M1f.232](Q-M1f.232-a-module-has-no-export-list.md) — A module has no export list
- [Q-M1f.234](Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md) — One short name bound to two full names in one file is refused
- [Q-M1f.235](Q-M1f.235-a-module-has-one-path-from-the-program-files.md) — A module has one path, from the program file's directory
- [Q-M1f.237](Q-M1f.237-a-name-prints-as-the-main-file-writes-it-else.md) — A name prints as the main file writes it, else by its full name
- [Q-M1f.238](Q-M1f.238-a-full-name-of-a-module-no-import-brings-is.md) — A full name of a module no import brings is refused
- [Q-M1f.239](Q-M1f.239-a-program-declares-no-name-under-the-full-name.md) — A program declares no name under the full name of a module it imports, but its relation again
- [Q-M1f.240](Q-M1f.240-a-module-keeps-its-entry-rule-which-a-program.md) — A module keeps its entry rule, which a program may list
- [Q-M1f.241](Q-M1f.241-a-modules-declared-name-holds-no-dot.md) — A module's declared name holds no dot
- [Q-M1f.247](Q-M1f.247-every-import-brings-its-module-whole.md) — Every import brings its module whole
- [Q-M1f.249](Q-M1f.249-the-answer-does-not-depend-on-the-import-form.md) — The answer does not depend on the import form
- [Q-M1f.250](Q-M1f.250-a-listed-name-a-module-states-facts-of-names.md) — A listed name a module states facts of names the relation those facts are of
- [Q-M1f.251](Q-M1f.251-a-prefixed-name-that-names-nothing-its-module.md) — A prefixed name that names nothing its module declares is refused
- [Q-M1f.252](Q-M1f.252-a-modules-name-has-no-empty-segment-and-no-slash.md) — A module's name has no empty segment and no slash
- [Q-M1f.253](Q-M1f.253-under-an-alias-a-name-prints-as-the-main-file.md) — Under an alias, a name prints as the main file spells it
- [Q-M1f.319](Q-M1f.319-no-module-reserves-its-names.md) — No module reserves its names
- [Q-M2.43](Q-M2.43-a-files-declaration-of-a-modules-relation-is-one.md) — A file's declaration of a module's relation is one more declaration of it
- [Q-M2.45](Q-M2.45-a-module-owns-what-it-declares-and-imports-order.md) — A module owns what it declares, and imports order the modules above `std.core`
- [Q-M2.80](Q-M2.80-the-declarator-the-kernels-words-and-false-and.md) — The declarator, the kernel's words and `false` and `not` are below every module
- [Q-M2.81](Q-M2.81-a-short-name-an-imported-module-declares.md) — A short name an imported module declares is refused unless the file lists or declares it
