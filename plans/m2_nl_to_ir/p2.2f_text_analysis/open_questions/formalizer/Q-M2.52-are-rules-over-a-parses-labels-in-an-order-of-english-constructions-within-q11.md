# Q-M2.52 — Are rules over a parse's labels, written in an order of English constructions, within the condition and Q11?

**Status:** open

**Raised 2026-11-27 by [S2.2f.2a](../../s2.2f.2a_parses_to_step1_by_rules.md)**, writing the rules over spaCy's
dependency parse.

**The question.** The user's condition (2026-11-27) is that the rules rely *"on finite amount of terms that AMR uses,
not rely on NL words"*, and S2.2f.2a's check holds every rule file to its parse's closed vocabulary: no rule names a
word, a lemma or a concept. But a rule set is more than its names. The rules over the dependency parse
(`einaf/rules/spacy.v1.ein`) read a statement in a fixed order of the parser's labels that is an order of English
constructions: the subject, then a passive auxiliary, the root, a complement and its preposition, an attribute, an
adverb and its preposition, the root's preposition and a preposition its object governs; a thing called by a
relative clause's object; a cardinal before what it counts. [Q11](../../../open_questions/formalizer/Q11-link-grammar-value.md)
ruled out *"any strictly pre-defined grammars"*. Is a hand-written order of a parser's labels a pre-defined grammar
of English in Q11's sense, or within the condition, since it names only the parser's labels? The rules over AMR are
less exposed (AMR's roles are already a sentence's meaning, not its English order), but they too fix an order of
roles and a priority of names.

**The default that stands**: within. The rules name only the parse's closed vocabulary, the check holds them to it,
and an English sentence reaches them only through the parser's labels, which the parser's model, a trained network,
assigns; the order is the rules' reading of the labels, the way a step's grammar is EinAf's reading of Ein's.

**The alternatives.**

1. **The default.**
2. **Outside Q11's ruling for the dependency parse, within it for AMR**: the rules over spaCy's labels are dropped,
   and the stage's spaCy columns stand as a measurement only.
3. **Outside for both**: the stage's rules stand as a measurement of what a parse carries, and no arm of S2.2f.3 or
   later gives a model their program.

**What bears on it.** S2.2f.3 may give the model a rules' program as step 1's start where S2.2f.2a's table says it
helps ([L-M2.47](../../findings/text-analysis/L-M2.47-rules-over-a-parses-closed-vocabulary-reach-step-1-on-as-many-cells-as-the-parse.md)):
the two rule sets reach the same count of cells, 56 of 68, by different readings
([L-M2.49](../../findings/text-analysis/L-M2.49-the-two-parses-reach-complementary-cells-and-name-a-voice-two-ways.md)).
