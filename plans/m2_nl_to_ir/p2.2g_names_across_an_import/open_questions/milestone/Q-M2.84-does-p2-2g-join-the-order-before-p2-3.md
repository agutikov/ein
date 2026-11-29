# Q-M2.84 — Does P2.2g join the order before P2.3: does P2.3 wait for S2.2g.3?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; P2.2g's
**Raised 2026-11-27 by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md)**, its proposal's
[§ 8](../../proposal/README.md#8-p23-and-the-order-before-it), from
[L-M2.70](../../findings/plan/L-M2.70-p2-3s-attribute-programs-would-read-otherwise-under-a-module-scoped-name-or-declarator.md)

## The question

The phase's plan keeps P2.2g outside [the order before P2.3](../../../README.md#the-order-before-p23) *unless
S2.2g.1 finds that P2.3's programs would read otherwise* (its default 2), and the milestone's order has S2.2g.3 among
the `P2.2x` stages that run on the user's word before P2.2d, with *P2.2g blocks P2.3 only if its first stage finds
that P2.3's programs would read otherwise under a ruling*. They would under some rulings and not under others. Does
P2.3 wait for S2.2g.3?

## What each ruling does to P2.3's programs

The attribute programs (`examples/zebra3.1.ein` to `zebra3.4.ein`, `zebra.ein`, `zebra2*.ein`, and EinAf's
`contract/zebra/step2.ein` and `step3.ein`):

- **under the proposal's recommendation**, each gains a `:symbols` entry for std.slots' or std.bijection's words
  ([Q-M2.82](../kernel/Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md)'s F2), and the formalizer's
  target shape changes by that line;
- **under the smallest change** (the proposal's § 7), nothing of them moves;
- **under the user's reading** (every name a module writes the module's), they move on the same words and on
  nothing else of theirs.

## The default

**P2.3 waits for S2.2g.3 only if the ruling moves P2.3's programs**, the plan's default 2 read with S2.2g.1's
finding.

## The proposal's recommendation

Under the recommended design, **P2.3 waits for S2.2g.3**, which runs in the order's third step, before P2.2d, so
that P2.2d's descriptions (S2.2d.3) meet the library's selecting words where S2.2g.3 leaves them and P2.3 builds on
that shape. Under the smallest change P2.3 does not wait.

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: *waits*: P2.3 waits for S2.2g.3, whose change moves its attribute programs by a `:symbols` entry. A question of the process: it stays here.
