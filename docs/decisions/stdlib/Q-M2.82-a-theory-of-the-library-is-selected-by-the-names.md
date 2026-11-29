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

A module declares each of its words, the roles of its places as labels, and closes it: a program states a selecting
word, and no search guesses one. `std.slots` declares its two so:

```lisp
(relation slot-partition R Isa Sub Super Index
  :why "{?3} is an equivalence whose classes are slots, each holding one {?4}-member of every {?5}-child of {?6}, named by its {?7} member")
(relation slot-spatial R S Isa Index
  :why "{?4} holds between two members of {?3}'s slots where it holds between their {?6} members")
(__closed__ slot-partition)
(__closed__ slot-spatial)
```

and a program lists them, `(import std.slots :symbols (slot-partition slot-spatial))`. One written unlisted is
refused at load ([Q-M2.81](../imports/Q-M2.81-a-short-name-an-imported-module-declares.md)). `std.elim`'s `functional`
and `total` are its own relations, of three places and of two, and `std.algebra`'s are rules, of one place and of
two: a program that imports both modules lists one name of each pair and writes the other in full.

**Why.** The user's ruling. One convention selects every theory: by its module's names, which are the module's
whoever imports it and whatever the program names its own relations. Read by spelling, a program's own relation
that happened to share a word selected a theory, and a word written where no import bound it selected nothing, in
silence. A theory's words are its module's vocabulary, which is what a library's own atoms are for.

**Held by.** `stdlib/algebra.ein`, `slots.ein`, `bijection.ein`, `elim.ein`, `typing.ein` and `debts.ein`, each
declaring and closing its words; the programs under `tests/stdlib/`, which list them; every corpus program, which
answers as it did before the words were declared; `ein-ir/tests/kb_semantics.rs`'s zebra registry test.
