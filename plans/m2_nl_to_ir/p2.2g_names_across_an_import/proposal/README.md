# The design of an import: a proposal

**Stage:** [S2.2g.2](../s2.2g.2_the_users_reading_worked_out.md) of [P2.2g](../README.md), on the user's word
*"track C p2.2g - start with proposal of complete import design and pause for review"*. **For the user's review; the
phase stops here.** Nothing of Ein changed.

**How to read the examples.** Every program below ran on the main checkout's release binary (the code of `87d5db47`,
`stdlib sha256:59b1794a…`), and every output quoted is what it printed. Three kinds of program:

- **today's Ein**: [`cases/`](cases/), Q-M2.43's cases over [`cases/m.ein`](cases/m.ein), and library programs as
  they are in the tree;
- **STAND-IN**: a program [written by hand in today's Ein](standins/) for an Ein that does not exist, one folder a
  reading. Each says so in its header, and so does every table cell that quotes one. A module is written in place
  with its names spelled as the reading resolves them (`m.Cy`), in a folder with no `m.ein`, so that `m.Cy` is a
  plain name of the main file ([Q-M1f.239](../../../../docs/decisions/imports/Q-M1f.239-a-program-declares-no-name-under-the-full-name.md));
- **a library copy**: the checkout's `stdlib/` copied by [`run.py`](run.py) under `out/lib/`, edited as a reading
  would resolve it, and passed by `$EIN_STDLIB`. Each edit is written in `run.py` and asserted.

[`run.py`](run.py) runs everything and writes [`out/summary.md`](out/summary.md), with every raw output under
`out/raw/`; [`census_r.py`](census_r.py) counts what the designs would refuse or move, beside
[S2.2g.1's census](../census/census.py) (§ 11).

## 0. In one screen

**There is one knowledge base.** An import brings its module's facts and rules into it whole, and a rule matches
every fact whose atoms it names, whoever wrote the fact. So the whole design of an import is one function: **for
each name a file writes, which atom it denotes.** Sharing a spelling shares the facts; hiding a name hides no fact.

**Two readings of that function:**

- **A name is a module's by declaration** (Ein today). A file owns the names it declares, `m.likes`, `m.mfan`;
  every other name it writes (a constant, a label, a relation nobody declares, the declarator `relation`) is free,
  and is the one atom of that spelling in every file.
- **Every name a module writes is the module's** (the user's reading). A file owns every name it writes, `m.Cy`,
  `m.Person`, unless an import binds it to another file's; only the words below every module are shared.

**What the programs show** (§ 1). Where a program writes only a module's declared names, the two readings answer
alike. They part wherever a file and a module share a spelling neither declares: the calculator's digits (its root
is dead under the user's reading, § 1.4), std.slots' `slot-partition` (the theory goes silent, § 1.3), labels (§
1.5), and the declarator, if each module has its own: std.contradiction then reads none of the program's
declarations (§ 1.2).

**The recommendation** (§ 6): keep ownership by declaration, and complete it.

1. **The declarator, with the kernel's other words and the library's `false` and `not`, is below every module**:
   no file owns it, no import qualifies it. That answers *how to import `m.relation`*: there is no `m.relation`; m's
   `relation` and the program's are one word. std.core is stated as the bottom of the import order.
2. **Q-M2.43: yes.** A file's declaration of a module's relation, written listed, aliased or in full, is one more
   declaration of that relation, as the user's first statement says. A rule or a macro declared so stays refused.
3. **A module's name must be bound to be written.** A short name that a module the file imports declares, which
   the file neither lists nor declares, is refused (E-173, E-11).
4. **A theory's selecting words are its module's.** std.slots declares `slot-partition` and `slot-spatial`, and a
   program lists them as it lists std.algebra's `symmetric`.
5. **Public by description, not by enforcement**: no export list and no reserved relation. The public face is the
   selecting words, requests and results that the library describes, in described programs in its own tree
   (Q-M2.37).
6. **Constants and labels stay shared** (Q-M1f.137), and E-174 is kept and pinned by a test.
7. **E-172 is written as a rule**: `false` and `not` take no full name in any file.

**What it costs:** 42 corpus programs and 10 of EinAf's gain an entry in a `:symbols` list (4). P2.3's attribute
programs are among them, so P2.3 waits for S2.2g.3. One corpus test is refused by (3). No answer moves. **The
smallest change, if today's reading stays** (§ 7): E-172 written, a declaration under an alias's prefix refused
(E-173's third way, E-176), and E-175's cells tested. Nothing in the corpus moves, and nothing waits.

**The questions** (§ 10): Q-M2.43, Q-M2.45 and Q-M2.37, with the five this page adds, Q-M2.80 to Q-M2.84, each
with its default.

## 1. The programs, first

### 1.1 Q-M2.43's cases

The module, [`cases/m.ein`](cases/m.ein), is S2.2e.1's with a rule that reads declarations:

```ein
(relation likes Person Drink :why "{?3} likes {?4}")
(rule mfan () :match (likes ?a ?b) :assert (mfan ?a) :why "{?a} likes {?b}")
(rule mdecl () :match (relation ?R ?A ?B) :assert (mdecl ?R ?A ?B)
  :why "{?R} is declared over {?A} and {?B}")
(likes Cy Milk)
```

Each case writes `Ann`'s fact in its own spelling and a rule `pdecl` of its own over `(relation ?R ?A ?B)`. Each
ran with `ein solve --no-search FILE`. The table gives what m's rule `mfan` concludes (does m read the program's
fact?) and which declarations the rules see.

| case | the program writes | **today** | **every name the module's** (STAND-IN, [`standins/user/`](standins/user/)) | **m's own `m.relation`** (STAND-IN, [`standins/literal/`](standins/literal/)) | **recommended** |
|---|---|---|---|---|---|
| [c0](cases/c0-aliased-undeclared.ein) | `(import m :as a)`, `(a.likes Ann Tea)` | one relation: `mfan` → Ann, Cy; both rules see `a.likes Person Drink` | [u0](standins/user/u0.ein): `mfan` → Ann, `m.Cy`; both rules see `m.likes m.Person m.Drink` | [l0](standins/literal/l0.ein): `mfan` → Ann, `m.Cy`; m's rule sees `m.likes m.Person m.Drink`, **the program's sees nothing** | as today |
| [c1](cases/c1-bare-own.ein) | `(import m)`, its own `(relation likes Person Drink …)`, `(likes Ann Tea)` | two relations: `m.mfan` → Cy; both rules see `likes Person Drink` and `m.likes Person Drink`; H 22 candidates | [u1](standins/user/u1.ein): two relations; both rules see `likes Person Drink` and `m.likes m.Person m.Drink` | not run: as l3, each rule sees its own file's declaration | as today |
| [c2](cases/c2-aliased-own.ein) | `(import m :as a)`, its own `likes`, declared | as c1, with `a.likes` | as c1 | as c1 | as today |
| [c3](cases/c3-listed-declared.ein) | `:symbols (likes mfan mdecl)`, `(relation likes …)` | **refused**: `'likes' is bound to two full names in the program, likes (its own declaration) and m.likes` (Q-M1f.234) | [u3](standins/user/u3.ein): one relation, two declarations over other labels: `m.likes Person Drink` and `m.likes m.Person m.Drink`, **the user's two facts** with `relation` shared; `mfan` → Ann, `m.Cy` | [l3](standins/literal/l3.ein): `(relation m.likes Person Drink)` and `(m.relation m.likes m.Person m.Drink)`, **the user's two facts exactly**: m's rule sees only m's, the program's only the program's | [r3](standins/recommended/r3.ein): one relation, two declarations; one fact `(relation m.likes Person Drink)`, two `:why` texts; `mfan` → Ann, Cy |
| [c4](cases/c4-aliased-declared.ein) | `(import m :as a)`, `(relation a.likes …)`, `(a.likes Ann Tea)` | **loads, and `a.likes` is the program's own**: `a.mfan` → Cy alone; `a.likes` → Ann Tea alone (E-173's third way) | as c3 | as c3 | as c3 |
| [c5](cases/c5-full-declared.ein) | `(import m)`, `(relation m.likes …)` | **refused**: `the program declares 'm.likes', a full name of m, which the program imports` (Q-M1f.239) | as c3 | as c3 | as c3 |
| [c6](cases/c6-unlisted.ein) | `:symbols (mfan mdecl)`, `(likes Ann Tea)`, undeclared | loads, `likes` the program's own, in silence: `mfan` → Cy (E-173's first way) | the program's own, as a design choice (two spellings of `likes` are two atoms) | the same | **refused** (proposed line, § 6.2) |
| [c7](cases/c7-relation-listed.ein) | `:symbols (likes mfan relation)` | **refused**: `(import m :symbols …) — not provided by the module: relation` | refused: m has no `relation` of its own | **loads**, and the program's declarations become facts of `m.relation`: [l7](standins/literal/l7.ein) | refused, the line saying `relation` is every file's (§ 6.1) |

