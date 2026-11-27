# E-161 — A description of a blind program takes gigabytes before its facts budget

**Kind:** limit
**Status:** open
**Filed:** by [S2.5.3](../../s2.5.3_metrics.md), 2026-11-27, on `ddbb9ace` (the kernel of `5ea08820`)
**Owner:** none; it is a case of [E-100](../../../evaluation/bounds/E-100-nothing-bounds-a-calls-memory-in-process.md)
(nothing bounds a call's memory in process), measured

## The limit

**The facts budget bounds a description's facts, not its memory, and on a program the blind enumerator answers the
memory comes first.** The readings of *certified* ask each final program a description; the replay
(`einaf kernel-cost`) asks each recorded question again alone in a process that holds no model and takes the
process's peak resident memory. On S2.2.5's one shot (exp-0005, exp-0006: 171 questions, the median a load of 36 ms,
a question of 6 ms and a peak of 17 MiB), the four questions past a gigabyte or near it are descriptions of programs
whose H the blind enumerator wrote:

| record | program | candidates | question | stopped by | asked in | peak |
|---|---|---:|---|---|---:|---:|
| exp-0006 | `boxes13` (modules given) | 612 | describe | the clock, 60 s | 60 039 ms | **7 251 MiB** |
| exp-0005 | `pencils` | 3 232 | describe | the facts budget (3 234 states) | 14 168 ms | 1 017 MiB |
| exp-0005 | `boxes13` | 306 | describe | the facts budget (46 973 states) | 36 958 ms | 929 MiB |
| exp-0005 | `boxes12` | 272 | describe | the facts budget (37 130 states) | 27 637 ms | 621 MiB |

`--single` and `--maximal --single` on the same programs take 23 to 51 MiB. The one description that reached neither
its budget nor its end in a minute holds 7 GiB when the clock stops it: a run of a few minutes would hold the
machine's memory, and only the clock, a machine's measure, stops it.

## Evidence

`einaf/experiments/exp-0006/out/kernel_cost.jsonl`, the line `boxes13/1`, step `reading`, `describe`
(`peak_kib` 7 425 600, `ask_us` 60 039 270, `work` `clock`); the others in `exp-0005/out/kernel_cost.jsonl`. Taken
with `einaf/target/gate/einaf kernel-cost einaf/experiments/exp-0005 einaf/experiments/exp-0006` on AC, the load
average 2.5 to 3.7, EinAf's gate build (debug assertions on, the system allocator); each question a process
(`einaf kernel-cost --one`), its work held equal to the record's where no clock stopped it. `einaf run exp-0006`,
`einaf readings` and `einaf kernel-cost` write it again with no model.

## What it costs the application

A loop that asks a description at each iteration ([S2.4.1](../../../p2.4_loop/s2.4.1_state_machine.md)) can hold
gigabytes per question on the programs a model writes without a theory of what must be filled, where the blind
enumerator answers; the description is the reading the user decides *certified* on beside the other two
([Q-M2.10](../../../open_questions/answer/Q-M2.10-what-does-ein-certifies-a-unique-model-mean-on-r.md)). A bound on
memory needs the kernel in a process of its own (E-100), or a budget that counts what a description keeps.
