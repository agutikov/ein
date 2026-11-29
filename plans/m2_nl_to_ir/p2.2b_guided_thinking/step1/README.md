# S2.2b.2 — step 1 with guided thinking: the records and the report

**What this is.** [S2.2b.2](../s2.2b.2_step1_guided.md)'s runs and its report: step 1 of the formalization on
S2.2.4's sixteen texts under eight conditions, one greedy run each, 128 runs, thinking off, on, guided three ways and
budgeted, every run a record under `runs/` (this host's; git ignores it). Run 2026-11-29 on `master` at `f8f5ac21` and
this phase's EinAf (`f38d42ca`; the amendment's two conditions on `ad7742e6`), on AC power, the card holding 72 MiB
before each run, the desktop's.

**The plan** is [`plan.tsv`](plan.tsv) (committed `e8675d83` before the first generation; its amendment 1 committed
`ad7742e6` before its lines ran), run by [`run.sh`](run.sh). **The readings**: [`table.py`](table.py) (every run's
stop, thinking, program, judgement and comparisons, `--runs` a line a run), [`tally.py`](tally.py) (S2.2f.1's 68 cells,
judged in [`cells.tsv`](cells.tsv)), [`show.py`](show.py) (a text's step 1 under every condition, sentence by
sentence), [`solved.tsv`](solved.tsv) (what says a thinking solved, fixed with the plan), [`matches.py`](matches.py) and
[`solved_by_hand.tsv`](solved_by_hand.tsv) (the reading by hand).

## In one screen

- **Thinking left alone, instructed or scaffolded loops in every run, and writes no step 1**: 48 of 48, the thinking
  never closed, the stop on a loop ending it between its 391st and 4 738th token, cycles of 10 to 1 460 tokens. A thinking
  with a shape (the guide's questions, the scaffold's heading) loops as an unguided one does under greedy decoding
  ([L-M2.91](../../findings/thinking/L-M2.91-greedy-thinking-on-step-1-loops-before-it-closes-guided-or-not.md)).
- **Held to the grammar, the thinking closes on 31 of 32, and step 1 parses on 31.** Under the first guide the model
  copies the questions under the headings and answers none (569 tokens, the same text on all 16 items); under the
  second guide, whose questions are a numbered list, it writes an analysis of the questions' shape, 172 to 1 095
  tokens ([L-M2.92](../../findings/thinking/L-M2.92-held-to-the-grammar-the-model-copies-the-questions-the-guide-writes-under-a-heading.md)).
- **The budget alone writes the best step 1**: the thinking left alone and closed by the runtime at 2 048 tokens, 43
  of S2.2f.1's 68 cells right and 14 wrong, against thinking off's 31 and 24; most of the gain in the kinds (19 against
  8), the two denials and the order cells. It writes a step 1 on 11 of 16: two thinkings looped before the budget,
  and three step 1s derailed after a close in mid-sentence ([L-M2.93](../../findings/thinking/L-M2.93-a-thinking-closed-at-its-budget-writes-the-best-step-1-of-the-conditions.md)).
- **The guided analysis and its program part**: held to the grammar under the second guide, the step 1 holds 45 of the
  analysis's things and 50 the analysis never named, writes denials the analysis calls statements, and is right on 29
  cells, off's 31 ([L-M2.94](../../findings/thinking/L-M2.94-the-guided-analysis-and-the-step-1-written-after-it-part.md)).
- **A thinking on step 1's prompt plans the program; it seldom solves**: by hand, alone states the answer on 3 of 15
  readable items, instructed on 2, scaffolded and held on none; the pattern fixed with the plan over-reads (9, 8, 2) on
  the prompt's examples' numbers.

## The conditions, side by side

