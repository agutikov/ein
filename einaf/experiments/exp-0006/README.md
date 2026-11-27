# exp-0006 — S2.2.5's one shot, the word theory's modules given, replayed in order from its recorded calls, each question once

**Registered** 2026-11-27, before its run, by `einaf register`; the plan is [`plan.json`](plan.json). The record is written by `einaf run exp-0006` under `out/`, which git ignores.

## What the record is evidence for

As the library condition's record, on S2.2.5's 13 runs with examples/word_problems/'s modules given beside the library: the widest condition of the library ablation, labelled so, and no part of a main arm. It is exp-0004 again: exp-0004's kernel.jsonl wrote the last step's questions twice (the step's judgement is the complete program's, one call), which the record's writer no longer does.

## The reading each outcome has

- Each episode replays to the program S2.2.5 committed for it (program.ein); one that does not is a finding of the replay (a prompt or a library moved), and its line names it.
- The stand-in reader's verdicts are the ones S2.2.5's tables read, unless an answer changed with the kernel or the formatters since; each change is a finding.
- The outcome of a complete program under --single is the kernel's today; one that differs from S2.2.5's is a change of the kernel's, read against its commit.

## The plan

| | |
|---|---|
| arm | B2 |
| variant | module-dir |
| arrangement, strategy, level | filter, one-shot, none |
| thinking | false |
| the model | qwen3.5:4b |
| calls answered by | replay-in-order |
| formalization | mode steps, grammar on, catalogue whole, 12288 generated tokens a call, a clock of 60 s a kernel call, cut keep-forms |
| modules given | examples/word_problems |
| seeds | 1 |
| split | s2.2.5 |
| instances | 13 |

| instance | text | answer line | gold |
|---|---|---|---|
| bob1 | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/bob1.txt` | word | 3 |
| gap | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/gap.txt` | word | @undetermined |
| gap_fact | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/gap_fact.txt` | word | Bob 3|Alice 6|9 |
| contra | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/contra.txt` | word | @contradiction |
| unused | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/unused.txt` | word | 3 |
| bystander | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/bystander.txt` | word | 9 |
| before | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/before.txt` | word | 7 |
| kinds | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/kinds.txt` | word | @undetermined |
| kinds_full | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/kinds_full.txt` | word | 8 |
| more | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/more.txt` | word | Alice 7 |
| boxes12 | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/boxes12.txt` | word | 4 |
| boxes13 | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/boxes13.txt` | word | @undetermined |
| pencils | `plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/pencils.txt` | word | 47|21 |
