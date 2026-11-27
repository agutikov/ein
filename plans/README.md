# Plans

Forward-looking roadmap for Ein. The 2021 prototype informs the
design; the actual *implementation* of the design lives here.

The companion research notes (no implementation steps, no schedule)
stay in [`docs/ideas/`](ideas). Plans cross-link to those
ideas where they originate; they do not duplicate them.

## Roadmap at a glance

The big-picture narrative behind the milestone stack (user
framing 2026-05-24):

- **M1 — solve the problem stated in ein.** The first step:
  given a puzzle already encoded in the IR, solve it with the
  graph-native engine. This is what the existing
  M1 core graph reasoning
  delivers; the Zebra puzzle is the acceptance gate.
- **M2 — EinAf: iterative autoformalization, through Level D.** The
  second step, and since 2026-08-23 the whole of the research programme:
  drop the *human encodes the puzzle* assumption, then ask whether the
  kernel's feedback makes the model that replaces the human *better*.
  Level B is the old *NL → IR* — a one-shot formalizer on a benchmark it
  has not seen; Level C is the loop, the baselines and the ablations;
  Level D is the formal account, the frozen benchmark, the released
  records and (with M5) the paper. [M2](m2_nl_to_ir/README.md), reshaped
  around the research plan [`EinAf.md`](m2_nl_to_ir/EinAf.md).
- **M2's theory pass — ontology + rules induction from facts** (the thread
  [F4](followups/f4_cross_cutting.md) / [F7](followups/f7_rule_induction.md)
  carried as "M2+"). No longer beyond M2: the formalizer's steps 2 and 3, the theory
  ([S2.2.4](m2_nl_to_ir/p2.2_formalizer/s2.2.4_passes.md)), select the
  activators *that the puzzle implicitly assumes* from the stdlib catalogue
  and synthesise a rule only when the catalogue lacks the property, so the
  engine (a) actually *can* solve the puzzle rather than sitting on a
  half-typed KB and (b) reflects the common-sense implicits an NL statement
  leans on. Induction *from facts* (F7 B′, F5) stays a followup.

