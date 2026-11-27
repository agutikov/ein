# L-M2.60 — S2.2.5's recorded calls no longer replay by digest; in order, every program replays byte for byte

**Status:** closed by [S2.5.1](../../s2.5.1_experiment_record.md) (`cbca712a`): a plan's runtime may be
`replay-in-order`, and exp-0005 and exp-0006 read S2.2.5's calls so (exp-0003 and exp-0004 before them, whose
`kernel.jsonl` wrote the last step's questions twice). P2.2's own
[`from_text/replay.sh`](../../../p2.2_formalizer/from_text/replay.sh), kept as P2.2 left it, replays by digest and meets
the same refusal today.
**Found:** by [S2.5.1](../../s2.5.1_experiment_record.md), 2026-11-27, running exp-0001 and exp-0002
**Owner:** S2.5.1

## What

**Every step 2 of S2.2.5's 29 committed one-shot runs is `not-recorded` when replayed by digest today**: step 1's
request is the one recorded, and step 2's is not, since the catalogue steps 2 and 3 show has changed since the runs
were made ([S2.2e.5](../../../p2.2e_kernel_fixes/s2.2e.5_recordings_follow_the_library.md) took the library's digest out
of it, [S2.2e.2](../../../p2.2e_kernel_fixes/s2.2e.2_slots_neighbours.md) changed `std.slots`' rules it shows). So every
episode ends after step 1, *No answer: the program was refused.* **Read in order** (each call answered by the recorded
call in its place, whatever the request), the same calls give **every one of the 29 complete programs byte for byte**
as committed, judged by today's kernel.

## Evidence

The index, [`einaf/experiments/README.md`](../../../../../einaf/experiments/README.md): exp-0001 (library, by digest,
at `b01f1966`) and exp-0002 (module-dir, by digest, at `cbca712a`), each `calls.failed` 16/32 and 13/26,
`answer.invalid` every episode; exp-0003 and exp-0004 (the same, in order, at `cbca712a`) and exp-0005 and exp-0006
(again, at `d22e24c6`), no call failed. The comparison of each record's `programs/INSTANCE/1/program.ein` with
`plans/m2_nl_to_ir/p2.2_formalizer/from_text/runs/CONDITION/INSTANCE/program.ein`: 16 of 16 and 13 of 13 the same.
The records are under each experiment's `out/`, which git ignores: on a checkout with none, `einaf run exp-0005`
writes it with no model.

## What it costs

A record made by a replay by digest is a record of what the prompts are today, not of what the model was asked; a
record of past calls under prompts that have moved is read in order, and its `model.answered_by` says so. The
one-shot numbers S2.2.5 read are recorded again on the record's layout ([S2.5.1 § Record](../../s2.5.1_experiment_record.md#record)).
