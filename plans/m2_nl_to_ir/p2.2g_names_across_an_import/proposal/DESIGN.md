# Names across an import: the design

How a name a file writes denotes an atom, in a program and the modules it imports.

**The examples** are programs in [`design/`](design/), run from that folder with `ein`, the engine's binary.
Every output is what `ein` printed on the program shown. Two kinds of output are marked:

- **designed**: a load error this design specifies, which the current binary does not print.
- **twin**: an answer computed on the program's in-place twin. In the twin, the module is written into the
  program with every name it declares in full (`drinks.likes`), and the program imports nothing.

## 1. One knowledge base, three kinds of name

**An import brings its module whole**: its facts, rules and macros, and its own imports, one copy per program,
into **one knowledge base**. A rule matches every fact whose atoms it names, whichever file wrote the fact. So the
whole design is one function: **for each name a file writes, the atom it denotes.** Two spellings that denote one
atom share every fact of it. No name hides a fact.

A name is of one of three kinds:

| kind | the names | the atom it denotes |
|---|---|---|
| **below every module** | `relation` `absent` `open` `eq` `neq` `and` `or` `__closed__`, and the library's `false` `not` | one atom, in every file. No file owns it, and no import qualifies it |
| **declared** | a relation, a rule or a macro a file declares | the declaring file's. A module's has a full name, the module's name, a dot and the name (`drinks.likes`). The main file's keep their names |
| **shared** | every other name: an object, a label, a relation no file declares | one atom a spelling, in every file |

The forms' words (`rule`, `query`, `solve`, `config`, `trace`, `macro`, `import`) and the keywords (`:match`,
`:why`, …) are syntax, not names.

The module of the first examples, [`design/drinks.ein`](design/drinks.ein):

```lisp
(relation likes Person Drink :why "{?3} likes {?4}")
(relation fan Person :why "{?3} is a fan")
(rule fans () :match (likes ?a ?b) :assert (fan ?a) :why "{?a} likes {?b}")
(rule tea () :match (likes ?a Tea) :assert (tea-drinker ?a) :why "{?a} likes Tea")
(likes Cy Milk)
```

Here `likes`, `fan`, `fans` and `tea` are declared, and drinks owns them as `drinks.likes`, `drinks.fan`,
`drinks.fans` and `drinks.tea`. `relation` is below every module. `Person`, `Drink`, `Cy`, `Milk`, `Tea` and
`tea-drinker` are shared.

## 2. A module's declared names

### 2.1 Three spellings, one atom

A file writes a declared name of a module it imports in one of three ways:

- short, where its import lists the name;
- under the import's alias;
- in full.

All three denote the same atom, and the answer does not depend on the spelling.

[`design/listed.ein`](design/listed.ein):

```lisp
(import drinks :symbols (likes fan))
(likes Ann Tea)
(query :goal (fan ?a))
(query :goal (tea-drinker ?a))
(solve :no-search)
```

<!-- output -->
```text
$ ein solve listed.ein
  query 1 of 2      (fan ?a)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = Ann
                      ?a = Cy
  as :expect        (model (fan Ann) (fan Cy))

  query 2 of 2      (tea-drinker ?a)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = Ann
  as :expect        (model (tea-drinker Ann))
```

The program's `(likes Ann Tea)` is a fact of `drinks.likes`, so drinks' rule `fans` derives `(fan Ann)` beside the
module's own `(fan Cy)`. drinks' rule `tea` matches the program's `Tea`, a shared name, and concludes
`(tea-drinker Ann)`.

[`design/aliased.ein`](design/aliased.ein) writes `(import drinks :as d)` and `(d.likes Ann Tea)`.
[`design/full.ein`](design/full.ein) writes `(import drinks)` and `(drinks.likes Ann Tea)`. Each answers the same
rows, printed in the file's own spelling:

<!-- output -->
```text
$ ein solve aliased.ein                     $ ein solve full.ein
  query 1 of 2      (d.fan ?a)                query 1 of 2      (drinks.fan ?a)
                      ?a = Ann                                    ?a = Ann
                      ?a = Cy                                     ?a = Cy
  query 2 of 2      (tea-drinker ?a)          query 2 of 2      (tea-drinker ?a)
                      ?a = Ann                                    ?a = Ann
```

A state prints the main file's spelling of a name, and the full name where the main file has none.

### 2.2 A short name must be bound

A short name that a module the file imports declares is written only where the file lists it, or declares it.
Otherwise the file cannot say which it means, the module's name or one of its own. So it is refused.