The end-to-end target the milestone stack converges on is the
worked solution in [`examples/README.md`](../docs/ein/user/02-guide/06-zebra-walkthrough.md): the
human Wikipedia walkthrough of the Zebra puzzle annotated as ein
inference (NL ↔ ein rule ↔ branch-depth, plus learnt no-goods). M1
must reproduce the *inference* column — the rule firings, branches,
and contradictions that take the encoded `zebra2.ein` to the final
table. M2's ultimate ambition is the *full* row — `NL problem → facts
→ ontology+rules → solution → NL explanation of solution steps` —
i.e. NL parses into the same `(facts …)` / `(ontology …)` blocks the
engine consumes, and the engine's trace renders back into the same
NL paragraphs the README cites.

Two adjacent secondary milestones surface Ein externally, plus the Rust engine
that came before both, the three milestones that came out of it — one created
from its last phases, two by promotion since — one created out of a review of
the tree they left, and one out of that review's close:

- **M1a — the Rust engine (ein.rs)** — **shipped 2026-08-23**, between M1 and M2; the
  engine that ships from M2 onward. Its plan folder and its record
  (`docs/history/m1a_rust/`) are deleted and in git. Inside it:
  integer-encoded atoms and facts, a register matcher, copy-on-write forks,
  multi-core search. All four landed. It ships a **library and a CLI**;
  server mode was dropped 2026-08-18 and the PyO3 binding deferred 2026-08-21
  for want of a consumer
  ([Q-M1a.23](../docs/decisions/engine/Q-M1a.23-ein-has-no-binding-for-another-language.md)).
- **M20 — GUI** ([m20_gui/](m20_gui/README.md)) after M1a —
  **Tauri 2 + React + Monaco + Cytoscape.js**, linking the ein.rs crates
  directly (stack decided 2026-08-18). Renumbered from M1b 2026-08-23.
- **M1c — External validation** — **shipped 2026-08-24**; its record,
  `docs/history/m1c_external_validation/`, is deleted and in git.
  The check that is *not* relative to Ein's own past: the stdlib's rules got
  expectations of their own (`:expect` on `query`, `ein test`, 45 programs, and
  a coverage number in the gate). Created 2026-08-21 out of M1a's ex-P1a.11
  plus a benchmark phase that left for M10 on 2026-08-23; the plan tree was
  deleted the day it shipped.
- **M1d — From saturation to satisfiability** — **shipped 2026-08-27**; its
  record, `docs/history/m1d_satisfiability/`, is deleted and in git, and the note
  it began with is [`ideas/11`](ideas/11-saturation-and-satisfiability.md).
  Why an under-determined puzzle does not finish, and what saturation lacks to
  be a decision procedure: existence requirements (`total` / `surjective` with
  the force their names claim) as first-class obligations rather than as
  refutations at the extreme — plus the `Open` verdict, `--models key`, and a
  second traversal that reaches 32 models in **86** enterings where the lattice
  needs 17 204 592. Created 2026-08-21 out of M1a's ex-P1a.12 plus the F14
  note; the plan tree was deleted the day it shipped.
- **M1e — Review processing** — **closed 2026-10-14** (the work ran
  2026-08-27 → 09-01); its record, `docs/history/m1e_review_processing/`, is
  deleted and in git.
  The full-tree review of 2026-08-27, processed: **63 findings** in nine topics
  and **10 open questions**, every one dispositioned. Its spine was that a
  finding is a claim until something holds it. The review's own verification
  stage was aborted, so sixty of the sixty-three were one reader's reading, and
  every task ended in a fixture, a test, a measured number or a written
  decision. The wrong answers its probes found and filed are M1e2's.
- **M1e2 — Correctness: every known wrong answer** (`m1e2_correctness/`, deleted
  by M1f's S1f.20.9 and in git) after M1e, **closed 2026-11-08** with no
  `docs/history/` record, on the user's instruction. Created 2026-10-14 out of M1e's close and a survey
  taken the same day (`inventory.md`): twelve
  wrong answers and one contested reading, all but one reachable at default
  settings and three of them a wrong verdict word, among them a seven-line
  program the engine calls *contradictory* with
  `exhausted = true`. The first phase builds the means to **see** an answer
  (every artefact of a run rendered to markdown with SVG graphs, a case
  register, the user's review). The second fixes them, one stage per wrong
  answer. It goes before M1f, whose acceptance is stated relative to the
  answers this milestone corrects. It closed with 103 register rows fixed, 1
  not wrong and 10 open, each deferred to F21, F22 or M1f's S1f.10.6; its
  no-owner items, and twenty known wrong answers with no row yet, went to M1f's
  P1f.5.
- **M1f — The structure of the hypothesis set, and the documentation ein does
  not have** (*plans deleted at its close — git history*)
  beside M1e — the two phases M1e carried that were **not** review processing,
  given an M-number on 2026-08-29. `P1f.10`, re-planned on 2026-11-15 as two independent tracks, discovers the
  structure of a program's hypothesis set (exclusions, groups, what is exactly
  one, what couples the groups) and shows it, and separately measures whether
  that structure makes a route over R cheaper, spending it only where it does
  and moving no answer doing it; `P1f.5` takes M1e2's no-owner
  items (P1e2.5 until 2026-11-08: the grammar generated, names and digits,
  closed keywords, `eq`/`neq` as relations and the rest), removes `:priority`
  before the generated grammar is swapped in, and last makes `:why` required
  through a loader flag and writes the NL pages; `P1f.20`, split out of P1f.5 on 2026-11-08,
  rebuilt the doc tree as `docs/ein/` and `docs/decisions/`, and closed on 2026-11-17; `P1f.22`, nested facts,
  created on 2026-11-17, explained them, drew every object once, erased `written` and made a saved state load as
  itself, and closed on 2026-11-18; `P1f.23`, the review's rulings, built, created on 2026-11-18, built what the user
  ruled of the review bundle of the items that waited at P1f.22's close (the canonical drawing and its fold, the
  layered layout, the kernel reading no theory's name, a `:why` reading its own form, the numerals' check, a relation
  any atom first in a tuple, the slice of a knowledge base), and closed on 2026-11-19; `P1f.21`, the kernel's verdicts
  as rules, created on 2026-11-17, made `(false)` the standard library's convention and the contradiction a theory a
  program imports, let a non-monotone program load under a warning, held what a state owes and what it supposes as
  `open` facts and removed the `hrule` form, and closed on 2026-11-25 on the user's word. **M1f closed on 2026-11-25**,
  on the user's word (*"after p1f.22 closed, hand over all remain open findings to followups and then close M1f"*),
  and its folder was deleted: its answers are decisions under `docs/decisions/`, its rulings about the process that
  still bind are the root ledger's ([`open_questions.md`](open_questions.md)), and its open findings and the
  defaults its phases took are followups F22, F23 and F28 to F33. **The work stops after M1f** (the user's ruling).
- **M1g — Logic in Ein** ([m1g_logic/](m1g_logic/README.md)) after M1f — planned
  2026-11-11 on the user's instruction, and it **runs after M1f is complete**:
  from the truth tables of M1f's S1f.6.17 to propositional logic (a formula a
  nested fact, its valuations hypotheses, so a truth table is the region R),
  proof systems (Hilbert's axiom sets, natural deduction, a written proof
  checked by saturation), first-order logic (the fragment Ein's own rules are,
  which is [F1b](followups/f1b_logical_formulation.md) promoted, and formulas
  with quantifiers as data) and Peano's numbers with induction. Its first
  phase is a survey on real programs that stops for the user, and the engine
  work the logic turns out to need is its sixth phase, not a milestone of its
  own (the user, 2026-11-11). Not a theorem prover, and not engine arithmetic.
  Extended 2026-11-12 with three phases from the user's replies to the
  calculator's questions: *unsatisfiable against owing*, a theory of types,
  and one equation by three methods (arithmetic read backwards, search, algebra).
- **M1h — Beyond word problems** ([m1h_beyond_word_problems/](m1h_beyond_word_problems/README.md))
  — planned 2026-11-12 on the user's instruction, written into the calculator
  phase's questions. What the word problems of M1f's P1f.6 showed a need for,
  one subject a phase: temporal and causal theories as stdlib modules,
  slicing (what of a program an answer used), gaps, assumptions and readings,
  and the formula against its calculation; then the user's three
  applications, a school prose text with fifty questions in five groups and
  the theories that answer them, requirements verification (a survey first),
  and TRIZ. The id M1h is not the engine milestone the user declined on
  2026-11-11; where it sits against M1g is not ruled. **Written out as seven
  phase directories and 37 stage files on 2026-11-13**, on the user's
  instruction of that day (*"materialize M1h phases"*): each phase begins
  with real programs or a survey and stops for the user before anything
  ships, and a stage past a stop is a file in outline whose tasks are written
  at the stop. Not started.
- **M1k — other notations read as Ein facts** ([m1k_notations_as_facts/](m1k_notations_as_facts/README.md))
  — created 2026-11-18 on the user's instruction (*"M1k: p1f.30 -> p1k.10; p1k.20: arbitrary S-expressions as Ein
  facts …"*): a labelled graph read as a knowledge base, the inverse of `ein render` (P1k.10, moved from M1f's
  P1f.30, its examples done), and arbitrary S-expressions (Lisp, SMT-LIB, link grammar's output) parsed as Ein facts
  and drawn (P1k.20). Each phase runs only on the user's word.
- **M1n — non-monotone programs** ([m1n_non_monotone_programs/](m1n_non_monotone_programs/README.md))
  — created 2026-11-19 on the user's instruction (*"create new milestone M1n for non-monotone programs"*, *"pull F21
  and related followups and ideas"*): F21 moved into it with its probes and the register's five `W8` rows; four
  phases drafted from F21's decisions (detection complete, what a node's state is, what a flagged program's answer
  is, other ways to compute). Each phase runs only on the user's word.
- **M1p — Ein to natural language** ([m1p_ein_to_natural_language/](m1p_ein_to_natural_language/README.md))
  — created 2026-11-20 on the user's instruction (*"new milestone M1p improve ein to NL translation … 3 phases:
  custom formatting, facts formatting, reasoning formatting"*): what replaces the text a fact once took from its
  relation's declaration, so that every fact, inference and conclusion reads in natural language, and a value such
  as a decimal number is written as text by a format of its own. Three phases drafted as subjects and open
  questions. Each phase runs only on the user's word.
- **M1j — `nlp/` and `smt/` as one proof of concept** (`m1j_nlp_smt_poc/`, deleted
  by M1f's S1f.20.9 and in git) — **done 2026-11-13**, built on branch `m1j` and merged as `3d941d81`, planned 2026-11-12 on the user's
  note; small. The Zebra puzzle's sentences, over a limited vocabulary,
  through link grammar and a small Racket converter to SMT code, run by a
  Python wrapper, in [`nl2smt/`](../nl2smt/README.md): adding, removing,
  reordering or swapping sentences changes or breaks the solution. Not M3
  revived: nothing links a solver into Ein.
- **M5 — paper + presentation** ([m5_presentation/](m5_presentation/README.md))
  after M2. Renumbered from M2b 2026-08-23.
- **M10 — External benchmarks** ([m10_external_benchmarks/](m10_external_benchmarks/README.md))
  after M1a — the same problems stated for Z3, CVC5, SWI-Prolog, Soufflé,
  Clingo and Lean, run by one harness, compared on the *answer* first and
  the clock second. M1c's P1c.2 until 2026-08-23, when it was promoted; the
  answers it establishes are checked back in as M1c's `:expect`, so the two
  are still one pipeline.
- **M12 — Rules as data** ([m12_rules_as_data/](m12_rules_as_data/README.md)) —
  planned 2026-11-12 on the user's instruction. It pulls together what the
  ideas and followups say about rules as data
  ([F5](followups/f5_rules_as_data.md) first) and designs nothing; its first
  phase, a census of the rules the corpus holds, their shapes with names
  abstracted and the connections between them, ran the same day
  ([`rule_census.md`](m12_rules_as_data/rule_census.md)). Later phases are
  the user's to define once the results are read.
- **M15 — An Ein MCP server** ([m15_mcp_server/](m15_mcp_server/README.md)) —
  planned 2026-11-12 on the user's one-line note; a placeholder that lists
  what would have to be decided and designs nothing.
- **M14 — Ein server** ([m14_ein_server/](m14_ein_server/README.md)) —
  created 2026-11-27 on the user's instruction: Ein as a server that holds
  programs as databases, its rule libraries loaded once, and answers
  saturation, R under limits, H step by step, a program's found properties,
  parts of states and the models found; for M15 and M17. Nothing designed.
- **M17 — Formalizing a text that does not fit into the model's context**
  ([m17_long_text_formalization/](m17_long_text_formalization/README.md)) —
  created 2026-11-27 on the user's instruction (named M20 in it; M20 is the
  GUI's, and the user gave it M17): a text split into chapters, each
  formalized and loaded into M14's server, merged, its conflicts found, the
  chapters before summarized for the next, like an attention window. Nothing
  designed.

The followups in [`followups/`](followups/README.md) park the
research-level threads (self-modification F2/F5/F6, formal
foundations F1/F1b, rule induction F7, cross-cutting F4, three
task classes F3).

**Dropped 2026-08-18 — M3 (SMT integration).** The milestone wired a
`(hard-slice …)` handoff from the graph engine to Z3/CVC5 and lifted
models and unsat cores back into the IR (5 phases, ~1 month, Q25–Q30).
User decision: the *idea* is dropped, not merely the schedule — Ein
stays a graph-native reasoner with no solver back-end. The plan folder
is in git history. What stays: [`nl2smt/smt/`](../nl2smt/README.md) (`smt/` until M1j) as a scratch area,
its CVC4 submodule deinitialised since, and [`docs/lib/02`](../docs/lib/02-solvers-csp-sat-smt.md)
as external-tech catalogue and [M5](m5_presentation/README.md) Track A's
*comparison* axis — which M1c's
[M10](m10_external_benchmarks/README.md) turns
into a corpus and a harness, scheduled 2026-08-21. Benchmarking Z3 is the
opposite of integrating it.

## Schema

Four-level hierarchy, mirroring `/home/user/work/acva/plans/` (out of tree):

```
Milestone  →  Phase  →  Stage  →  Task
   (M)         (P)       (S)       (T)
