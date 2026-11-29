# M2 — Open questions

Milestone-scoped. Cross-milestone questions live in
[`plans/open_questions.md`](../../open_questions.md).

Two id forms share this ledger. **Q7–Q11** are sticky ids from the cross-milestone pool, assigned when the
milestone was *NL → IR*; they keep their numbers. **Q-M2.n** is the milestone-scoped form, which
[M10](../../m10_external_benchmarks/open_questions.md) uses too: Q-M2.1–4 arrived with the 2026-08-23 reshape around
[`EinAf.md`](../EinAf.md), Q-M2.8–11 with the analysis M2 started from, 2026-11-25
([`analysis/`](../analysis/README.md)), Q-M2.12–13 with the user's answers of that day, Q-M2.14–15 with the
answers that followed them, Q-M2.16 with the re-plan, Q-M2.17 with the user's answers to the re-plan, Q-M2.18–21 with
P2.1's report, filed in the phase's folder and moved here at its close ([below](#questions-of-a-phase)), Q-M2.22 to Q-M2.34 with P2.2 (its re-plan to the
user's steps and its stages), filed in that phase's folder and moved here open at its close, and Q-M2.35 to Q-M2.42
with [the analysis of that phase](../p2.2_formalizer/report/ANALYSIS.md) and the routing of its results, filed here at
the same close, 2026-11-27 ([below](#questions-of-a-phase)).

**Q-M2.5, Q-M2.6 and Q-M2.7 were this ledger's Q23, Q24 and Q25 until 2026-11-25.** Those three ids were already the
root ledger's, given to questions of M1's, and two of them are decision files under `docs/decisions/` (a premise
says what a variable ranges over; Ein has no ordinal form). An id is never reused, so M2's three took the next free
ids of the milestone, and every file of this folder that cited them cites the new ones.

**How it is kept.** One file a question, `<topic>/<id>-<slug>.md`, under the topic it is about: its id and title,
its status (open, or ruled by the user and when), and its text. The index below lists the open questions first and
the user's rulings after them. A ruling is the user's words
as given, then what the coordinator reads them to mean, **which the user may correct**; the options a ruled
question weighed are not kept here (`git show 5d678042:plans/m2_nl_to_ir/open_questions.md` has those of the
analysis, `git show 6a3c9a75:plans/m2_nl_to_ir/open_questions.md` those of Q-M2.12 and Q-M2.13).

**Where an answer lands.** An answer about Ein is a file under `docs/decisions/`, under the id of its question,
written with the change that makes it true; an answer about EinAf or about how the work is done stays here, beside
its question. EinAf is a project of its own, outside Ein ([Q-M2.8](einaf/Q-M2.8-where-does-einaf-live.md)), so an answer
about the harness is the second kind.

## Index

### Open

| Q | title | decided |
|---|---|---|
| [Q7](answer/Q7-llm-as-surface-generator.md) | Is the surface generator (NL output) allowed to be an LLM? | **outside the research question**, parked with its working answer; the answer's own words are ruled, [Q-M2.12](answer/Q-M2.12-what-prints-the-answer.md) |
| [Q8](formalizer/Q8-ambiguous-parses.md) | Where do ambiguous NL parses go — branched on the IR, or rejected? | [S2.4.5](../p2.4_loop/s2.4.5_alternatives_as_hypotheses.md), by experiment; the form is settled, a hypothesis `(open F)` (the user, 2026-11-25) |
| [Q9](formalizer/Q9-ontology-provenance.md) | Per-puzzle declared ontology vs ontology inferred from text | [S2.2.4](../p2.2_formalizer/s2.2.4_passes.md) — reframed as theory *selection*; its default, for the user's review: B with C in the main arms (the text's vocabulary, the catalogue's theories), A the escape hatch. The stage ran and P2.2 closed on the default: **the user's to rule** |
| [Q10](formalizer/Q10-direct-llm-constraint.md) | When is direct LLM → constraint emission acceptable (skip the IR)? | [P2.8](../p2.8_representations/README.md) — Stage L is this question asked properly |
| [Q-M2.3](answer/Q-M2.3-what-is-the-unit-of-faithfulness-without-a-gold-theory.md) | What is the unit of faithfulness without a gold theory? | [S2.4.4](../p2.4_loop/s2.4.4_faithfulness.md) |
| [Q-M2.4](answer/Q-M2.4-is-the-fixed-point-syntactic-or-semantic.md) | Is the fixed point syntactic or semantic? | [S2.4.1](../p2.4_loop/s2.4.1_state_machine.md) |
| [Q-M2.6](formalizer/Q-M2.6-one-gbnf-or-many.md) | One GBNF grammar per task, or one grammar for everything? | [S2.2.3](../p2.2_formalizer/s2.2.3_gbnf.md); its default, for the user's review: *many*, a grammar a step, the whole grammar kept for a program in one call. The stage ran and P2.2 closed on the default: **the user's to rule** |
| [Q-M2.10](answer/Q-M2.10-what-does-ein-certifies-a-unique-model-mean-on-r.md) | What does *Ein certifies a unique model* mean on R? | **the user, after experiments** (*"it depends on problem shape"*) |
| [Q-M2.15](milestone/Q-M2.15-where-does-m2-stop-for-the-next-iteration-of-ein.md) | Where does M2 stop for the next iteration of Ein? | **the user**, at a level's gate; until then every gate is a stop |
| [Q-M2.18](einaf/Q-M2.18-are-einafs-fmt-and-clippy-steps-of-the-gate.md) | Are EinAf's fmt and clippy steps of the gate? | **the user**; P2.1's default stands meanwhile ([its defaults](../defaults/p2.1.md)) |
| [Q-M2.19](kernel/Q-M2.19-do-ein-summary-2-and-ein-test-report-6-keep-their-numbers.md) | Do `ein-summary/2` and `ein-test-report/6` keep their numbers? | **the user**; P2.1's default stands meanwhile |
| [Q-M2.20](kernel/Q-M2.20-what-are-max-steps-name-unit-and-default.md) | What are `--max-steps`' name, unit and default? | **the user**; P2.1's default stands meanwhile |
| [Q-M2.21](kernel/Q-M2.21-a-missing-files-line-the-pages-python-spelling-or-eins-own.md) | A missing file's line: the page's Python spelling, or Ein's own words? | **the user**; P2.1's default stands meanwhile |
| [Q-M2.22](answer/Q-M2.22-is-a-membership-no-sentence-states-a-faithfulness-event.md) | Is a membership no sentence states a faithfulness event, or the ontology the formalization searches for? | **the user**; P2.2's default stands meanwhile: an event. It decides what [S2.3.1](../p2.3_benchmark/s2.3.1_families_and_seed_set.md)'s instances count and what [S2.4.4](../p2.4_loop/s2.4.4_faithfulness.md) reads |
| [Q-M2.23](kernel/Q-M2.23-does-the-library-grow-a-reading-of-a-literal-vocabulary.md) | Does the library grow a reading of a literal vocabulary? | **the user**; default: no module, the catalogue's recipes. A change over time and one selecting fact a verb for the read-back are the two readings P2.2's runs missed |
| [Q-M2.25](answer/Q-M2.25-is-a-clause-of-a-sentence-a-source-or-only-the-whole.md) | Is a clause of a sentence a `:source`, or only the whole sentence? | **the user**; default: the whole sentence. Nine of the sixteen word problems quote a clause, which [S2.3.1](../p2.3_benchmark/s2.3.1_families_and_seed_set.md) takes in |
| [Q-M2.26](answer/Q-M2.26-does-zebra3-1-quote-in-each-membership-the-sentence-that-names.md) | Does `zebra3.1.ein` quote, in each membership of a thing a sentence names, that sentence? | **the user**; default: no, the contract's reading is `einaf/contract/zebra/step3.ein` |
| [Q-M2.27](model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md) | Do the runs with thinking on stay greedy, when greedy thinking loops? | **the user**, on [P2.2c](../p2.2c_decoding_and_model_alone/README.md)'s measurement; default: greedy, every loop recorded |
| [Q-M2.28](model/Q-M2.28-is-a-token-held-to-its-grammar-by-the-chain-s-choice-first.md) | Is a generated token held to its grammar by the chain's choice first? | **the user**; default: yes. Under a chain that draws it is [S2.5.2](../p2.5_harness/s2.5.2_baselines.md)'s to state |
| [Q-M2.29](formalizer/Q-M2.29-are-step-2-s-facts-held-to-the-relations-step-2-declares.md) | Are step 2's facts held to the relations step 2 declares? | **the user**; default: no grammar holds them, the contract's check does. A strict cut ([Q-M2.36](formalizer/Q-M2.36-how-are-the-three-steps-cut.md)) makes it moot |
| [Q-M2.30](model/Q-M2.30-does-a-grammar-the-model-writes-under-fix-its-layout.md) | Does a grammar the model writes under fix its layout? | **the user**; default: no fixed layout |
| [Q-M2.31](model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md) | Does a step's grammar bound the comment lines the model writes? | **the user**, on [S2.2c.1](../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md)'s measurement; default: no bound |
| [Q-M2.32](formalizer/Q-M2.32-which-mode-does-baseline-b2-run-with.md) | Which mode does baseline B2 run with: the three steps, or the whole program in one call? | **the user**; default: the steps. [S2.2d.2](../p2.2d_formalizer_corrected/s2.2d.2_the_cut.md) measures the cuts beside it |
| [Q-M2.33](answer/Q-M2.33-is-a-class-with-several-rows-an-answer-of-several-values-or-the-undetermined-text.md) | Is one class with several rows an answer of several values, or the undetermined text? | **the user**; default: its lines. [S2.5.3](../p2.5_harness/s2.5.3_metrics.md)'s answer rule reads the ruling |
| [Q-M2.34](kernel/Q-M2.34-does-einaf-s-kernel-call-set-the-lever-that-keeps-one-justification.md) | Does EinAf's kernel call set the lever that keeps one justification a fact? | **the user**; default: no. [S2.2e.3](../p2.2e_kernel_fixes/s2.2e.3_clock_and_a_dead_root.md) is the kernel's side |
| [Q-M2.35](formalizer/Q-M2.35-is-there-an-answer-query-for-each-question-of-the-text.md) | Is there an answer query for each question of the text? | **the user**; the default that stands is one answer query, the proposal *yes*. [S2.2d.1](../p2.2d_formalizer_corrected/s2.2d.1_a_query_a_question.md) runs on the ruling |
| [Q-M2.36](formalizer/Q-M2.36-how-are-the-three-steps-cut.md) | How are the three steps cut? | **the user**, on [S2.2d.2](../p2.2d_formalizer_corrected/s2.2d.2_the_cut.md)'s measurement; today's cut stands meanwhile |
| [Q-M2.38](formalizer/Q-M2.38-is-a-description-abbreviated-to-its-word-or-written-as-a-term.md) | Is a description abbreviated to its word, or written as a term of its own? | **the user**; default: `zebra3.1.ein`, the abbreviation, stated as a rule |
| [Q-M2.39](milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md) | What is the minimal goal's instance, if the model alone solves the Zebra text? | **the user**, on [S2.2c.2](../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md)'s measurement; the Zebra text stands meanwhile |
| [Q-M2.40](einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md) | Is *the model reasons, and Ein checks its answer* an arm? | **the user**; default: no third arm. [S2.2c.3](../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md) and [S2.4.6](../p2.4_loop/s2.4.6_ein_as_a_tool.md) bear on it |
| [Q-M2.41](formalizer/Q-M2.41-is-a-misread-statement-repaired-before-any-theory.md) | Is a misread statement repaired before any theory? | **the user**: the principle is the user's. [S2.4.2](../p2.4_loop/s2.4.2_repair.md) carries it |
| [Q-M2.42](kernel/Q-M2.42-are-e-104-and-e-105-fixed-before-the-benchmark-is-built.md) | Are E-104 and E-105 fixed before the benchmark is built? | **the user**; the default taken at P2.2's close: [P2.2e](../p2.2e_kernel_fixes/README.md), before P2.3 |
| [Q-M2.60](model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md) | Does every run of EinAf ask for the stop on a loop? | open; the default, off unless a run asks (S2.2c.1); moved here at P2.2c's close, 2026-11-29 |
| [Q-M2.61](einaf/Q-M2.61-does-the-tool-s-argument-stay-free-of-a-grammar.md) | Does the tool's argument stay free of a grammar? | open; the default, free, as ruled (S2.2c.3); moved here at P2.2c's close, 2026-11-29 |
| [Q-M2.47](formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md) | Is step 1 the rules' program over a parse from here on, the model writing steps 2 and 3, or does the model keep step 1? | open; default: nothing changes before the user rules: the formalizer's step 1 stays the model's; the rules' step 1 an arm S2.6.4 measures and an item P2.2d reads; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.52](formalizer/Q-M2.52-are-rules-over-a-parses-labels-in-an-order-of-english-constructions-within-q11.md) | Are rules over a parse's labels, written in an order of English constructions, within the condition and Q11? | open; default: within: they name only the parse's closed vocabulary, held by the check; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.55](formalizer/Q-M2.55-where-does-the-described-thing-stand-in-its-clause.md) | Where does the described thing stand in its clause? | open; default: left out, as the plan wrote it; the theory knows each clause relation's place; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.56](formalizer/Q-M2.56-is-a-noun-with-no-determiner-a-description-or-its-kind.md) | Is a noun with no determiner a description, or its kind? | open; default: a description, `(the coffee)` as `(the dog)`; a noun a number counts its kind, `(be five house)`; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.57](formalizer/Q-M2.57-is-a-nouns-own-preposition-a-description-or-part-of-the-key.md) | Is a noun's own preposition under the verb's a description of it, or part of the key? | open; default: a description, `(the right (of ivory_house))`, `(the row (of three chair))`; AMR's `:source` a clause; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.58](formalizer/Q-M2.58-is-a-membership-the-rules-write-a-kind-or-one-of-a-partitions-things.md) | Is a membership the rules write a thing's kind, or one of a partition's things? | open; default: the rules write `instance` as now, a thing's kind; a theory that partitions keeps a membership of its own (`is-a`); moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.59](formalizer/Q-M2.59-does-step-1-carry-the-sentences-order-as-a-moment.md) | Does step 1 carry the sentences' order as a moment? | open; default: no; a step 2 brings it, and a word problem whose sentences change what is so is not completed after the rules' step 1; moved here at P2.2f's close, 2026-11-29 |
| [Q-M2.48](model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md) | Where does guided thinking enter the formalizer and the arms? | open, for the user: **the phase's verdict**; moved here at P2.2b's close, 2026-11-30 |

### Ruled by the user

| Q | title | the user, 2026-11-25 |
|---|---|---|
| [Q-M2.1](kernel/Q-M2.1-when-is-the-kernel-frozen.md) | When is the kernel frozen? | *"use current state - after M1f closed"* |
| [Q-M2.2](model/Q-M2.2-must-the-model-be-local.md) | Must the model be local? | *"yes"* |
| [Q-M2.5](model/Q-M2.5-local-model-choice.md) | Which local model? | *"Qweb3.5:4b"*, read as `qwen3.5:4b` |
| [Q-M2.7](einaf/Q-M2.7-what-language-is-the-frontend-written-in.md) | What language is the frontend written in? | *"Rust"* |
| [Q-M2.8](einaf/Q-M2.8-where-does-einaf-live.md) | Where does EinAf live? | *"./einaf/, ./docs/einaf/, etc..."*, then *"own tree, in this repository, outside of ein … but inside the development process"*, then *"One tree - yes, preferred, docs/einaf/ - separately"* |
| [Q-M2.9](kernel/Q-M2.9-does-the-kernel-grow-a-machine-surface-for-diagnostics.md) | Does the kernel grow a machine surface for diagnostics? | *"(b)"*: it does, in its own terms |
| [Q-M2.11](answer/Q-M2.11-what-is-a-flagged-program-to-the-loop.md) | What is a flagged program to the loop? | *"(a)"*: an outcome of its own, never certified |
| [Q-M2.12](answer/Q-M2.12-what-prints-the-answer.md) | What prints the answer? | *"don't run M1p now, use as much of existing ein NL features … use additional external formatters"*; the answer is *"a sentence, like zebra's"*; EinAf's fixed texts where no program prints one, *"OK"* |
| [Q-M2.13](einaf/Q-M2.13-who-calls-the-kernel.md) | Who calls the kernel: the harness, the model, or both? | both: the tool, *"recommened but optional"*, and the filter, *"forced to write ein code"* |
| [Q-M2.14](model/Q-M2.14-what-runs-the-model.md) | What runs the model? | *"llama-cpp with rust wrapper, not ollama"* |
| [Q-M2.16](kernel/Q-M2.16-what-of-the-kernel-may-change-inside-m2.md) | What of the kernel may change inside M2? | *"we can change kernel without changing ein language syntax and semantics … bug fixes allowed"* |
| [Q-M2.17](milestone/Q-M2.17-what-is-the-milestones-minimal-goal.md) | What is the milestone's minimal goal? | the model, *"with help of Ein or through Ein"*, solves the Zebra puzzle: *"this is a minimal goal"* |
| [Q11](formalizer/Q11-link-grammar-value.md) | Does link-grammar enrich LLM input usefully, or is it dead weight? | 2026-11-27: *"link-grammar will not be used, any strictly pre-defined grammars will not be used"*; the input side is [P2.2f](../p2.2f_text_analysis/README.md)'s, trained networks, AMR first |
| [Q-M2.24](kernel/Q-M2.24-does-ein-hold-that-an-answer-does-not-depend-on-the-order.md) | Does Ein hold that an answer does not depend on the order of a program's forms? | 2026-11-27: *"it already guarantees that … So for now let's state it and record as a known fact, a guarantee, so if will ever see different behaviour it would be considered a bug"*; [S2.2e.4](../p2.2e_kernel_fixes/s2.2e.4_order_and_table_rows.md) wrote the decision, no test: [`Q-M2.24-an-answer-does-not-depend-on-the-order.md`](../../../docs/decisions/language/Q-M2.24-an-answer-does-not-depend-on-the-order.md) (`cc393635`) |
| [Q-M2.44](formalizer/Q-M2.44-what-should-the-first-formalization-leave-too-little-or-too-much.md) | What should the first formalization leave: too little, or too much? And how does a statement carry its confidence? | 2026-11-27: *"agree with default, coverage first; and measured confidence is exactly what has to be utilized"*; [S2.2d.7](../p2.2d_formalizer_corrected/s2.2d.7_first_iteration_and_relaxation.md) builds it |
| [Q-M2.46](process/Q-M2.46-what-does-ci-check-and-how-long-may-a-run-take.md) | What does CI check, and how long may a run of it take? | 2026-11-28: *"CI verifies only correctness. Failed CI means a solver bug. All performance checks we will run here locally on dev host"*; per commit *"10min is a target, not hard limit, hard limit is 20min"*, past ten only for a test critical for correctness; *"./run_tests.sh - (a); Confirm the split"* |
| [Q-M2.37](../p2.2g_names_across_an_import/open_questions/kernel/Q-M2.37-where-do-a-library-s-descriptions-of-its-rules-live.md) | Where do a library's descriptions of its rules live? | 2026-11-29: *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*: I3, described programs in the library's tree, which the gate runs and EinAf's catalogue reads; made true by S2.2g.3 |

The stage files are re-planned to these rulings (M2's README, [§ The plan as re-planned](../README.md#the-plan-as-re-planned)):
no stage still decides a question that is ruled here.

## Topics

| topic | what it holds | questions |
|---|---|---|
| [`kernel/`](kernel/) | what of Ein the milestone reads and may change: when the kernel is frozen, its machine surface, what a stage may change in it | [Q-M2.1](kernel/Q-M2.1-when-is-the-kernel-frozen.md), [Q-M2.9](kernel/Q-M2.9-does-the-kernel-grow-a-machine-surface-for-diagnostics.md), [Q-M2.16](kernel/Q-M2.16-what-of-the-kernel-may-change-inside-m2.md), [Q-M2.19](kernel/Q-M2.19-do-ein-summary-2-and-ein-test-report-6-keep-their-numbers.md), [Q-M2.20](kernel/Q-M2.20-what-are-max-steps-name-unit-and-default.md), [Q-M2.21](kernel/Q-M2.21-a-missing-files-line-the-pages-python-spelling-or-eins-own.md), [Q-M2.23](kernel/Q-M2.23-does-the-library-grow-a-reading-of-a-literal-vocabulary.md), [Q-M2.24](kernel/Q-M2.24-does-ein-hold-that-an-answer-does-not-depend-on-the-order.md), [Q-M2.34](kernel/Q-M2.34-does-einaf-s-kernel-call-set-the-lever-that-keeps-one-justification.md), [Q-M2.37](../p2.2g_names_across_an_import/open_questions/kernel/Q-M2.37-where-do-a-library-s-descriptions-of-its-rules-live.md), [Q-M2.42](kernel/Q-M2.42-are-e-104-and-e-105-fixed-before-the-benchmark-is-built.md) |
| [`einaf/`](einaf/) | EinAf itself: the language it is written in, where it lives, who calls the kernel | [Q-M2.7](einaf/Q-M2.7-what-language-is-the-frontend-written-in.md), [Q-M2.8](einaf/Q-M2.8-where-does-einaf-live.md), [Q-M2.13](einaf/Q-M2.13-who-calls-the-kernel.md), [Q-M2.18](einaf/Q-M2.18-are-einafs-fmt-and-clippy-steps-of-the-gate.md), [Q-M2.40](einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md) |
| [`model/`](model/) | the model: local, which one, what runs it | [Q-M2.2](model/Q-M2.2-must-the-model-be-local.md), [Q-M2.5](model/Q-M2.5-local-model-choice.md), [Q-M2.14](model/Q-M2.14-what-runs-the-model.md), [Q-M2.27](model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md), [Q-M2.28](model/Q-M2.28-is-a-token-held-to-its-grammar-by-the-chain-s-choice-first.md), [Q-M2.30](model/Q-M2.30-does-a-grammar-the-model-writes-under-fix-its-layout.md), [Q-M2.31](model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md) |
| [`formalizer/`](formalizer/) | the formalizer and its inputs: ambiguous readings, ontologies, direct emission, link grammar (ruled out), the grammar at decoding | [Q8](formalizer/Q8-ambiguous-parses.md), [Q9](formalizer/Q9-ontology-provenance.md), [Q10](formalizer/Q10-direct-llm-constraint.md), [Q11](formalizer/Q11-link-grammar-value.md), [Q-M2.6](formalizer/Q-M2.6-one-gbnf-or-many.md), [Q-M2.29](formalizer/Q-M2.29-are-step-2-s-facts-held-to-the-relations-step-2-declares.md), [Q-M2.32](formalizer/Q-M2.32-which-mode-does-baseline-b2-run-with.md), [Q-M2.35](formalizer/Q-M2.35-is-there-an-answer-query-for-each-question-of-the-text.md), [Q-M2.36](formalizer/Q-M2.36-how-are-the-three-steps-cut.md), [Q-M2.38](formalizer/Q-M2.38-is-a-description-abbreviated-to-its-word-or-written-as-a-term.md), [Q-M2.41](formalizer/Q-M2.41-is-a-misread-statement-repaired-before-any-theory.md) |
| [`answer/`](answer/) | the answer and what certifies it: the words it is printed in, faithfulness, the fixed point, *unique*, a flagged program | [Q7](answer/Q7-llm-as-surface-generator.md), [Q-M2.3](answer/Q-M2.3-what-is-the-unit-of-faithfulness-without-a-gold-theory.md), [Q-M2.4](answer/Q-M2.4-is-the-fixed-point-syntactic-or-semantic.md), [Q-M2.10](answer/Q-M2.10-what-does-ein-certifies-a-unique-model-mean-on-r.md), [Q-M2.11](answer/Q-M2.11-what-is-a-flagged-program-to-the-loop.md), [Q-M2.12](answer/Q-M2.12-what-prints-the-answer.md), [Q-M2.22](answer/Q-M2.22-is-a-membership-no-sentence-states-a-faithfulness-event.md), [Q-M2.25](answer/Q-M2.25-is-a-clause-of-a-sentence-a-source-or-only-the-whole.md), [Q-M2.26](answer/Q-M2.26-does-zebra3-1-quote-in-each-membership-the-sentence-that-names.md), [Q-M2.33](answer/Q-M2.33-is-a-class-with-several-rows-an-answer-of-several-values-or-the-undetermined-text.md) |
| [`milestone/`](milestone/) | the milestone: where it stops for Ein, its minimal goal | [Q-M2.15](milestone/Q-M2.15-where-does-m2-stop-for-the-next-iteration-of-ein.md), [Q-M2.17](milestone/Q-M2.17-what-is-the-milestones-minimal-goal.md), [Q-M2.39](milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md) |
| [`process/`](process/) | how the work is checked: what the CI tiers and the local gate run, and in what time | [Q-M2.46](process/Q-M2.46-what-does-ci-check-and-how-long-may-a-run-take.md) |

## Questions of a phase

**Each phase keeps an `open_questions/` folder of its own**, beside its README, kept as this one is: one file a
question under a topic folder, and an index. A question a phase raises takes **the next free id of this ledger's
sequence**, `Q-M2.<n>`, whichever folder it is filed in. **At the phase's close** what is open moves here, under the
same topic, and what is ruled stays in the phase's folder, which M2 keeps.

| phase | its questions |
|---|---|
| P2.1 | none: Q-M2.18 to Q-M2.21, raised by its report, moved here open at its close, 2026-11-26, its folder deleted (`git log --diff-filter=D -- plans/m2_nl_to_ir/p2.1_kernel_as_instrumentation`) |
| [P2.2](../p2.2_formalizer/README.md) | none: Q-M2.22 to Q-M2.34, raised by its re-plan and its stages, moved here open at its close, 2026-11-27, none of them ruled; Q-M2.35 to Q-M2.42, raised by [the analysis of the phase](../p2.2_formalizer/report/ANALYSIS.md) and the routing of its results, were filed here at the same close. Its folder is kept ([its index](../p2.2_formalizer/open_questions/README.md)) |
| [P2.2b](../p2.2b_guided_thinking/README.md) | **closed 2026-11-30**: Q-M2.48, the phase's verdict, open for the user, moved [here](#open); its design questions, each with its default, are in [its README](../p2.2b_guided_thinking/README.md) |
| [P2.2c](../p2.2c_decoding_and_model_alone/README.md) | **closed 2026-11-29**, both questions moved [here](#open): Q-M2.60, raised by S2.2c.1 (does every run ask for the stop on a loop by default?), and Q-M2.61, raised by S2.2c.3 (does the tool's argument stay free of a grammar?), open ([its index](../p2.2c_decoding_and_model_alone/open_questions/README.md)); it also reads questions of this ledger, named at the head of its README |
| [P2.2d](../p2.2d_formalizer_corrected/README.md) | none yet: planned 2026-11-27, not started, postponed by the user to run after the other `P2.2x`; it reads questions of this ledger, named at the head of its README |
| [P2.2e](../p2.2e_kernel_fixes/README.md) | none open: Q-M2.43, raised by S2.2e.1, moved to P2.2g ([its index](../p2.2e_kernel_fixes/open_questions/README.md)) |
| [P2.2f](../p2.2f_text_analysis/README.md) | **closed 2026-11-29**: its seven open, Q-M2.47, Q-M2.52 and Q-M2.55 to Q-M2.59, moved [here](#open); Q-M2.50, Q-M2.51, Q-M2.53 and Q-M2.54, ruled by the user, stay in [its folder](../p2.2f_text_analysis/open_questions/README.md) |
| [P2.2g](../p2.2g_names_across_an_import/README.md) | Q-M2.43, moved from P2.2e when the phase was planned for it; Q-M2.45, the user's generic questions of modules; and Q-M2.37, the milestone's, moved in on the user's word; Q-M2.80 to Q-M2.84, raised by S2.2g.2's proposal of the whole design of an import; **all ruled by the user 2026-11-29**, *"I accept plans/m2_nl_to_ir/p2.2g_names_across_an_import/proposal/DESIGN.md"*, by the proposal's recommendation, and made true by S2.2g.3; Q-M2.84, about the process, stays a ruling in the phase's folder ([its index](../p2.2g_names_across_an_import/open_questions/README.md)) |
| [P2.3](../p2.3_benchmark/README.md) to [P2.10](../p2.10_result_artifact_demo/README.md) | none yet |

**The next free id is Q-M2.49.** (P2.2b took Q-M2.48, in its folder, from the block it was given, Q-M2.48, Q-M2.49 then Q-M2.90 on. S2.2f.3 and S2.2f.4 took Q-M2.47, in P2.2f's folder; the block they were given is Q-M2.47 to Q-M2.49, then Q-M2.90 on. Q-M2.37, Q-M2.43 and Q-M2.45 are P2.2g's, in its folder; Q-M2.50 to Q-M2.59 are reserved for P2.2f while it runs in a worktree; S2.2f.1 took Q-M2.50, in the phase's folder. While the four tracks of 2026-11-27 run side by side, each takes ids from a block of its own: P2.2c (track A) Q-M2.60 to Q-M2.69, S2.5.1 and S2.5.3 (track B) Q-M2.70 to Q-M2.79, P2.2g (track C) Q-M2.80 to Q-M2.89, S2.2f.2a (track D) what is left of P2.2f's block; the sequence on `master` goes on from Q-M2.46 below them; Q-M2.46, the CI's ruling of 2026-11-28, took it.)