[`design/unlisted.ein`](design/unlisted.ein):

```lisp
(import drinks :symbols (fan))
(likes Ann Tea)
(query :goal (fan ?a))
```

<!-- output -->
```text
$ ein solve unlisted.ein                                                          # designed
kb load error: unlisted.ein:3:2: 'likes' is a name drinks declares, which this file neither lists nor declares — list it, write drinks.likes, or declare it to make it the file's own
```

std.core is imported by no line, and its names are not counted here.

### 2.3 A file's own name, by declaring it

A file that declares a name owns it, beside an import that declares the same short name and does not list it.

[`design/shadow.ein`](design/shadow.ein):

```lisp
(import drinks :symbols (fan))
(relation likes Person Drink :why "{?3} likes {?4}, here")
(likes Ann Tea)
(query :goal (fan ?a))
(query :goal (likes ?a ?b))
(solve :no-search)
```

<!-- output -->
```text
$ ein solve shadow.ein
  query 1 of 2      (fan ?a)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = Cy
  as :expect        (model (fan Cy))

  query 2 of 2      (likes ?a ?b)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = Ann · ?b = Tea
  as :expect        (model (likes Ann Tea))
```

The program's `likes` is its own relation. drinks' rule reads `drinks.likes`, so it finds only the module's
`(likes Cy Milk)`, and `fan` holds of Cy alone.

### 2.4 A name is listed from the module that declares it

A module re-exports nothing. A program lists each name from the module that declares it, whichever import brought
that module. The calculator's programs list the request from `std.math.decimal-arith`, the numeral `n` from
`std.math.decimal` and the zero `z` from `std.math.arith`, as
[`examples/arith/add.ein`](../../../../examples/arith/add.ein) does:

```lisp
(import std.math.decimal-arith :symbols (decimal-arith add let sum-of))
(import std.math.decimal :symbols (n))
(import std.math.arith :symbols (z))
(let apples (n (n z 1) 7))
(let pears  (n z 5))
(add apples pears)
(query :goal (sum-of apples pears ?fruit) :goal-text "there are {?fruit} pieces of fruit")
```

<!-- output -->
```text
$ ein solve examples/arith/add.ein
  query 2 of 2      (sum-of apples pears ?fruit)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?fruit = (n (n z 2) 2)
                        “there are (n (n z 2) 2) pieces of fruit”
```

### 2.5 One short name, one declaration

- **One short name, one full name:** a short name bound to two full names in one file is refused. That happens when
  it is listed from two modules, or listed from one and declared by the file as a rule or a macro.
- **A module's prefix:** a declaration under a module's prefix names something that module declares.
- **Another file's alias:** a dotted name under another file's alias, `inner.likes`, is a name of the main file's
  own.

[`design/prefix-undeclared.ein`](design/prefix-undeclared.ein):

```lisp
(import drinks)
(relation drinks.hates Person Drink :why "{?3} hates {?4}")
```

<!-- output -->
```text
$ ein solve prefix-undeclared.ein
kb load error: prefix-undeclared.ein:3:11: the program declares 'drinks.hates', a full name of drinks, which the program imports — a declaration's full name is its own file's, and a full name of drinks is one drinks declares (Q-M1f.239)
```

## 3. Declaring a module's relation again

**A file's declaration of a name it binds to a module's relation is one more declaration of that relation.** This
holds in all three spellings:

- listed: `(relation likes …)` beside `:symbols (likes)`;
- aliased: `(relation d.likes …)` beside `:as d`;
- in full: `(relation drinks.likes …)` beside a bare import.

The relation stays one: it is the module's. Each declaration has two parts:

- **a fact of `relation`:** two declarations with the same labels are one fact, since the knowledge base is a set.
- **an entry of the kernel's table, with its own `:why`.**

Whatever reads declarations reads each of them: the rules that match `(relation ?R …)`, the blind enumerator, and
the texts.

[`design/redeclare.ein`](design/redeclare.ein) declares `likes` again, with a text of its own, and a rule that
reports every declaration it sees:

```lisp
(import drinks :symbols (likes fan))
(relation likes Person Drink :why "{?3} is fond of {?4}")
(likes Ann Tea)
(rule declared () :match (relation ?R ?A ?B) :assert (declared ?R ?A ?B) :why "{?R} is declared over {?A} and {?B}")
(query :goal (fan ?a))
(query :goal (declared ?R ?A ?B))
(solve :no-search)
```