```

| level     | id form     | granularity        | artefact                                        |
|-----------|-------------|--------------------|-------------------------------------------------|
| Milestone | `M<n>`      | months             | directory with `README.md` + `open_questions.md` |
| Phase     | `P<m>.<p>`  | weeks              | sub-directory                                    |
| Stage     | `S<m>.<p>.<s>` | ≤ 1 week         | one Markdown file (`s<m>.<p>.<s>_<title>.md`)    |
| Task      | `T<m>.<p>.<s>.<t>` | hours to ~2 days | section inside the stage file                   |

A *task* is the unit of execution: a self-contained feature, an
investigation that ends in a written decision, or a measured
experiment. Tasks are listed under `## Tasks` inside their stage file
and use a stable id.

## Layout

```
plans/
├── README.md                         this file (schema + index)
├── open_questions.md                 cross-milestone questions, and the process rulings M1f left binding; sticky Q ids
├── ideas.md                          rolling scratchpad
├── m1_core_graph_reasoning/          (deleted at P1.22 — M1 shipped; see git history)
├── m1a_rust/, m1c_external_validation/, m1d_satisfiability/, m1e_review_processing/
│                                     (deleted when each shipped; their records, under
│                                     docs/history/, deleted by M1f's S1f.20.9; all in git)
├── m1e2_correctness/, m1j_nlp_smt_poc/  (deleted by M1f's S1f.20.9 — finished; in git)
├── m1f_hypothesis_and_documentation/ (deleted at its close, 2026-11-25 — closed on the user's word; in git)
├── wrong_answers/                    the open wrong answers: register.toml, its rules, witnesses
├── m1g_logic/                        logic in Ein — planned 2026-11-11, runs after M1f
│   ├── README.md                     (promotes followups/f1b; the user's instruction verbatim)
│   ├── open_questions.md             Q-M1g.1–12
│   ├── p1g.1_survey_and_design/        4 — stops for the user
│   ├── p1g.2_propositional_logic/      4
│   ├── p1g.3_proof_systems/            5 (1 optional)
│   ├── p1g.4_first_order_logic/        5
│   ├── p1g.5_peano_and_induction/      4
│   ├── p1g.6_engine_requirements/      7, provisional until P1g.1's stop
│   ├── p1g.7_unsatisfiable_against_owing/  README (added 2026-11-12)
│   ├── p1g.8_a_theory_of_types/        README (added 2026-11-12)
│   ├── p1g.9_one_equation_three_methods/  README (added 2026-11-12)
│   ├── p1g.10_school_algebra/          7 — stops for the user (moved from M1f's P1f.8, 2026-11-13)
│   └── p1g.11_school_geometry/         4 — stops for the user (moved from M1f's P1f.8, 2026-11-13)
├── m1k_notations_as_facts/          other notations read as Ein facts — created 2026-11-18
│   ├── README.md                     (the user's instruction verbatim)
│   ├── p1k.10_graph_to_kb/           a labelled graph as a knowledge base (was M1f's P1f.30); its examples done
│   └── p1k.20_s_expressions_as_facts/  S-expressions as Ein facts — not started
├── m1n_non_monotone_programs/      non-monotone programs — created 2026-11-19
│   ├── README.md                     (the user's instruction verbatim; four phases drafted)
│   ├── f21_non_monotone_programs_decided.md  F21, moved from followups/: the analysis, D1–D7, what was handed over
│   └── f21_probes/                   F21's fourteen probes, read by three censuses
├── m1p_ein_to_natural_language/    Ein to natural language — created 2026-11-20
│   ├── README.md                     (the user's instruction verbatim; three phases drafted)
│   ├── p1p.1_custom_formatting/      a value written as text by a format of its own — not started
│   ├── p1p.2_facts_formatting/       every fact a sentence — not started
│   └── p1p.3_reasoning_formatting/   an inference, a refutation and an answer in words — not started
├── m1h_beyond_word_problems/         beyond word problems — planned 2026-11-12, phases written out 2026-11-13
│   ├── README.md                     (the user's TODO verbatim; each phase's source section)
│   ├── open_questions.md             Q-M1h.1–20, none ruled
│   ├── p1h.1_temporal_and_causal_theories/     8 (3 in outline) — stops for the user at S1h.1.5
│   ├── p1h.2_slicing/                          6 (2 in outline) — stops at S1h.2.4; an engine phase
│   ├── p1h.3_gaps_assumptions_and_readings/    7 (1 in outline) — stops at S1h.3.6
│   ├── p1h.4_the_formula_and_the_calculation/  7 (2 in outline) — stops at S1h.4.5
│   ├── p1h.10_a_school_text/                   5 (3 in outline) — stops at S1h.10.1 and at S1h.10.2
│   ├── p1h.20_requirements_verification/       2 — a survey that stops, and the place of the plan after it
│   └── p1h.30_triz/                            2 — a survey that stops, and the place of the plan after it
├── m2_nl_to_ir/                      EinAf — iterative autoformalization, Levels B → D
│   ├── README.md                     (the folder keeps its NL → IR name; Level B is that)
│   ├── open_questions/               Q7–Q11 + Q-M2.1–21, one file a question under its topic; the index: the open ones first, the user's rulings after
│   ├── evaluation/                   what this application finds of Ein (strengths, weaknesses, gaps, bugs, limits), one file an entry under its topic, for Ein's next iteration
│   ├── findings/                     what M2 finds that is neither Ein's nor a question, L-M2.n (the open ones of P2.1 and P2.2)
│   ├── defaults/                     the defaults a closed phase took that still stand, one file a phase (P2.1's whole; P2.2's a map into its kept folder)
│   ├── analysis/                     the plan against the project, 2026-11-25: what the re-plan was written from (six audits, the host, the probes)
│   ├── EinAf.md                      the research plan, verbatim (the ideas/11 precedent)
│   ├── reading.md, reading/          the reading list by question; the user's notes on papers, one file a paper by its arXiv id
│   ├── benchmarks.md                 the registry of benchmarks: every one M2 names, its source, where it is named, what M2 does with it
│   ├── p2.2_formalizer/                  Stage B   (6: S2.2.0a and S2.2.1–5, under the user's notes on the steps; closed 2026-11-27, its folder kept, with its report and the analysis against its goals)
│   ├── p2.2b_guided_thinking/            (3: S2.2b.1–3; planned 2026-11-26 on the user's word, not started)
│   ├── p2.2c_decoding_and_model_alone/   (3: S2.2c.1–3; a generation that ends, the model alone; planned 2026-11-27 at P2.2's close, not started)
│   ├── p2.2d_formalizer_corrected/       (7: S2.2d.1–7, the seventh on the user's question of 2026-11-27; the one shot's formalizer corrected; planned 2026-11-27 at P2.2's close, not started)
│   ├── p2.2e_kernel_fixes/               (7: S2.2e.1–7, the fifth on the user's choice for L-M2.31, the sixth and seventh on the user's word for E-130 and E-131, all seven done; closed 2026-11-27 on the user's word; Ein's two bugs and a clock; planned 2026-11-27 at P2.2's close, started the same day)
│   ├── p2.2f_text_analysis/              (5: S2.2f.1–4 and S2.2f.2a, the rules' arm over AMR and spaCy on the user's word; the text analysed by trained networks, AMR first, the check first; planned and started 2026-11-27 on the user's word, in worktrees; S2.2f.1 and S2.2f.2 done, S2.2f.3 waits for S2.2c.1)
│   ├── p2.2g_names_across_an_import/     (3: S2.2g.1–3; what a module's names are in the program that imports it, for Q-M2.43; planned 2026-11-27 on the user's word, not started)
│   ├── p2.3_benchmark/                   Stage C   (4)
│   ├── p2.4_loop/                        Stages E, F   (6: the filter's five and Ein as a tool)
│   ├── p2.5_harness/                     Stages D, H, N   (4)
│   ├── p2.6_ablations/                   Stage G   (1 — the analysis arm, in place of link grammar: Q11 ruled)
│   ├── p2.7_failure_scaling_generalization/   Stages I, J, K   (README)
│   ├── p2.8_representations/             Stage L   (README)
│   ├── p2.9_formal_account/              Stage M   (README)
│   └── p2.10_result_artifact_demo/       Stages O, Q   (README; P is M5's)
│       (every phase folder: findings/, open_questions/, evaluation/, each a README and an index; at the phase's close what is open moves up)
├── m5_presentation/                  paper + talk after M2 (was m2b_presentation)
│   └── README.md
├── m10_external_benchmarks/          Z3 / CVC5 / Prolog / Soufflé / Clingo / Lean
│   ├── README.md                     (was m1c_external_validation/p1c.2_*)
│   ├── open_questions.md
│   └── s10.1_problem_corpus.md …     5 stages, no phase level
├── m12_rules_as_data/                rules as data — planned 2026-11-12
│   ├── README.md                     (the user's instruction verbatim; the sources pulled together)
│   └── rule_census.md                P12.1's results: shapes, groupings, connections
├── m14_ein_server/                   Ein as a server — created 2026-11-27
│   └── README.md                     (the user's instruction verbatim; each line against what ships; what would have to be decided)
├── m15_mcp_server/                   an Ein MCP server — planned 2026-11-12
│   └── README.md                     (a placeholder: what would have to be decided)
├── m17_long_text_formalization/      a text longer than the model's context — created 2026-11-27
│   └── README.md                     (the user's instruction verbatim; each line against what exists; what would have to be decided)
├── m20_gui/                          the GUI — Tauri 2 + React + Monaco + Cytoscape
│   └── README.md                     (was m1b_gui)
├── m3_smt_integration/               (deleted 2026-08-18 — dropped; see git history)
└── followups/                        parking lot — neither MVP-blocking nor scheduled
    ├── README.md
    ├── f1_categorical_formulation.md
    ├── f2_self_modifying_language.md
    ├── f3_three_task_classes_first_class.md
    └── f4_cross_cutting.md
```

