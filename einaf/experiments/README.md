# EinAf's experiments

**An experiment is registered before it runs.** `einaf register PLAN.json` gives it the next id, writes its plan
(`exp-NNNN/plan.json`) and its pre-registration (`exp-NNNN/README.md`: what the record is evidence for and the reading
each outcome has), and adds its line below; those are committed. `einaf run exp-NNNN` writes the record under
`exp-NNNN/out/`, which git ignores: a run's record is written again by running its plan again, and is kept on the host
that ran it. `einaf evaluate` writes the record's metrics, and `einaf report` a table from records alone. The layout and
the commands are [the experiment record](../../docs/einaf/10-record.md).

## Index

| id | registered | title | arm | split | instances | status |
|---|---|---|---|---|---|---|
| [exp-0001](exp-0001/README.md) | 2026-11-27 | S2.2.5's one shot, the library alone, replayed from its recorded calls | B2 | s2.2.5 | 16 | recorded at `b01f1966`; by digest, no step 2 answered (the catalogue changed since the calls) |
| [exp-0002](exp-0002/README.md) | 2026-11-27 | S2.2.5's one shot, the word theory's modules given, replayed from its recorded calls | B2 (module-dir) | s2.2.5 | 13 | recorded at `cbca712a`; by digest, no step 2 answered (the catalogue changed since the calls) |
| [exp-0003](exp-0003/README.md) | 2026-11-27 | S2.2.5's one shot, the library alone, replayed in order from its recorded calls | B2 | s2.2.5 | 16 | recorded at `cbca712a`; superseded by exp-0005: its kernel.jsonl writes the last step's questions twice |
| [exp-0004](exp-0004/README.md) | 2026-11-27 | S2.2.5's one shot, the word theory's modules given, replayed in order from its recorded calls | B2 (module-dir) | s2.2.5 | 13 | recorded at `cbca712a`; superseded by exp-0006: its kernel.jsonl writes the last step's questions twice |
| [exp-0005](exp-0005/README.md) | 2026-11-27 | S2.2.5's one shot, the library alone, replayed in order from its recorded calls, each question once | B2 | s2.2.5 | 16 | recorded at `d22e24c6` |
| [exp-0006](exp-0006/README.md) | 2026-11-27 | S2.2.5's one shot, the word theory's modules given, replayed in order from its recorded calls, each question once | B2 (module-dir) | s2.2.5 | 13 | recorded at `d22e24c6` |