`python3 table.py` (with `EINAF` an einaf built from this phase's tree). *Ended / loop / budget*: how the generation
stopped. *Thinking closed*: by the model, or by the runtime at the budget. *Solved*: the plan's pattern; by hand, every
run the pattern names read, and the sample of twelve others (`solved_by_hand.tsv`). *Loads*: step 1's judgement at
root is not *invalid*. *Findings*: the contract's check at step 1. *In order*: the thinking's headings are the
questions', in order. *Six texts*: the facts and the sentences of the hand's step 1 the run's step 1 holds, names
folded.

<!-- output -->
```text
| condition | runs | ended / loop / budget | thinking closed | thinking tokens (median; max) | generated tokens | wall s | solved: the pattern; by hand (of readable) | step 1 parses | loads | findings | in order | six texts: facts as the hand's | six texts: sentences as the hand's |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| off | 16 | 16 / 0 / 0 | - | - | 3868 | 67 | - | 16 | 14 | 11 | - | 2 of 25 | 25 of 27 |
| alone | 16 | 0 / 16 / 0 | 0 of 16 | 3670; 6583 | 58840 | 936 | 9; 3 (of 15) | 0 | 0 | 0 | - | 0 of 25 | 0 of 27 |
| instructed | 16 | 0 / 16 / 0 | 0 of 16 | 2210; 4250 | 38075 | 622 | 8; 2 (of 15) | 0 | 0 | 0 | 0 of 16 | 0 of 25 | 0 of 27 |
| scaffolded | 16 | 0 / 16 / 0 | 0 of 16 | 1534; 10368 | 32790 | 540 | 2; 0 (of 15) | 0 | 0 | 0 | 8 of 16 | 0 of 25 | 0 of 27 |
| held | 16 | 14 / 2 / 0 | 16 of 16 | 569; 569 | 13857 | 228 | 0; 0 (of 15) | 16 | 13 | 67 | 16 of 16 | 4 of 25 | 24 of 27 |
| budget-alone | 16 | 9 / 7 / 0 | 14 of 16 | 2049; 2049 | 37217 | 602 | 7; 2 (of 15) | 11 | 11 | 48 | - | 6 of 25 | 25 of 27 |
| budget-scaffolded | 16 | 3 / 13 / 0 | 4 of 16 | 1534; 2049 | 25427 | 411 | 2; 0 (of 15) | 4 | 4 | 17 | 8 of 16 | 5 of 25 | 17 of 27 |
| held-guide2 | 16 | 12 / 4 / 0 | 15 of 16 | 218; 1095 | 9146 | 147 | 0; 0 (of 15) | 15 | 12 | 59 | 16 of 16 | 5 of 25 | 25 of 27 |
```

**Off is P2.2f's baseline to the byte**: today's step 1 with thinking off is S2.2f.3's `none` on all six texts, so its
68 cells are `none`'s. **Where the loops began**: alone between tokens 783 and 4 738 (median 3 060), periods 25 to 614;
instructed 812 to 3 966, periods 10 to 155; scaffolded 391 to 4 528, periods 12 to 1 460; every one inside the
thinking. Held's two loops (zebra, more) and held-guide2's four are in a section or the program, periods 21 to 54;
budget-alone's five after the close are in the program, three of them a period of 1 right after the close
(`(10000000…`). The amendment's rule chose **budget-scaffolded**: instructed and scaffolded both ended on 0 items, the
tie to the stronger.

## Step 1 on the 68 cells

S2.2f.1's cells, judged by its rules on every condition that wrote a step 1, after every run had ended
([`cells.tsv`](cells.tsv), each cell's verdicts with a note), `python3 tally.py`. Right / wrong / not carried; in
brackets the reading alone, where a fault of Ein's writing (`(n z 12)`) counts right. A text with no step 1 is *not
carried* on all its cells.

<!-- output -->
```text
| class | cells | off | held | budget-alone | budget-scaffolded | held-guide2 |
|---|---:|---|---|---|---|---|
| name | 2 | 2 / 0 / 0 | 0 / 2 / 0 | 0 / 2 / 0 | 0 / 2 / 0 | 0 / 2 / 0 |
| voice | 4 | 0 / 4 / 0 | 0 / 4 / 0 | 0 / 4 / 0 | 0 / 4 / 0 | 0 / 4 / 0 |
| negation | 2 | 0 / 2 / 0 | 0 / 2 / 0 | 2 / 0 / 0 | 0 / 0 / 2 | 2 / 0 / 0 |
| kind | 26 | 8 / 6 / 12 | 5 / 5 / 16 | 19 / 1 / 6 | 6 / 9 / 11 | 8 / 9 / 9 |
| number | 8 | 6 / 2 / 0 (7 / 1 / 0) | 5 / 2 / 1 (6 / 1 / 1) | 5 / 0 / 3 | 3 / 0 / 5 | 6 / 2 / 0 (7 / 1 / 0) |
| unstated | 1 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 0 / 0 / 1 | 1 / 0 / 0 |
| coreference | 5 | 3 / 1 / 1 | 4 / 0 / 1 | 3 / 1 / 1 | 2 / 2 / 1 | 3 / 1 / 1 |
| order | 13 | 7 / 6 / 0 | 10 / 3 / 0 (11 / 2 / 0) | 9 / 4 / 0 | 2 / 4 / 7 | 6 / 5 / 2 |
| question | 7 | 4 / 3 / 0 | 4 / 3 / 0 | 4 / 2 / 1 | 1 / 2 / 4 (2 / 1 / 4) | 3 / 3 / 1 |
| **all** | 68 | 31 / 24 / 13 (32 / 23 / 13) | 29 / 21 / 18 (31 / 19 / 18) | 43 / 14 / 11 | 14 / 23 / 31 (15 / 22 / 31) | 29 / 26 / 13 (30 / 25 / 13) |

| condition | cells of the texts it wrote | the condition | off | gained | lost |
|---|---:|---|---|---|---|
| held | 68 | 29 / 21 / 18 | 31 / 24 / 13 | 6: s4 z7 z19 z20 z29 z32 | 8: a2 m2 m4 z1 z2 z10 z18 z26 |
| budget-alone | 62 | 43 / 14 / 5 | 26 / 24 / 12 | 20: m3 s1 s4 s6 s8 t6 t7 z3 z4 z6 z7 z9 z13 z15 z16 z25 z28 z30 z32 z34 | 3: t2 z10 z26 |
| budget-scaffolded | 41 | 14 / 23 / 4 | 13 / 16 / 12 | 5: t5 t7 z4 z16 z34 | 4: t2 t4 z10 z26 |
| held-guide2 | 63 | 29 / 26 / 8 | 26 / 24 / 13 | 8: s1 s4 s6 s8 t7 z4 z16 z34 | 5: m2 t2 t4 z10 z26 |
```

What the cells show beside P2.2f's arms (its 29 to 34 right with an analysis in the prompt, the rules' 56):

- **No condition writes a passive in its voice** (0 of 4 everywhere, as every arm of P2.2f): held-guide2 declares
  `(relation drinks Drink House :why "a {?3} is drunk in a {?4}")`, the passive's reading under the active's name, and
  the Ukrainian becomes a drink.
- **The denials**: budget-alone and held-guide2 write both as stored negations; off and held as statements.
- **Multi-word names are split in every guided condition** (*Old Gold*, *Lucky Strike*: two arguments), which off had
  one name each; the facts then stand at a count no declaration has.
- **No condition places a person in a chair no sentence names** (s5 right where the seating was written).
- **Budget-alone writes a membership for nearly every name, with sound kinds** (14 of the Zebra puzzle's 17 kind
  cells), and is alone in writing twelve `(n (n z 1) 2)` and the middle house the third of five.

## The analysis against its own step 1, and against the hand's

`python3 table.py`'s last table: each part, both / the analysis alone / the other alone, summed. A thinking not of the
questions' shape reads as nothing (alone, instructed, budget-alone: every hand's part on the other side).