Stage files have a stable shape:

```markdown
# S<m>.<p>.<s> — <title>

**Phase:** P<m>.<p> (<title>)
**Estimate:** N days
**Depends on:** ...
**Implements idea:** [<idea>](../../ideas/<file>.md)

## Context
...

## Acceptance
- ...

## Tasks

### Task T<m>.<p>.<s>.<n> — <title>
...
```

## Status

| milestone | depth        | status   | rough estimate |
|-----------|--------------|----------|----------------|
| M1 | *(plans removed at P1.22 — git history)* | **shipped** — done 2026-06-17 (gate green) | ~3 months |
| M1a               | *(plans removed 2026-08-23, the record `docs/history/m1a_rust/` at M1f's S1f.20.9 — git history)* | **shipped** — done 2026-08-23, all eleven phases closed. `solve zebra2.ein -e` end-to-end in **29.0 ms** with peak RSS 17 MB, `--jobs N` a further **3.17–4.40×** on 8 cores with every counter identical over 20 712 cells, and the gate **616 tests in 1 m 51 s** | est. ~7 months; ran 2026-08-17 → 2026-08-23 |
| M1c | *(plans removed 2026-08-24, the record `docs/history/m1c_external_validation/` at M1f's S1f.20.9 — git history)* | **shipped** — done 2026-08-24, one phase and five stages. `:expect` on `query`, `ein test` as the fourth subcommand, 45 programs in `tests/stdlib/`, and **38 of 73 never-firing stdlib rules → 0**, held by `cargo test` in 0.04 s. Its benchmark phase left for M10 on 2026-08-23 | est. ~2.5 weeks; ran 2026-08-23 → 2026-08-24 |
| M1d | *(plans removed 2026-08-27, the record `docs/history/m1d_satisfiability/` at M1f's S1f.20.9 — git history)* | **shipped** — done 2026-08-27, four phases and eighteen stages. A program can state a requirement, a state can say what it **owes**, the verdict word `Open` reports it, every verdict states whether its count is certified, and `EIN_TRAVERSAL=tree` reaches 32 models in **86** enterings against the lattice's 17 204 592. P1d.10 closed as it stood, three of six stages shipped | est. ~2 months; ran 2026-08-21 → 2026-08-27 |
| M1e | *(plans removed 2026-10-14, the record `docs/history/m1e_review_processing/` at M1f's S1f.20.9 — git history)* | **closed** 2026-10-14; the work ran 2026-08-27 → 09-01. The 2026-08-27 review processed: all **63 findings** dispositioned and all **10 questions** answered, the gate 738 → **821 tests**. Its probes found wrong answers the review never listed; they are M1e2's | est. ~11 weeks; ran six days |
| M1e2 | *(plans removed at M1f's S1f.20.9 — git history)* | **closed** 2026-11-08, no `docs/history/` record by the user's instruction: 103 rows fixed, 1 not wrong, 10 open and deferred (F21, F22, M1f S1f.10.6); the no-owner items are M1f's P1f.5. Created 2026-10-14 at M1e's close. Every known wrong answer: P1e2.1 makes each one visible (dumps, every artefact of a run rendered to markdown with graphs, a case register that is a cargo test, the user's review); P1e2.2 fixes them, one stage each — W1–W12 and C1 of `inventory.md` | ~8 weeks |
| M1f | *(plans removed at its close, 2026-11-25 — git history)* | **closed** 2026-11-25 on the user's word, after its last phase, P1f.21, closed that day — the language as ruled, the calculator, the structure of the hypothesis set, and the pages a released system would have, in eight phases run here (P1f.5, P1f.6, P1f.7, P1f.10, P1f.20, P1f.21, P1f.22, P1f.23; P1f.8 moved to M1g, P1f.30 to M1k). Its answers are decisions under `docs/decisions/`, its binding process rulings the root ledger's, its open findings and its phases' defaults followups F22, F23 and F28 to F33. The work stops after M1f | ~18 weeks |
| [M1g](m1g_logic/README.md) | **full** — 11 phases, 40 stage files (1 optional; P1g.6's seven provisional; P1g.7, P1g.8 and P1g.9 a README each, added 2026-11-12; P1g.10 and P1g.11, school algebra and school geometry, eleven stage files, moved in from M1f's P1f.8 on 2026-11-13) | **planned** 2026-11-11 on the user's instruction, not started; runs after M1f is complete. Logic in Ein: propositional logic, proof systems, first-order logic, Peano and induction, and the engine requirements they turn out to have; P1g.1, a survey on real programs, stops for the user first. Promotes F1b | — (no estimates, the user's ruling of 2026-11-08) |
| [M1h](m1h_beyond_word_problems/README.md) | **full to each phase's stop** — 7 phases, 37 stage files (13 past a stop, in outline; two of those hold the place of a plan written after a survey), written out 2026-11-13 on the user's instruction | **planned** 2026-11-12 on the user's instruction, not started. Beyond word problems: temporal and causal theories, slicing, gaps and assumptions, the formula against the calculation; then a school text with fifty questions, requirements verification, TRIZ. Every phase stops for the user before anything ships; Q-M1h.1–20 are open, and its place against M1g is not ruled | — (no estimates, the user's ruling of 2026-11-08) P1h.6, statements, negations and questions (F20 promoted, an open fact read as a question), added 2026-11-18 as a README. |
| [M1k](m1k_notations_as_facts/README.md) | 2 phases: P1k.10 (from M1f's P1f.30, examples done), P1k.20 (README) | **created** 2026-11-18 on the user's instruction, not started as a milestone: other notations (DOT, S-expressions) read as Ein facts | — |
| [M1n](m1n_non_monotone_programs/README.md) | F21 moved in, with its probes; 4 phases drafted (README) | **created** 2026-11-19 on the user's instruction, not started: non-monotone programs, the decisions F21 deferred |
| [M1p](m1p_ein_to_natural_language/README.md) | 3 phases drafted (README each): custom formatting, facts formatting, reasoning formatting | **created** 2026-11-20 on the user's instruction, not started: every fact, inference and conclusion in natural language, and a value's own format |
| M1j | *(plans removed at M1f's S1f.20.9 — git history)* | **done** 2026-11-13, built on branch `m1j` and merged as `3d941d81`, planned 2026-11-12 on the user's note; small. Zebra sentences through link grammar and a Racket converter to SMT code, under a Python wrapper, in [`nl2smt/`](../nl2smt/README.md); a proof of concept | — |
| [M2](m2_nl_to_ir/README.md)             | **re-planned 2026-11-25**: stage depth for P2.2–P2.5 (20 stage files, S2.2.0a added by the user 2026-11-25; S2.2.0f, added the same day, the user's notes on the whole of P2.2 since 2026-11-26), one stage file for P2.6, phase READMEs for P2.7–P2.10; [`analysis/`](m2_nl_to_ir/analysis/README.md), the plan against the project, which it was re-planned from; [`evaluation/`](m2_nl_to_ir/evaluation/README.md), what the application finds of Ein | **started 2026-11-25** on the user's word, from an analysis of its plan; the user answered its questions the same day and the next, and the plan is **re-planned** to the rulings, which are in [its ledger](m2_nl_to_ir/open_questions/README.md): EinAf is Rust, one package under `einaf/`, a project of its own over ein.rs; the model is local, `qwen3.5:4b`, run through a Rust binding to llama.cpp; Ein is both a tool the model may call and a filter it cannot avoid, compared with a chain of thought; the answer is what the Ein program prints, a sentence, with EinAf's formatters and without M1p; the kernel grows a machine surface for diagnostics and a bound inside a saturation, and may gain any feature or bug fix that leaves Ein's syntax and semantics as they are; the minimal goal is the Zebra puzzle solved by the model with Ein; and the milestone keeps an evaluation of Ein for Ein's next iteration. Open, and holding no phase: Q-M2.10 (after experiments) and Q-M2.15 (at a level's gate). **P2.1 is closed 2026-11-26** on the user's word, its four stages run to their end, and its folder deleted (`git log --diff-filter=D -- plans/m2_nl_to_ir/p2.1_kernel_as_instrumentation`): what it left open is the milestone's, and [its defaults](m2_nl_to_ir/defaults/p2.1.md) stand; **P2.2 is started 2026-11-26** on the user's word, *"start next phase plans/m2_nl_to_ir/p2.2_formalizer, execute s2.2.0a and pause"*; S2.2.0a ran to its end, and then, *"Ok, I like what I see, after s2.2.0a continue with other stages of the phase"*, the phase ran its other stages to its end (S2.2.4 again on *"continue the phase"* after the user stopped it to ask about the grammar) and stopped for the user's review with [its report](m2_nl_to_ir/p2.2_formalizer/report/README.md) and [an analysis against its goals](m2_nl_to_ir/p2.2_formalizer/report/ANALYSIS.md); **P2.2 is closed 2026-11-27** on the user's word, *"close p2.2"*, after *"Ok I agree, do it"* to the routing of its results: its folder is kept, what it left open is the milestone's, and [its defaults](m2_nl_to_ir/defaults/p2.2.md) stand ([its close](m2_nl_to_ir/p2.2_formalizer/README.md#the-close-2026-11-27)); **P2.2b, guided thinking, is planned** on the user's word (*"add new phase p2.2b for guided thinking"*), and **P2.2c (a generation that ends, and the model alone), P2.2d (the formalizer corrected) and P2.2e (Ein's two bugs, and a clock) are planned 2026-11-27** at that close, for what P2.2's results left with no owner before the benchmark; **P2.2e is started 2026-11-27** on the user's word (*"start p2.2e"*), ran to its end and **is closed the same day** on the user's word (*"… close p2.2e"*), its folder kept; **[P2.2f](m2_nl_to_ir/p2.2f_text_analysis/README.md), the text analysed by trained networks (AMR first), is planned and started 2026-11-27** on the user's word, in git worktrees beside P2.2e, to S2.2f.2, with Q11 ruled the same day (no link grammar, no strictly pre-defined grammar); **P2.2g, names across an import, is planned** the same day; and then **four tracks are started side by side** on the user's word: P2.2c to its end with a report, S2.5.1 and S2.5.3's first part, P2.2g to a proposal of the whole design of an import and a stop for review, and S2.2f.2a; **P2.2d is postponed**, to run whole after every other `P2.2x` phase and before P2.3 ([the order](m2_nl_to_ir/README.md#the-order-before-p23)); P2.2b is not started; **no other phase or stage of M2 starts until the user says so.** The phases: the kernel as instrumentation, the one-shot formalizer, the benchmark (Level B), the loop, baselines, ablations, failure analysis (Level C), representations, the formal account, the result and the demo (Level D) | — (no estimates, the user's ruling of 2026-11-08) |
| [M5](m5_presentation/README.md)         | placeholder README only | parked — paper + talk after M2 (was M2b) | TBD |
| [M10](m10_external_benchmarks/README.md) | **full** — 5 stage files, no phase level | queued behind M1a — the same problems through Z3, CVC5, SWI-Prolog, Soufflé, Clingo and Lean (was M1c's P1c.2) | ~2.5 weeks |
| [M12](m12_rules_as_data/README.md)      | README + the census's results page | **planned** 2026-11-12 on the user's instruction, not started as a milestone. Rules as data: the sources pulled together, nothing designed. Its first phase, the census of rules, ran 2026-11-12 ([`rule_census.md`](m12_rules_as_data/rule_census.md)); later phases are the user's to define | — |
| [M14](m14_ein_server/README.md)         | README only | **created** 2026-11-27 on the user's instruction, not started: Ein as a server, programs held as databases, for M15 and M17. Nothing designed | — |
| [M15](m15_mcp_server/README.md)         | placeholder README only | **planned** 2026-11-12 on the user's one-line note, not started: an Ein MCP server. Nothing designed | — |
| [M17](m17_long_text_formalization/README.md) | README only | **created** 2026-11-27 on the user's instruction (named M20 in it, given M17 by the user), not started: a text longer than the model's context, formalized chapter by chapter into M14's server, merged, its conflicts found. Nothing designed | — |
| [M20](m20_gui/README.md)                | README + stack decision | parked — depends on M1a, blocks nothing; Tauri stack settled 2026-08-18 (was M1b) | TBD |
| ~~M3 — SMT integration~~                | *(deleted 2026-08-18 — dropped; see git history)* | **dropped** | — |
| [followups](followups/README.md)        | theme files only | parking lot | unscheduled |

## Glossary

| term              | meaning                                                                 |
|-------------------|-------------------------------------------------------------------------|
| **IR**            | the project's S-expression intermediate representation (designed in P1.1) |
| **graph engine**  | the typed-hypergraph reasoner of M1 (the project's "core")              |
| **trace**         | a markdown + DOT log of the reasoning steps that produced an answer     |
| **ontology layer** | types, instances, value domains, a-priori inter-type relations           |
| **fact layer**    | the relations stated by the problem text                                |
| **reasoning layer** | derived relations, rejected hypotheses, hypothesis branches            |
| **task class**    | A=solve, B=gaps, C=contradictions (per [idea 03](ideas/03-three-task-classes.md)) |

## How to use this directory

- **When starting on a stage**: read the parent phase's `README.md`,
  then the stage file; tasks inside should be executable from the
  given context plus the linked idea note.
- **When parking a question**: add it to the nearest-scope
  `open_questions.md` with a fresh `Q<n>` id (don't reuse).
- **When a stage is done**: append `**Status:** done — <date>` under
  the heading. Don't delete; the trail is the project's memory.
- **When the plan changes**: edit in place. Plans are living
  documents; commit history is the audit trail.
