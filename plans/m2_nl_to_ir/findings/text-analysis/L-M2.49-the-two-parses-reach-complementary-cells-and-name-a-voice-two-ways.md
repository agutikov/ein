# L-M2.49 — The two parses reach complementary cells, 61 of 68 between them, and name an active and a passive two ways

**Status:** open
**Found:** by [S2.2f.2a](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md), 2026-11-27
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md) (a run over both parses, not built)

## What

**Each rule set is right on five cells the other is not**: over SPRING, the numbers spaCy reads as words (s2, z1)
and three kinds spaCy's parse leaves without one (*the Spaniard* a person, z4; *Kools* a product, z13, z25); over
spaCy, *by how many* asked (m5), *Ann* kept in *Ann sits next to Bob* (s4), *green* a colour (z9), and the brands
*Old Gold* and *Chesterfields* as products where SPRING has gold and a road (z11, z21). **Right in one or the other:
61 of 68**; neither reaches the three pronouns, the two elided nouns, *than whom*, or *Parliaments* (a legislature,
an organisation). **An active and a passive verb are named two ways**: AMR's keys keep one frame and its roles,
`drink-01_ARG0_ARG1` (*the Ukrainian drinks tea*) and `drink-01_ARG1_location` (*coffee is drunk in the green
house*), the same concept in both names, which is what a `converse` reads; spaCy's keep the sentence's voice in its
words, `drink` and `be_drunk_in`, which is the hand's step-1 convention (`drinks`, `is-drunk-in`) and shares no
structure between the two. **A run over both parses is not built**: the table suggests it, but it needs the two
parses' things aligned, an AMR node to a token, which only IBM's learned aligner gives for every node
([L-M2.46](L-M2.46-only-ibms-parser-aligns-a-node-to-its-word-by-what-it-learned.md)), and a rule that chooses
between two readings of one cell, which is a choice no closed vocabulary makes.

## Evidence

`python3 plans/m2_nl_to_ir/p2.2f_text_analysis/check/rules_tally.py`, its last table; the step-1 programs of
`einaf rules run`; [the stage's record](../../p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md#record).
