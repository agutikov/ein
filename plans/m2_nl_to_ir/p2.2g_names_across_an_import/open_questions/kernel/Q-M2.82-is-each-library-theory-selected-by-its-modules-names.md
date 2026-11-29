# Q-M2.82 — Is each library theory selected by its module's names?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; P2.2g's
**Raised 2026-11-27 by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md)**, its proposal's
[§ 3.6](../../proposal/README.md#36-a-theorys-selecting-words-e-170s-interfaces), from
[E-170](../../evaluation/language/E-170-every-name-a-module-does-not-declare-is-one-atom-in-every-file-and-the-library-rests-on-it.md)
and [L-M2.70](../../findings/plan/L-M2.70-p2-3s-attribute-programs-would-read-otherwise-under-a-module-scoped-name-or-declarator.md)

## The question

std.algebra is selected by its declared rules, which a program lists: `(import std.algebra :symbols (symmetric
…))`. Six modules also read words no file declares, by spelling: std.slots (`slot-partition`, `slot-spatial`),
std.bijection (`bijection-hierarchy`, `typecheck-hierarchy`), std.algebra and std.bijection (`bijective`),
std.algebra (`join`), std.debts (its eight words), std.typing (`type-hierarchy`, `reflexive`), std.elim
(`functional`, `total`). Does each module declare the words it is selected by, so that they are its names, which a
program lists, as the user's *"every module has it's atoms"* asks of a module's vocabulary?

## The options

- **F1** today: free words, read by spelling. Two conventions for selecting a theory, and a program's own word of
  that spelling selects it by coincidence.
- **F2**: declared by their modules, listed by programs. One convention.

## What the proposal's programs show

`examples/zebra3.1.ein` under a library copy in which std.slots declares its two words: listing them,
`(import std.slots :symbols (slot-partition slot-spatial))`, answers as today (112 candidates, *Norwegian,
Japanese*). Not listing them, the program's words are its own: `H, from blind: 20 294 candidates`, the goal has no
row at root, and nothing says so, unless [Q-M2.81](Q-M2.81-is-a-short-name-a-module-the-file-imports-declares-refused-unless-listed-or-declared.md)'s
E1b refuses it.

## What it costs

The six modules and their pages; **42 corpus programs and 10 of EinAf's** gain a `:symbols` entry, P2.3's
attribute programs among them; EinAf's catalogue groups, its contract's zebra steps, and two recorded fixtures
([L-M2.71](../../findings/einaf/L-M2.71-a-ruling-that-makes-std-slots-words-its-own-moves-einafs-two-recorded-fixtures.md)).
AGENTS.md's sentence of std.debts (*the eight words it writes or reads are no module's*) is rewritten. No answer
moves.

## The default

**F1**: nothing changes until the user rules.

## The proposal's recommendation

**F2**, with E1b. It gives the declaration [Q-M2.37](Q-M2.37-where-do-a-library-s-descriptions-of-its-rules-live.md)'s
second place names, and what a module's public face is ([Q-M2.45](Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md)'s
H2) is then read off its declarations.

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: F2: each theory is selected by names its module declares; the six modules declare their words. The answer about Ein is the decision [Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md), written by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md).

## The words declared with no label, 2026-11-29

**The user, of [E-177](../../evaluation/language/E-177-a-rule-over-every-closure-reads-the-librarys-closures-of-its-selecting-words.md)**:
*"E-177 - No labels"*. A library module declares the words a theory is selected by with no label, so that no search
guesses one and the module writes no closure of them; the roles of a word's places are said by its described
program. [S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md) makes it true and rewrites the decision
[Q-M2.82](../../../../../docs/decisions/stdlib/Q-M2.82-a-theory-of-the-library-is-selected-by-the-names.md) to it.