`c4` against `r3`, the case where today and the recommendation part (each query's rows; the `over` and `class` lines
left out):

```text
$ ein solve --no-search c4-aliased-declared.ein                 # today
  query 1 of 4      (a.mfan ?a)
                      ?a = Cy
  query 2 of 4      (a.likes ?a ?b)
                      ?a = Ann · ?b = Tea
  query 3 of 4      (a.mdecl ?R ?A ?B)
                      ?A = Person · ?B = Drink · ?R = a.likes
                      ?A = Person · ?B = Drink · ?R = m.likes

$ ein solve --no-search r3.ein                                  # STAND-IN: the recommended design
  query 1 of 4      (m.mfan ?a)
                      ?a = Ann
                      ?a = Cy
  query 3 of 4      (m.mdecl ?R ?A ?B)
                      ?A = Person · ?B = Drink · ?R = m.likes
```

The l7 stand-in is the user's literal reading taken one step further, the program importing `m.relation`: m's
rule reads all three declarations, `m.likes Person Drink`, `pal Person Person` and `m.likes m.Person m.Drink`, and
`(m.likes Ann Tea)` beside `(not (m.likes Ann Tea))` leaves root alive (`∅ in R — root is alive and owes
nothing`), because std.contradiction, imported, reads its own declarator and so none of the program's
declarations.

**What the kernel reads as a declaration** (`ein show hyps`, the blind enumerator guessing at each declared
relation): today's c0 has 10 candidates, `(a.likes Ann Cy)` … `(a.likes Tea Milk)`. The stand-in u0 has the same
10, over `m.Cy` and `m.Milk`: the module's constants are guessed in the program under either reading, unless a
design says otherwise (§ 3.4). l0 has `no candidate`. That is the stand-in's limit, not the reading's: today's Ein
cannot write a declaration form whose fact is not `relation`, so m's declaration there is two plain facts. A
literal reading that keeps the kernel's table (the form, read by the loader) would guess at `m.likes` as today.

### 1.2 A module's rule that reads the program's declaration

[`cases/clash.ein`](cases/clash.ein) imports `std.contradiction` and writes `(relation likes Person Drink …)`,
`(likes Ann Tea)` and `(not (likes Ann Tea))`, and nothing else. Run as it is, and under the library copy
`own-declarator`, in which the four modules whose rules read `(relation ?R …)` (`std.algebra`, `std.bijection`,
`std.contradiction`, `std.debts`, none of which declares a relation of its own) each read a declarator of their own,
`std-contradiction-relation` and so on. That copy is the literal reading's library: each module's `relation` is its
own.

```text
$ ein solve clash.ein                                           # today
  states (k_s)      0
  empty             every node is dead — root's own fixpoint holds a contradiction

$ EIN_STDLIB=out/lib/own-declarator ein solve clash.ein         # library copy: each module its own declarator
  states (k_s)      2
  ∅                 in R — root is alive and owes nothing
  query             (likes ?a ?b)
  over              all of R — 2 states → 2 projection classes
    class 1 of 2    1 state (1)
                      ?a = Ann · ?b = Tea
    class 2 of 2    1 state (2)
                      ?a = Ann · ?b = Tea
                      ?a = Tea · ?b = Ann
```

**The answer moves**: `(import std.contradiction)` stops being the switch
([Q-M1f.557](../../../../docs/decisions/stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md)) for
every relation a program declares. Of the corpus's 470 programs with an import, 174 have a rule of one file reading
another file's declaration, std.contradiction's in each of them
([E-171](../evaluation/language/E-171-the-library-reads-a-programs-declarations-through-the-one-declarator.md)).

### 1.3 zebra3.1 over std.slots

[`examples/zebra3.1.ein`](../../../../examples/zebra3.1.ein) writes `(slot-partition same-house instance type
Attribute House)` and two `(slot-spatial …)` facts beside a bare `(import std.slots)`. No file declares either word.
std.slots' rule matches the spelling
([E-170](../evaluation/language/E-170-every-name-a-module-does-not-declare-is-one-atom-in-every-file-and-the-library-rests-on-it.md)).
It ran in five ways:

