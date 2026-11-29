# M2 — status

A short view of where the milestone's phases and stages stand, and what comes next. The milestone's
[README](README.md) is the plan; [§ The order before P2.3](README.md#the-order-before-p23) is the order, the user's.
Written at `a7267d6d`, P2.2c's row and track A's plan updated at S2.2c.3's end and at its report; nothing here is a
ruling.

## Phases and stages

| phase | state | stages |
|---|---|---|
| P2.1 the kernel as instrumentation | closed, folder deleted | S2.1.1–S2.1.4 done |
| [P2.2](p2.2_formalizer/README.md) the formalizer | closed, folder kept | S2.2.0a–S2.2.5 done; [report](p2.2_formalizer/report/README.md), [analysis](p2.2_formalizer/report/ANALYSIS.md) |
| [P2.2e](p2.2e_kernel_fixes/README.md) Ein's bugs and a clock | **closed** 2026-11-27; reopened and closed again 2026-11-29 (*"close p2.2e"*) | S2.2e.1–S2.2e.7 done; [report](p2.2e_kernel_fixes/report/README.md); [S2.2e.8](p2.2e_kernel_fixes/s2.2e.8_an_activator_bound_to_a_fact.md) (E-146, the register's `W98/activator-fact`) done 2026-11-29, merged (fbfb2239): E-146 closed, the row moved to the regressions, [L-M2.34](findings/einaf/L-M2.34-einafs-reading-binds-a-sentence-first-for-a-reason-ein-no-longer-has.md) open, moved to the milestone's at [the second close](p2.2e_kernel_fixes/README.md#the-second-close-2026-11-29) |
| [P2.2c](p2.2c_decoding_and_model_alone/README.md) a generation that ends, the model alone | **closed** 2026-11-29 (*"Close it now"*), [its close](p2.2c_decoding_and_model_alone/README.md#the-close-2026-11-29) | [S2.2c.1](p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md) done (the stop on a loop); [S2.2c.2](p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md) done ([its report](p2.2c_decoding_and_model_alone/alone/README.md): the model alone solves the Zebra text 5 of 5 under its own sampler, and fails the renamed puzzle and both edits); [S2.2c.3](p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md) done ([its report](p2.2c_decoding_and_model_alone/tool/README.md): offered Ein as a function, the model calls at once and stops reasoning, none of its 72 programs prints an answer, 0 of 9 episodes answer; the tool is not where P2.4 starts; Q-M2.61 raised); [the phase report](p2.2c_decoding_and_model_alone/report/README.md) written, every table of the stages written again from the records and identical |
| [P2.5](p2.5_harness/README.md), ahead of the phase | track B done | [S2.5.1](p2.5_harness/s2.5.1_experiment_record.md) done (the experiment record); [S2.5.3](p2.5_harness/s2.5.3_metrics.md)'s first part done (the metrics, `stated/1`); S2.5.2, S2.5.3's second part, S2.5.4 wait for P2.4 |
| [P2.2g](p2.2g_names_across_an_import/README.md) names across an import | S2.2g.3 and S2.2g.4 done and merged (887f4f97); **closed** 2026-11-30 (*"close p2.2b and p2.2g when complete"*), [its close](p2.2g_names_across_an_import/README.md#the-close-2026-11-30) | [S2.2g.1](p2.2g_names_across_an_import/s2.2g.1_every_name_a_module_writes.md) done (the survey); [S2.2g.2](p2.2g_names_across_an_import/s2.2g.2_the_users_reading_worked_out.md) done: [the proposal](p2.2g_names_across_an_import/proposal/README.md); [S2.2g.3](p2.2g_names_across_an_import/s2.2g.3_the_ruling_made_true.md) only on the ruling |
| [P2.2f](p2.2f_text_analysis/README.md) the text analysed (AMR first) | **closed** 2026-11-29 (*"I agree to close p2.2f, will return to it's results when needed in p2.2b, p2.2d and later"*), [its close](p2.2f_text_analysis/README.md#the-close-2026-11-29) | S2.2f.1, S2.2f.2, [S2.2f.2a](p2.2f_text_analysis/s2.2f.2a_parses_to_step1_by_rules.md) done (track D); [S2.2f.2b](p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md) (one fact a sentence, the rules rewritten) done 2026-11-29, merged (211c4b78), its Q-M2.55 to Q-M2.57 open and E-146, a wrong answer of Ein's, fixed by S2.2e.8; [S2.2f.2c](p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md) (the rules' step 1 to the answer with `zebra4.ein`'s theory) done 2026-11-29, merged (42b1a045): the Zebra puzzle's answer as R's one state over spaCy and SPRING, no fact edited; Q-M2.58, Q-M2.59 and E-148 for the user; P2.2f's id blocks are used up, a later stage takes the milestone's next ids; [S2.2f.3](p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md) and [S2.2f.4](p2.2f_text_analysis/s2.2f.4_verdict.md) done 2026-11-29, merged (94e7053f): a parse's analysis helps only as the rules' program, step 1 from the rules right on 56 of 68 cells against the model's 29 to 34 under any prompt, and no arm reaches the one shot's answer, steps 2 and 3 being what the model does not write; Q-M2.47 (is step 1 the rules' program from here on), E-133 and E-134 (a describe past the host's memory, EinAf's clock not ending it) for the user |
| [P2.2b](p2.2b_guided_thinking/README.md) guided thinking | **closed** 2026-11-30 (*"close p2.2b and p2.2g when complete"*), [its close](p2.2b_guided_thinking/README.md#the-close-2026-11-30) | S2.2b.1–S2.2b.3 done, merged (11293f26), [the phase report](p2.2b_guided_thinking/report/README.md): guided thinking answers no better than thinking off; the budget alone writes the best step 1 (43 of 68 cells), and no condition reaches the one shot's answer |
| [P2.2d](p2.2d_formalizer_corrected/README.md) the formalizer corrected | **postponed** by the user: runs whole after every other `P2.2x`, before P2.3 | S2.2d.1–S2.2d.7 |
| [P2.3](p2.3_benchmark/README.md) to [P2.10](p2.10_result_artifact_demo/README.md) | planned | P2.3 closes Level B; P2.7 Level C; P2.10 with M5 Level D |

## Waiting for the user

- **P2.2d**, the last `P2.2x` phase before P2.3: the user's word to start it (it stops after S2.2d.2 for Q-M2.36).
- **From P2.2b, closed**: Q-M2.48, the phase's verdict (default: thinking off stays the formalizer's), in the
  milestone's ledger.
- **From P2.2f, closed**, in the milestone's ledgers: Q-M2.47 (is step 1 the rules' program from here on), Q-M2.52,
  Q-M2.55 to Q-M2.59, E-133, E-134 and E-148, each with its default.
- **From P2.2g**: E-179 (14 of the library's 18 selecting words have no described program: should every one, and the
  rest of each module's public face, get one?); E-178, narrowed to a closure a program writes, met by no corpus program.
- **Filed by the tracks, each with its default**: Q-M2.61 (does the tool's argument stay free of a grammar; free, as
  ruled), Q-M2.60 (the stop on a loop by default), Q-M2.52 (rules over a
  parse's labels within Q11), Q-M2.70 (how a record is released), Q-M2.71 (`stated/1` as every arm's rule); and
  Q-M2.27 and Q-M2.31 with S2.2c.1's measurements beside them.
- **Q-M2.39, the minimal goal's instance**: S2.2c.2 measured that the model alone solves the Zebra text under its
  own sampler, so the goal's premise fails on that text; the renamed puzzle and the two edits are where it fails alone.
- The rest of [the ledger](open_questions/README.md#open), each with the default that stands meanwhile.

## Nearest plans

1. **P2.2c is closed** (2026-11-29), its open items in the milestone's ledgers.
2. **Master is green** after S2.2e.8, S2.2f.2b to S2.2f.4, S2.2g.3 and S2.2g.4: the gate on `fe2c0856`
   (`./run_tests.sh` exited 0, 30 steps, 1 617 tests passed, none failed) and the nightly on the same commit
   (`./run_tests.sh --nightly` exited 0, 79 steps, 219 tests passed, none failed).
3. **Nothing is running.** P2.2b, P2.2c, P2.2e, P2.2f and P2.2g are closed; the gate is green on `11293f26`.
4. **The user's order, 2026-11-29**: *"after p2.2c,p2.2g,p2.2f complete - execute p2.2b and then p2.2d"*: when
   S2.2g.3 and P2.2f's stages are done, **P2.2b** runs to its report (done, closed 2026-11-30); then, on the user's
   word, **P2.2d**, which stops after S2.2d.2
   for the user's ruling of Q-M2.36 (the user's choice, *"Stop for my ruling"*); then **P2.3**, the benchmark, and the Level B gate.