<!-- output -->
```text
$ ein solve twin/redeclare.ein                                                    # twin
  query 1 of 2      (drinks.fan ?a)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = Ann
                      ?a = Cy
  as :expect        (model (drinks.fan Ann) (drinks.fan Cy))

  query 2 of 2      (declared ?R ?A ?B)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?A = Person · ?B = Drink · ?R = drinks.likes
  as :expect        (model (declared drinks.likes Person Drink))
```

`fan` holds of Ann and Cy, as without the second declaration. The two declarations share their labels, so they are
one fact of `relation`, and the rule sees `drinks.likes` declared over `Person` and `Drink` once.

**A rule or a macro is never declared under a module's relation.** [`design/rule-under-import.ein`](design/rule-under-import.ein):

```lisp
(import drinks :symbols (likes))
(rule likes () :match (fan ?a) :assert (fan ?a) :why "{?a}")
```

<!-- output -->
```text
$ ein solve rule-under-import.ein                                                 # designed
kb load error: rule-under-import.ein:3:7: 'likes' is drinks' relation, which this file lists — a file may declare a module's relation again, and never a rule or a macro under its name: give the rule a name of its own
```

## 4. Below every module

### 4.1 The declarator

`relation` is one word in every file. A module's declaration is `(relation drinks.likes Person Drink)`, and a
program's declarations are facts of the same `relation`. So **a library rule that reads `(relation ?R …)` reads
every file's declarations.** std.contradiction pairs a fact with its stored negation this way, for every relation a
program declares. [`cases/clash.ein`](cases/clash.ein):

```lisp
(import std.contradiction)
(relation likes Person Drink :why "{?3} likes {?4}")
(likes Ann Tea)
(not (likes Ann Tea))
(query :goal (likes ?a ?b))
```

<!-- output -->
```text
$ ein solve ../cases/clash.ein
  states (k_s)      0
  empty             every node is dead — root's own fixpoint holds a contradiction
  unsat core        (likes Ann Tea)
  unsat core        (not (likes Ann Tea))
  refuted by        (given)
```

No module has a `relation` of its own. [`design/relation-prefixed.ein`](design/relation-prefixed.ein):

```lisp
(import drinks)
(drinks.relation drinks.likes Person Drink)
```

<!-- output -->
```text
$ ein solve relation-prefixed.ein                                                 # designed
kb load error: relation-prefixed.ein:3:2: 'drinks.relation' names nothing: relation is below every module, the word every file declares with; drinks' declarations are facts of it
```

`m.relation`, `a.relation` and `:symbols (relation)` are refused alike. The kernel's other words, `absent`, `open`,
`eq`, `neq`, `and`, `or` and `__closed__`, are below every module in the same way.

### 4.2 `false` and `not`

`false` and `not` are the library's two names, and they are below every module:

- **`(false)`:** a module's `(false)` is the fact std.core's rule reads.
- **`(not X)`:** a module's `(not X)` is the fact std.contradiction's rules read beside `X`.
- **Declaring them:** a declaration of either, in any file, binds the shared atom and takes no full name.

[`design/guard.ein`](design/guard.ein) is a module whose rule reads two relations it does not declare, which are
therefore shared names, and concludes `(false)`:

```lisp
(rule no-both () :match (and (p ?x) (q ?x)) :assert (false) :why "{?x} is both p and q")
```

[`design/guarded.ein`](design/guarded.ein):

```lisp
(import guard)
(relation p T :why "{?3} is p")
(relation q T :why "{?3} is q")
(p a)
(q a)
(solve :no-search)
```

<!-- output -->
```text
$ ein solve guarded.ein
  states (k_s)      0
  empty             every node is dead — root's own fixpoint holds a contradiction
  unsat core        (p a)
  unsat core        (q a)
  refuted by        guard.no-both
```

Two modules that each declare a rule named `false` declare one rule twice:

<!-- output -->
```text
kb load error: nd2.ein:2:7: 'false' is declared as a rule by nd and by nd2 — false and not take no full name, so two modules' rules of one such name are one rule declared twice   # designed
```

### 4.3 std.core

std.core is the module every file stands on. It is loaded into every program once, after the program's forms and
its imports', under its full names, and no line imports it. It is the bottom of the import order (§ 8).

## 5. Shared names

Every name no file declares is one atom a spelling, in every file:

- an object (`Ann`, `Tea`, a digit);
- a label (`Person`, `T`);
- a relation no file declares (`tea-drinker`).

An object of one file is an object of every file. In § 2.1, drinks' rule `tea` matches the program's `Tea`, and
concludes `tea-drinker`, which the program queries by that spelling. Values are shared across files, and the
library rests on it:

