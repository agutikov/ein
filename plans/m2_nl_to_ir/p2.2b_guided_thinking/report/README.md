# P2.2b — the phase report, for the user's review

**What this is.** P2.2b, *guided thinking: the model decomposes, Ein solves*, ran its three stages, S2.2b.1 to S2.2b.3,
in one git worktree on 2026-11-29 and 30, on the user's order (*"after p2.2c,p2.2g,p2.2f complete - execute p2.2b and then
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

**What it found** (235 runs, every one greedy and a record):

| | |
|---|---|
| **a thinking nothing holds loops before it closes** (S2.2b.2) | thinking on step 1, left alone, instructed or scaffolded: 48 of 48 runs loop inside the thinking, no step 1 written; instructed and scaffolded thinkings do answer the questions in order, and loop on one decision (L-M2.91) |
| **a grammar closes it; the first guide is copied** (S2.2b.2) | held to the questions' sections, the thinking closes on 31 of 32; under the first guide it is the questions themselves, copied, the same 569 tokens on every item (L-M2.92); under the second, an analysis of the questions' shape, short and shallow, which its step 1 follows loosely (L-M2.94) |
| **the budget alone writes the best step 1** (S2.2b.2) | the thinking left alone and closed by the runtime at 2 048 tokens: 43 of S2.2f.1's 68 cells right against thinking off's 31, the kinds most (19 against 8), both denials, *they*; held to the grammar 29, P2.2f's analyses in the prompt 29 to 34, the rules over a parse 56 (L-M2.93) |
| **a better step 1 does not reach a better answer** (S2.2b.3) | that step 1 given to steps 2 and 3 off answers 1 of 11 (L-M2.97); the one shot thinking off answers 4 of 16, every way of thinking 1 or 0; no condition answers the Zebra puzzle |
| **held, steps 2 and 3 loop inside a section** (S2.2b.3) | their thinking closes on 5 of 20 calls: a bounded section has room for four repeats (L-M2.95) |
| **in one call the program follows its held thinking** (S2.2b.3) | it closes on 15 of 16, 46 of the forms it names are written, the mechanism it says is the kernel's on 15 of 15; its plans are the examples' shape and its answers no better (L-M2.96) |
| **the thinking seldom solves** | read by hand: left alone 3 of 15 readable items, instructed 2, scaffolded and held none: on step 1's prompt the thinking plans the program |

**The verdict is the user's**: [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md),
*where does guided thinking enter the formalizer and the arms?* Its default: **thinking off stays the formalizer's and
the arms', no arm of guided thinking is added; P2.6's *thinking before the program* measures the budget on step 1 and
held thinking in one call beside unguided thinking; P2.2d reads that steps 2 and 3, not step 1, are where the answer is
lost.**

## 2. The acceptance, item by item

