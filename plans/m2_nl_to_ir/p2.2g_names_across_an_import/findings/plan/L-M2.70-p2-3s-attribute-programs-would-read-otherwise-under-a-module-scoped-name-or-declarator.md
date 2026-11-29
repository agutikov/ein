# L-M2.70 — P2.3's attribute programs would read otherwise under a module-scoped name or declarator, and as they are under today's reading

**Status:** closed 2026-11-29: the user ruled that P2.3 waits for S2.2g.3 ([Q-M2.84](../../open_questions/milestone/Q-M2.84-does-p2-2g-join-the-order-before-p2-3.md)), and [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md) (`f4d74f79`) gave the attribute programs (`zebra.ein`, `zebra2*.ein`, `zebra3.1.ein` to `zebra3.4.ein`, `zebra4.ein`) and the contract's zebra steps (`3f0e2f7a`) the `:symbols` entry of the words they select by, each answering as before
**Found:** by [S2.2g.1](../../s2.2g.1_every_name_a_module_writes.md), 2026-11-27, its census, on `a2a25fb5`
**Owner:** the user's ruling of [Q-M2.84](../../open_questions/milestone/Q-M2.84-does-p2-2g-join-the-order-before-p2-3.md),
which [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md) filed: whether P2.2g joins
[the order before P2.3](../../../README.md#the-order-before-p23)

## What

The phase's plan keeps P2.2g out of the order before P2.3 *unless S2.2g.1 finds that P2.3's programs would read
otherwise* ([its README](../../README.md#order), default 2). They would, under two of the readings S2.2g.2 weighs,
and not under today's:

- **Under module-scoped names** (the user's reading, every name a module writes the module's): the attribute
  programs talk to `std.slots` through `(slot-partition …)` and `(slot-spatial …)`, and to `std.bijection` and
  `std.algebra` through `(bijective …)`, `(bijection-hierarchy …)` and `(typecheck-hierarchy …)`, relations no file
  declares, which the module's rules read by spelling
  ([E-170](../../evaluation/language/E-170-every-name-a-module-does-not-declare-is-one-atom-in-every-file-and-the-library-rests-on-it.md)).
  Scoped, the program's fact and the module's pattern are two relations, and the module computes nothing.
- **Under a module-scoped declarator**: `std.contradiction`'s `clash-of-*` and `std.algebra`'s `total`,
  `surjective` and their obligations read the program's declarations
  ([E-171](../../evaluation/language/E-171-the-library-reads-a-programs-declarations-through-the-one-declarator.md)).
- **Under today's reading** nothing moves, and a ruling that keeps it changes none of them.

## Evidence

[S2.2g.1's census](../../census/census.py), its § P2.3's programs: `examples/zebra3.1.ein` to `zebra3.4.ein`,
`zebra.ein`, `zebra2.ein` and its variants, and `einaf/contract/zebra/step2.ein` and `step3.ein` each meet a module
on one to three undeclared relations (`slot-partition` `slot-spatial`; or `bijection-hierarchy` `bijective`
`typecheck-hierarchy`, `zebra2-hints.ein` `bijective` alone), and in each 4 to 12 rules of a module read its
declarations (`std.algebra`'s and `std.contradiction`'s, and `std.bijection`'s where it is imported).
`einaf/contract/zebra/step1.ein` imports nothing. None writes a module's circuit, and none states a relation
the library derives.

## What it bears on

Whether P2.3 waits for S2.2g.3 is the ruling's: if the ruling scopes a module's undeclared names or its declarator,
the formalizer's target shape and every attribute program move with the library before P2.3 builds on them; if it
keeps today's reading for them, P2.2g stays outside the order.
