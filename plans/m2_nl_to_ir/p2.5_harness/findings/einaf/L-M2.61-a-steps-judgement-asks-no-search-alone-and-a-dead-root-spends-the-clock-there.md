# L-M2.61 — A step's judgement asks `--no-search` alone, and a dead root spends the clock there

**Status:** open
**Found:** by [S2.5.1](../../s2.5.1_experiment_record.md), 2026-11-27, reading the `kernel.jsonl` of exp-0003 and of
exp-0005, its run again
**Owner:** none in the phase; the default, [S2.4.1](../../../p2.4_loop/s2.4.1_state_machine.md), which chooses the
questions a loop asks a program at each iteration

## What

**The one shot judges each step's program at root with `--no-search` alone, and the complete program with
`--no-search` and `--single`**; `--no-search` prints a dead root's core, so it takes it
([Q-M1f.29](../../../../../docs/decisions/read-out/Q-M1f.29-a-question-that-prints-no-core-writes-a-dead.md)), and on the
model's Zebra program, dead at root on a link several rules derive, that search runs to the 60 s clock each time
([E-126](../../../evaluation/bounds/E-126-a-root-that-dies-on-a-link-several-rules-derive-takes-its-time-past-every-clock.md),
closed by the clock). The episode's four questions (step 3's program is the complete one, judged once):

| step | question | outcome | asked in |
|---|---|---|---:|
| 1 | `--no-search` | not decided (root alive, R not searched) | 34 ms |
| 2 | `--no-search` | not decided, the deadline | 60 006 ms |
| complete | `--no-search` | not decided, the deadline | 60 008 ms |
| complete | `--single` | inconsistent | 31 ms |

So **120 of the episode's 122.7 s are two questions that came back *not decided***, and step 2's judgement, the one
the next step's design reads, says *not decided* where `--single` says *inconsistent* in 31 ms. The answer is right by
its own rule: it is read off `--single`.

## Evidence

`einaf/experiments/exp-0005/out/kernel.jsonl`, the episode `zebra/1` (each line's `asked.question`, its outcome,
`work.ask_us`); the run's stderr, *einaf run: episode zebra/1: inconsistent (3 calls), 122.7 s* on exp-0003 (the
three calls are replayed, so the episode's wall is the kernel's and EinAf's). `einaf run exp-0005` writes the record
again with no model.

## What it costs

A loop that judges each iteration's program by `--no-search` alone pays the clock on every dead root whose core
search is long, and reads *not decided* where a question that takes no core decides. Which questions an iteration
asks is the loop's design; `--single` beside `--no-search`, or a clock of its own for the core, are the two this
record points at.
