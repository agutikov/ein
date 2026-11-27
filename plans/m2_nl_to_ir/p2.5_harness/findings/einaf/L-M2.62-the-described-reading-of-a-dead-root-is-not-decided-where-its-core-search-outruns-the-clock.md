# L-M2.62 — The described reading of a dead root is not decided where its core search outruns the clock

**Status:** open
**Found:** by [S2.5.3](../../s2.5.3_metrics.md), 2026-11-27, taking the readings of exp-0005 (`einaf readings`)
**Owner:** none in the phase; it rests on [E-113](../../../evaluation/bounds/E-113-a-dead-state-s-core-costs-minutes-on-a-link-re-derived-many.md)
(the core search's cost) and [Q-M2.34](../../../open_questions/kernel/Q-M2.34-does-einaf-s-kernel-call-set-the-lever-that-keeps-one-justification.md)
(whether EinAf's call sets the lever that keeps one justification), the user's

## What

**Of the three readings of *certified*, the description is the one that prints a dead root's core, so it is the one
that pays for it.** On the model's Zebra program (exp-0005, `zebra/1`), dead at root on a link several rules derive,
`--single` and `--maximal --single` say *Contradiction* in one saturation (31 and 33 ms), and the description runs
the record's 60 s clock and comes back *not decided*:

| reading | outcome | asked in |
|---|---|---:|
| `single` (the record's object) | inconsistent | 31 ms |
| `maximal` | inconsistent | 33 ms |
| `described` | not decided, the deadline | 60 006 ms |

R is decided empty at root's first saturation; what the description does not finish is the core, an explanation
([E-126](../../../evaluation/bounds/E-126-a-root-that-dies-on-a-link-several-rules-derive-takes-its-time-past-every-clock.md)'s
close: *a description and `--no-search` print root's core and still search for it*). So **under the described
reading an inconsistent program can be *not decided***, counted in `certified.described.not-decided` and in no
class, and the description's contradiction detection under-counts it (`h1.described.contradiction.recall`).

## Evidence

`einaf/experiments/exp-0005/out/readings.jsonl`, the line `zebra/1` (`described.outcome`, the asked object's
`work.ask_us`); `ein solve einaf/experiments/exp-0005/out/programs/zebra/1/program.ein -T 5` aborts at the clock, and
`--single` answers *Contradiction*; with `-T 150` the description answers after 74 s (`ein.rs/target/gate/ein`
at `5ea08820`, on AC, the load average about 4):

<!-- output -->
```text
  states (k_s)      0
  unsat core        (instance GreenHouse House)
  unsat core        (type Color Attribute)
  core search       cut at its budget of 64 environments per fact: a smaller core may exist
  refuted by        std.slots.slot-no-fill
``` `einaf run exp-0005` then `einaf readings einaf/experiments/exp-0005` write it
again with no model.

## What it costs

Not the answer: `--single`'s reading is decided, and the answer rule reads `--single`'s object. A table of the
readings by shape shows the described reading *not decided* on exactly the programs whose core search is long, which
is a property of the explanation and not of R; the lever of Q-M2.34, or a budget of its own for the core, would make
the description decide them as `--single` does.