| how | H (`ein show hyps`) | `ein solve` |
|---|---|---|
| **today** | `from obligations: 112 candidates` | 1 state, 68 719 459 314 commitments; 112 candidates, 42 dead alone; 353 saturations; *Norwegian, Japanese* |
| **library copy `slots-declares`**: std.slots declares the two words, so they are `std.slots.slot-partition` and `std.slots.slot-spatial`, and the program's spelling is its own. This is the user's reading for these words, and the recommended design's library **without** its refusal | `from blind: 20 294 candidates` | `--no-search`: `∅ in R — root is alive and owes nothing`, the goal `has no row`; the full run **did not finish in 120 s**. Silent: nothing says the theory was never selected |
| the same copy, the program listing them, `(import std.slots :symbols (slot-partition slot-spatial))` (the recommended design; the user's reading with the words imported) | | **as today**: 112 candidates, 353 saturations, *Norwegian, Japanese* |
| **library copy `own-declarator`** (the literal `m.relation`) | `from obligations: 180 candidates` | the same answer at 180 candidates, 110 dead alone, 564 saturations: std.contradiction no longer pairs a fact with its stored negation for the program's relations, so root denies less and the search visits more |
| the same copy, the program adding `(import std.contradiction :symbols (clash-2))`, `(clash-2 same-house)`, `(clash-2 next-to)` | | **as today**: 112 candidates, 353 saturations: the program's remedy under that reading is to activate by hand what the declaration used to |

### 1.4 The calculator's digits

[`examples/arith/add.ein`](../../../../examples/arith/add.ein) writes `(n (n z 1) 7)` and asks `(sum-of …)`. Under
the user's reading the digit `7` the program writes is the program's, and the one the library's tables write is
`std.math.digits.7`. The library copy `own-digits` stands for that: every digit the modules under `stdlib/math/`
write is spelled `d0` … `d9`, consistently, so the library still computes with its own.

```text
$ ein solve add.ein                                             # today
  states (k_s)      1
  query 2 of 2      (sum-of apples pears ?fruit)
                      ?fruit = (n (n z 2) 2)

$ EIN_STDLIB=out/lib/own-digits ein solve add.ein               # library copy: the digits the library's own
add.ein: query 1 of 2 :expect FAILED — the claim lists 1 class, the query has 0: …
  states (k_s)      0
  empty             every node is dead — root's own fixpoint holds a contradiction
  unsat core        (add (n (n (n (n (n (n z 1) 2) 3) 0) 7) 8) (n (n (n (n z 4) 5) 6) 7))
  refuted by        std.math.decimal.not-decimal-is-false

$ EIN_STDLIB=out/lib/own-digits ein solve add-library-digits.ein   # the program writes the library's digits
  query 2 of 2      (sum-of apples pears ?fruit)
                      ?fruit = (n (n z d2) d2)
  :expect           holds
```

The program's numeral is not one the library knows, so the library's check flags it and root is dead. Written in
the library's digits, which stands for listing them, `(import std.math.digits :symbols (0 1 2 …))`, it answers.
219 corpus programs meet `std.math.digits`' constants (S2.2g.1's census).

### 1.5 A module's label in the program's H (E-174)

S2.2g.1's [`probes/public/label-own.ein`](../probes/public/label-own.ein) writes an object `Thing`;
[`label-hides.ein`](../probes/public/label-hides.ein) is the same program importing `lab`, which writes `Thing` as
a label. [`standins/user/u-label.ein`](standins/user/u-label.ein) is the second under the user's reading.

```text
$ ein show hyps label-own.ein
note: label-own.ein: H, from `blind`: 1 candidate
(kind Thing)
$ ein show hyps label-hides.ein
note: label-hides.ein: H, from `blind`: no candidate
$ ein show hyps u-label.ein                                     # STAND-IN: the user's reading
note: u-label.ein: H, from `blind`: 1 candidate
(kind Thing)
```

### 1.6 What the programs show

- **Where a program writes only a module's declared names, every reading answers alike** (c0 against u0: the
  same rows, `m.Cy` for `Cy`).
- **The readings part on shared spellings no file declares**: the digits (§ 1.4), a theory's selecting words (§
  1.3), labels (§ 1.5), and the declarator if it is per module (§ 1.2, l7).
- **Today's Ein is not consistent with itself on Q-M2.43's shape**: c3, c4 and c5 are one program written in the
  three import forms, and today the aliased one loads while the other two are refused, against
  [Q-M1f.249](../../../../docs/decisions/imports/Q-M1f.249-the-answer-does-not-depend-on-the-import-form.md)'s
  *a program one form refuses, the others refuse*. No corpus program has the shape (`census_r.py`, A: 0), so no
  test sees it ([E-176](../evaluation/language/E-176-q-m2-43s-three-spellings-of-one-declaration-load-in-one-form-and-are-refused-in-two.md)).

## 2. The user's reading, written out

The user's words, of 2026-11-27, kept in
[Q-M2.43](../open_questions/kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md)
and [Q-M2.45](../open_questions/kernel/Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md):

> "in your examples 2 facts are different, imported is (m.relation m.likes m.Person m.Drink) and program's is
> (relation m.likes Person Drink) - I don't yet wknow how to import `m.relation`"

> "every module has it's atoms, facts and rules; modules form a lattice with import (are they?); what and where we
> want to be feasible/exposed/public and what hidden/private"

and, before the correction, of what a declaration under an import is:

> "2 relation declarations is also possible because they are different facts, that may be used by different rules -
> this is Ein's semantic. We would not change Ein sematic to help dumb 4B LLM write programs, we will do it another
> way."

**Read so: every name a module writes is the module's, unless the module took it from an import.** S2.2g.1's table,
row by row (its module [`probes/table/m.ein`](../probes/table/m.ein)). *Shared* means one atom with the program's
spelling. "The bottom's" means a word below every module, which no file owns (§ 3.3).

| row | the name | today | the user's reading: in m | the user's reading: in the program |
|---|---|---|---|---|
| N1 | a declared relation, `likes` | `m.likes` | `m.likes` | `likes` listed, `a.likes`, `m.likes`: as today |
| N2, N3 | declared rules and macros, `mfan`, `fond` | `m.mfan`, `m.fond` | the same | as today |
| N4 | constants, `Cy`, `Milk`, `Tea` | shared: m's rule `mtea` matches the program's `Tea` | `m.Cy`, `m.Milk`, `m.Tea`: `mtea` matches `m.Tea` alone | its own `Tea`; m's by `m.Tea`, or listed (Q-M1f.250 and .251 would have to let a program list or prefix a name m only writes) |
| N5 | labels, `Person`, `Drink` | shared: a rule over `(relation ?R Person ?B)` reads m's declaration and the program's | `m.Person`, `m.Drink` | its own `Person`; E-174 goes (§ 1.5) |
| N6 | a relation m states and does not declare, `drinks`; m's fact of the program's `pal` | shared: one `drinks`; `(pal Cy Dee)` is a fact of the program's `pal` | `m.drinks`; `(m.pal m.Cy m.Dee)`, a fact of m's own `pal`: **a module can state no fact of a relation of the program's** | its own `drinks` |
| N7 | a relation only m's rule concludes, `fan` | shared with the program's `fan` | `m.fan` | its own `fan` |
| N8 | a declared name as an argument, `(about likes)` | `m.likes` | the same | the same |
| N9 | the declarator, `relation` | the kernel's one atom, in every file | the user's literal words: `m.relation`, *"I don't yet wknow how to import"* it (§ 3.2, option B3); or the bottom's, every file's (B2) | `relation`: its own (B3) or the bottom's (B2) |
| N10 | the kernel's other words, `absent`, `neq`, `open` | the kernel's | the bottom's: a module's `(absent …)` is the kernel's word only if the word is shared | the bottom's |
| N11 | the library's `false` and `not` | shared, and bound by no full name (E-172) | the bottom's: a module's `(false)` spelled `m.false` would be no fact std.core's rule reads, and the module's refutations would kill nothing | the bottom's |
| N12 | std.core's rule | `std.core.inconsistent`, last | the bottom module's | as today |
| N13 | a name m takes from a module it imports | that module's full name; no re-export | the same | the same; a library that shows a façade would need re-export |
| N14 | m's `(query …)`, `(solve …)`, `(config …)` | not brought | the same | the same |
| N15 | m's alias, `inner` | m's file's spelling | the same | the same |

