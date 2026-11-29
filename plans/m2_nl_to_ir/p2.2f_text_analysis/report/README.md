# P2.2f — the phase report, for the user's review

**What this is.** P2.2f, *the text analysed by trained networks before it is formalized: AMR first*, ran its seven
stages, S2.2f.1 to S2.2f.4 with S2.2f.2a, S2.2f.2b and S2.2f.2c added on the user's word, each in a subagent in a git
worktree of its own, and **stops here for the user's review. It is not closed**: closing it is the user's word. This
page is what to review: what the phase built and found, the verdict arm by arm, the acceptance item by item, commands
to run with their real outputs, worked examples, the pictures, the numbers, the defaults, the questions left, and
what the phase found.

**The user's words that ran it**: *"Ok, add new phase for investigation of this approach, especially AMR"* and
*"start p2.2f in worktree"* (2026-11-27, S2.2f.1 and S2.2f.2); *"track D - run one stage"* (S2.2f.2a); the review of
S2.2f.2a's step 1, *"1 - yes, write points into p2.2f next stage, plan one or more several stages for improvement of
einaf/rules. 2 - yes"* and *"3 - yes"* (S2.2f.2b, S2.2f.2c, 2026-11-29); *"Ok, let's go ahead with p2.2c, p2.2g,
p2.2f"* (2026-11-29: S2.2f.3, then S2.2f.4, which ends with this report).

**How to see it again.** Everything under [`out/`](out/) is written by [`make_report.sh`](make_report.sh) **with no
model, no parser and no GPU**: what the model wrote is replayed from S2.2f.3's records, the parsers' analyses are the
committed recorded files, every program goes through the kernel again.

```sh
EINAF=einaf/target/release/einaf EIN=ein.rs/target/gate/ein sh plans/m2_nl_to_ir/p2.2f_text_analysis/report/make_report.sh
```

`out/INDEX.tsv` lists every command with its exit code and seconds; `out/NAME.out` is a command's stdout,
`out/NAME.err` its stderr; `out/svg/` the pictures. **Nothing under `out/` is committed** (the user's rule: what a
script writes again). **Two kinds of input**: what is committed runs on any checkout (the recorded analyses
`einaf/tests/fixtures/analysis/`, the rules, the theories, the stages' scripts and tables); what this host alone holds
is what the model wrote in S2.2f.3 (`arms/runs/`, 20 MB) and the parsers' raw outputs (`check/runs/` of the main
checkout, `arms/runs/nlp/`), which git ignores as the user ruled; a command that reads them is skipped on a host
without them, and `out/SKIPPED.txt` says which.