<!-- output -->
```text
| condition | against | runs | states | denies | things | memberships | relations | numbers | goal |
|---|---|---:|---|---|---|---|---|---|---|
| scaffolded | the hand's analysis | 6 | 21 / 10 / 4 | 0 / 0 / 2 | 35 / 29 / 18 | 17 / 39 / 22 | 5 / 24 / 15 | 5 / 4 / 1 | 1 / 8 / 6 |
| held | its own step 1 | 16 | 0 / 0 / 50 | 0 / 0 / 0 | 0 / 0 / 95 | 0 / 0 / 56 | 0 / 32 / 39 | 0 / 0 / 27 | 0 / 0 / 20 |
| budget-scaffolded | its own step 1 | 4 | 22 / 10 / 0 | 0 / 0 / 0 | 31 / 25 / 12 | 11 / 42 / 1 | 9 / 16 / 3 | 9 / 4 / 0 | 3 / 4 / 2 |
| budget-scaffolded | the hand's analysis | 6 | 21 / 10 / 4 | 0 / 0 / 2 | 35 / 29 / 18 | 17 / 39 / 22 | 5 / 24 / 15 | 5 / 4 / 1 | 1 / 8 / 6 |
| held-guide2 | its own step 1 | 15 | 26 / 8 / 21 | 0 / 0 / 2 | 45 / 53 / 50 | 28 / 36 / 14 | 21 / 12 / 12 | 29 / 2 / 1 | 16 / 0 / 3 |
| held-guide2 | the hand's analysis | 6 | 8 / 2 / 17 | 0 / 0 / 2 | 11 / 14 / 42 | 5 / 11 / 34 | 0 / 12 / 20 | 5 / 0 / 1 | 1 / 4 / 6 |
```