**What the reading needs that Ein does not have:**

1. **A bottom**, the words no file owns: the kernel's (`relation`, `absent`, `open`, `eq`, `neq`, `and`, `or`,
   `__closed__`) and the library's two (`false`, `not`), with std.core. Without it no module's `(false)` reaches
   std.core and no `(absent …)` is the kernel's.
2. **A way to share a constant**: a program lists or prefixes a name a module only writes (`:symbols (Tea)` is
   refused today, *not provided by the module*). A library shares its constants among its own modules the same
   way, `std.math.decimal-arith` with `std.math.digits` on 14 constants.
3. **Re-export, or a program listing from the module that writes each name**: the digits from `std.math.digits`,
   `z` from `std.math.arith`, `n` from `std.math.decimal`.
4. **A rule for a module's constants in H**: they are guessed today (u0's 10 candidates), and Q-M1f.137 says why;
   a module's own constant could be left out of what the program guesses about.

## 3. The aspects, each with its options

Each aspect has options, today's among them, named so the user can rule one at a time. **R** marks the
recommendation and **U** what the user's reading takes. *Supersedes* names decisions by id; *cost* uses S2.2g.1's
census (`../census/out/census.md`) and this stage's (`out/census_r.md`).

### 3.1 What a module owns (Q-M2.45, its first question)

| option | what a module owns | programs | supersedes | cost |
|---|---|---|---|---|
| **A1** today, **R** | the names it declares, each with a full name; its facts and rules come into the one knowledge base whole; every other name it writes is shared | c0–c7 as they are | none | none |
| **A2** U | every name it writes but the bottom's and what it imports | u0, u1, u3; the calculator dead (§ 1.4) | [Q-M1f.137](../../../../docs/decisions/imports/Q-M1f.137-an-imported-facts-constants-are-names.md), [.231](../../../../docs/decisions/imports/Q-M1f.231-every-name-a-module-declares-has-a-full-name.md), [.250](../../../../docs/decisions/imports/Q-M1f.250-a-listed-name-a-module-states-facts-of-names.md), [.251](../../../../docs/decisions/imports/Q-M1f.251-a-prefixed-name-that-names-nothing-its-module.md), [.306](../../../../docs/decisions/hypotheses/Q-M1f.306-the-guessable-atoms-are-the-programs-names-never.md) | 338 of 470 importing programs meet a module's constant; the library meets itself on its digits and labels in 284 programs; every program that writes a numeral lists its digits |
| **A3** a module owns every relation it writes, declared or not; constants and labels shared (Prolog's modules) | | std.slots' words become its own (§ 1.3); digits shared | Q-M1f.137 in part, .250 | 42 + 10 programs list a theory's words (as R's F2), but by a rule the module cannot see in its own text: a name is the module's by where it stands |

**Why R takes A1.** An atom is a value: two are one when their names are one word
([Q-M1f.380](../../../../docs/decisions/language/Q-M1f.380-an-objects-identity-is-its-name-or-its-tuple.md)), and
the library is built on values shared across files: the numerals, the labels its rules read through variables, the
words a theory is selected by. A module system scopes *bindings*: what a file defines. A2 scopes values, so that
`7` in two files is two numbers unless one imports the other's. The user's concern, a module's own vocabulary, is
met where it matters by F2 (§ 3.6): the words a theory is selected by become the module's names.

### 3.2 The declarator: how to import `m.relation`

What `relation` is today, from Q-M2.45 (the user's *"is a `relation` the kernel word? in what sense?"*): a form at
the top, which the loader turns into two things: **an entry of the kernel's table** (`Program::declarations`, which
the blind enumerator, the labels it never guesses and the `:why` texts read), and **two facts**, `(relation likes
Person Drink)` and `(relation likes)`, which rules read. The kernel reads the table and never the fact's name, so
[Q-M1f.436](../../../../docs/decisions/engine/Q-M1f.436-the-kernel-reads-no-theorys-name.md) holds under every option
below: only which rules see the fact moves.

| option | what `relation` is | programs | supersedes | cost |
|---|---|---|---|---|
| **B1** today | the kernel's one word in every file, reserved; `m.relation` refused, *names nothing* | c0–c7 | none | none |
| **B2** **R**, and U with a bottom | the same atom, **said in the user's terms**: a word below every module, which no file owns and every file has as it has the grammar. m's declaration is `(relation m.likes …)`; `m.relation` stays refused, with a line that says why | as B1 | none; a page and a decision state it | a line |
| **B3** U, literally | each module's own: m declares by `(m.relation m.likes m.Person m.Drink)`; the kernel's table still holds every declaration form; a module's rules read its own file's declarations; a program imports `m.relation` by listing it, and its declarations become m's facts | l0, l3, l7; `clash.ein` alive; zebra3.1 at 180 candidates, its remedy two hand-written activators (§ 1.2, 1.3) | [Q-M1f.557](../../../../docs/decisions/stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md) (the import is no longer the switch), [Q-M1f.447](../../../../docs/decisions/language/Q-M1f.447-a-relation-is-overloaded-by-its-count-of.md) (what reads a declaration reads each, across files) | 174 programs whose library rules read their declarations; a program's declarations can be facts of one declarator only, so a program that imports std.contradiction and std.algebra could feed one of them |

**Why R takes B2.** B3 answers *how to import `m.relation`*, and l7 shows what follows: a program that imports
m's declarator gives its declarations to m and to no other module, so the library's theories of relations
(contradiction, totality, bijection) each need the program's declarations written again, or activated by hand. B2
says what B1 does in the user's terms. The declarator is not m's to export, because it was never m's.

### 3.3 The bottom, and the order imports make (Q-M2.45, its second question)

The census's import graph of the library: 28 modules, 51 edges, 8 that import nothing, 12 that nothing imports; of
378 pairs of modules, 286 have no module above both and 264 none below both. No module imports std.core. A cycle is
refused (S2.2g.1's `probes/order/`: `import cycle: c1.ein -> c2.ein -> c1.ein`, and a module or a program that
imports itself).