**Contents**: [1 In one screen](#1-in-one-screen) · [2 The verdict](#2-the-verdict-arm-by-arm) ·
[3 The acceptance](#3-the-acceptance-item-by-item) · [4 Try it](#4-try-it-commands-with-their-real-outputs) ·
[5 Examples, worked](#5-examples-worked) · [6 Pictures](#6-pictures) · [7 Defaults](#7-the-defaults-taken-for-the-user-to-correct) ·
[8 Questions](#8-questions-for-the-user) · [9 What the phase found](#9-what-the-phase-found) ·
[10 What is left, and where it goes](#10-what-is-left-and-where-it-goes) · [11 Housekeeping](#11-housekeeping-disclosures)

---

## 1. In one screen

**What the phase built** (EinAf only, and the phase's tools; nothing of Ein changed):

- **An environment for trained parsers on this host** (S2.2f.1, `tools/setup.sh`): three AMR parsers (SPRING, XFM,
  IBM's), Stanza and spaCy, a coreference resolver, word senses; two Pythons, every cache under `build/nlp/`, nothing
  under `~`; each tool alone on the card, 2.1 to 4.0 GB or the CPU. `tools/more_texts.sh` parses a new text.
- **The analysis written for the formalizer** (S2.2f.2): a recorded file a text, `einaf-analysis/1`, read by EinAf
  with no Python; given to step 1 as PENMAN, a node a line, or Ein facts the kernel loads (`--analysis`).
- **Step 1 read off a parse by Ein rules, with no model** (S2.2f.2a to S2.2f.2c): rules that name only the parse's
  closed vocabulary (AMR's roles, spaCy's label sets), held to it by a check; one fact a sentence, a described noun
  phrase a nested term (`(live_in (the man (smoke Chesterfields)) (the house (next_to …)))`); completed by a theory
  written once by hand, the Zebra puzzle's published answer (`einaf rules run … --theory`).
- **Step 1 given, three new ways** (S2.2f.3, `dbfa9d50`): `--through 1` (step 1 alone), `--start PROGRAM` (a step-1
  program shown as step 1's start) and `--step1 PROGRAM` (taken as step 1, no call); and **the model's own analysis**,
  `einaf analysis model`, each sentence's AMR asked of `qwen3.5:4b` under a grammar of PENMAN.

**What it found**:

| | |
|---|---|
| **the parsers read the texts right** (S2.2f.1) | 50 to 56 of the check's 68 cells, against the model's step 1's 43 at best: numbers in their facts, negations, passives' roles, *next to* in order; wrong on the brands (*Parliaments* a legislature, *Old Gold* gold) and blind to coreference across sentences |
| **an analysis in step 1's prompt does not help** (S2.2f.3) | SPRING's AMR as text 32 / 25, as facts 30 / 28, with spaCy's entities 29 / 30, IBM's 34 / 23, against 31 / 24 with none; **no arm writes a passive in its voice** though SPRING's graphs have all four right; placements no sentence states, denials beside a graph that says `:polarity -` |
| **the model cannot write the analysis** (S2.2f.3) | its own AMR is right on 22 of the 68 cells (SPRING 55); it writes the prompt's paragraph as a graph on 7 of 34 sentences; step 1 given it moves as many cells as a parser's (34 / 21) |
| **the rules carry what the parse read** (S2.2f.2a to S2.2f.2c) | step 1 by rules, no model: 56 of 68 cells (58 on the reading), 34 of 34 sentences over spaCy; completed by a theory written by hand, the Zebra puzzle's answer as R's one state |
| **…on the texts they were written on** (S2.2f.3) | on ten word problems they were not: every program loads, 15 of 24 statements carried; a sentence of two clauses, a conjunct's number, an indirect object fail |
| **the model shown the rules' step 1 copies it** (S2.2f.3) | 54 / 5 against the rules' 56 / 3 |
| **the one shot does not get better** (S2.2f.3) | no arm answers the Zebra puzzle; on S2.2.4's sixteen texts every arm is right on 2 to 4, one with a value at most; **given the rules' step 1, steps 2 and 3 write no theory**: declarations and a loop |
| **two bounds of the kernel do not hold** (E-134) | a description of a program with blind H of 1 377 candidates grows by 100 to 200 MB a second under the facts budget, and EinAf's 60 s clock did not end it; one one shot reached 26 GB of the host's 32 and was killed |

**The verdict** (S2.2f.4): **feasible as a reader of the text by rules over a parse, not as a hint in the model's
prompt**; what limits the answer now is steps 2 and 3, the theory the model does not write.

**What waits for the user**: closing the phase; [Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md)
(is step 1 the rules' from here on?); the open questions of the rules' design (Q-M2.52, Q-M2.55 to Q-M2.59); E-133,
E-134, E-141, E-148 of the evaluation (§ 8).

## 2. The verdict, arm by arm

From [S2.2f.4's record](../s2.2f.4_verdict.md#record), where the tables by tool and by arm are whole, with their costs.

| arm | step 1, S2.2f.1's 68 cells (right / wrong / not) | one shot, sixteen texts: right (with a value) | step 1's prompt, the Zebra puzzle | feasible |
|---|---|---|---|---|
| none, the baseline (S2.2.4's step 1, cell for cell) | 31 / 24 / 13 | 2 (0) | 4 787 tokens | — |
| SPRING's AMR as text | 32 / 25 / 11 | — | 6 252 | **no** |
| SPRING's AMR as Ein facts | 30 / 28 / 10 | — | 10 746 | **no** |
| SPRING's AMR and spaCy's entities | 29 / 30 / 9 | — | 6 430 | **no** |
| IBM's AMR as text | 34 / 23 / 11 | 2 (1) | 6 233 | **no** |
| the model's own AMR | 34 / 21 / 13 | 4 (1) | 6 544 | **no** |
| the rules' step 1 as the model's start | 54 / 5 / 9 | 2 (0) of 15 | 6 008 | the rules', copied |
| **the rules' step 1, no model** | **56 / 3 / 9** (58 reading) | 4 (1) | — | **step 1 yes** (on the texts covered); the answer no |

## 3. The acceptance, item by item

From [the phase's README](../README.md#acceptance); each stage's own is in its record.

| item | | where |
|---|---|---|
| S2.2f.1's table, for each text and failure class, what each tool reads right against the hand's step 1 and the model's; each tool's install, version and peak GPU memory | **met** | [`check/README.md`](../check/README.md), [S2.2f.1's record](../s2.2f.1_the_check.md#record) |
| Where a tool passed: the analysis written as text and as Ein facts, the facts loading under `ein solve --no-search`, EinAf's tests replaying the recorded analyses with no Python and no GPU | **met** | [S2.2f.2's record](../s2.2f.2_the_analysis_written.md#record), `einaf/tests/analysis.rs` |
| S2.2f.2a's rules, over AMR and over spaCy's parse, each held to its closed vocabulary by a check, a step-1 program for each of the six texts, read against the hand's on the failure classes | **met**, and S2.2f.2b and S2.2f.2c after them | [S2.2f.2a](../s2.2f.2a_parses_to_step1_by_rules.md#record), [S2.2f.2b](../s2.2f.2b_one_fact_a_sentence.md#record), [S2.2f.2c](../s2.2f.2c_the_rules_step_1_to_the_answer.md#record) |
| S2.2f.3's arms run on the six texts, every run recorded, each read on the failure classes; the Zebra puzzle one shot under the best arm, its answer and its outcome | **met**: seven arms, 42 runs, 68 cells each; the one shot under the best arm and four others, and the sixteen texts under five | [S2.2f.3's record](../s2.2f.3_step1_with_the_analysis.md#record) |
| The verdict, arm by arm; what S2.6.4 measures; what Ein showed of itself, in the evaluation | **met** | [S2.2f.4's record](../s2.2f.4_verdict.md#record); E-133, E-134 |
| The gate green on the phase's last commit that changes EinAf; a stage that changes no code gets the link check | **EinAf's step met** on `dbfa9d50` (163 passed, 1 ignored), fmt and clippy clean, the link check and the release voice clean; `./run_tests.sh` is the coordinator's, after the merge | [S2.2f.3's tests](../s2.2f.3_step1_with_the_analysis.md#tests) |

## 4. Try it: commands, with their real outputs

From the repository's root; `einaf` is `einaf/target/release/einaf` (no feature is needed for any command here),
`ein` the gate profile's `ein.rs/target/gate/ein`; `A=plans/m2_nl_to_ir/p2.2f_text_analysis/arms`, `R=$A/runs`
(this host's records). Every output is the file `make_report.sh` wrote, linked beside it.

**The check's counts** (S2.2f.1, [out](out/s1-tally.out)):

<!-- output -->
```text
$ python3 plans/m2_nl_to_ir/p2.2f_text_analysis/check/tally.py | grep -E '^\| (class|\*\*all)'
| class | cells | M1 | M1 reading | M2 | M2 reading | xfm | spring | ibm | stanza | spacy | coref | wsd |
| **all** | 68 | 41 / 22 / 5 | 43 / 20 / 5 | 27 / 23 / 11 (7 n/a) | 28 / 22 / 11 (7 n/a) | 53 / 7 / 8 | 55 / 7 / 6 | 50 / 12 / 6 | 54 / 6 / 8 | 56 / 3 / 9 | 4 / 0 / 64 | 8 / 9 / 51 |
```

**The analysis as facts, loaded** (S2.2f.2, [out](out/s2-facts.out)):

<!-- output -->
```text
$ einaf analysis show einaf/tests/fixtures/analysis/zebra.json --form facts > z.ein && ein solve --no-search z.ein | sed -n '3,9p'
  asked             root alone — --no-search: root's fixpoint, and R is not searched
  ∅                 in R — root is alive and owes nothing
  R                 not searched — --no-search builds no node past root: a bare `ein solve FILE` describes R
  lattice           monotone (the static check) — R is convex: no hole
  universe          no candidate: the program states :no-search
  route             none — --no-search: root's node, and no node past it
  work              1 saturation · 0 facts beyond root
```

**The rules' step 1 and its completion by a theory written by hand** (S2.2f.2b, S2.2f.2c; [out](out/s2b-zebra-spacy.out),
[out](out/s2c-zebra.out)):

<!-- output -->
```text
$ einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy --out DIR > /dev/null; sed -n '/statements ──/,/answer query ──/p' DIR/step1.ein
(be five house :source "There are five houses.")
(live_in Englishman red_house :source "The Englishman lives in the red house.")
(own Spaniard (the dog) :source "The Spaniard owns the dog.")
(be_drunk_in (the coffee) green_house :source "Coffee is drunk in the green house.")
…
(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))) :source "The man who smokes Chesterfields lives in the house next to the man with the fox.")
…
$ T=einaf/tests/fixtures/theories; einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy --theory $T/zebra.ein --theory $T/zebra.spacy.ein --out DIR | tail -5
  the theory       145 forms after the step-1 program, none of its facts edited: einaf/tests/fixtures/theories/zebra.ein, einaf/tests/fixtures/theories/zebra.spacy.ein
  it brings        count 5, descriptions 19, kinds 37, names 4, row 4, theory 66, verbs 10
  the whole        monotone; describe: one, 1 state, 353 saturations
  the answer       class 1 of 1, 1 state: ?x16 = Norwegian · ?x17 = Japanese
                   “Who drinks water? Norwegian. Who owns the zebra? Japanese.”
```

**The model's own analysis, replayed** (S2.2f.3, this host's record; [out](out/s3-model-amr.out),
[out](out/s3-model-amr-same.out)):

<!-- output -->
```text
$ einaf analysis model einaf/tests/fixtures/analysis/zebra.json --out OUT.json --calls C.jsonl --replay $R/model-amr/zebra.calls.jsonl
sentence  1: 22 tokens (end-of-turn), 2 nodes
sentence  2: 66 tokens (end-of-turn), 7 nodes
sentence  3: 42 tokens (end-of-turn), 4 nodes
…
$ cmp OUT.json $R/model-amr/zebra.json && echo 'the replay writes the recorded analysis, byte for byte'
the replay writes the recorded analysis, byte for byte
```

**Step 1 under an arm, replayed** (each of the seven, [out](out/s3-step1-rules-start.out)), and **the table**
([out](out/s3-tally.out)):

<!-- output -->
```text
$ einaf steps run einaf/contract/zebra/text.txt --id zebra --answer-line zebra --through 1 --loop-stop --cut keep-forms \
    --start $R/rules/zebra/start.ein --replay $R/step1/rules-start/zebra/calls.jsonl --out DIR
zebra: steps mode, grammar on, whole
  step 1 given the program …/runs/rules/zebra/start.ein (sha256:4f7586e4…) as its start, shown after the text
  through step 1
  step 1     6008 prompt tokens, 1076 generated (end-of-turn), 51 forms; at root not decided; H from blind (12522); 0 findings
  stopped: the run makes step 1 alone (through 1)
$ cmp DIR/step1.out.ein $R/step1/rules-start/zebra/step1.out.ein && echo 'step 1 as recorded'
step 1 as recorded
$ python3 $A/tally.py | grep '\*\*all'
| **all** | 68 | 41 / 22 / 5 | 27 / 23 / 11 (7 n/a) | 43 / 20 / 5 | 31 / 24 / 13 | 32 / 25 / 11 | 30 / 28 / 10 | 29 / 30 / 9 | 34 / 23 / 11 | 34 / 21 / 13 | 54 / 5 / 9 | 55 / 7 / 6 | 56 / 3 / 9 | 22 / 17 / 29 | 56 / 3 / 9 | 32 / 23 / 13 | 33 / 24 / 11 | 32 / 26 / 10 | 30 / 29 / 9 | 56 / 3 / 9 | 58 / 1 / 9 |
```

(The columns: M1, M2, M1 on the reading; none, amr-text, amr-facts, amr-entities, amr-ibm, model-amr, rules-start;
SPRING, spaCy, the model's graphs, rules-step1; then on the reading alone.)

**The one shot under the rules' step 1, replayed** ([out](out/s3-oneshot-rules-step1.out)):

<!-- output -->
```text
$ einaf from-text einaf/contract/zebra/text.txt --id zebra --answer-line zebra --loop-stop \
    --gold-answer 'Norwegian water|Japanese zebra' --step1 $R/rules/zebra/step1.ein --replay $R/oneshot/rules-step1/zebra/generations.jsonl
step 1 given the program …/runs/rules/zebra/step1.ein (sha256:b7b51902…) as step 1 itself, no call
step 1     given, no call, 51 forms; at root not decided; H from blind (12522); 0 findings
step 2     12680 prompt tokens, 1512 generated (loop, 25.8 s), 44 forms; stopped on a loop: 44 forms kept, 38 repeats dropped
step 3     13566 prompt tokens, 310 generated (loop, 5.4 s), 0 forms; stopped on a loop: 0 forms kept, 0 repeats dropped
stopped: step 3's output does not parse, or is empty
the program: H from blind (28891); 1 findings of the check
  --no-search: not decided (--no-search: root is alive, and R was not searched), 0.3 s
  --single: several (Ambiguity: two states found, which differ), 0.4 s
the answer: no-row (from einaf)
against the gold answer "Norwegian water|Japanese zebra": wrong (the fixed text "The statements do not determine the answer." against values)
The statements do not determine the answer.
```

The other one shots of the Zebra puzzle replay the same way (`out/s3-oneshot-*.out`); `none`'s and `amr-ibm`'s ask
`--no-search` of a dead root for 84 s and 117 s here.

## 5. Examples, worked

### 5.1 *Coffee is drunk in the green house.* through every stage

The passive the model wrote active in P2.2 (L-M2.24), and what each stage does with it. **The hand's step 1**
(`einaf/contract/zebra/step1.ein`):

```ein
(is-drunk-in Coffee     Green       :source "Coffee is drunk in the green house.")
(instance Coffee        Drink       :source "Coffee is drunk in the green house.")
(instance Green         Color       :source "Coffee is drunk in the green house.")
```

**The parsers** (S2.2f.1): SPRING right, IBM a person named Coffee and an adjective *drunk*
([out](out/s1-penman.out), [out](out/s1-ibm-lines.out)):

<!-- output -->
```text
$ einaf analysis show einaf/tests/fixtures/analysis/zebra.json --parser spring | sed -n '/Coffee is drunk/,/^$/p'
# ::snt Coffee is drunk in the green house.
(z1 / drink-01
      :ARG1 (z2 / coffee)
      :location (z3 / house
            :mod (z4 / green)))
$ einaf analysis show einaf/tests/fixtures/analysis/zebra.json --form lines --parser ibm | sed -n '/Sentence 4/,/^$/p'
Sentence 4: Coffee is drunk in the green house.
  d drunk [drunk] :domain p :location h
  p person [Coffee] :name n
  n name [Coffee] :op1 "Coffee"
  h house [house] :name n2
  n2 name [house] :op1 "Green" :op2 "House"
```

**The model's own AMR** (S2.2f.3), the house the thing drunk ([out](out/s3-model-amr-show.out)):

<!-- output -->
```text
# ::snt Coffee is drunk in the green house.
(c / coffee
      :ARG0 (d / drink-01
            :ARG0 (p / person
                  :polarity -)
            :ARG1 (h / house
                  :location (g / green))))
```

**The rules over spaCy's parse** (S2.2f.2b), the sentence's own words in its voice: `(be_drunk_in (the coffee)
green_house :source "Coffee is drunk in the green house.")`. **Step 1 under each arm** (S2.2f.3), the coffee the
drinker in every arm the model writes ([out](out/s3-show.out), `python3 arms/show.py zebra`):

<!-- output -->
```text
=== zebra.4: Coffee is drunk in the green house.
  [none]
      (drinks Coffee GreenHouse :source "Coffee is drunk in the green house.")
      (instance Coffee Thing :source "Coffee is drunk in the green house.")
      (instance GreenHouse House :source "Coffee is drunk in the green house.")
  [amr-text]
      (drinks Coffee Green-House :source "Coffee is drunk in the green house.")
  [amr-facts]
      (drinks Coffee Green-House :source "Coffee is drunk in the green house.")
      (instance Coffee Thing :source "Coffee is drunk in the green house.")
      (instance Green-House Color :source "Coffee is drunk in the green house.")
  [amr-entities]
      (drinks Coffee Green-House :source "Coffee is drunk in the green house.")
      (instance Coffee Thing :source "Coffee is drunk in the green house.")
      (instance Green-House Color :source "Coffee is drunk in the green house.")
  [amr-ibm]
      (drinks Coffee Green-House :source "Coffee is drunk in the green house.")
      (instance Coffee Thing :source "Coffee is drunk in the green house.")
      (instance Green-House House :source "Coffee is drunk in the green house.")
  [model-amr]
      (drinks Coffee GreenHouse :source "Coffee is drunk in the green house.")
  [rules-start]
      (be_drunk_in (the coffee) green_house :source "Coffee is drunk in the green house.")
      (instance green_house house :source "Coffee is drunk in the green house.")
  [rules-step1]
      (be_drunk_in (the coffee) green_house :source "Coffee is drunk in the green house.")
      (instance green_house house :source "Coffee is drunk in the green house.")
```

**Completed by a theory written by hand** (S2.2f.2c), the rules' step 1 reaches the published answer
([out](out/s2c-zebra.out)); **completed by the model** (S2.2f.3's one shot, `--step1`), step 2 loops writing
declarations, step 3 writes nothing, and the answer is *not determined* ([out](out/s3-oneshot-rules-step1.out)).

### 5.2 The seating's denials, and placements no sentence states

*Cy does not sit in the first chair.* Every parser writes `:polarity -`; the hand writes `(not (sits-in Cy First))`.
The model with no analysis writes `(sits Cy First)` (S2.2.4's step 1, and today's baseline, the same); **given
SPRING's graph as text it writes `(sit Cy Chair1)`, the denial still a statement, and three placements no sentence
states**: `(sit Ann Chair2)`, `(sit Bob Chair1)`, `(sit Cy Chair3)` quoting *Ann sits next to Bob.* Given the entities
beside, or IBM's graph, or its own, it writes the denial right; the rules write `(not (sit_in Cy first_chair))`.
(`python3 arms/show.py seating`.)

### 5.3 The rules on a text they were not written on

*Bob has 5 apples and 2 pears.* (`kinds_full`, S2.2.4's): the rules over spaCy's parse write `(have Bob (n z 5) apple)`
and `(have Bob (n z 5) pear)`, the conjunct's 2 lost and the 5 carried to it; *Bob has 5 apples, Alice has 3 pears.*
(`kinds`): only `(have Alice (n z 3) pear)` (L-M2.39, [`arms/sentences_ten.tsv`](../arms/sentences_ten.tsv)).

## 6. Pictures

Drawn by `ein render kb` from the analysis's facts form, sentence 4 of the Zebra puzzle alone with the vocabulary
(`out/svg/`, written by `make_report.sh`; Graphviz's `dot`):

| | SPRING | IBM | the model's own |
|---|---|---|---|
| *Coffee is drunk in the green house.* | [zebra4-spring.svg](out/svg/zebra4-spring.svg) | [zebra4-ibm.svg](out/svg/zebra4-ibm.svg) | [zebra4-model.svg](out/svg/zebra4-model.svg) |
| *Kools are smoked in the yellow house.* | [zebra8-spring.svg](out/svg/zebra8-spring.svg) | | [zebra8-model.svg](out/svg/zebra8-model.svg) |

The one shot's program under `--step1` on the Zebra puzzle, `ein render program`:
[oneshot-rules-step1.svg](out/svg/oneshot-rules-step1.svg). S2.2f.1's drawings of every graph of the three parsers,
PENMAN beside each picture, are under the main checkout's `check/runs/amr-*/index.md` (gitignored; `tools/run_all.sh`
draws them again).

## 7. The defaults taken, for the user to correct

Each stage's are in its record: [S2.2f.1](../s2.2f.1_the_check.md#defaults-taken) (12),
[S2.2f.2](../s2.2f.2_the_analysis_written.md#defaults) (14), [S2.2f.2a](../s2.2f.2a_parses_to_step1_by_rules.md#defaults),
[S2.2f.2b](../s2.2f.2b_one_fact_a_sentence.md#defaults) (9), [S2.2f.2c](../s2.2f.2c_the_rules_step_1_to_the_answer.md#defaults)
(15). S2.2f.3's and S2.2f.4's, in full: [S2.2f.3's defaults](../s2.2f.3_step1_with_the_analysis.md#defaults),
[S2.2f.4's](../s2.2f.4_verdict.md#defaults). The ones that most shape what is read here:

- **One greedy run an arm a text** (the phase's plan, default 8): the arms are compared on one generation each, which
  cannot tell an analysis's help from what any change of the prompt moves (L-M2.36).
- **Arm 5 the v2 rules over spaCy, given two ways** (as step 1's start, and taken as step 1), by the plan's own rule
  (S2.2f.2a's table says the rules help) with S2.2f.2c's result in view.
- **The best analysis beside AMR is spaCy's named entities** (S2.2f.2's proposal); the dependency parse reaches the
  model through the rules only.
- **The model's own analysis is AMR in PENMAN, a sentence alone a call**, under a grammar of PENMAN, with the same
  paragraph on the notation step 1 is shown and four examples of AMR's own kind; given to step 1 under the same
  template as a parser's (*written by a trained parser*).
- **`--cut keep-forms` for step 1's runs**, the one shot's reading, so that a step the stop on a loop ended keeps the
  forms it wrote.
- **The sixteen texts scored by S2.2.5's gold answers** and the stand-in reader, the seating's (*Bob*) and youngest's
  (*Cy*) from the steps by hand.
- **The renamed puzzle (Q-M2.39's proposal) was not run**: no arm reaches the Zebra text's answer in the one shot, so
  a renamed text says nothing more.

## 8. Questions for the user

- **New: [Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md)**,
  *is step 1 the rules' program over a parse from here on, the model writing steps 2 and 3?* Default: nothing changes
  before the user rules; the rules' step 1 is an arm S2.6.4 measures, and an item P2.2d reads.
- **Open from earlier stages, each with its default**: [Q-M2.52](../../open_questions/formalizer/Q-M2.52-are-rules-over-a-parses-labels-in-an-order-of-english-constructions-within-q11.md)
  (are the rules within Q11?), [Q-M2.55](../../open_questions/formalizer/Q-M2.55-where-does-the-described-thing-stand-in-its-clause.md)
  to [Q-M2.59](../../open_questions/formalizer/Q-M2.59-does-step-1-carry-the-sentences-order-as-a-moment.md) (the rules'
  design: a clause's place, a bare noun, a noun's preposition, the membership a partition reads, a moment).
- **The evaluation's open entries for the user**: E-141 (the proposal of a warning, a limit and a flag for `ein render
  kb`), E-148 (the static check reads relations, not shapes), and S2.2f.3's
  [E-133](../../evaluation/language/E-133-two-declarations-of-one-relation-at-one-count-are-one-relation.md) (two
  declarations at one count are one relation: whether a finding of EinAf's check is wanted).
- **The milestone's, which this phase measured beside**: [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md)
  (the minimal goal's instance): no arm of this phase reaches the Zebra text's answer in the one shot.

## 9. What the phase found

The ledgers: [findings](../findings/README.md), [open questions](../open_questions/README.md),
[evaluation](../evaluation/README.md). S2.2f.3's and S2.2f.4's:

| id | what | owner |
|---|---|---|
| [L-M2.35](../../findings/text-analysis/L-M2.35-given-a-trained-parsers-analysis-step-1-reads-the-texts-no-better.md) | given a trained parser's analysis, as text or as facts, step 1 reads the six texts no better than with none | P2.2d, S2.6.4 |
| [L-M2.36](../../findings/text-analysis/L-M2.36-the-models-own-amr-is-a-poor-analysis-and-moves-step-1-as-much-as-a-parsers.md) | the model's own AMR is a poor analysis, and moves step 1 as much as a parser's | P2.2b |
| [L-M2.37](../../findings/text-analysis/L-M2.37-shown-the-rules-step-1-as-its-start-the-model-copies-it.md) | shown the rules' step 1 as its start, the model copies it | P2.2d |
| [L-M2.38](../../findings/text-analysis/L-M2.38-the-one-shot-under-each-arm.md) | the one shot under each arm: no arm answers the Zebra puzzle, 2 to 4 of sixteen texts; given the rules' step 1, no theory | P2.2d, Q-M2.39 |
| [L-M2.39](../../findings/text-analysis/L-M2.39-on-ten-texts-they-were-not-written-on-the-rules-carry-15-of-24-statements.md) | on ten texts they were not written on, the rules carry 15 of 24 statements | Q-M2.47, S2.6.4 |
| [E-133](../../evaluation/language/E-133-two-declarations-of-one-relation-at-one-count-are-one-relation.md) | two declarations of one relation at one count are one relation; the passive written in the active's loads in silence | EinAf's check, if the user wants a finding |
| [E-134](../../evaluation/bounds/E-134-a-one-shot-grew-past-the-hosts-memory.md) | the facts budget does not bound a description's memory, and EinAf's clock does not end it past a point | the iteration of Ein, with the user |
| [Q-M2.47](../../open_questions/formalizer/Q-M2.47-is-step-1-the-rules-program-over-a-parse-from-here-on.md) | is step 1 the rules' program over a parse from here on? | the user |

The earlier stages': L-M2.40 to L-M2.49 (S2.2f.1, S2.2f.2, S2.2f.2a: the parsers right where step 1 was wrong, the
brands and the passive of *drink* where they misread, coreference the gap, word senses, the environment, the facts
form's tokens, only IBM's alignment learned, the rules as many cells as the parse, what needs a word, the two parses
complementary), L-M2.80 to L-M2.84 (S2.2f.2b, S2.2f.2c: one fact a sentence, the theory to the answer, what a step 2
must bring); Q-M2.50 to Q-M2.59; E-140 to E-149, three of them ruled by the user (E-140, E-143 expected; E-141 the
proposal of a warning, a limit and a flag), E-146 a wrong answer of Ein fixed by S2.2e.8.

## 10. What is left, and where it goes

[S2.2f.4's record § Where it goes](../s2.2f.4_verdict.md#where-it-goes-t22f42) says it by stage, each an item for that
stage, not a requirement:

- **S2.6.4** measures the arm that passed, **the rules' step 1 over spaCy's parse**, on the benchmark's families,
  where L-M2.39 says to look first; the arms that failed need not be measured again while the model is the same.
- **P2.2d** reads that, after a step 1 that reads the text right, the model does not write the theory (L-M2.38), and
  what a step 2 must bring (L-M2.84); and E-133's check.
- **P2.2b** reads that the model cannot write the analysis at greedy, thinking off (L-M2.36); the 68 cells measure
  whatever its guided thinking writes.
- **Not done here**: the dependency parse given to the model as text (it reaches the model through the rules alone);
  the rules made general (L-M2.39); a run over both parses (S2.2f.2a's proposal, which needs IBM's alignment);
  coreference across sentences (no tool passed); the renamed puzzle (Q-M2.39's proposal), since no arm answers the
  Zebra text.
- **Closing the phase** is the user's word; at its close, what is open moves to the milestone's folders of the same
  names ([S2.2f.4 § The ledgers](../s2.2f.4_verdict.md#the-ledgers)).

## 11. Housekeeping, disclosures

- **A scratch `CARGO_HOME`**: EinAf with `--features cuda` needs `bindgen` 0.72.1, which `~/.cargo` does not hold
  (the build failed `--offline`); the stage copied `~/.cargo/registry` and `~/.cargo/git` into the session's
  scratchpad and built there, which fetched the missing crates into the copy. Nothing was written under `~/.cargo`.
  The gate profile's builds (EinAf's tests, `ein`) used `~/.cargo` offline, with no fetch.
- **The parsers ran once more** (S2.2f.3), on the ten word problems, in the main checkout's `build/nlp/`; `HOME`
  pointed there as `tools/env.sh` sets it, and nothing under `~` changed but the desktop's caches.
- **The GPU**: the model and a parser never ran together (the model takes 5.3 GB with its context of 65 536 tokens,
  IBM's parser 3.8 GB); the card held 72 MiB, the desktop's, before every run (`arms/runs/log.tsv`).
- **One run took the host's memory**: the one shot `rules-start` on `unused` reached 26.3 GB of resident memory with
  0.5 GB of the host's 32 left, and the stage killed it (exit 143, no record); every later line ran under a watchdog
  that kills an `einaf` past 12 GB, which killed none. To find where, the stage made that one shot again call by call
  outside the plan (three generations, kept in the session's scratchpad, not under `arms/runs/`), and measured its
  program's description with a memory cap (E-134).
- **No wrong answer of Ein was found**; nothing of Ein changed. EinAf changed in one commit (`dbfa9d50`).
- **Ids taken**: L-M2.35 to L-M2.39, Q-M2.47, E-133 and E-134, from the blocks the coordinator gave; the milestone's three
  ledgers' *next free* lines moved (L-M2.90, Q-M2.48, E-135).
