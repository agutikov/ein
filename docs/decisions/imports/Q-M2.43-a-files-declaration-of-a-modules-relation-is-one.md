# Q-M2.43 — A file's declaration of a module's relation is one more declaration of it

A file that declares a name it binds to a relation a module declares declares that relation again: the declaration
is one more declaration of the module's relation, and the name keeps the module's full name. It holds in the three
spellings a file binds a module's name in, and they answer alike:

```lisp
(import drinks :symbols (likes))   (relation likes Person Drink :why "{?3} is fond of {?4}")
(import drinks :as d)              (relation d.likes Person Drink :why "{?3} is fond of {?4}")
(import drinks)                    (relation drinks.likes Person Drink :why "{?3} is fond of {?4}")
```

Each is a declaration of `drinks.likes`, beside the module's own `(relation likes Person Drink …)`. A declaration
has two parts, and each is read as a declaration is ([Q-M1f.447](../language/Q-M1f.447-a-relation-is-overloaded-by-its-count-of.md)):
a fact of `relation`, which two declarations with the same labels state once, since a knowledge base is a set; and
an entry of the kernel's table, with its own `:why`. What reads declarations reads each: the rules that match
`(relation ?R …)`, the blind enumerator, and the texts. The module's facts and the program's facts of the relation
are facts of one relation, which the module's rules read.

**A rule or a macro is never declared under a module's relation**, in any spelling: `(rule likes …)` beside
`:symbols (likes)` is refused at load, *'likes' is drinks' relation, which this file lists — a file may declare a
module's relation again, and never a rule or a macro under its name: give the rule a name of its own*. A declaration
under a module's prefix names something the module declares as a relation: `(relation drinks.hates …)`, a name
`drinks` does not declare, is refused ([Q-M1f.239](Q-M1f.239-a-program-declares-no-name-under-the-full-name.md)), and so is
`(relation d.hates …)` under the alias, and a relation declared under a module's rule or macro stays refused as two
full names of one short name ([Q-M1f.234](Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md)). A file that
declares a name it neither lists nor writes under a module's prefix owns it
([Q-M2.81](Q-M2.81-a-short-name-an-imported-module-declares.md)). A module writes no dotted declaration
([Q-M1f.241](Q-M1f.241-a-modules-declared-name-holds-no-dot.md)), so a module declares another module's relation
again under the name it lists.

**Why.** The user's ruling: *"if it is imported with :symbols then it is the same relation and in this case it is
just 2 different relation declarations"*. A declaration never changes which relation a name means: a program
answers alike with and without a declaration of what it imports, and the three spellings of one program answer
alike ([Q-M1f.249](Q-M1f.249-the-answer-does-not-depend-on-the-import-form.md)), where one of them once made a
relation of the file's own in silence.

**Held by.** `ein_ir::imports`' table of a file's names; `ein-ir/tests/imports_full_names.rs`:
`a_files_declaration_of_a_modules_relation_is_one_more_declaration_of_it`; `ein-cli/tests/declared_counts.rs`:
`a_relation_declared_again_under_an_import_is_the_modules_in_every_spelling`; `ein-cli/tests/import_invariance.rs`:
`a_relation_declared_again_answers_alike_in_the_three_spellings`.
