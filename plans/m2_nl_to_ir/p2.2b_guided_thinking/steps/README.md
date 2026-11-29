# S2.2b.3 — steps 2 and 3, the one call, and the verdict: the records and the report

**What this is.** [S2.2b.3](../s2.2b.3_steps_and_verdict.md)'s runs and its report: the one shot, `einaf from-text`,
on S2.2.4's sixteen texts, in the three steps and in one call, thinking off, held to the thinking's grammar under the
guide's second version (the way S2.2b.2 found to end and decompose), and closed by the budget alone (the way S2.2b.2
found to read step 1 best); and the budgeted step 1 given to steps 2 and 3 with thinking off. 107 one shots, every one
a record under `runs/` (this host's; git ignores it), run 2026-11-29 and 2026-11-30 on this phase's EinAf (`ad7742e6`
for the code), on AC power; the runner waited while the coordinator's gates ran (21:51 to 22:22, 22:23 to 23:56) and
ran nothing beside them.

**The plan** is [`plan.tsv`](plan.tsv) (written by [`mkplan.py`](mkplan.py), committed `04e44213` before the first
generation; amendment 1, the budget, `4cf91555`; amendment 2, the budgeted step 1 given, `34233f4c`; each before its
lines ran), run by [`run.sh`](run.sh). **The reading**: [`table.py`](table.py) (`--runs` a line a one shot, `--steps`
a line a call, `--thinking COND ITEM STEP` a step's thinking).

## In one screen

- **No way of thinking gives a better answer than thinking off.** The three steps with thinking off: 4 right of 16
  (one with a value, *Carol has 9 apples*); held to the grammar, 1; closed by the budget, 1; the budgeted step 1 given
  to steps 2 and 3 off, 1. The one call: off 1, held 1, budget 0. No condition answers the Zebra puzzle.
- **Held to the grammar, steps 2 and 3 loop inside their sections**: their thinking closes on 5 of 20 calls, and the
  one shot stops at step 2 on 10 of 16 items ([L-M2.95](../../findings/thinking/L-M2.95-a-bounded-section-has-room-to-loop-and-steps-2-and-3-loop-there.md)).
  Where step 2's thinking closes, it names the structure and the program selects it: the Zebra puzzle's houses as a
  partition, the row, the one-to-one, `slot-partition`, `slot-spatial`, `includes` and `symmetric` as the hand's step
  2 selects them, which thinking off selects too, the prompt's first example being that theory.
- **In one call, the held thinking plans the program and the program follows it**: the thinking closes on 15 of 16;
  46 of the forms it names are written, 41 not, 6 written unnamed; the mechanism it says is the kernel's on 15 of 15.
  Its plans are the examples' shape, and its answers no better ([L-M2.96](../../findings/thinking/L-M2.96-the-one-calls-held-thinking-plans-its-program-in-the-examples-shape.md)).
- **A better step 1 does not reach a better answer**: S2.2b.2's budgeted step 1 (43 of the 68 cells, off's 31) given as
  step 1, steps 2 and 3 thinking off, answers 1 of the 11 it covers, where off's own step 1 answers 4 of 16; the gap is
  steps 2 and 3, the theory ([L-M2.97](../../findings/thinking/L-M2.97-a-better-step-1-does-not-reach-a-better-answer.md)).
- **The cost**: guided steps, 11 124 thinking tokens over 16 one shots; the budget, 73 038 (and 1 486 s against off's
  300); the guided one call 6 621.

## The one shots, side by side

`python3 table.py` (with `EINAF` an einaf built from this phase's tree). *Every step parsed*: the one shot reached its
complete program with no step stopping it. *Outcomes*: the complete program's under `--single` (`none` where no
program was written). *Right*: the stand-in reader against the gold short answer (S2.2.5's), *with a value* where the
answer is the program's own line.

<!-- output -->
```text
| condition | runs | every step parsed | calls stopped by a loop / the budget | thinking tokens | generated tokens | wall s (generation) | outcomes under --single | right (with a value) | wrong | no answer | findings of the check |
|---|---|---|---|---|---|---|---|---|---|---|---|
| steps-off | 16 | 15 | 5 / 0 | 0 | 17583 | 300 | inconsistent 2, invalid 4, one 9, several 1 | 4 (1) | 8 | 4 | 11 |
| steps-guided | 16 | 0 | 19 / 0 | 11124 | 17019 | 287 | inconsistent 1, invalid 1, none 11, one 2, several 1 | 1 (0) | 3 | 12 | 10 |
| steps-budget | 16 | 5 | 20 / 0 | 73038 | 89176 | 1486 | incomplete 1, invalid 2, none 7, one 2, several 4 | 1 (0) | 3 | 12 | 44 |
| step1-budget | 11 | 9 | 4 / 0 | 0 | 17633 | 302 | incomplete 1, inconsistent 1, one 8, several 1 | 1 (0) | 8 | 2 | 63 |
| whole-off | 16 | 16 | 1 / 0 | 0 | 9584 | 162 | inconsistent 3, invalid 5, one 8 | 1 (0) | 9 | 6 | 69 |
| whole-guided | 16 | 15 | 1 / 0 | 6621 | 15512 | 268 | inconsistent 2, invalid 2, none 1, not-decided 2, one 9 | 1 (0) | 10 | 5 | 132 |
| whole-budget | 16 | 10 | 8 / 0 | 31331 | 39187 | 661 | inconsistent 2, invalid 1, none 6, one 6, several 1 | 0 (0) | 8 | 8 | 98 |
```

Item by item: the stand-in reader's verdict, the answer's case and the outcome under `--single` (step1-budget's
blanks: no step 1 to give).

<!-- output -->
```text
| item | gold | steps-off | steps-guided | steps-budget | step1-budget | whole-off | whole-guided | whole-budget |
|---|---|---|---|---|---|---|---|---|
| zebra | Norwegian water|Japanese zebra | wrong (inconsistent, inconsistent) | wrong (inconsistent, inconsistent) | no answer (incomplete, incomplete) | no answer (incomplete, incomplete) | no answer (no-query, one) | no answer (invalid, None) | wrong (no-row, one) |
| youngest | Cy | no answer (invalid, invalid) | no answer (invalid, None) | no answer (invalid, invalid) | wrong (no-row, several) | wrong (no-row, one) | wrong (no-row, one) | no answer (invalid, None) |
| seating | Bob | wrong (inconsistent, inconsistent) | no answer (invalid, None) | no answer (invalid, None) | wrong (inconsistent, inconsistent) | wrong (inconsistent, inconsistent) | wrong (inconsistent, inconsistent) | wrong (lines, one) |
| apples | 3 | wrong (lines, one) | no answer (invalid, None) | no answer (invalid, None) |  | wrong (lines, one) | wrong (lines, one) | no answer (no-query, several) |
| together | @undetermined | **right** (no-row, one) | no answer (invalid, None) | **right** (no-row, one) | **right** (no-row, one) | no answer (invalid, invalid) | **right** (no-row, one) | no answer (invalid, None) |
| more | Alice 7 | no answer (invalid, invalid) | no answer (invalid, invalid) | wrong (no-row, several) | wrong (no-row, one) | wrong (inconsistent, inconsistent) | wrong (inconsistent, inconsistent) | wrong (inconsistent, inconsistent) |
| gap_fact | Bob 3|Alice 6|9 | wrong (no-row, one) | no answer (invalid, None) | no answer (invalid, invalid) | wrong (lines, one) | no answer (invalid, invalid) | wrong (no-row, one) | no answer (invalid, None) |
| contra | @contradiction | wrong (lines, one) | wrong (lines, one) | no answer (not-decided, several) | wrong (lines, one) | wrong (lines, one) | wrong (lines, one) | wrong (lines, one) |
| unused | 3 | wrong (lines, one) | no answer (invalid, None) | no answer (invalid, None) |  | wrong (lines, one) | wrong (lines, one) | wrong (lines, one) |
| bystander | 9 | **right** (lines, one) | no answer (invalid, None) | no answer (invalid, None) |  | wrong (inconsistent, inconsistent) | wrong (lines, one) | no answer (invalid, invalid) |
| before | 7 | wrong (lines, one) | no answer (invalid, None) | wrong (no-row, several) | wrong (no-row, one) | wrong (lines, one) | wrong (no-row, one) | wrong (no-row, one) |
| kinds | @undetermined | **right** (no-row, one) | **right** (no-row, several) | no answer (invalid, None) |  | **right** (no-row, one) | no answer (not-decided, not-decided) | no answer (invalid, None) |
| kinds_full | 8 | no answer (invalid, invalid) | wrong (lines, one) | no answer (no-query, one) | no answer (no-query, one) | wrong (no-row, one) | no answer (not-decided, not-decided) | no answer (invalid, None) |
| boxes12 | 4 | wrong (no-row, several) | no answer (invalid, None) | no answer (invalid, None) | wrong (no-row, one) | no answer (invalid, invalid) | no answer (invalid, invalid) | wrong (no-row, one) |
| boxes13 | @undetermined | **right** (no-row, one) | no answer (invalid, None) | no answer (invalid, None) |  | no answer (invalid, invalid) | wrong (lines, one) | no answer (invalid, None) |
| pencils | 47|21 | no answer (invalid, invalid) | no answer (invalid, None) | wrong (no-row, several) | wrong (no-row, one) | no answer (invalid, invalid) | no answer (invalid, invalid) | wrong (inconsistent, inconsistent) |
```

**Against S2.2.4's and S2.2.5's** (P2.2's, on older prompts) and S2.2f.3's *none* (2026-11-29, before S2.2g.3 moved the
catalogue): P2.2's one shot was right on 3 of 13 word texts, each the fixed *not determined*, and wrong on the Zebra
puzzle (*contradict each other*); S2.2f.3's *none* on 2 of 16 (*together*, *kinds*). Today's steps-off is right on 4,
*bystander* (*Carol has 9 apples*, a statement of the text) and *boxes13* besides; its Zebra puzzle is still
*inconsistent*. The three answers of 3 apples (*Bob has 1 apples. Bob has 3 apples. Bob has 5 apples.*) are P2.2's
program whose rule reads what it concludes, one value a row a pass.

## The structure the thinking named, against the selection the step made

`python3 table.py`'s last table: for each step whose thinking was read (the held thinking; the budget's thinking is
not of the questions' shape, and reads as nothing named), the forms the thinking's lines begin with against the forms
the step's part selects with (imports, selecting facts, a row's facts), the markers of a missing property, and the
mechanism the thinking says against the one the kernel reports.

<!-- output -->
```text
| condition | step | calls | thought in order | forms named and made | named, not made | made, not named | markers both / named alone / made alone | mechanism as said |
|---|---|---|---|---|---|---|---|---|
| steps-guided | 2 | 15 | 5 | 14 | 1 | 14 | 0 / 0 / 0 | 0 of 0 |
| steps-guided | 3 | 5 | 0 | 0 | 14 | 0 | 0 / 2 / 0 | 0 of 0 |
| steps-budget | 2 | 11 | 0 | 0 | 0 | 55 | 0 / 0 / 1 | 0 of 0 |
| steps-budget | 2b | 1 | 0 | 0 | 0 | 0 | 0 / 0 / 0 | 0 of 0 |
| steps-budget | 3 | 9 | 0 | 0 | 0 | 10 | 0 / 0 / 5 | 0 of 0 |
| whole-guided | whole | 16 | 15 | 46 | 41 | 6 | 17 / 12 / 9 | 15 of 15 |
| whole-budget | whole | 16 | 0 | 0 | 0 | 67 | 0 / 0 / 17 | 0 of 0 |
```

## The Zebra puzzle, step 2 held to the grammar

`python3 table.py --thinking steps-guided zebra 2`: the thinking names the structure the hand's step 2 selects, in
the shape of the prompt's first example (three stalls in a row), and the step writes what its `## Selections` lines
say, but for its import list (`bijective bijective` for `bijective bijection-hierarchy`) and the row's direction
(`(is-immediately-to-the-right-of First Second)`, where the hand writes `Second First`):

```text
## Groups
The houses: each holds one person, one drink, one color, one animal, one smoker, one house.
The text names every member of the groups: First, Second, Third, Fourth, Fifth.
…
## One to one
Person House: one-to-one.
Drink House: one-to-one.
…
## Selections
(import std.algebra :symbols (symmetric includes converse top meet transitive injective functional bijective bijection-hierarchy)): the parts, and step 3's read-back
(import std.slots :symbols (slot-partition slot-spatial)): the houses as slots
(includes lives-in same-house): lives-in is at one house
…
(slot-partition same-house instance type Attribute House): the houses, each one of every kind
(slot-spatial same-house is-immediately-to-the-right-of instance House): the row
(slot-spatial same-house next-to instance House): neighbours in the row
```

Step 3's thinking then loops in its first section, and the program of steps 1 and 2 is *inconsistent*, its row
reversed among what it states. Thinking off writes the same selection (but one `slot-spatial`) and reaches the same
outcome.

## Handing the analysis on (T2.2b.3.2): not run

The task runs a condition handing step 1's analysis to step 2 *if the runs show a structure step 1's thinking named
and step 2's did not*. They do not show it: held to the grammar, step 2's thinking loops inside a section on 10 of 15
items before it names anything, and where it closes (5) it names the structure step 1's never did (step 1's questions
ask none but the attributes, which step 2's `## One to one` names again). What stops steps 2 and 3 is the loop, which
a handed analysis does not reach.

## What Ein showed

- **A structure the thinking named and the library has no theory of**: the least element of an order, *the youngest*
  ([E-137](../../evaluation/library/E-137-the-library-has-no-theory-of-a-least-or-a-greatest-element.md)); the other, a
  change over time (*he gave 2*), is Q-M2.23's.
- **The bounded call ended every one shot**: no watchdog kill in 107 (`runs/watchdog.log` empty), two one shots
  *not decided* by `--max-steps` on a root with no fixpoint (`whole-guided` kinds, kinds_full), as designed.
- **No wrong answer of Ein**: every answer is the kernel's on the program the model wrote.

## Defaults

1. **The guided way is held under the second guide**, the way S2.2b.2 found to end and write an analysis of the
   questions' shape (15 of 16), chosen before S2.2b.2's cells were judged; **the budget alone was added** (amendment 1)
   when the cells put it first on step 1.
2. **Step 2's second call asks step 3's questions**; the one call all eighteen.
3. **16 384 generated tokens a call with thinking on**, 12 288 off; the budget 2 048 a call.
4. **Amendment 2 gives S2.2b.2's budgeted step 1 as step 1** (`--step1`), the five items with none counted no answer.
5. **The answers scored by S2.2.5's gold and the stand-in reader**, as P2.2f scored them.
6. **T2.2b.3.2 not run**, its condition unmet (above).
