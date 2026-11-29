# Q-M2.82 — A theory of the library is selected by the names its module declares

A program selects a theory of the standard library by names its module declares, and lists them as it lists any
declared name. The selecting words are of two kinds: a rule's name, written as its activator, `(symmetric next-to)`;
and a relation the module declares for the purpose, `(slot-partition …)`. The library's:

| module | its selecting words |
|---|---|
| `std.algebra` | its rules' names (`symmetric`, `includes`, `converse`, `compose`, `top`, `meet`, …), and the relations `bijective` and `join` |
| `std.slots` | `slot-partition`, `slot-spatial` |
| `std.bijection` | `bijection-hierarchy`, `typecheck-hierarchy`, and `std.algebra`'s `bijective`, which it lists |
| `std.elim` | `functional`, `total` |
| `std.typing` | `type-hierarchy`, `reflexive` |
| `std.debts` | `debts-of-owed`, the requirements and payments `debt-due` and `debt-paid`, the verdict `debts-discharged`, and the four instances `total-owed-of`, `surjective-owed-of`, `slot-owed-room-of`, `slot-owed-fill-of` |

A module declares each of its words **with no label**: a relation declared with no label has no count the blind
enumerator guesses facts at ([Q-M1f.447](../language/Q-M1f.447-a-relation-is-overloaded-by-its-count-of.md)), so a
program states a selecting word, no search guesses one, and the module writes no closure of it. The roles of a
word's places are said by its module's header and by its described program
([Q-M2.37](Q-M2.37-a-modules-public-face-is-described-by-programs.md)). `std.slots` declares its two so:

```lisp
(relation slot-partition
  :why "a fact of {?2} names an equivalence whose classes are slots, each holding one member of every sub-kind of a kind, named by its member of an index kind")
(relation slot-spatial
  :why "a fact of {?2} names a relation that holds between two members of a partition's slots where it holds between their index members")
```

and a program lists them, `(import std.slots :symbols (slot-partition slot-spatial))`. One written unlisted is
refused at load ([Q-M2.81](../imports/Q-M2.81-a-short-name-an-imported-module-declares.md)). `std.elim`'s `functional`
and `total` are its own relations, of three places and of two, and `std.algebra`'s are rules, of one place and of
two: a program that imports both modules lists one name of each pair and writes the other in full.

**Why.** The user's ruling. One convention selects every theory: by its module's names, which are the module's
whoever imports it and whatever the program names its own relations. Read by spelling, a program's own relation
that happened to share a word selected a theory, and a word written where no import bound it selected nothing, in
silence. A theory's words are its module's vocabulary, which is what a library's own atoms are for. **No label**, by
the user's ruling: a word with no label is never guessed, so the library writes no closure, which a program's rule
over every closure would read as one of its own; and the word leaves no label behind it, which would keep a
program's object of that name out of H
([Q-M2.83](../hypotheses/Q-M2.83-a-modules-label-is-a-shared-name.md)). What a declaration no longer says, the
roles of the word's places, its described program says.

**Held by.** `stdlib/algebra.ein`, `slots.ein`, `bijection.ein`, `elim.ein`, `typing.ein` and `debts.ein`, each
declaring its words with no label and closing none, which `ein-ir/tests/imports_semantics.rs`'
`every_selecting_word_a_module_declares_has_no_label` holds; the programs under `tests/stdlib/`, which list them;
every corpus program, which answers as it did before the words were declared; `ein-ir/tests/kb_semantics.rs`'s zebra
registry test.
