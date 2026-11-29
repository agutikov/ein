# Q-M2.81 — Is a short name that a module the file imports declares refused unless the file lists or declares it?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; P2.2g's
**Raised 2026-11-27 by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md)**, its proposal's
[§ 3.7](../../proposal/README.md#37-import-shapes-and-spellings-e-173-q-m243-e-176), from
[E-173](../../evaluation/language/E-173-four-ways-to-write-a-modules-name-and-get-a-name-of-the-programs-own-with-no-message.md)'s
first and second ways and the milestone's
[E-11](../../../evaluation/stdlib/E-11-a-theory-selected-under-a-name-the-file-does-not-list-is.md)

## The question

A file writes `likes` short beside `(import m :symbols (mfan))`, and m declares `likes`. Today the name is the
file's own, in silence (Q-M1f.236,
Q-M1f.264):
m's rule never reads the file's fact ([`proposal/cases/c6-unlisted.ein`](../../proposal/cases/c6-unlisted.ein):
`(mfan ?a)` → Cy alone). Is it refused instead, unless the file lists it, writes it in full, or declares it, so
that shadowing a module's name is said by a declaration? Only the imports a file writes count; std.core, which no
file imports by a line, does not.

## The options

- **E1a** today: the file's own, silent.
- **E1b**: refused, *(proposed line)* `'likes' is a name m declares, which this file neither lists nor declares —
  list it, write m.likes, or declare it to make it the file's own`.

## What it reaches

`proposal/census_r.py`, S: **1 of 726 corpus programs**,
`tests/stdlib/math/binary-arith/22_what_stays_silent.ein`, a test of the silence, which writes the theory's
accumulator `(bin-b 1 z)` and would write it in full; **none of EinAf's 63**; none of the library's modules; **9
of the model's 88** final programs in P2.2's tracked runs, each of which loads today and answers something else.

## The default

**E1a**: nothing changes until the user rules.

## The proposal's recommendation

**E1b**, on Ein's grounds: a file that writes its import's declared name short cannot say which it means, the
ambiguity [Q-M1f.234](../../../../../docs/decisions/imports/Q-M1f.234-one-short-name-bound-to-two-full-names-in-one.md)
already refuses between two imports. That the model's commonest slip becomes a refusal follows; it is not the
reason. With [Q-M2.82](Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md)'s F2 it is what keeps a
program that forgets to list `slot-partition` from loading in silence.

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: E1b: a short name that a module the file imports declares, which the file neither lists nor declares, is refused; `std.core`, imported by no line, not counted. The answer about Ein is the decision [Q-M2.81](../../../../../docs/decisions/imports/Q-M2.81-a-short-name-an-imported-module-declares.md), written by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md).
