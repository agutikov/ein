# P2.2b — the phase report, for the user's review

**What this is.** P2.2b, *guided thinking: the model decomposes, Ein solves*, ran its three stages, S2.2b.1 to S2.2b.3,
in one git worktree on 2026-11-29, on the user's order (*"after p2.2c,p2.2g,p2.2f complete - execute p2.2b and then
p2.2d"*), and **stops here for the user's review** (*"stop at p2.2b report for review before starting p2.2d"*). **It is
not closed**: closing it is the user's word, and so is starting P2.2d. This page is what to review: what the phase
built and found, the acceptance item by item, commands to run with their real outputs, a worked example a stage with
the thinking shown, the numbers, the defaults, the questions left with the verdict among them, and what goes where.

**How to see it again.** Everything under [`out/`](out/) is written by [`make_report.sh`](make_report.sh) **with no
model and no GPU**: what the model wrote is replayed from the phase's records, every program goes through the kernel
again.

```sh
EINAF=einaf/target/release/einaf EIN=ein.rs/target/gate/ein sh plans/m2_nl_to_ir/p2.2b_guided_thinking/report/make_report.sh
```

`out/INDEX.tsv` lists every command with its exit code and seconds; `out/NAME.out` is a command's stdout. **Nothing
under `out/` is committed** (the user's rule: what a script writes again). **Two kinds of input**: what is committed
runs on any checkout (the questions, the analyses by hand, the grammars, the two recorded runs under
`einaf/tests/fixtures/steps/`, the stages' scripts and tables); what this host alone holds is what the model wrote
(`step1/runs/`, `steps/runs/`, `runs/llama/`), which git ignores as the user ruled; a command that reads them is
skipped on a host without them, and `out/SKIPPED.txt` says which.

**Contents**: [1 In one screen](#1-in-one-screen) · [2 The acceptance](#2-the-acceptance-item-by-item) ·
[3 Try it](#3-try-it-commands-with-their-real-outputs) · [4 Examples, worked](#4-examples-worked) ·
[5 The numbers](#5-the-numbers) · [6 Defaults](#6-the-defaults-taken-for-the-user-to-correct) ·
[7 Questions](#7-questions-for-the-user) · [8 What the phase found](#8-what-the-phase-found) ·
[9 What goes where](#9-what-goes-where) · [10 Housekeeping](#10-housekeeping-disclosures)

---

## 1. In one screen

**What the phase built** (EinAf only, and the phase's scripts; nothing of Ein changed):

- **The questions a thinking answers**, the user's list made into nine headings for step 1 (Sentences, Things, Kinds,
  Relations, Properties, Attributes, Quantities, Changes, Question), five for step 2 (Groups, Orders, One to one,
  Dependencies, Selections) and four for step 3 (Read-back, Rules, Left open, Mechanism), each saying what a line is
  and what part of the program it decides; **an analysis by hand** before each step of the contract's six texts and
  the prompts' three examples (27), each determining its step in both directions, which a test holds.
- **The four ways as request modes of a run**: instructed (the guide after the prompt), scaffolded (the assistant's
  turn begun at the first heading), held (the thinking under a grammar of the questions' sections, joined to the
  step's grammar after `</think>`, which llama.cpp reads as EinAf does, 54 of 54), budgeted (`--think-budget N`: the
  runtime writes `</think>` itself); a guide's second version; the thinking recorded with each step;
  `einaf thinking questions|read|check|joined|programs`. The page is [`docs/einaf/14-thinking.md`](../../../../docs/einaf/14-thinking.md).

**What it found** — S3_ONE_SCREEN

## 2. The acceptance, item by item

ACCEPTANCE

## 3. Try it: commands, with their real outputs

TRYIT

## 4. Examples, worked

EXAMPLES

## 5. The numbers

NUMBERS

## 6. The defaults taken, for the user to correct

DEFAULTS

## 7. Questions for the user

QUESTIONS

## 8. What the phase found

FOUND

## 9. What goes where

WHERE

## 10. Housekeeping, disclosures

HOUSEKEEPING
