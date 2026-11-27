# P2.2c — findings: the phase's

What the phase finds that is neither a finding of Ein ([its evaluation](../evaluation/README.md)) nor a question for
the user ([its open questions](../open_questions/README.md)): of EinAf, the plan, the process, the model, the host.
One file a finding, `<topic>/L-M2.<n>-<slug>.md`, its id the next free of the milestone's one sequence, which
[the milestone's findings](../../findings/README.md) names.

**At the phase's close** what is open moves to [the milestone's `findings/`](../../findings/README.md), under the same
topic; what is closed goes with the phase's folder.

## Index

| id | finding | topic | status | owner |
|---|---|---|---|---|
| [L-M2.50](einaf/L-M2.50-a-stop-on-a-loop-ends-every-recorded-loop-and-no-generation-that-ended-by-itself.md) | A stop on a loop ends every loop P2.2 recorded and no generation that ended by itself, and changes no token before it | `einaf` | open, a measurement (S2.2c.1) | [Q-M2.60](../open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md); [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md) |
| [L-M2.51](model/L-M2.51-a-block-whose-heading-counts-up-is-a-loop-no-exact-cycle-names.md) | A block whose heading counts up is a loop no exact cycle names | `model` | open (S2.2c.1) | [P2.2b](../../p2.2b_guided_thinking/README.md) |
| [L-M2.52](einaf/L-M2.52-p2-2s-records-of-step-2-on-no-longer-replay-by-digest.md) | P2.2's records of step 2 on no longer replay by digest, and a slim call's request only its own commit renders | `einaf` | open (S2.2c.1) | none in the phase; bears on [S2.5.1](../../p2.5_harness/s2.5.1_experiment_record.md) |
| [L-M2.53](einaf/L-M2.53-llama-cpp-reads-a-samplers-window-of-minus-one-as-zero.md) | llama.cpp at the binding's commit reads a sampler's window of −1 as 0, which turns DRY off | `einaf` | closed by `fa3122b5` (S2.2c.1) | — |
| [L-M2.54](model/L-M2.54-a-bound-of-three-comment-lines-turns-half-the-comment-loops-into-a-program.md) | A bound of three comment lines turns half the comment loops into a program, most of them refused at the load, and the rest into a loop of forms | `model` | open, a measurement (S2.2c.1) | [Q-M2.31](../../open_questions/model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md) |
| [L-M2.55](model/L-M2.55-dry-ahead-of-greedy-ends-seven-of-the-eleven-step-calls-with-a-program-and-sends-two-past-the-stop.md) | DRY ahead of greedy ends 7 of the 11 step calls that looped with a program that loads, and sends 2 to the budget where no cycle is left for the stop | `model` | open, a measurement (S2.2c.1) | [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md); [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md) |