| option | what Ein states | supersedes | cost |
|---|---|---|---|
| **G1** today | nothing: a cycle is refused; std.core is loaded into every program and imported by no module | none | none |
| **G2** **R** | **imports form a partial order with one bottom, std.core**, below every module. The words below every module (§ 3.2) are no module's, and std.core is the module every file stands on. A program's load is the set of modules below its imports, closed downward, and those sets form a lattice under union and intersection. **The modules themselves do not, and Ein does not require it.** | none ([Q-M1f.551](../../../../docs/decisions/stdlib/Q-M1f.551-std-core-is-loaded-into-every-program.md) restated, not changed) | a decision and a page. If the loader imports std.core into every module and not only the program, nothing loads otherwise: one copy, last |
| **G3** a lattice of modules required | every two modules have a least module above both | none | a module for each of 286 pairs, to no answer's benefit: rejected |

The answer to the user's *"modules form a lattice with import (are they?)"*: **no**, and nothing needs them to. What
a program loads does form one, a distributive lattice of downward-closed sets, and with std.core the order has one
bottom.

### 3.4 Constants and labels (E-170, E-174)

| option | what they are | programs | supersedes | cost |
|---|---|---|---|---|
| **C1** today, **R** | shared, one atom a spelling | add.ein answers; zebra3.1 as is | none | E-174 stays |
| **C2** U | the module's; shared only by an import of them | add.ein dead, revived by the library's digits (§ 1.4); u-label guesses `(kind Thing)` | Q-M1f.137, .250, .251, [.372](../../../../docs/decisions/language/Q-M1f.372-ein-has-no-types-a-declarations-slot-names-are.md) | 338 + 24 EinAf programs; every numeral program lists its digits |

**E-174 apart** (a module's label keeps the program's object of that name out of H), whichever of C1 and C2:

| option | | cost |
|---|---|---|
| **J1** today, **R** | kept as the design: labels are shared names, and no candidate is about a label. Pinned by a test across an import, which none holds today (E-175) | a test |
| **J2** | leave out of H only the labels the main file writes | H grows by every library label a program's blind enumerator meets (`Number`, `Digit`, `Input`, …), and R with it, wherever the blind enumerator writes |
| **J3** | C2's: the label is the module's, so no question | C2's cost |

### 3.5 The kernel's words and the library's names (E-172)

Today a module's `(relation not …)` or `(rule false …)` takes no full name (the resolver renames no reserved name),
against Q-M1f.231's *every name a module declares*. Two modules' rules `false` are then one name with two bodies,
refused with `conflicting definitions of 'false': same name, different body (at nd2.ein:2:7)` (S2.2g.1,
`n11-declared-twice.ein`). No corpus program has a module declare either name.

| option | | supersedes | cost |
|---|---|---|---|
| **D1** today | as above, unwritten | none | E-172 stands |
| **D2** **R**, and the smallest fix | **written as a rule**: `false` and `not` are below every module, like the kernel's words, so a declaration of either, in any file, binds the shared atom and takes no full name; two declarations of one *rule* of that name are refused as two rules of one name, the line naming both files | Q-M1f.231 amended (its exception stated), Q-M1f.557 cites it | a line and a test |
| **D3** | a module may not bind `false` or `not`; only the main file | Q-M1f.557 (*a relation, a rule and an alias may bind either*) | a refusal; no corpus program |
| **D4** | a module's binding takes a full name like any other | Q-M1f.557 | the resolver renames every occurrence of a declared name, so the module's own `(false)` becomes `(nd.false)` and its refutations stop reaching std.core's rule: rejected |

### 3.6 A theory's selecting words (E-170's interfaces)

std.algebra is selected mostly by its declared rules' names, which a program lists, `(import std.algebra :symbols
(symmetric includes …))`. Six modules also read words no file declares, by spelling, std.algebra among them for
`bijective` and `join`. `census_r.py`'s W, over the corpus and EinAf:

| word | read by | programs |
|---|---|---|
| `slot-partition`, `slot-spatial` | std.slots | 20, 15 |
| `bijective` | std.algebra, std.bijection | 13 |
| `bijection-hierarchy`, `typecheck-hierarchy` | std.bijection | 11, 7 |
| `debts-discharged`, `debt-due`, `debt-paid`, `debts-of-owed`, `total-owed-of`, `surjective-owed-of`, `slot-owed-room-of`, `slot-owed-fill-of` | std.debts | 9, 8, 8, 5, 4, 3, 1, 1 |
| `functional`, `total` | std.elim | 3, 3 |
| `type-hierarchy`, `reflexive` | std.typing | 3, 1 |
| `join` | std.algebra | 2 |

In all, **42 corpus programs and 10 of EinAf's** write at least one of them. EinAf's catalogue says it in words, of
std.slots: *its two selecting facts are no module's names, so the import lists nothing*.

| option | | programs | supersedes | cost |
|---|---|---|---|---|
| **F1** today | free words, read by spelling | zebra3.1 as is | none | two conventions for selecting a theory; a program's own `slot-partition`, by coincidence, selects std.slots |
| **F2** **R**, and what U takes for these words | **each module declares the words it is selected by**, and a program lists them as it lists std.algebra's. One convention: a theory is selected by its module's names | zebra3.1 listing them answers as today; not listing them is refused under E1b (§ 3.7), and **silent** without E1b (20 294 blind candidates, § 1.3) | no decision; AGENTS.md's sentence of std.debts (*the eight words it writes or reads are no module's*) | the library's six modules and their pages; 42 + 10 programs gain a `:symbols` entry; P2.3's attribute programs among them (L-M2.70); EinAf's catalogue, contract and fixtures (L-M2.71) |

A detail for S2.2g.3: `functional` and `total` are std.algebra's declared rules and std.elim's free words at once,
so under F2 std.elim declares its own and a program that imports both lists one of them.

### 3.7 Import shapes and spellings (E-173, Q-M2.43, E-176)

E-173's four ways to write a module's name and get one of the program's own, with no message:

| way | today | options | **R** |
|---|---|---|---|
| 1. a short name not listed (c6), E-11's case | the file's own, silent ([Q-M1f.236](../../../../docs/decisions/imports/Q-M1f.236-a-short-name-a-file-writes-and-lists-from-no.md), [Q-M1f.264](../../../../docs/decisions/imports/Q-M1f.264-a-gate-functions-name-a-program-writes-and-does.md)) | **E1a** keep; **E1b** refuse a short name that a module *the file itself imports* declares, unless the file lists or declares it (*to shadow, declare*); std.core, which no file imports by a line, is not counted | **E1b** |
| 2. a macro's call not listed | the same | covered by E1b, a macro being declared | E1b |
| 3. a declaration under an alias (c4) | the file's own relation; no decision says it | **E3a** keep; **E3b** refuse it, as Q-M1f.239 refuses one under a full name; **E3c** Q-M2.43's yes, a second declaration of m's relation, in all three spellings | **E3c** |
| 4. another file's alias, `inner.likes` | the file's own: a dotted name of no module's prefix is the main file's, which a saved state's full names need | keep, and pin by a test (E-175) | keep |

**What E1b reaches** (`census_r.py`, S): **1 of 726 corpus programs**, a test written to show the silence,
[`tests/stdlib/math/binary-arith/22_what_stays_silent.ein`](../../../../tests/stdlib/math/binary-arith/22_what_stays_silent.ein),
which writes the theory's accumulator `(bin-b 1 z)` unlisted and would write it in full. **None of EinAf's 63.**
**9 of the model's 88** final programs in P2.2's tracked runs: `add` in six, `sub` and `diff-of` in two, std.algebra's
`functional`, `injective` and `transitive` in one. Each loads today (`ein solve --no-search`, exit 0), the name
the program's own. Library modules: none.

**Why E1b, on Ein's grounds.** A file that writes a short name its own import declares cannot say which it means,
the module's or its own. That is the ambiguity
[Q-M1f.234](../../../../docs/decisions/imports/Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md)
already refuses between two imports. Shadowing stays possible, and is said: the file declares the name. That the
model's commonest slip ([E-11](../../evaluation/stdlib/E-11-a-theory-selected-under-a-name-the-file-does-not-list-is.md))
becomes a refusal follows; it is not the reason.

**Q-M2.43's three spellings must agree** (Q-M1f.249, `import_invariance.rs` rewrites a program into each form).
Today c4 loads and c3, c5 refuse (E-176). E3b makes all three refuse, and E3c makes all three load as one
relation with two declarations. Either restores the invariance. E3c is the user's first statement, and the
*yes* row Q-M2.43 drew before the user's correction. Under B2 and C1, with `relation` and the labels shared, the
correction's two facts become two declarations of one relation, one fact of `relation` where the labels agree.

**Re-export and an import of every name** (`:use`): not proposed. Under A1 nothing needs a façade, and a
program lists from the module that declares a name ([Q-M1f.231](../../../../docs/decisions/imports/Q-M1f.231-every-name-a-module-declares-has-a-full-name.md)).
Under A2 the calculator would need one.

### 3.8 Public and private (Q-M2.45, its third question)

What a program may do with a module today (S2.2g.1 § 4): write any declared name by its full name, list it, alias
it; state a fact of any of the module's relations, its circuit's too; see every fact. S2.2g.1's
[`probes/public/state-a-result.ein`](../probes/public/state-a-result.ein) states `(sum-of (n z 2) (n z 2) (n z 5))`
beside the request:

```text
$ ein solve state-a-result.ein
  query 1 of 2      (sum-of (n z 2) (n z 2) ?s)
                      ?s = (n z 4)
                      ?s = (n z 5)
  query 2 of 2      (std.math.decimal-arith.add-run ?t ?x ?y ?c ?r)      # a step of the circuit, by its full name
                      ?c = 0 · ?r = (std.math.decimal-arith.b 4 z) · ?t = (std.math.decimal-arith.sum (n z 2) (n z 2)) · ?x = z · ?y = z
                      …
