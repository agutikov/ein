# E-175 — Cells of the import table no test holds

**Kind:** gap
**Status:** closed 2026-11-29 by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`): every cell is held by a test, the listed name bound through a lower module, the module and the program that import themselves and the dotted name under another file's alias by `imports_full_names.rs`' `the_import_tables_other_cells`, the declaration under an alias by `a_files_declaration_of_a_modules_relation_is_one_more_declaration_of_it`, the label by `declared_counts.rs`' `a_modules_label_is_no_candidate_of_the_program`, the library's names declared twice by `a_word_below_every_module_is_no_modules`, and a module's rule reading the program's declarations under every import shape by `a_modules_rule_reads_the_programs_declarations_under_every_import_shape`
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), for the cells the ruling keeps

## What

**Cells of the import table no test holds.** S2.2g.1 probed every cell of its table; these answer as the decisions
say, or as no decision says, and nothing in the gate would fail if they moved:

- **A name listed from a module that binds it through its own import**
  ([Q-M1f.250](../../../../../docs/decisions/imports/Q-M1f.250-a-listed-name-a-module-states-facts-of-names.md)'s
  example, `gate` through a module of `circuit`): `(import n :symbols (likes))`, where `n` lists `likes` from `m` and
  states a fact of it, binds `likes` to `m.likes`. `imports_semantics.rs` lists only a name no file declares, and no
  corpus program lists such a name (the census's C4: 0).
- **A module, or the program's own file, that imports itself**: each refused as a cycle (`import cycle:
  selfm.ein -> selfm.ein`, `import cycle: itself.ein -> itself.ein`); the tests hold a cycle of two modules.
- **A dotted name under another file's alias**, a name of the program's own
  ([E-173](E-173-four-ways-to-write-a-modules-name-and-get-a-name-of-the-programs-own-with-no-message.md), its
  fourth way).
- **A declaration under an alias**, the program's own relation (E-173's third; Q-M2.43's open case).
- **A module's label taken out of H for the program's object**
  ([E-174](E-174-a-modules-label-keeps-the-programs-object-of-that-name-out-of-h.md)).
- **Two modules that declare a library name**, refused as one name
  ([E-172](E-172-a-modules-declaration-of-false-or-not-takes-no-full-name-so-two-modules-that-declare-one-clash.md)).
- **A module's rule reading the program's declarations under each import shape**: held for `std.contradiction`
  under a bare import (`declared_counts.rs`' `what_reads_a_declaration_reads_each_with_an_import_as_without`) and,
  in effect, by every corpus program that imports it; under `:as` and `:symbols` only through
  `import_invariance.rs`' corpus sweep.

## Evidence

The probes named in [S2.2g.1's record](../../s2.2g.1_every_name_a_module_writes.md#record), each with its command
and output; the tests read for each cell are named in its table.

## What it costs the application

Nothing yet: each answers today as the table says. A change to the resolver that moved one would go unseen by the
gate.
