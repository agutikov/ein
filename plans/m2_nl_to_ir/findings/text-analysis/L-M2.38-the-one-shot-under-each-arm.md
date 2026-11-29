# L-M2.38 — The one shot under each arm: no arm reaches the Zebra puzzle's answer, and on S2.2.4's sixteen texts each is right on 2 to 4, one with a value at most; given the rules' step 1, the model writes no theory

**Status:** open
**Found:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md); then [P2.2d](../../p2.2d_formalizer_corrected/README.md) (steps 2
and 3 after a step 1 that reads the text) and the milestone's
[Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md)

## What

`einaf from-text`, the three steps, `qwen3.5:4b` thinking off and greedy, the stop on a loop, each step's output the
forms written before a cut; one run an arm a text; scored against S2.2.5's gold answers by the stand-in reader
(`python3 arms/runs_table.py`, the records under `arms/runs/oneshot/`):

| arm | right (a value) | wrong | no answer | the Zebra puzzle |
|---|---|---:|---:|---|
| none, the same day's baseline | 2 (0) | 10 | 4 | *The statements contradict each other.* (as P2.2's) |
| amr-ibm, IBM's AMR given to step 1 | 2 (1) | 8 | 6 | *contradict each other* |
| model-amr, the model's own AMR given to step 1 | 4 (1) | 9 | 3 | *do not determine the answer* |
| rules-start, the rules' step 1 shown as step 1's start (the best arm) | 2 (0) of 15 | 12 | 1 | *do not determine the answer* |
| rules-step1, the rules' step 1 taken as step 1 | 4 (1) | 12 | 0 | *do not determine the answer* |

- **The rights are cheap**: of the 14, 11 are the fixed text *The statements do not determine the answer.* where the
  gold is *undetermined* (*together*, `kinds`, `boxes13`), printed because the program found no row; the three with a
  value are `bystander`'s *Carol has 9 apples*, which the text states (amr-ibm, model-amr, rules-step1). No arm answers
  a text whose answer needs a computation or a search: *apples* prints *5*, the seating *contradict*, *youngest*
  *not determine*, under every arm. P2.2's one shot (S2.2.5) was right on 3 of 13 word texts, all three the
  undetermined fixed text, and wrong on the Zebra puzzle.
- **Given the rules' step 1, steps 2 and 3 do not complete it**: on the Zebra puzzle step 2 declares 44 relations
  `house_color`, `house_owner`, … `house_keep_of` and loops (the stop ends it, 38 repeats dropped), and step 3 writes
  no form; 6 of the 16 runs end with step 3's output empty, 9 calls end on a loop. Where S2.2f.2c's theory, written by
  hand, brings 145 forms after the same step 1 and reaches the published answer (L-M2.83), the model brings
  declarations and no rule, no import and no selection of the library's.
- **The arms that did better on step 1's cells do not do better in the one shot**: amr-ibm and model-amr were three
  cells above the baseline (L-M2.35, L-M2.36), rules-start twenty-three; none changes what the one shot answers.
- **One run grew past the host's memory**: rules-start on `unused`, 26 GB of resident memory after six minutes, killed
  by the stage to keep the host alive, no record written ([E-134](../../evaluation/bounds/E-134-a-one-shot-grew-past-the-hosts-memory.md)).

## Why it matters

The phase's question was whether an analysis helps the formalizer; the one shot says that what limits the answer now
is not step 1's reading but steps 2 and 3: with step 1 read right by rules, the model does not write the theory a
text needs. That is P2.2d's, and the minimal goal's premise (Q-M2.39) is untouched: no arm of this phase gets the
Zebra text's answer from the model.
