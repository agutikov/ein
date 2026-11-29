# E-170 — Every name a module does not declare is one atom in every file, and the library rests on it

**Kind:** strength
**Status:** closed 2026-11-29: the strength stands, as the user ruled it (A1 and F2, [Q-M2.45](../../../../../docs/decisions/imports/Q-M2.45-a-module-owns-what-it-declares-and-imports-order.md), [Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md)): every name a module does not declare stays one atom in every file, and the words a theory is selected by are now its module's, made so by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`)
([Q-M2.45](../../open_questions/kernel/Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md))
**Filed:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, on `a2a25fb5` (the binary of
`87d5db47`)
**Owner:** the user's ruling of [Q-M2.82](../../open_questions/kernel/Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md) and Q-M2.45, which [S2.2g.2's proposal](../../proposal/README.md) asks with its options (§ 3.1, 3.6)

## What

**Every name a module does not declare is one atom in every file, and the library rests on it.** A constant
(`Cy`, a digit), a label (`Person`, `Number`), a relation nobody declares (`slot-partition`, `bijective`) and the
head of a fact standing as an argument are names of the program, whichever file writes them
([Q-M1f.137](../../../../../docs/decisions/imports/Q-M1f.137-an-imported-facts-constants-are-names.md)). Three
things of the library work through that and no other way:

- **The calculator's numerals**: a program writes `(n z 4)`, and the digit `4` is the atom `std.math.digits`' tables
  and `std.math.decimal-arith`'s rules write. 219 corpus programs meet `std.math.digits`' constants; the library's
  own modules meet each other on them (`std.math.decimal-arith` · `std.math.digits` 14 constants,
  `· std.math.num9` 16).
- **Interfaces by a relation no file declares**: `std.slots` reads `(slot-partition …)` and `(slot-spatial …)`,
  `std.bijection` `(bijection-hierarchy …)` and `(typecheck-hierarchy …)`, `std.algebra` and `std.bijection`
  `(bijective …)`, `std.algebra` `(join …)`, `std.debts` `(debts-of-owed)`, `(debt-due …)`, `(debt-paid …)`,
  `(debts-discharged)` and four `…-of` activators, `std.typing` `(type-hierarchy …)` and `(reflexive …)`,
  `std.elim` `(functional R 0 1)` and `(total R 0)`: 19 pairs of a name and a library module (and two of a test's
  module), each written by a program and read by the module's rule by spelling alone. The module neither declares nor states them, so a program can neither list one
  (`not provided by the module: slot-partition`) nor write it by the module's name (`'std.slots.slot-partition'
  names nothing`).
- **Labels across files**: a label any file writes is one atom with the same name elsewhere, read by rules over
  declarations (`(relation ?R Person ?B)` matches the module's and the program's), and never guessed by the blind
  enumerator ([E-174](E-174-a-modules-label-keeps-the-programs-object-of-that-name-out-of-h.md)). 69 programs meet a
  module's label.

## Evidence

[S2.2g.1's census](../../census/census.py), § C1 of its `out/census.md`: of 470 corpus programs with an import, 338
meet a module's constant (326 the program's with a module's, 284 two modules' with each other); 287 have a module's
rule matching a literal the program writes, 33 a program's rule matching one a module writes; the P2.3 attribute
programs `zebra3.1.ein` to `zebra3.4.ein`, `zebra2*.ein` and `einaf/contract/zebra/step2.ein`, `step3.ein` among
them. The probes: [`probes/table/`](../../probes/table/)'s six columns (`(tea-fan ?a)` → Ann Eve, the module's rule
matching the program's `Tea`; `(pmilk ?a)` → Cy, the program's rule matching the module's `Milk`, in every import
shape), [`probes/public/slots-listed.ein`](../../probes/public/slots-listed.ein) and
[`slots-full.ein`](../../probes/public/slots-full.ein), each refused as quoted above.

## What it serves

A program talks to a theory by writing its words, with no import list for a word the theory does not declare: the
formalizer's Zebra target writes `(slot-partition same-house …)` beside `(import std.slots)` and nothing else. A
module-scoped constant, the user's reading (`m.Cy`), would make each of the three a pair of atoms: the calculator
would compute nothing for a program's numeral, the interfaces would be read by no rule, and labels would stop
matching across files, unless each name became a declaration the program lists.
