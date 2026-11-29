# Q-M2.37 — Where do a library's descriptions of its rules live?

**Status:** ruled by the user, 2026-11-29 ([below](#the-ruling-2026-11-29)); S2.2g.3 makes it true. Before the ruling it was open; **P2.2g's since 2026-11-27**, on the user's word, *"maybe worth move it into plans/m2_nl_to_ir/p2.2g_names_across_an_import ?"*, and *"Ok"* to the split the coordinator proposed: the question moves to [P2.2g](../../README.md), beside
[Q-M2.45](Q-M2.45-what-is-a-module-its-names-the-order-imports-make-and-what-is-public.md) (what of a module is
public), since a module's descriptions are part of its public face; the work stays in
[S2.2d.3](../../../p2.2d_formalizer_corrected/s2.2d.3_entries_described.md), which writes the descriptions under
this question's default, EinAf's tree, in a layout a library can take over

**Raised 2026-11-27 by the user**, written up in
[the analysis of P2.2, § 12](../../../p2.2_formalizer/report/ANALYSIS.md#12-what-a-library-says-of-its-rules-to-whoever-selects-them),
and filed at the phase's close the same day. The user's words:

> Probably stdlib, or other lib the LLM can import, should carry NL description/documentation of existing rules
> when it selects what to use.
> Because, if I take my own understanding:
>     symmetric - is quite simple
>     includes, compose, converse - is harder to understand
>     top, meet - absolute ambiguity
>     slot-partition, slot-spatial - may look simple, but at the same time exact semantic is not obvious

**The question.** A selector is told today what a rule *derives*: the rule's `:why`, a sentence of one firing; the
reference page; and EinAf's catalogue, by hand. None says what a selecting fact is *for* or what its arguments
need, and a library that is not the standard one has no description at all
([E-128](../../../evaluation/stdlib/E-128-a-library-cannot-say-what-a-selecting-fact-is-for-or-what-it-needs.md),
[L-M2.30](../../../findings/model/L-M2.30-modules-shown-with-no-description-were-imported-by-no-run.md)). Where does a
description of a rule for its use live, so that whoever selects reads it and something keeps it true?

| the place | what it takes | what it costs |
|---|---|---|
| the module's comments, read by EinAf | nothing of Ein | words nothing checks, and no form for an argument's role |
| a declaration of the selecting fact in the module, its labels the roles, its `:why` the sentence | no new syntax | a declaration is a fact others read: the blind enumerator guesses at every declared relation and `std.contradiction` activates from every declaration |
| a described program beside the module, one a selectable fact or idiom, in the library's tree | EinAf's catalogue entries moved to the library, as programs the gate runs; a directory given beside the library read the same way | a place and a layout to choose in Ein's tree |
| a keyword of the language on `rule` and `macro`, beside `:why` | the description a part of the form | a change to Ein's syntax, which M2 does not make |

**The default that stands**: EinAf's catalogue, by hand, under `einaf/catalogue/`; a module given beside the
library shown by its forms.

**The proposal**: the third, with the first's words where they serve; the fourth written into the evaluation for
the iteration of Ein that follows. Until the user rules, [S2.2d.3](../../../p2.2d_formalizer_corrected/s2.2d.3_entries_described.md)
writes the descriptions in EinAf's own tree, where they are today, in a layout a library could take over.

**What bears on it.** It is Ein's to settle and not EinAf's: the library is Ein's
([Q-M2.16](../../../open_questions/kernel/Q-M2.16-what-of-the-kernel-may-change-inside-m2.md) lets a library change that leaves the syntax and the
semantics as they are). [Q-M2.23](../../../open_questions/kernel/Q-M2.23-does-the-library-grow-a-reading-of-a-literal-vocabulary.md): for `top` and
`meet` a description is the lesser repair, and one selecting fact a verb the greater.

## S2.2g.2's proposal (2026-11-27)

[The proposal](../../proposal/README.md) reads the four places with the public face its design gives
([§ 3.9](../../proposal/README.md#39-a-modules-descriptions-q-m237)). Where a theory's selecting words are its
module's names ([Q-M2.82](Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md)'s F2), the second place
exists, a declaration naming the word; but a declaration's `:why` reads one fact of the relation, not what the word
is for, and each label it writes leaves H
([E-174](../../evaluation/language/E-174-a-modules-label-keeps-the-programs-object-of-that-name-out-of-h.md)).
**It recommends the third**, a described program a selecting word or idiom in the library's tree, run by the gate
and read by EinAf's catalogue, with the declaration naming the word, and the fourth to the evaluation. The layout
is S2.2g.3's to choose with S2.2d.3. The default above stands until the user rules.

## The ruling (2026-11-29)

**Ruled by the user, 2026-11-29**: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, the design the proposal recommended written as its final state ([`DESIGN.md`](../../proposal/DESIGN.md)), after *"Ok, let's go ahead with p2.2c, p2.2g, p2.2f"*. The options taken: I3: described programs in the library's tree, `stdlib/described/`, run by the gate and read by EinAf's catalogue; I4 to the evaluation. The answer about Ein is the decision [Q-M2.37](../../../../../docs/decisions/stdlib/Q-M2.37-a-modules-public-face-is-described-by-programs.md), written by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md).
