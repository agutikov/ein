# E-136 — At step 1, root is *not decided* whatever the step 1 reads

**Kind:** weakness
**Status:** open
**Filed:** by [S2.2b.2](../../p2.2b_guided_thinking/s2.2b.2_step1_guided.md), 2026-11-29, on `ad7742e6`
**Owner:** none; the contract's check is what reads a step 1 today ([`docs/einaf/07-steps.md` § 4](../../../../docs/einaf/07-steps.md#4-the-contracts-check))

## What

**Root's judgement of a step-1 program is the same for every step 1 that loads**: *not decided*, under `--no-search`,
H from the blind enumerator. S2.2b.2's step 1s range from thinking off's 31 of S2.2f.1's 68 cells right to the
budgeted thinking's 43 (and held's thinking, a copy of the questions, 29); root says *not decided* of each, and the
step 1s it refuses (8 of 128) are refused for one reason, an answer query whose goal names a relation step 1 did not
declare (`gt`, `cmp-of`, `sum-of`, `need`). A step 1 holds statements and an ontology and no theory; the kernel has
nothing to decide, and so nothing that tells a reading of the text from a misreading of it, guided or not.

## Evidence

`step1/runs/COND/ITEM/run.json`, `steps[0].judged.feedback[0].outcome`; `python3 step1/table.py --runs`.

## What it costs the application

A loop that would choose between two step 1s, or correct one, has no signal of Ein's at that step but a refusal: what
tells them apart is the contract's check (`undeclared`, `wrong-count`: 11 findings for off, 48 for the budgeted
thinking, 59 for held-guide2's, which count writing and not reading) and the cells, which are a hand's. The kernel's
first judgement that reads a step 1's content is the complete program's.
