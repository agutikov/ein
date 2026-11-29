# P2.2g — open questions: the phase's

The questions the phase raises for the user, for [the milestone's ledger](../../open_questions/README.md), kept as it
keeps its own: one file a question, `<topic>/<id>-<slug>.md`, its id the next free `Q-M2.<n>` of the milestone's one
sequence, which [the milestone's ledger](../../open_questions/README.md#questions-of-a-phase) names. The defaults the
plan took are in [its README](../README.md#defaults-taken-at-the-plan); the questions it reads, raised before it,
are the milestone's. **An answer about Ein is a file under `docs/decisions/`**, under the id of its question,
written with the change that makes it true.

**At the phase's close** what is open moves to [the milestone's `open_questions/`](../../open_questions/README.md),
under the same topic; what is ruled stays in the phase's folder.

## Index

Every question of the phase was ruled by the user on 2026-11-29 (*"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*); [S2.2g.3](../s2.2g.3_the_ruling_made_true.md) makes the ruling true, and each answer about Ein is a decision under `docs/decisions/`, Q-M2.84, of the process, staying here.

| id | question | topic | status | raised by |
|---|---|---|---|---|
| [Q-M2.43](kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md) | Is a program's declaration of a relation it takes from a module a second declaration of the module's relation? With the user's correction: what is a module's every name, its declarator `relation` among them, in the program that imports it, and how does a program import `m.relation`? | `kernel` | **ruled 2026-11-29**: E3c, *yes*, in all three spellings; a rule or a macro so declared refused | [S2.2e.1](../../p2.2e_kernel_fixes/s2.2e.1_declared_again_under_an_import.md), on the user's statement; moved here 2026-11-27 with the phase |
| [Q-M2.45](kernel/Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md) | What is a module: its atoms, facts and rules; the order imports make; and what of it is public? | `kernel` | **ruled 2026-11-29**: A1, G2, H2 | the user, 2026-11-27, of the phase |
| [Q-M2.37](kernel/Q-M2.37-where-do-a-library-s-descriptions-of-its-rules-live.md) | Where do a library's descriptions of its rules live? | `kernel` | **ruled 2026-11-29**: I3, described programs under `stdlib/described/`; I4 to the evaluation | the user, 2026-11-27, at P2.2's close; moved here from the milestone's ledger the same day, on the user's word |
| [Q-M2.80](kernel/Q-M2.80-is-the-declarator-with-the-kernels-words-and-false-and-not-below-every-module.md) | Is the declarator, with the kernel's other words and `false` and `not`, below every module? (*how to import `m.relation`*; E-172; std.core the order's bottom) | `kernel` | **ruled 2026-11-29**: B2 and D2; E-172 written | [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md), its [proposal](../proposal/README.md) |
| [Q-M2.81](kernel/Q-M2.81-is-a-short-name-a-module-the-file-imports-declares-refused-unless-listed-or-declared.md) | Is a short name that a module the file imports declares refused unless the file lists or declares it? (E-173, E-11) | `kernel` | **ruled 2026-11-29**: E1b | [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md) |
| [Q-M2.82](kernel/Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md) | Is each library theory selected by its module's names? (E-170's interfaces) | `kernel` | **ruled 2026-11-29**: F2; the words declared with no label, by the user's ruling of E-177 ([S2.2g.4](../s2.2g.4_selecting_words_without_labels.md)) | [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md) |
| [Q-M2.83](kernel/Q-M2.83-is-a-modules-label-the-programs-name-in-h.md) | Is a module's label, written by the program as an object, left out of H? (E-174) | `kernel` | **ruled 2026-11-29**: J1, tested | [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md) |
| [Q-M2.84](milestone/Q-M2.84-does-p2-2g-join-the-order-before-p2-3.md) | Does P2.2g join the order before P2.3: does P2.3 wait for S2.2g.3? (L-M2.70) | `milestone` | **ruled 2026-11-29**: P2.3 waits for S2.2g.3 | [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md) |
| [Q-M2.85](process/Q-M2.85-does-dot-wellformed-hold-a-drawings-structure-or-its-routing.md) | Does `dot_wellformed` hold a drawing's structure, or its routing? (S2.2g.4's gate) | `process` | **ruled 2026-11-29**: structure, not routing (*"Check structure, not routing"*), made true by [S2.2g.4](../s2.2g.4_selecting_words_without_labels.md) | [S2.2g.4](../s2.2g.4_selecting_words_without_labels.md) |