- **the numerals:** `(n (n z 1) 7)` in a program is built of the digits the calculator's tables write, so the
  calculator computes with it (§ 2.4);
- **the labels** its rules read through variables;
- **the objects of its tables.**

What the standard library writes and shares this way:

| what | the names |
|---|---|
| objects | `0`–`9` and `10` (the decimal tables); `0` `1` (binary, the circuits); `gt` `lt`; `neg` `pos`; `f0000`–`f1111` (std.bool.gates' sixteen functions) |
| labels | `Binary` `Bit` `Bits` `Bound` `Column` `Digit` `Digits` `Fault` `Function` `Input` `Instance` `Integer` `Multiples` `Name` `Nested` `Number` `Operand` `Order` `Rational` `Remainder` `Request` `Row` `Rule` `Sign` `Step` `Tag` `Thing` `Type` `Wire` |

**A label is no candidate's.** A label is a shared name, and the blind enumerator proposes no candidate about a
label, whichever file writes it. The probe [`probes/public/label-own.ein`](../probes/public/label-own.ein) writes
`(seen Thing)` beside a relation `kind`. [`label-hides.ein`](../probes/public/label-hides.ein) is the same program
with an import of [`lab`](../probes/public/lab.ein), whose declaration `(relation owns Person Thing …)` writes
`Thing` as a label:

<!-- output -->
```text
$ ein show hyps label-own.ein
note: label-own.ein: H, from `blind`: 1 candidate
(kind Thing)
$ ein show hyps label-hides.ein
note: label-hides.ein: H, from `blind`: no candidate
```

## 6. Selecting a theory

**A theory is selected by its module's names**, and a program lists them as it lists any declared name. A theory's
selecting words are of two kinds:

- **a rule's name**, written as an activator, such as `(symmetric next-to)`;
- **a relation the module declares** for the purpose, such as `(slot-partition …)`.

The library's selecting words:

| module | its selecting words |
|---|---|
| std.algebra | its rules' names (`symmetric`, `includes`, `converse`, `compose`, `top`, `meet`, …), and the relations `bijective` and `join` |
| std.slots | `slot-partition`, `slot-spatial` |
| std.bijection | `bijection-hierarchy`, `typecheck-hierarchy`, and std.algebra's `bijective`, which it lists |
| std.elim | `functional`, `total` |
| std.typing | `type-hierarchy`, `reflexive` |
| std.debts | `debts-of-owed`, the requirements and payments `debt-due` and `debt-paid`, the conclusion `debts-discharged`, and the four activators `total-owed-of`, `surjective-owed-of`, `slot-owed-room-of`, `slot-owed-fill-of` |

**A module declares each of its selecting words with no label.** A relation declared with no label is one the blind
enumerator guesses no fact of, so a program states a selecting word, no search guesses one, and the module writes no
closure of it. The word leaves no label behind it either: the roles of its places are no shared name (§ 5), and they
are said by the word's described program (§ 7). std.slots declares its two words so:

```lisp
(relation slot-partition
  :why "a fact of {?2} names an equivalence whose classes are slots, each holding one member of every sub-kind of a kind, named by its member of an index kind")
(relation slot-spatial
  :why "a fact of {?2} names a relation that holds between two members of a partition's slots where it holds between their index members")
```

[`zebra3.1.ein`](../../../../examples/zebra3.1.ein) selects std.algebra by its rules' names and std.slots by its two
words:

```lisp
(import std.algebra :symbols (symmetric includes converse compose top meet))
(import std.slots :symbols (slot-partition slot-spatial))
…
(slot-partition same-house instance type Attribute House)
(slot-spatial   same-house is-immediately-to-the-right-of instance House)
(slot-spatial   same-house next-to instance House)
```

From the repository's root:

<!-- output -->
```text
$ ein solve examples/zebra3.1.ein
  states (k_s)      1
  universe          112 candidates, 42 dead alone
  work              353 saturations · 75 333 facts beyond root
  query             (and (drinks ?who_water Water) (owns ?who_zebra Zebra))
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?who_water = Norwegian · ?who_zebra = Japanese
                        “The Norwegian drinks water. The Japanese owns the zebra.”
```

A program that writes `slot-partition` without listing it is refused by § 2.2:

<!-- output -->
```text
kb load error: zebra3.1.ein:178:2: 'slot-partition' is a name std.slots declares, which this file neither lists nor declares — list it, write std.slots.slot-partition, or declare it to make it the file's own   # designed
```

## 7. What a module offers

**A module's public face** is made of:

- the words it is selected by (§ 6);
- the requests it answers, such as `(add X Y)`;
- the results it writes, such as `(sum-of X Y S)`.

**Each is described by a program in the library's tree.** That program carries its description in a header, then
runs with an `:expect`. The header says:

- what the word is for;
- how a program writes it, and the role of each argument;
- what it gives, in facts and in H;
- what it needs, and what the kernel shows when a need is unmet.

The gate runs these programs, and EinAf's catalogue reads them, so the description and the theory cannot part. A
library given by `$EIN_STDLIB` or `--module-dir` carries its own. [`design/symmetric.ein`](design/symmetric.ein):

```lisp
;;; std.algebra · symmetric
;;;
;;; For:     a relation of two places that holds both ways round.
;;; Write:   (symmetric R), R a relation of two places the program declares,
;;;          with `symmetric` listed from std.algebra.
;;; Gives:   for every held (R a b), the fact (R b a).
;;; Gives H: nothing.
;;; Needs:   nothing else; with no held fact of R the rule fires on none.
(import std.algebra :symbols (symmetric))
(relation next-to House House :why "{?3} is next to {?4}")
(symmetric next-to)
(next-to h1 h2)
(solve :no-search)
(query :goal (next-to ?a ?b) :expect (model (next-to h1 h2) (next-to h2 h1)))
```

<!-- output -->
```text
$ ein solve symmetric.ein
  query             (next-to ?a ?b)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?a = h1 · ?b = h2
                      ?a = h2 · ?b = h1
  as :expect        (model (next-to h1 h2) (next-to h2 h1))
  :expect           holds
```

**Everything else of a module is its circuit**: the relations its rules write and read on the way to a result.

- **A program may use it:** it may write a circuit name by its full name, and every state shows the circuit's facts.
- **No program is offered it:** no page, catalogue entry or described program names it.
- **Nothing is enforced:** a module has no export list, reserves no relation, and re-exports nothing. A name is a
  handle on facts every rule can match, so hiding it would protect nothing.

[`probes/public/state-a-result.ein`](../probes/public/state-a-result.ein) states a result of its own beside the
request, and reads a step of the circuit by its full name:

```lisp
(import std.math.decimal-arith :symbols (add sum-of))
(import std.math.decimal :symbols (n))
(import std.math.arith :symbols (z))
(add (n z 2) (n z 2))
(sum-of (n z 2) (n z 2) (n z 5))
(solve :no-search)
(query :goal (sum-of (n z 2) (n z 2) ?s))
(query :goal (std.math.decimal-arith.add-run ?t ?x ?y ?c ?r))
```

<!-- output -->
```text
$ ein solve state-a-result.ein
  query 1 of 2      (sum-of (n z 2) (n z 2) ?s)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?s = (n z 4)
                      ?s = (n z 5)

  query 2 of 2      (std.math.decimal-arith.add-run ?t ?x ?y ?c ?r)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?c = 0 · ?r = (std.math.decimal-arith.b 4 z) · ?t = (std.math.decimal-arith.sum (n z 2) (n z 2)) · ?x = z · ?y = z
```

The program's `(sum-of … (n z 5))` is a fact like any other. The theory concludes `(n z 4)`, and both are held. What
a theory promises is in its description, and a program that states a result writes that fact itself.

## 8. The import order

**Imports form a partial order, with std.core at the bottom.** A cycle is refused, and so is a module or a program
that imports itself. [`probes/order/`](../probes/order/) has `c1.ein` importing `c2`, which imports `c1`:

<!-- output -->
```text
$ ein solve cycle.ein                                                             # designed
kb load error: import cycle: c1.ein -> c2.ein -> c1.ein
```

**A program's load is the set of modules below its imports**, closed downward:

- each module is read once;
- std.core is loaded last;
- a module's name is a path from the program file's directory, for a module's own imports too.

**These loads form a lattice** under union and intersection. The modules themselves need not: two modules may have
no module above both, and none below both.

## 9. What holds

- **A module written in place answers as its import.** The twin of § 3, every name the module declares in full,
  answers as the program that imports the module.
- **The answer does not depend on the import form.** Listed, aliased and full spellings bind the same atoms (§ 2.1,
  § 3), and a name the design refuses is refused in every form.
- **The kernel reads no theory's name.** The declarator, the kernel's words and `false` and `not` are the same atom
  in every file. What a fact means is what the rules that match it make of it, whichever file wrote them.