```

| option | | supersedes | cost |
|---|---|---|---|
| **H1** today | everything public, nothing reserved; what a theory promises is its documentation's to say ([Q-M1f.232](../../../../docs/decisions/imports/Q-M1f.232-a-module-has-no-export-list.md), [Q-M1f.319](../../../../docs/decisions/imports/Q-M1f.319-no-module-reserves-its-names.md)) | none | the public face is nowhere written as such |
| **H2** **R** | **public by description**: a module's public face is the words it is selected by (F2), and the requests and results it describes (§ 3.9). Everything else is its circuit, which a program may write and nothing offers: no page, no catalogue entry, no described program. Not enforced | none; Q-M1f.232 cites where the face is written | the descriptions (§ 3.9) |
| **H3** an export list, `(export …)` | names not exported cannot be written by an importer | Q-M1f.232 | the library uses its circuits across modules by name: `std.math.int` lists 13 names of `std.math.decimal-arith`, `std.math.rat` 12 of it, 6 of `std.math.int` and 3 of `std.math.gcd`, `std.math.convert` 6 of `std.math.binary-arith`, so an export list needs friends. A hidden name hides no fact: the facts are in the one knowledge base, and every state prints them in full |
| **H4** a reservation: a program may not state a fact of a relation the module's rules conclude | 2 + 2 = 5 refused | Q-M1f.319 | two kinds of fact, one a file may not write, which Q-M1f.319 rejects. 240 programs state facts of 67 relations modules declare; one of those relations the library also concludes by name, `std.bool.circuit.val`, stated by 3 programs |
| **H5** U | privacy for every name a module does not export, by C2 | as A2 | as A2 |

**Why H2.** In Ein a name is a handle on facts that every rule can match, so hiding a name protects nothing a
reservation would not, and a reservation is a second kind of fact. What a program needs from a module is to know
which words are for it. That is a description, and Q-M2.37 asks where descriptions live.

### 3.9 A module's descriptions (Q-M2.37)

The user's words: *"Probably stdlib, or other lib the LLM can import, should carry NL description/documentation of
existing rules when it selects what to use."* The places, read with the public face above:

| place | under R | cost |
|---|---|---|
| **I1** the module's comments | the words where the module's authors already write them; nothing checks them | none |
| **I2** a declaration of the selecting word, its labels the roles, its `:why` the sentence | **F2 makes the declaration**, so the place exists. But a declaration's `:why` reads one fact of the relation (`{?3}` its first argument), not what the word is for, and each label leaves H (E-174): roles named `R`, `Index` would keep a program's object `Index` out of H. So the declaration names the word, bare or with labels, and points at its description | the labels' E-174 effect, or no labels |
| **I3** **R** a described program a selecting word or idiom, in the library's tree, run by the gate | the text [S2.2d.3](../../p2.2d_formalizer_corrected/s2.2d.3_entries_described.md) writes (what it is for, each argument's role and need, what it gives H, what the kernel shows when a need is unmet, what it is written with, a program and its answer), beside the module, read by EinAf's catalogue, so the two cannot part; a library given by `$EIN_STDLIB` or `--module-dir` carries its own | a layout in `stdlib/` (a described program is a `.ein` there, so it ships embedded and has a corpus entry); the place is S2.2g.3's to choose with S2.2d.3 |
| **I4** a keyword beside `:why` on `rule`, `macro`, `relation` | to the evaluation, for the iteration of Ein that follows | a syntax change, which M2 does not make |

## 4. Each reading against the invariances and the kernel

| | Q-M1f.137, a module written in place answers as its import | Q-M1f.249, the answer does not depend on the import form | Q-M1f.436, the kernel reads no theory's name | E-171, one declarator the library reads |
|---|---|---|---|---|
| **today** | holds; the twin writes declared names in full | holds on the corpus; **fails on Q-M2.43's shape** (E-176) | holds | holds |
| **recommended** | holds as written; r3 is the twin of c3–c5 | holds, c3–c5 one answer; E1b refuses alike in every form, since a bare import binds no short name and an alias binds `a.` names only | holds: B2 changes no word the kernel reads | holds |
| **every name the module's** (B2) | holds **rewritten**: the twin writes every name of the module in full (u0, u1, u3 are those twins) | holds if every form binds the same atoms | holds | holds |
| **m's own `m.relation`** (B3) | the twin cannot be written in today's Ein (a declaration form writes `relation`); l0–l7 approximate it | holds | holds: the kernel reads the table, the rules the fact | **fails** by design: § 1.2 |

## 5. What each design costs

| | the loader | the library | the corpus (of 470 importing; 726 in all) | EinAf (of 63) | P2.3 |
|---|---|---|---|---|---|
| **the smallest change** (§ 7) | one refusal, one line | none | none moves (`census_r.py` A: 0) | none | does not wait |
| **recommended** (§ 6) | a file's declaration bound to a module's relation; the E1b refusal; two lines (`m.relation`, E-172) | six modules declare their selecting words; their pages; described programs (with S2.2d.3) | 42 programs gain a `:symbols` entry; 1 test writes a name in full; no answer moves | 10 programs; the catalogue's std.slots and std.bijection groups; the contract's zebra steps; two recorded fixtures move (L-M2.71) | waits for S2.2g.3 |
| **every name the module's** | names resolved per file; a bottom; constants listable; re-export or long import lists; a rule for module constants in H | every module imports the constants it shares (the calculator's digits, its labels) | 338 meet a module's constant, 174 a declaration read across files under B3, 452 one of the two that change what a rule matches; every numeral program lists digits | 24 meet a constant; the calculator entries list digits | waits |

## 6. The recommended design

**Ownership by declaration, completed.** Each statement is written as the decision S2.2g.3 would record, with what
it supersedes.

### 6.1 What a module owns, and what is below every module

1. **A file owns the names it declares**: a relation, a rule, a macro, each with one full name, the module's name
   and the name (`m.likes`); the main file's keep their names. **Every other name a file writes is shared**: one
   atom a spelling, in every file (Q-M1f.137, .231 kept).
2. **Below every module are the words no file owns**: the kernel's (`relation`, `absent`, `open`, `eq`, `neq`,
   `and`, `or`, `__closed__`) and the library's two (`false`, `not`). No import qualifies one, and a declaration of
   `false` or `not`, in any file, binds the shared atom and takes no full name (E-172 written; Q-M1f.231 amended;
   Q-M1f.557 cites it). Two rules of one such name are refused, the line naming both files:
   *(proposed line, not real output)* `kb load error: nd2.ein:2:7: 'false' is declared as a rule by nd and by nd2 —
   false and not take no full name, so two modules' rules of one such name are one rule declared twice`.
