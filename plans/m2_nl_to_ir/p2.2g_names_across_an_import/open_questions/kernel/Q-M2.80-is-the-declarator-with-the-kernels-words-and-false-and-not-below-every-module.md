# Q-M2.80 — Is the declarator, with the kernel's other words and `false` and `not`, below every module?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; P2.2g's
**Raised 2026-11-27 by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md)**, its proposal's
[§ 3.2, 3.3 and 3.5](../../proposal/README.md#32-the-declarator-how-to-import-mrelation), from the user's
*"I don't yet wknow how to import `m.relation`"* (kept in
[Q-M2.43](Q-M2.43-is-a-programs-declaration-of-a-modules-relation-a-second-declaration-of-it.md)) and
[E-172](../../evaluation/language/E-172-a-modules-declaration-of-false-or-not-takes-no-full-name-so-two-modules-that-declare-one-clash.md)

## The question

Is `relation`, with `absent`, `open`, `eq`, `neq`, `and`, `or`, `__closed__` and the library's `false` and `not`,
**a word below every module**, which no file owns and no import qualifies, so that there is no `m.relation` to
import, m's declaration being `(relation m.likes …)`; and is std.core, the module every program gets, stated as the
bottom of the import order? Or does each module have its own declarator?

## The options

| option | what `relation` is | what the proposal's programs show |
|---|---|---|
| **B1** today | the kernel's one word, reserved, unqualified; unstated in the user's terms | Q-M2.43's cases as today |
| **B2** | the same atom, stated as below every module; `m.relation` refused, the line saying why | as B1, with a line |
| **B3** | each module's own, `m.relation`; a module's rules read its own file's declarations; a program imports `m.relation` by listing it, and its declarations become m's facts | `clash.ein` alive where it was dead; zebra3.1 at 180 candidates where it had 112, restored by two activators written by hand; the program that imports `m.relation` feeds m and no other module |

And for `false` and `not` (E-172): **D1** today, unwritten; **D2** written: a declaration of either in any file binds
the shared atom and takes no full name, and two modules' rules of one such name are refused, the line naming both;
**D3** a module may not bind either; **D4** a module's binding takes a full name, rejected (its own `(false)` would
stop reaching std.core's rule).

## The default

**B1 and D1**: nothing changes until the user rules.

## The proposal's recommendation

**B2 and D2**, and the order stated with std.core its bottom (G2): the proposal's
[§ 6.1](../../proposal/README.md#61-what-a-module-owns-and-what-is-below-every-module). B2 changes no answer and
no word the kernel reads
([Q-M1f.436](../../../../../docs/decisions/engine/Q-M1f.436-the-kernel-reads-no-theorys-name.md)); B3 makes
`(import std.contradiction)` no longer the switch
([Q-M1f.557](../../../../../docs/decisions/stdlib/Q-M1f.557-the-contradiction-is-a-theory-a-program-imports.md))
in the 174 corpus programs whose library rules read their declarations
([E-171](../../evaluation/language/E-171-the-library-reads-a-programs-declarations-through-the-one-declarator.md)).

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: B2 and D2: the declarator, the kernel's other words and `false` and `not` are below every module; E-172 written as a rule. The answer about Ein is the decision [Q-M2.80](../../../../../docs/decisions/imports/Q-M2.80-the-declarator-the-kernels-words-and-false-and.md), written by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md).