- **The guided analysis decides less than step 1 writes.** Held-guide2's step 1 writes 50 names its analysis never
  listed, and leaves 53 of the analysis's out (`He`, `5`, `Apples` listed as things; the program writes `Bob`, a
  numeral, `Apple`). Its denials are `states:` in the analysis (0 of 2), stored negations in the program (2 of 2).
- **Against the hand's analysis**, scaffolded's is the closest (35 things in both), and it never closes.

## Examples

**Alone, the Zebra puzzle** (`python3 table.py --thinking alone zebra`): it plans step 1 from the prompt's example,
*"Here, 'There are five houses.' implies 5 distinct houses. I should probably name them House1 …"*, and from its
2 586th token repeats a list of nationalities: *"'The Englishman' is a person. 'The Spaniard' is a person. …"*, until
the stop. **Scaffolded, the seating**: it copies the first question under the scaffold's heading, then answers it
right, *"3. "Cy does not sit in the first chair." -> denies"*, and loops on a chair's name: *"So the chairs are First,
Middle, Third. Wait, "Third" is not in the text."* **Held, youngest**: the thinking is the guide's questions word for
word, the backticks the grammar refuses dropped and each line cut at 200 characters; then a step 1 as off writes it.
**Held under the second guide, apples** (172 thinking tokens; `python3 table.py --thinking held-guide2 apples`):

```text
## Sentences
states: Bob has 5 apples.
states: He gave 2 to Alice.
asks: How many apples does Bob have?

## Things
Bob: "Bob"
Alice: "Alice"
He: "He"
Apples: "apples"
5: "5"
2: "2"
…
## Question
goal: (has Bob ?n Apples)
answer: Bob has {?n} apples.
```

and its step 1, `(has Bob (n z 5) Apple …)`, `(gave Bob (n z 2) Alice …)`, the query `(has Bob ?n Apple)`: *He* as
a thing of its own in the analysis and Bob in the program; no moment in either (the hand's Start and After).

## What root said

Every step 1 that loaded is **not decided** at root under `--no-search`, guided or not, from off's 31 right cells to
budget-alone's 43: a step 1 holds no theory, so root's judgement tells nothing of how well it reads its text
([E-136](../../evaluation/answer/E-136-at-step-1-root-is-not-decided-whatever-the-step-1-reads.md)). The eight step 1s
refused (off: more, boxes13; held: more, before, boxes12; held-guide2: more, boxes12, boxes13) are refused for one
reason: the answer query's goal names a relation step 1 does not declare, `gt`, `cmp-of`, `sum-of`, `need`, a
calculator's word it has not imported, or one it forgot.

## Defaults

1. **One greedy run a condition an item** (the phase's design question 5, Q-M2.27's default); no repeat, and a seed
   varies nothing.
2. **16 384 generated tokens with thinking on**, S2.2.2's budget with thinking on, against 12 288 off; a run is
   reported at its whole cost.
3. **The budget is 2 048 thinking tokens**, the least power of two at least twice the longest step-1 analysis by hand
   (the Zebra puzzle's, 783 of the model's tokens).
4. **The amendment's two conditions**: budget-scaffolded by the plan's rule; held-guide2 added on reading held's copied
   thinking, the second guide changing nothing but how the questions are written.
5. **Solved** read off every run by the plan's pattern, then by hand on every run it names and on the plan's sample of
   twelve (`random.Random(1)`); the hand's reading is the one reported.
6. **The 68 cells judged by a subagent of the stage's agent** by S2.2f.1's rules, after every run had ended, with
   S2.2f.3's notes as calibration; a kind added that the text does not give (`(instance Apple Good)`, the prompt's
   example's) wrong, as S2.2f.3 judged rules-start's; off is S2.2f.3's `none`, byte-identical.
7. **The comparison of an analysis with a program is mechanical**, names folded; a thinking not of the questions'
   shape reads as nothing.