3. **There is no `m.relation`.** m's `relation` and the program's are one word: m's declaration is `(relation
   m.likes Person Drink)`. `m.relation`, `a.relation` and `:symbols (relation)` stay refused, the line saying so:
   *(proposed)* `'m.relation' names nothing: relation is below every module, the word every file declares with;
   m's declarations are facts of it`.
4. **The import order** is a partial order with one bottom, std.core; a cycle is refused; Ein states no lattice of
   modules (Q-M2.45; Q-M1f.551 restated).

### 6.2 What a program writes of a module

5. **A name a module declares is written by its full name, an alias, or short where the file lists it** (as today).
6. **A short name that a module the file imports declares, which the file neither lists nor declares, is refused**
   (E1b; supersedes Q-M1f.236 and Q-M1f.264): *(proposed)* `kb load error: c6-unlisted.ein:5:2: 'likes' is a name m
   declares, which this file neither lists nor declares — list it, write m.likes, or declare it to make it the
   file's own`.
7. **A file's declaration of a name it binds to a module's relation, written listed, aliased or in full, is one more
   declaration of that relation** (Q-M2.43's yes, E3c; amends Q-M1f.234 and Q-M1f.239). A rule or a macro so
   declared stays refused, and so does a declaration under a module's prefix of a name the module does not declare
   (Q-M1f.239, .251).

### 6.3 What a module offers

8. **A theory is selected by its module's names.** std.slots, std.bijection, std.debts, std.typing, std.elim and
   std.algebra (`bijective`, `join`) declare the words they are selected by; a program lists them (F2).
9. **A module's public face is described, not enforced**: no export list and no reservation (Q-M1f.232 and .319
   kept). The face is its selecting words, requests and results, each with a described program in the library's
   tree, which EinAf's catalogue reads (Q-M2.37: I3; I4 to the evaluation).
10. **Labels stay shared, and E-174 is the design**, pinned by a test across an import (J1).

### 6.4 Why this design

- **It is the user's first statement made consistent** ("*if it is imported with :symbols then it is the same
  relation and in this case it is just 2 different relation declarations*"), and it answers the correction's open
  point: `m.relation` cannot be imported because m never had one.
- **It moves the user's reading where a module's vocabulary is concerned** (statement 8): a theory's words become
  the theory's, which is what *"every module has it's atoms"* asks of a library. It keeps values shared, on which
  the calculator and every shared label rest.
- **Every silent way to write a module's name and get one of the program's own goes**, except a dotted name under
  another file's alias, which saved states need.
- **It moves no answer.** zebra3.1 listing its words answers as today, and E1b reaches one test of the corpus.
- **Each statement is separable**: the user can take 6.2 without 6.3, or 8 without 6, and each has its own
  question (§ 10).

### 6.5 What S2.2g.3 would do under it

1. **Decisions** under `docs/decisions/`: Q-M2.43 (statement 7), Q-M2.80 (2, 3, 4), Q-M2.81 (6), Q-M2.82 (8), Q-M2.45
   (1, 4, 9), Q-M2.37 (9), Q-M2.83 (10); Q-M1f.231, .234, .239, .557 amended and Q-M1f.236, .264 superseded, each by
   id.
2. **The loader** (`ein-ir/src/imports.rs`): in `tables`, a file's declaration of a name it binds to a module's
   relation binds to that full name, and a rule or a macro so declared is refused; in `name_map`, the E1b refusal
   over the imports the file writes; the two lines of 6.1. **Tests**: Q-M2.43's cases c0–c7 as tests, answering as
   the decisions say; E-175's cells; `import_invariance.rs` holding c3, c4 and c5 to one answer.
3. **The library**: the six modules declare their words (`std.algebra` declares `bijective`, which `std.bijection`
   lists); their headers, `stdlib/README.md`, the `04-stdlib/` pages, the manifest; the `tests/stdlib/` programs
   list the words.
4. **The corpus**: 42 programs gain a `:symbols` entry, and `22_what_stays_silent.ein` writes `bin-b` in full.
   Each program's answer is checked to be unmoved, and the shape golden is re-banked with that list.