From [the phase's README](../README.md#acceptance); each stage's own is in its record
([S2.2b.1](../s2.2b.1_questions_by_hand.md#record), [S2.2b.2](../s2.2b.2_step1_guided.md#record),
[S2.2b.3](../s2.2b.3_steps_and_verdict.md#record)).

| item | | where |
|---|---|---|
| The questions, the scaffold and the thinking's grammar exist, versioned, each step's part held by EinAf's tests with no model, and the analysis by hand of each of S2.2.1's texts accepted by them | **met**: the question files by their digests; 27 analyses by hand (the six texts' and the three examples', before each step), each determining its step in both directions and accepted by the joined grammar, from the heading and after the scaffold; llama.cpp's sampler reading 54 texts of 54 as EinAf does | `einaf/tests/thinking.rs`; [S2.2b.1's record](../s2.2b.1_questions_by_hand.md#record) |
| For step 1, on the Zebra text and the word problems, under each condition: ended or looped, its thinking's tokens, whether it solved, the analysis against the hand's, step 1's program against off; every run a record | **met**: 16 texts under 8 conditions, 128 runs; solved by the plan's pattern and by hand; the analysis against the hand's and against its own step 1; step 1 on S2.2f.1's 68 cells | [S2.2b.2's report](../step1/README.md) |
| For steps 2 and 3 and the one call, the same on the assembled program, its outcome among the seven and its answer, against S2.2.4's and S2.2.5's | **met**: 107 one shots, steps and one call, thinking off, held and budgeted, and the budgeted step 1 given; the structure the thinking named against the selection made | [S2.2b.3's report](../steps/README.md) |
| The verdict is the user's: a question in the phase's ledger, with its default and the runs it rests on | **met**: Q-M2.48 | [the question](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md) |
| What the phase finds of Ein is in the evaluation; of EinAf and the process, in its findings | **met**: E-135 to E-137; L-M2.90 to L-M2.97 | [§ 8](#8-what-the-phase-found) |
| EinAf's checks: its tests (no model, every committed record replayed), fmt, clippy; the link check and the release voice | **met** on the phase's last commit (§ 10) | |

## 3. Try it: commands, with their real outputs

From the repository's root; `einaf` is `einaf/target/release/einaf` (no feature is needed for any command here),
`ein` the gate profile's `ein.rs/target/gate/ein`; `P=plans/m2_nl_to_ir/p2.2b_guided_thinking`. Every output is the
file `make_report.sh` wrote, named beside it.

**A step's questions, its guide and its scaffold** (`out/s1-questions.out`, `s1-guide.out`, `s1-scaffold.out`):

<!-- output -->
```text
$ einaf thinking questions 1 | head -3
## Sentences
Which sentences state something, which deny something, and which ask? A line a sentence, in the text's order: `states:`, `denies:` (it says that something does not hold) or `asks:`, then the sentence word for word.
It decides: the statements, each sentence the `:source` of its facts, a denial's a stored negation; the answer query.
$ einaf thinking questions 1 --scaffold
I decide what the text is made of, question by question, and do not solve it: the answer is Ein's to find.

## Sentences
```

**An analysis by hand held to its step 1** (`out/s1-check-zebra-1.out`): both directions, nothing left over.

<!-- output -->
```text
$ einaf thinking check einaf/contract/zebra/thinking1.txt einaf/contract/zebra/step1.ein --step 1
shape: in order (9 sections, 3 answered none, 68 lines)
states       both  15  the analysis alone []  the part alone []
denies       both   0  the analysis alone []  the part alone []
things       both  30  the analysis alone []  the part alone []
memberships  both  30  the analysis alone []  the part alone []
relations    both   9  the analysis alone []  the part alone []
numbers      both   0  the analysis alone []  the part alone []
goal         both   2  the analysis alone []  the part alone []
```

**The joined grammar a held request carries, and an analysis by hand joined to its step accepted by it**
(`out/s1-grammar-youngest-1.out`, `out/s1-accept-youngest-1.out`):

<!-- output -->
```text
$ einaf grammar render 1 --text einaf/contract/youngest/text.txt --thinking | grep '^think-'
think-first ::= [^#\n\r<>|`]
think-char ::= [^\n\r<>|`]
think-line ::= think-first think-char{0,199} "\n"
think-body ::= think-line{1,40}
think-1 ::= "\n"? "## Sentences\n" think-body
…
$ einaf thinking joined einaf/contract/youngest --step 1 > y.txt
$ einaf grammar accept --grammar g.gbnf --root guided y.txt
y.txt: accepted
```

**llama.cpp's sampler against EinAf's acceptor**, the model's vocabulary loaded alone (`out/s1-llama.out`, from the
record `tools/llama_check.sh` wrote):

<!-- output -->
```text
$ python3 $P/report/llama_summary.py $P/runs/llama/llama.txt | head -1
54 of 54 read alike; 18 accepted by both, 36 refused by both
```

**A committed run of step 1 held to the grammar, replayed on any checkout** (`out/fixture-apples-held-guide2.out`):

<!-- output -->
```text
$ einaf steps run einaf/contract/apples/text.txt --id apples --answer-line word --through 1 --loop-stop --cut keep-forms \
    -T 60 --request-mode thinking-held --guide 2 --max-tokens 16384 \
    --replay einaf/tests/fixtures/steps/apples-held-guide2/calls.jsonl --out DIR
apples: steps mode, grammar on, whole
  through step 1
  step 1     6169 prompt tokens, 310 generated (end-of-turn), 5 forms; at root not decided; H from blind (0); 0 findings
  stopped: the run makes step 1 alone (through 1)
$ einaf thinking read DIR --hand einaf/contract/apples     # a JSON line: its shape, held to its own step 1 and to the hand's
{"closed":true,…,"shape":{"extra":[],"in_order":true,"lines":20,"missing":[],"none":3},"step":"1","stop":"end-of-turn","thinking_tokens":172,…}
```

**A recorded step 1 replayed, this host's records** (`out/s2-replay-budget-alone.out`; one a condition):

<!-- output -->
```text
$ einaf steps run einaf/contract/zebra/text.txt --id zebra --answer-line zebra --through 1 --loop-stop --cut keep-forms \
    -T 60 --request-mode thinking-alone --think-budget 2048 --max-tokens 16384 --replay $P/step1/runs/budget-alone/zebra/calls.jsonl --out DIR
zebra: steps mode, grammar on, whole
  through step 1
  step 1     4785 prompt tokens, 3330 generated (end-of-turn), 58 forms; at root not decided; H from blind (10059); 4 findings
  stopped: the run makes step 1 alone (through 1)
$ cmp DIR/step1.out.ein $P/step1/runs/budget-alone/zebra/step1.out.ein && echo 'step 1 as recorded'
step 1 as recorded
```

**A one shot replayed** (`out/s3-replay-steps-guided.out`, `.err`):

<!-- output -->
```text
$ einaf from-text einaf/contract/zebra/text.txt --id zebra --answer-line zebra --gold-answer 'Norwegian water|Japanese zebra' \
    --loop-stop -T 60 --request-mode thinking-held --guide 2 --max-tokens 16384 --replay $P/steps/runs/steps-guided/zebra/generations.jsonl
The statements contradict each other.
step 1     6320 prompt tokens, 1703 generated (loop, 27.8 s), 26 forms; stopped on a loop: 26 forms kept, 2 repeats dropped; at root not decided; H from blind (4638); 7 findings
step 2     13306 prompt tokens, 1811 generated (end-of-turn, 31.9 s), 66 forms
step 3     14614 prompt tokens, 413 generated (loop, 7.6 s), 0 forms; stopped on a loop: 0 forms kept, 0 repeats dropped
stopped: step 3's output does not parse, or is empty
the program: H from obligations (194); 4 findings of the check
  --no-search: inconsistent (root is dead, so every node is), 0.0 s
  --single: inconsistent (Contradiction: R is empty and every node is dead), 0.0 s
the answer: inconsistent (from einaf)
against the gold answer "Norwegian water|Japanese zebra": wrong (the fixed text "The statements contradict each other." against values)
```

**The tables** (`out/s2-table.out`, `out/s2-tally.out`, `out/s3-table.out`): `python3 $P/step1/table.py`,
`python3 $P/step1/tally.py`, `python3 $P/steps/table.py`, printed in § 5.

## 4. Examples, worked

### 4.1 S2.2b.1: the Zebra puzzle's analysis by hand, before step 1

`einaf/contract/zebra/thinking1.txt`, in part: each thing the name step 1 spells, its words beside it; which words are
one thing is the decision a membership's `:source` cannot hold (E-135).

```text
## Things
First: "five houses", "the first house"
…
Old_Gold: "The Old Gold smoker"
Chesterfields: "The man who smokes Chesterfields"
Fox: "the man with the fox"
Horse: "the house where the horse is kept"
## Kinds
House: First, Second, Middle, Fourth, Fifth
Color: Red, Green, Ivory, Yellow, Blue
…
## Relations
lives-in Man House: "lives in"
is-drunk-in Drink House: "is drunk in"
…
## Question
goal: (and (drinks ?who_water Water) (owns ?who_zebra Zebra))
answer: The {?who_water} drinks water. The {?who_zebra} owns the zebra.
```

### 4.2 S2.2b.2: one text, the seating, under the thinking's conditions

**Scaffolded** (`python3 $P/step1/table.py --thinking scaffolded seating`): the thinking answers the first question
right, then loops on a chair's name, and no step 1 is written.

```text
## Sentences
…
1. "Ann, Bob and Cy sit in a row of three chairs." -> states
2. "Ann sits next to Bob." -> states
3. "Cy does not sit in the first chair." -> denies
4. "Bob does not sit in the middle chair." -> denies
5. "Who sits in the first chair?" -> asks
…
So the chairs are First, Middle, Third.
Wait, "Third" is not in the text.
The text says "first chair", "middle chair".
…
```

**Held under the first guide** (any item): the guide's questions, copied under each heading, the same 569 tokens.
**Held under the second guide** (`--thinking held-guide2 seating`, 244 tokens): an analysis, the denials called
`states:`, `sit-in-first-chair` a relation of its own; its step 1 then writes both denials as stored negations, `(not
(sit-in-first-chair Cy First))`, and places no person in a chair no sentence names. **Budgeted** (the thinking left
alone, closed at 2 048): `(sits-next-to Ann Bob)`, `(not (sits-in-first-chair Cy))`, the people persons and the chairs
chairs: the denials and the kinds right.

### 4.3 S2.2b.2: when the budget closes a thinking in mid-sentence

`unused`, the thinking left alone, closed by the runtime at its 2 048th token, `…Is it possible the text implies \``;
the program the step then writes, under its grammar:

```text
(No wait I am thinking in the thought block now I need to output the final response in the thought block first then …
```

### 4.4 S2.2b.3: the Zebra puzzle's step 2, held to the grammar

`python3 $P/steps/table.py --thinking steps-guided zebra 2`: the thinking names the structure the hand's step 2
selects, and the step writes what its `## Selections` lines say (the row's direction reversed); step 3's thinking then
loops, and the program of steps 1 and 2 is *inconsistent*:

```text
## Groups
The houses: each holds one person, one drink, one color, one animal, one smoker, one house.
…
## One to one
Person House: one-to-one.
…
## Selections
(import std.slots :symbols (slot-partition slot-spatial)): the houses as slots
(includes lives-in same-house): lives-in is at one house
…
(slot-partition same-house instance type Attribute House): the houses, each one of every kind
(slot-spatial same-house is-immediately-to-the-right-of instance House): the row
```

### 4.5 S2.2b.3: the one call's held thinking, youngest

`python3 $P/steps/table.py --thinking whole-guided youngest whole`: eighteen sections in 356 tokens; the order named as
a ranking, the youngest a missing property with no theory in the library (E-137), reached for through the calculator;
the age example's numerals copied into a text that has none. Its program's mechanism is `(solve :no-search)` as said;
its answer *The statements do not determine the answer.*

```text
## Quantities
(n z 12): "12 years"
(n z 5): "5 years"
asks: difference
…
## Orders
is-older-than: the persons, Ann to Cy: ranking
(is-older-than Ann Bob)
(is-older-than Bob Cy)
…
## Dependencies
the youngest: the oldest, the youngest, the calculator's comparison, cmp and cmp-of; missing: the youngest is the one who is not older than the other
…
## Mechanism
no-search
```

**Pictures**: `ein render program` of the one shots' programs, `out/svg/` (`steps-guided-zebra.svg`,
`whole-guided-youngest.svg`), written by `make_report.sh`.

## 5. The numbers

**S2.2b.2, step 1, 128 runs** (`python3 $P/step1/table.py`; the stage's report has every column):

| condition | ended / loop | thinking closed | thinking tokens, median | step 1 parses | loads | solved, by hand | 68 cells right / wrong / not |
|---|---|---|---:|---:|---:|---|---|
| off | 16 / 0 | — | — | 16 | 14 | — | 31 / 24 / 13 |
| alone | 0 / 16 | 0 | 3 670 | 0 | 0 | 3 of 15 | — |
| instructed | 0 / 16 | 0 | 2 210 | 0 | 0 | 2 of 15 | — |
| scaffolded | 0 / 16 | 0 | 1 534 | 0 | 0 | 0 of 15 | — |
| held | 14 / 2 | 16 | 569 | 16 | 13 | 0 of 15 | 29 / 21 / 18 |
| budget-alone | 9 / 7 | 14 | 2 049 | 11 | 11 | 2 of 15 | **43 / 14 / 11** |
| budget-scaffolded | 3 / 13 | 4 | 1 534 | 4 | 4 | 0 of 15 | 14 / 23 / 31 |
| held-guide2 | 12 / 4 | 15 | 218 | 15 | 12 | 0 of 15 | 29 / 26 / 13 |

**S2.2b.3, the one shot, 107 runs** (`python3 $P/steps/table.py`):

| condition | runs | every step parsed | thinking tokens | generated tokens | right (with a value) | wrong | no answer |
|---|---:|---:|---:|---:|---|---:|---:|
| steps-off | 16 | 15 | 0 | 17 583 | **4 (1)** | 8 | 4 |
| steps-guided | 16 | 0 | 11 124 | 17 019 | 1 (0) | 3 | 12 |
| steps-budget | 16 | 5 | 73 038 | 89 176 | 1 (0) | 3 | 12 |
| step1-budget | 11 | 9 | 0 | 17 633 | 1 (0) | 8 | 2 |
| whole-off | 16 | 16 | 0 | 9 584 | 1 (0) | 9 | 6 |
| whole-guided | 16 | 15 | 6 621 | 15 512 | 1 (0) | 10 | 5 |
| whole-budget | 16 | 10 | 31 331 | 39 187 | 0 (0) | 8 | 8 |

**The whole cost**: 219 220 generated tokens in S2.2b.2, 205 694 in S2.2b.3; the model's generation time 3 553 s and 3 466 s.

## 6. The defaults taken, for the user to correct

Each stage's are in its record: [S2.2b.1](../s2.2b.1_questions_by_hand.md#defaults) (9),
[S2.2b.2](../step1/README.md#defaults) (7), [S2.2b.3](../steps/README.md#defaults) (6). The ones that most shape what
is read here:

- **Greedy decoding, one run a condition an item** (Q-M2.27's default): every loop is greedy decoding's; the model's
  own sampler was not run.
- **The stop on a loop on every request** (Q-M2.60's default), so a loop costs its onset and four periods.
- **Every condition with thinking on is given 16 384 generated tokens**, thinking off 12 288; **the budget is 2 048
  thinking tokens**, twice the Zebra puzzle's analysis by hand rounded up to a power of two.
- **The questions dealt to the steps as the table deals them**, but denials and moments asked of step 1 (L-M2.90);
  step 2's second call asked step 3's.
- **The four ways cumulative**; the guide shows the three examples' thinking by hand; **the bounds** 40 lines, 200
  characters a section; the grammar of a held request begun after the scaffold's heading.
- **Two amendments of the step-1 plan** (budget-scaffolded by its rule; held-guide2 on reading held's copied thinking)
  and **two of the one shot's** (the budget beside the held way; the budgeted step 1 given), each before its lines.
- **The cells judged by a subagent** by S2.2f.1's rules, `(instance Apple Good)` (the example's kind) wrong; off is
  S2.2f.3's `none`, byte-identical; **solved** read by hand on every run the pattern names and on a sample of twelve.
- **T2.2b.3.2, the analysis handed on, not run**: the loop of steps 2 and 3 stops them before any hand-off can.

## 7. Questions for the user

- **New: [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md),
  the phase's verdict**: is guided thinking the formalizer's default, does it enter the arms, does P2.6 measure it?
  Default: thinking off stays the formalizer's and the arms'; P2.6's *thinking before the program* measures the budget
  on step 1 and held thinking in one call beside unguided thinking; P2.2d reads L-M2.93, L-M2.95 and L-M2.97.
- **The milestone's, each with the default this phase ran under**:
  [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md)
  (greedy thinking): every thinking nothing holds loops under greedy decoding, guided or not (L-M2.91); only a grammar
  or a budget closes it; whether the model's own sampler closes it is unmeasured.
  [Q-M2.60](../../open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md) (the stop on a
  loop by default): it ended 132 of the phase's calls at their loop. [Q-M2.31](../../open_questions/model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md)
  (no bound on comment lines): unchanged. [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md)
  (the Zebra text as ruled): no condition of the phase reaches its answer. [Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md)
  (step 1 stays the model's): the best thinking's step 1 (43 of 68 cells) is below the rules' (56), and neither reaches
  the answer. [Q-M2.36](../../open_questions/formalizer/Q-M2.36-how-are-the-three-steps-cut.md) (the cut that stands):
  the questions follow it.

## 8. What the phase found

The ledgers: [findings](../findings/README.md), [open questions](../open_questions/README.md),
[evaluation](../evaluation/README.md).

| id | what | owner |
|---|---|---|
| [L-M2.90](../../findings/thinking/L-M2.90-the-questions-written-to-the-table-missed-two-decisions-of-step-1.md) | the questions written to the table missed denials and moments, and two ask nothing step 1 writes | P2.2b; P2.2d |
| [L-M2.91](../../findings/thinking/L-M2.91-greedy-thinking-on-step-1-loops-before-it-closes-guided-or-not.md) | greedy thinking on step 1 loops before it closes, guided or not: 48 of 48 | Q-M2.27, Q-M2.48 |
| [L-M2.92](../../findings/thinking/L-M2.92-held-to-the-grammar-the-model-copies-the-questions-the-guide-writes-under-a-heading.md) | held to the grammar, the model copies the question the guide writes under a heading | P2.2b, Q-M2.48 |
| [L-M2.93](../../findings/thinking/L-M2.93-a-thinking-closed-at-its-budget-writes-the-best-step-1-of-the-conditions.md) | a thinking closed at its budget writes the best step 1, and derails where the close cuts a sentence | Q-M2.48, S2.2b.3 |
| [L-M2.94](../../findings/thinking/L-M2.94-the-guided-analysis-and-the-step-1-written-after-it-part.md) | the guided analysis and the step 1 written after it part | Q-M2.48 |
| [L-M2.95](../../findings/thinking/L-M2.95-a-bounded-section-has-room-to-loop-and-steps-2-and-3-loop-there.md) | a bounded section has room to loop, and steps 2 and 3 loop there | Q-M2.48 |
| [L-M2.96](../../findings/thinking/L-M2.96-the-one-calls-held-thinking-plans-its-program-in-the-examples-shape.md) | the one call's held thinking plans its program, in the examples' shape, and answers no better | Q-M2.48 |
| [L-M2.97](../../findings/thinking/L-M2.97-a-better-step-1-does-not-reach-a-better-answer.md) | a better step 1 does not reach a better answer | P2.2d, Q-M2.48 |
| [E-135](../../evaluation/natural-language/E-135-a-name-holds-no-words-of-the-text-that-name-its-thing.md) | a name holds no words of the text that name its thing (gap) | the next iteration |
| [E-136](../../evaluation/answer/E-136-at-step-1-root-is-not-decided-whatever-the-step-1-reads.md) | at step 1, root is *not decided* whatever the step 1 reads (weakness) | the next iteration |
| [E-137](../../evaluation/library/E-137-the-library-has-no-theory-of-a-least-or-a-greatest-element.md) | the library has no theory of a least or a greatest element (gap) | the next iteration |
| [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md) | where does guided thinking enter the formalizer and the arms? the verdict | the user |

**Met again, and filed before**: a dead root's core costs the Zebra puzzle's one shot its `--no-search` (72 s against
`--single`'s 0.08 s, the clock 60 s; E-113, E-126); a root with no fixpoint stopped by `--max-steps` (E-45). **No wrong
answer of Ein.**

## 9. What goes where

- **At the phase's close** (the user's word), what is open moves to the milestone's folders of the same names: the
  eight findings to `findings/thinking/`, the three entries to the evaluation's topics, Q-M2.48 to
  `open_questions/model/`.
- **The milestone's findings this phase owned**, and what it says of each, for the close to record: L-M2.7 (a lazy
  grammar fed from its trigger's group): the held grammar begins at the first token, the others at `</think>` as
  before; L-M2.16 (with thinking off the model thinks in comment lines): with thinking on it thinks in the thinking,
  and loops there (L-M2.91); L-M2.18 (polarity and kind go wrong in silence): the budgeted step 1 and held-guide2's
  write both denials as negations, and the budget's kinds are 19 of 26 right (off 8); L-M2.36 (the model's own AMR is a
  poor analysis): its guided analysis is shallow too (11 of the hand's 53 things); L-M2.51 (a heading that counts up):
  no such loop met, the held sections' headings fixed; L-M2.54 (a bound of three comment lines): not measured here.
- **P2.2d** reads L-M2.93, L-M2.95 and L-M2.97, and the questions as a checklist of step 1's decisions (L-M2.90);
  **S2.5.2** the arms (thinking off, the default); **P2.6** the two values of *thinking before the program* Q-M2.48's
  default names.
- **EinAf keeps what the phase built**: the request modes, `--think-budget`, `--guide`, the thinking's grammar,
  `einaf thinking`, [the page](../../../../docs/einaf/14-thinking.md), the two committed records the gate replays.

## 10. Housekeeping, disclosures

- **A scratch `CARGO_HOME`**: EinAf with `--features cuda` needs `bindgen` 0.72.1, which `~/.cargo` does not hold; the
  phase reused the copy of `~/.cargo/registry` and `~/.cargo/git` an earlier stage of this session had made in the
  session's scratchpad, **offline**, and fetched nothing. Nothing under `~/.cargo` was written. The analysis commands
  ran from a build of EinAf (no feature) into a second target directory in the scratchpad, so that the binary the runs
  used was never rebuilt under them.
- **The host went on its battery** (22 %, discharging at 60 W) after S2.2b.2's first two runs; the runner was stopped
  at once (one run, off/seating, was cut and made again from its start), and every run since waits for AC power before
  it starts (`8fd5126b`). Every recorded run ran on AC power.
- **The coordinator's gates ran beside the phase**: before the first generation (a nightly, waited for), and three
  twice during S2.2b.3 (21:51 to 22:22, and 22:23 to 23:56, a gate then a nightly); the runner waited each time, so
  no run of the model shared the host with a gate.
- **The watchdog** (`tools/watchdog.sh`, an einaf of this worktree past 12 GB killed) ran beside every run: **it
  killed none** (both `runs/watchdog.log` empty).
- **The GPU**: the card held 72 MiB, the desktop's, before every run (`runs/log.tsv`).
- **A subagent** of the phase's agent judged the 68 cells (S2.2b.2), by S2.2f.1's rules, with S2.2f.3's notes; its file
  is `step1/cells.tsv`, checked against the programs on a sample by the agent.
- **The checks**, on the phase's last commit, after `git merge master` (P2.2g's S2.2g.4 and its close): `cargo test
  --manifest-path einaf/Cargo.toml --profile gate`, **173 passed, none failed, 1 ignored** (a timing check), every
  committed record of the model replayed, this phase's two among them; `cargo fmt --check` and `cargo clippy --profile
  gate --all-targets -- -D warnings` clean; `utils/doc_audit.py --links --check --tracked` and
  `utils/check_release_voice.py` clean. `./run_tests.sh` is the coordinator's.
- **Master records the user's** *"close p2.2b and p2.2g when complete"* (P2.2g's close, `ac3298cb`); this phase was
  briefed to stop at its report and leave its close to the user's word, and does not close itself.
- **Nothing of Ein changed.** EinAf changed in `f38d42ca` (S2.2b.1), `ad7742e6` (the second guide, `einaf thinking
  programs`) and `5baaedf9` (two recorded runs the gate replays). **Ids taken**: L-M2.90 to L-M2.97, E-135 to E-137,
  Q-M2.48, from the blocks the coordinator gave; the milestone's next free: L-M2.98, E-138, Q-M2.49.