5. **The pages**: `02-syntax.md` § Import, `07-diagnostics.md` § 2 (a row for E1b; Q-M1f.234's and .239's rows
   rewritten), `03-reserved-names.md` (what is below every module), the theories page, the five `04-stdlib/` pages;
   AGENTS.md's sentence of std.debts.
6. **EinAf, in the same batch**: the catalogue's std.slots and std.bijection entries and groups list their words;
   the contract's zebra step 2 and step 3; the two recorded fixtures (L-M2.71); `einaf::check`'s `name-not-listed`
   finding now meets the kernel's refusal.
7. **Descriptions**, with S2.2d.3: the layout in the library's tree, and EinAf's catalogue reading it.
8. **The gate, and the nightly**, an engine and library change.

## 7. The smallest change, if today's reading stays

For a ruling that keeps every reading of today (A1, B1, C1, F1, H1), the bugs and gaps S2.2g.1 found need only:

1. **E-172 written**, D2: no behaviour changes but the line; a test of two modules' rules `false`.
2. **E-173's third way and E-176**: E3b, a declaration under an alias's prefix refused as one under a full name
   is; c3, c4 and c5 then refuse alike (Q-M1f.249 restored). A new decision under Q-M2.43, answered *no*; a row of
   `07-diagnostics.md`.
3. **E-175's cells as tests**: a listed name bound through a lower module, a module or a program that imports
   itself, another file's alias, a module's label out of H, a module's rule reading the program's declarations
   under `:as` and `:symbols`.

E-173's first, second and fourth ways stay as Q-M1f.236 says, *nothing warns*. Nothing in the corpus moves (A: 0),
EinAf is untouched, and P2.3 does not wait for it.

## 8. P2.3 and the order before it

[L-M2.70](../findings/plan/L-M2.70-p2-3s-attribute-programs-would-read-otherwise-under-a-module-scoped-name-or-declarator.md):
P2.3's attribute programs (`zebra3.1.ein` to `zebra3.4.ein`, `zebra.ein`, `zebra2*.ein`, the contract's zebra
steps) meet std.slots, std.bijection and std.algebra on free words.

- **Under the recommendation** each gains a `:symbols` entry, and the formalizer's target shape changes by that
  line. P2.3 should build on the shape S2.2g.3 leaves, so **P2.3 waits for S2.2g.3**, which the milestone's order
  already runs among the remaining `P2.2x` stages before P2.2d, whose catalogue work (S2.2d.3) the descriptions
  meet.
- **Under the smallest change** nothing of them moves, and P2.3 does not wait.
- **Under the user's reading** they move on the same words and on nothing else of theirs (§ 1.3), and the
  calculator's programs on their digits.

## 9. What the stage found

- [E-176](../evaluation/language/E-176-q-m2-43s-three-spellings-of-one-declaration-load-in-one-form-and-are-refused-in-two.md)
  (bug): Q-M2.43's three spellings of one declaration load in one form and are refused in two, against Q-M1f.249.
- [L-M2.71](../findings/einaf/L-M2.71-a-ruling-that-makes-std-slots-words-its-own-moves-einafs-two-recorded-fixtures.md)
  (EinAf): a ruling that makes std.slots' words its own moves EinAf's two recorded fixtures.
- **The model's slip is countable**: 9 of the model's 88 final programs in P2.2's tracked runs write a theory's
  declared name unlisted and undeclared (§ 3.7), which E-11 records in words.
- **The declarator per module changes an answer** where a library rule reads the program's declaration
  (`clash.ein`), and costs zebra3.1 60% more candidates where it does not (§ 1.2, 1.3).

## 10. The questions for the user

Each has a default, which stands until the user rules. The recommendation is the page's, never a ruling.

| question | the options here | default | recommended |
|---|---|---|---|
| [Q-M2.43](../open_questions/kernel/Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md), a program's declaration of a module's relation | E3a, E3b, E3c (§ 3.7) | E3a, nothing changes | **E3c**, yes in all three spellings |
| [Q-M2.45](../open_questions/kernel/Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md), what a module owns, the order, public and private | A1–A3, G1–G3, H1–H5 (§ 3.1, 3.3, 3.8) | today's (A1, G1, H1) | **A1, G2, H2** |
| [Q-M2.37](../open_questions/kernel/Q-M2.37-where-do-a-library-s-descriptions-of-its-rules-live.md), where descriptions live | I1–I4 (§ 3.9) | EinAf's catalogue, by hand | **I3**, I4 to the evaluation |
| [Q-M2.80](../open_questions/kernel/Q-M2.80-is-the-declarator-with-the-kernels-words-and-false-and-not-below-every-module.md), is the declarator, with the kernel's words and `false` and `not`, below every module? | B1–B3, D1–D4 (§ 3.2, 3.5) | B1, D1 | **B2, D2** |
| [Q-M2.81](../open_questions/kernel/Q-M2.81-is-a-short-name-a-module-the-file-imports-declares-refused-unless-listed-or-declared.md), is a module's short name refused unless listed or declared? | E1a, E1b (§ 3.7) | E1a | **E1b** |
| [Q-M2.82](../open_questions/kernel/Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md), is each library theory selected by its module's names? | F1, F2 (§ 3.6) | F1 | **F2** |
| [Q-M2.83](../open_questions/kernel/Q-M2.83-is-a-modules-label-the-programs-name-in-h.md), a module's label in H (E-174) | J1–J3 (§ 3.4) | J1, untested | **J1, tested** |
| [Q-M2.84](../open_questions/milestone/Q-M2.84-does-p2-2g-join-the-order-before-p2-3.md), does P2.3 wait for S2.2g.3? | § 8 | only if the ruling moves P2.3's programs | waits, under the recommendation |

**If the user takes the reading of § 2** (A2, C2, and B2 or B3), the same questions are answered by it. The page's
§ 2 lists what it then needs, § 5 what it costs, and S2.2g.3 starts from the calculator.

## 11. How to run it

```sh
cd plans/m2_nl_to_ir/p2.2g_names_across_an_import
EIN_BIN=/path/to/ein python3 census/census.py          # S2.2g.1's census → census/out/ (census.json is read below)
python3 proposal/census_r.py                           # S, W, A, X → proposal/out/census_r.md, census_r.json
EIN_BIN=/path/to/ein python3 proposal/run.py           # every program of this page → proposal/out/summary.md, out/raw/
EIN_BIN=/path/to/ein python3 proposal/run.py --only zebra   # one part: cases, standins, zebra, calc
```

`run.py` takes about two minutes, most of it the 120 s the unlisted zebra3.1 under `slots-declares` is given and
does not finish in. A library copy is `proposal/out/lib/<name>/`, and `EIN_STDLIB=$PWD/proposal/out/lib/<name> ein
solve FILE` runs any program under it.
