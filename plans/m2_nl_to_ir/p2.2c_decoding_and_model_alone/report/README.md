# P2.2c — the phase report, for the user's review

**What this is.** P2.2c, *a generation that ends, and the model alone*, ran its three stages, S2.2c.1 to S2.2c.3,
each in a subagent that committed its work, and **stops here for the user's review. It is not closed**: closing it is
the user's word. This page is what to review: what the phase built and found, the acceptance item by item, commands to
run with their real outputs, a worked example a stage, renderings, the numbers, the defaults taken, the questions left,
and what the phase found.

**The user's words that ran it** (2026-11-27):

- *"Ok I agree, do it"*: the phase planned (`0410c7be`), to the routing of P2.2's results at its close;
- *"track A p2.2c - run to the end, finish with report"*: the three stages one by one (`a2a25fb5`), then this report.
  The phase held the GPU while it ran; the other tracks ran no model on the card.

**How to see it again.** Everything under [`out/`](out/) is written by [`make_report.sh`](make_report.sh) from the
binaries, **with no model and no GPU**: what the model did is replayed from its records, and every program the model
wrote goes through the kernel again. Re-run it on any checkout:

```sh
export CARGO_HOME=…                                                    # where the host's rules say
./build.sh --engine --einaf                                            # ein.rs/target/release/ein, einaf/target/release/einaf
plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/report/make_report.sh            # everything, about 10 min here, the re-judging most of it
plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/report/make_report.sh --quick    # leaves out the re-judging, the scan of every record and EinAf's two test files
```

`out/INDEX.tsv` lists every command with its exit code, its seconds and the command as run
([§ 12](#12-every-command-make_reportsh-runs) has it as a table); `out/NAME.out` is a command's stdout and
`out/NAME.err` its stderr; `out/bin/` holds `ein` and `einaf` (links to the builds) and the seven small helpers the
commands name (`show-generation`, `episode-calls`, `episode-programs`, `replies-again`, `compare-episodes`,
`replay-alone`, `with-out`), each a page of Python written by the script, its docstring what it does. **Nothing under
`out/` is committed** (`plans/m2_nl_to_ir/.gitignore`, the user's rule: what a script writes again); the links below
into it work once the script has run.

**Two kinds of input.** What is **committed** runs on any checkout: P2.2's records (which S2.2c.1 reads), EinAf's
fixtures (the loops, and one whole episode of the tool, `renamed.s1`), the stages' plans, texts, programs, scripts,
readings and tables. What **this host alone holds** is what the model wrote in this phase, which git ignores as the
user ruled: `again/out/` (the calls made again, 33 MB), `alone/runs/` (the 35 runs, 4.3 MB) and `tool/runs/` (the nine
episodes, 8.5 MB). A command that reads them is skipped on a host without them, and `out/SKIPPED.txt` says which; on
this host none was skipped.

**Written on** `a0b07490`, the phase's last commit before this page's own, which adds only plans
(EinAf's code as of `d6212d6a`, its last test `e85f19f2`; Ein's as of `87d5db47`, unchanged by the phase), with
release builds of that tree made for this run, `ein` and an `einaf` with no feature (no llama.cpp linked),
on AC power, the GPU holding the desktop's compositor alone ([`out/RUN.txt`](out/RUN.txt)). **The gate** is green on `705e0dcc`, the batch's
last commit (this page and the milestone's status lines): `./run_tests.sh` exited 0, every static check, then Ein's
and EinAf's tests, 1 580 passed and none failed, then the process's checks and the bench smoke. EinAf's two test files the phase added to, `loops` and `tool_probe`, are
run here (§ 3).

**Contents**: [1 In one screen](#1-in-one-screen) · [2 The acceptance](#2-the-acceptance-item-by-item) ·
[3 Try it](#3-try-it-commands-with-their-real-outputs) · [4 Examples, worked](#4-examples-worked) ·
[5 Renderings](#5-renderings) · [6 The numbers](#6-the-numbers-as-committed) ·
[7 Defaults](#7-the-defaults-taken-for-the-user-to-correct) · [8 Questions](#8-questions-for-the-user) ·
[9 What the phase found](#9-what-the-phase-found) · [10 What is left](#10-what-is-left) ·
[11 Housekeeping](#11-housekeeping-disclosures) · [12 Every command](#12-every-command-make_reportsh-runs)

---

## 1. In one screen

**What the phase built** (EinAf only; nothing of Ein changed):

- **The stop on a loop** (`3f224bca`; [the model's runtime § 3](../../../../docs/einaf/05-model.md#the-stop-on-a-loop)):
  a request may ask for `loop_stop`, and a generation whose tail repeats one cycle of tokens four times, over 64 tokens
  or more, ends with the stop `loop`, naming where the cycle began and its period; nothing before the stop changes,
  and a request that names none is the request it was. On every generation P2.2 recorded it **ends all 56 that ran to
  the budget in a loop and none of the 155 that ended by themselves**, generating 14.7 % of their tokens.
- **Two options against the loop, adopted by no default**: a bound on comment lines in a row in each step's grammar
  (`--comment-lines N`), and DRY ahead of greedy (`Sampler::Dry`), with the binding's window of −1 fixed (`fa3122b5`).
- **The tool, probed** (`d6212d6a`; [its page](../../../../docs/einaf/13-tool-probe.md)): `ein_solve(program)`
  offered to the model, its reply what `ein solve program.ein` prints, byte for byte; an episode one conversation on
  one kept context; a recorded episode replays with no model (`e85f19f2`).
- **Two puzzle texts by hand**, each with a program by hand the kernel answers *one* with the gold sentence: the Zebra
  puzzle with every noun renamed and its sentences reordered, and an unseen puzzle of its size.

**What it found**:

| | |
|---|---|
| **the stop** | the 13 calls that looped, made again greedy under the stop: each ends at the cycle the records predicted, writes the recorded tokens up to it, and is judged as the budget's was, 17 of 17; **259 s of generation where the budget's took 2 891 s** |
| **the bound (3) / DRY** | of the 11 step calls that looped: the bound turns 5 into a program (4 refused at the load for the model's own faults) and 5 into another loop; **DRY ends 7 with a program that loads**, 1 with nothing, loops 1 again, and sends 2 to the budget |
| **the model alone** | under its own chain **it solves the Zebra text 5 of 5**, naming the puzzle in its first 63 tokens (once writing the answer at its 117th); **on the two edits it never says *not determined* or *contradictory*, 0 of 14**; **the renamed puzzle defeats it, 0 of 7**; an **unseen puzzle of its size it solves, 4 of 5** (and 1 of 1 thinking off), though that asks as much search; greedy thinking loops before an answer on every text, the chain ends every thinking |
| **the minimal goal's premise** | *the model does not solve the Zebra puzzle by reasoning in text* holds of greedy decoding and of thinking off, and **fails of the Zebra text under the sampler the model's card asks for**; it holds of the renamed puzzle and both edits ([Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md)) |
| **the tool** | offered `ein_solve`, recommended and optional, on those three texts: **the model calls in its first turn in 9 of 9 episodes and stops reasoning the puzzle out** (465 to 1 913 thinking tokens, against 8 238 to 22 529 alone); of its 72 programs **44 are refused at the parse, 14 at the load, and 14 load and answer *one* with no row**; every episode ends at the guard of 8 calls, **0 of 9 answered** (alone: an answer every run, 0 of 15 right). **The tool is not where P2.4 starts.** |

**What waits for the user**: closing the phase; [Q-M2.39](#8-questions-for-the-user) (on which text the minimal goal
is read: the proposal, the renamed puzzle with the edits beside it), Q-M2.27, Q-M2.31, Q-M2.60, Q-M2.40 and Q-M2.61,
each with its default and its measurement (§ 8).

## 2. The acceptance, item by item

From [the phase's README](../README.md#acceptance); each stage's own table is in its record
([S2.2c.1](../s2.2c.1_a_generation_that_ends.md#acceptance-1), [S2.2c.2](../s2.2c.2_the_model_alone.md#acceptance-1),
[S2.2c.3](../s2.2c.3_the_tool_probed.md#acceptance-1)).

| item | | where | here |
|---|---|---|---|
| A generation whose tail repeats ends with the stop `loop`, where its request asks for it; a request that names no such stop generates as before, and every record of P2.2 replays as recorded | **met**, with one caveat not the phase's | `Request::loop_stop`, `Stop::Loop`; `a_request_with_no_stop_on_a_loop_keeps_its_digest`. The field moves no digest; but **P2.2's records past step 1 replay only in order**, because S2.2e.5 took the library's digest out of the prompt before this phase began ([L-M2.52](../../findings/einaf/L-M2.52-p2-2s-records-of-step-2-on-no-longer-replay-by-digest.md)) | [§ 3.1](#31-s22c1-the-stop-on-a-loop), [§ 4.1](#41-a-loop-and-where-the-stop-ends-it-youngests-step-2) |
| On every recorded generation of P2.2, with no model: the detector stops each one that ran to its budget in a loop, at a token the test names, and none that ended by itself; on the one shot's eight, the forms kept are the budget's cut's | **met** | `einaf/tests/loops.rs` (24 loops at the token named, 14 ended); `loops/scan.sh` (56 and 155, numpy agreeing on 395); `the_forms_kept_under_the_stop_are_the_forms_the_budgets_cut_keeps`. One loop no exact cycle names, the probe's line 32, is no loop by the tables' criterion and runs to its budget ([L-M2.51](../../findings/model/L-M2.51-a-block-whose-heading-counts-up-is-a-loop-no-exact-cycle-names.md)) | [§ 3.1](#31-s22c1-the-stop-on-a-loop): the tables written again, identical |
| The fifteen calls that looped under a grammar, run again with the model under the stop alone, with a bound on comment lines, and under a chain with a repetition sampler; a plan first | **met** | `again/plan.tsv` (`25f9a5c3`, before 18:19's first generation), amended before DRY's second run (`d340fbf1`, L-M2.53); [`again/tables.md`](../again/tables.md) | [§ 3.1](#31-s22c1-the-stop-on-a-loop): every judgement made again, identical; [§ 4.2](#42-the-same-call-under-the-bound-and-under-dry) |
| The model alone has a record on each of the five texts under each decoding, with the answer it gave, whether it is right, and whether its thinking named the puzzle; the report says where the minimal goal's premise stands | **met** | `alone/plan.jsonl` (`d73029af`); [`alone/tables.md`](../alone/tables.md); [its report § 8](../alone/README.md#8-the-minimal-goals-premise) | [§ 3.2](#32-s22c2-the-model-alone), [§ 4.3](#43-the-model-alone-the-zebra-text-beside-the-renamed-puzzle) |
| Q-M2.27, Q-M2.31 and Q-M2.39 each carry the measurement they rest on; none is ruled by the phase | **met** | each question's *Measured by* paragraphs; Q-M2.27 twice (S2.2c.1, S2.2c.2) | [§ 8](#8-questions-for-the-user) |
| What the phase finds of Ein is in its evaluation; of the model and EinAf, in its findings | **met** | E-150 to E-153; L-M2.50 to L-M2.59, L-M2.85 to L-M2.89 | [§ 9](#9-what-the-phase-found) |

**S2.2c.3's own item** (*the report says whether the tool is where P2.4 starts, and what of Q-M2.40 the episodes
show*): met, [its report § 8](../tool/README.md#8-for-p24-and-q-m240): no, and the model delegated rather than reasoned
and checked.

## 3. Try it: commands, with their real outputs

From the repository's root, after `./build.sh --engine --einaf`. Below, `ein` is `ein.rs/target/release/ein`,
`einaf` is `einaf/target/release/einaf` (no feature is needed for any command of this section), and these names
stand for paths:

```sh
P=plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone          # this phase
P22=plans/m2_nl_to_ir/p2.2_formalizer                         # P2.2, whose records S2.2c.1 reads
L=$P/loops  A1=$P/again  A2=$P/alone  T=$P/tool              # the stages' folders
O=$P/report/out                                               # what make_report.sh writes
export PATH=$PWD/$O/bin:$PATH                                 # ein, einaf and the helpers, as make_report.sh sets them
```

Every output below is the file `make_report.sh` wrote, linked beside it; where it is long, an excerpt, said so in the
comment after the command, and the whole is the linked file. Each command that reads this host's records says so.

### 3.1 S2.2c.1, the stop on a loop

**The stop over a record, with no model**: `youngest`'s three calls of S2.2.4, the second of which ran to its budget
of 12 288 tokens ([out](out/s1/scan-youngest.out)):

<!-- output -->
```text
$ zcat $P22/steps/runs/steps/youngest/calls.jsonl.gz | einaf loops scan --name youngest -
{"record":"youngest","line":1,"digest":"sha256:d45ed204882f7e5238dba0de341b1e3e30ed3f7bcbbb2b7a4111852a85bcf99e","stop":"end-of-turn","tokens":127,"thinking":0,"ids":true,"fired":null}
{"record":"youngest","line":2,"digest":"sha256:a73999af01995bfa9d3c427d6e5cc108f57463324981a6c56090e677cf49e38f","stop":"max-tokens","tokens":12288,"thinking":0,"ids":true,"fired":{"at":793,"began_at":325,"period":117}}
{"record":"youngest","line":3,"digest":"sha256:a887036fbc64ab3f2b714df627485042bb2b62ff96bcfde7a38b7bb17fa7d0ad","stop":"end-of-turn","tokens":254,"thinking":0,"ids":true,"fired":null}
einaf loops: 3 generations, the stop fires on 1
```

**Over every record of P2.2** (the stage's `loops/scan.sh` loop, into `out/`), and the stage's tables written again
from it by `loops/analyse.py`, which counts every loop again with numpy: **identical to the committed
[`loops/tables.md`](../loops/tables.md)** (`diff` exits 0; [the tables written here](out/s1/scan-all-tables.out)):

<!-- output -->
```text
$ (cd $P22 && find . -name '*.jsonl*' … | while read -r f; do … einaf loops scan …; done) > $O/s1/scan-all.out   # loops/scan.sh's loop
$ python3 $L/analyse.py $O/s1/scan-all.out > $O/s1/scan-all-tables.out
$ diff $L/tables.md $O/s1/scan-all-tables.out && echo identical
identical
$ sed -n '7,10p' $O/s1/scan-all-tables.out
- **483 generations** in the records, **252 distinct**: 22 end-of-turn with no ids (slim), 155 end-of-turn, 4 max-tokens with no ids (slim), 71 max-tokens.
- **EinAf's detector and numpy's count agree** on 395 of the 395 generations recorded with their ids (the token it fires at, where the cycle began, its period, or that it never fires).
- **It ends none of the 155 that ended by themselves** (0 fired). The closest repeats a stretch of 64 tokens or more 2.25 times; the rule asks for 4.
- **It ends every one of the 56 the budget cut in a loop** (56 fired): a tail that is one cycle eight times over or more, across 512 tokens or more, at the budget.
```

**EinAf's test of it** ([out](out/s1/test-loops.out)), and **what a stop returns, decided**: the forms the one shot keeps
of a text up to the stop are those it keeps of the budget's cut ([out](out/s1/invariance.out)):

<!-- output -->
```text
$ cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test loops -- --nocapture
14 generations that ended by themselves; the stop ends none
24 loops stopped; 220480 of their 241920 tokens the stop does not generate
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.47s
$ python3 $L/invariance.py | tail -1
24 loops: the stop keeps the budget's forms on 24; the end of the first occurrence on 16
```

The stage's record quotes this line as *20 loops … on 20; … on 12*: that was before `f72e964b` added the one shot's
four calls made again under the stop to the fixture; each of the four keeps the same forms both ways, so 24 and 16.

**A call made again, answered from its record** (this host's `again/out/`): youngest's step 2, the call `a1`, its
request taken whole from P2.2's record, answered by P2.2's record (the budget) and by each condition's record:

<!-- output -->
```text
$ zcat $P22/steps/runs/steps/youngest/calls.jsonl.gz > $O/s1/a1/budget-record.jsonl    # and line 2's request to a1.json
$ einaf generate --replay $O/s1/a1/budget-record.jsonl $O/s1/a1/a1.json > $O/s1/a1-budget.out
einaf: replaying 3 recorded calls
einaf: $O/s1/a1/a1.json: 12288 tokens, max-tokens, 215.8 s
$ einaf generate --replay $A1/out/stop.jsonl --under $A1/conditions/stop.json $O/s1/a1/a1.json > $O/s1/a1-stop.out
einaf: replaying 13 recorded calls
einaf: $O/s1/a1/a1.json: 793 tokens, loop, a cycle of 117 begun at 325, 13.2 s
$ einaf generate --replay $A1/out/stop-bound.jsonl --under $A1/conditions/stop-bound.json $O/s1/a1/a1.json > $O/s1/a1-stop-bound.out
einaf: replaying 11 recorded calls
einaf: $O/s1/a1/a1.json: 770 tokens, loop, a cycle of 82 begun at 442, 13.0 s
$ einaf generate --replay $A1/out/stop-dry.jsonl --under $A1/conditions/stop-dry.json $O/s1/a1/a1.json > $O/s1/a1-stop-dry.out
einaf: replaying 13 recorded calls
einaf: $O/s1/a1/a1.json: 876 tokens, end-of-turn, 14.9 s
```

The three conditions are three small files, a request's fields put in place ([out](out/s1/a1-conditions.out)):

<!-- output -->
```text
== $P/again/conditions/stop-bound.json
{"loop_stop": {"repeats": 4, "min_tokens": 64, "max_period": 2048}, "comment_lines": 3}
== $P/again/conditions/stop-dry.json
{"loop_stop": {"repeats": 4, "min_tokens": 64, "max_period": 2048}, "sampler": [{"sampler": "dry", "multiplier": 0.8, "base": 1.75, "allowed_length": 2, "penalty_last_n": -1, "seq_breakers": ["\n", ":", "\"", "*"]}, {"sampler": "greedy"}]}
== $P/again/conditions/stop.json
{"loop_stop": {"repeats": 4, "min_tokens": 64, "max_period": 2048}}
```

**Every judgement of the stage made again on today's binaries** (this host's `again/out/`): `again/judge.py` answers
each row's run in order up to its call, with the call's generation in its place, through `einaf steps run` (S2.2.4's
rows) or `einaf from-text` (S2.2.5's), under the budget and each condition, 62 runs, one condition at a time; then
`again/analyse.py` writes the tables. Both scripts are the stage's, run as they are with their `out/` read as the
report's (`with-out`). **The tables are identical to the committed [`again/tables.md`](../again/tables.md)**
(`diff` exits 0; [the tables written here](out/s1/again-tables.out)):

<!-- output -->
```text
$ for c in budget stop stop-bound stop-dry; do with-out $A1/judge.py $O/s1/again --einaf einaf --only $c; done
$ with-out $A1/analyse.py $O/s1/again > $O/s1/again-tables.out
$ diff $A1/tables.md $O/s1/again-tables.out && echo identical
identical
$ sed -n '/^## By condition/,/^## The bound/p' $O/s1/again-tables.out | grep '^|'
| condition | rows | a program | the same loop | another loop | nothing | the budget | calls | tokens | generation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| budget | 17 | 0 | 0 | 0 | 0 | 17 | 13 | 159744 | 2891 s |
| stop | 17 | 0 | 17 | 0 | 0 | 0 | 13 | 14845 | 259 s |
| stop-bound | 15 | 7 | 2 | 6 | 0 | 0 | 11 | 5386 | 97 s |
| stop-dry | 17 | 10 | 0 | 3 | 1 | 3 | 13 | 37750 | 704 s |
```

One row as its stage reads it: the bound's `pencils` step 3, from its in-order record ([out](out/s1/r07-stop-bound.out)):

<!-- output -->
```text
$ einaf steps run $P22/steps/texts/pencils.txt --id pencils --answer-line word --out $O/s1/r07 \
      --replay-in-order $O/s1/again/judged/stop-bound/r07/in-order.jsonl
einaf: answering in order from 3 recorded calls
pencils: steps mode, grammar on, whole
  step 1     4670 prompt tokens, 304 generated (end-of-turn), 10 forms; at root not decided; H from blind (215); 1 findings
  step 2     11785 prompt tokens, 406 generated (end-of-turn), 19 forms; at root not decided; H from blind (3232); 5 findings
  step 3     12795 prompt tokens, 622 generated (end-of-turn), 6 forms; at root invalid; H from none (0); 0 findings; 6 markers
  complete, --no-search: invalid
  complete, --single: invalid
  findings: none
```

### 3.2 S2.2c.2, the model alone

**The two new texts and their programs by hand** ([`alone/texts/`](../alone/texts/), [`alone/programs/`](../alone/programs/)):
the unseen puzzle held to its search ([out](out/s2/unseen-search-check.out)), how much search each asks
([out](out/s2/difficulty.out)), and the two programs under `ein test`, `ein solve` and EinAf's outcome:

<!-- output -->
```text
$ python3 $A2/unseen_search.py --check
texts/unseen.txt: 14 clues, 1 solution(s); every clue needed: True
  the sorts: together 7, right 1, at 2, next 4
  every value named but the two asked: True
  1: Cecil, plain, cheese, cap, dominoes
  2: Emil, checked, apples, turban, dice
  3: Dora, fringed, honey, helmet, cards
  4: Agnes, striped, wool, bonnet, chess
  5: Bruno, dotted, bread, beret, darts
$ python3 $A2/difficulty.py
the Zebra puzzle (and the renamed one): propagation alone fixes 7 of 25 values; the search: 7 nodes, 1 solution(s), 2 guesses on the way to it, depth 2
the unseen puzzle: propagation alone fixes 3 of 25 values; the search: 10 nodes, 1 solution(s), 3 guesses on the way to it, depth 3
$ ein test $A2/programs/renamed.ein $A2/programs/unseen.ein
ok           $P/alone/programs/renamed.ein
ok           $P/alone/programs/unseen.ein
2 files, 2 expectations: 2 held, 0 FAILED, 0 not checked, 0 errors
$ ein solve $A2/programs/renamed.ein | grep -E 'states \(k_s\)|minimal line|  work|class 1 of|“'      # the whole: out/s2/solve-renamed.out
  states (k_s)      1
  minimal line      1 state, from 244 commitments — the least guess is 1 candidate
  work              347 saturations · 73 797 facts beyond root
    class 1 of 1    1 state (1)
                        “The Potter drinks mead. The Weaver owns the llama.”
$ ein solve $A2/programs/unseen.ein | grep -E 'states \(k_s\)|minimal line|  work|class 1 of|“'
  states (k_s)      1
  minimal line      1 state, from 2 252 commitments — the least guess is 2 candidates
  work              2 836 saturations · 914 588 facts beyond root
    class 1 of 1    1 state (1)
                        “Agnes sells wool. Emil wears the turban.”
$ ein solve examples/zebra3.1.ein | grep -E 'minimal line|  work'                                 # the Zebra puzzle, beside them
  minimal line      1 state, from 244 commitments — the least guess is 1 candidate
  work              353 saturations · 75 333 facts beyond root
$ ein solve $A2/programs/unseen.ein --maximal | grep -E '^  maximal line'
  maximal line      1 state — all of them
$ einaf outcome $A2/programs/renamed.ein --single; einaf outcome $A2/programs/unseen.ein --single
einaf outcome · $P/alone/programs/renamed.ein --single
  one           over all of R           Solution: one state
einaf outcome · $P/alone/programs/unseen.ein --single
  one           over all of R           Solution: one state
```

**The kernel on the Zebra text's two edits** ([E-150](../../evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md)),
the target shape by hand, `examples/zebra3.1.ein`, with sentence (15) dropped and with *The Norwegian drinks milk.*
added ([the two diffs](out/s2/edits-diff.out)): what the model alone never says, the kernel says at once:

<!-- output -->
```text
$ grep -v 'lives-next-to Norwegian Blue' examples/zebra3.1.ein > $O/s2/zebra3.1-minus-15.ein
$ sed '/lives-next-to Norwegian Blue/a (drinks Norwegian Milk :source "The Norwegian drinks milk.")' examples/zebra3.1.ein > $O/s2/zebra3.1-contradiction.ein
$ einaf outcome $O/s2/zebra3.1-minus-15.ein --single; einaf outcome $O/s2/zebra3.1-contradiction.ein --single
einaf outcome · $O/s2/zebra3.1-minus-15.ein --single
  several       over all of R           Ambiguity: two states found, which differ
einaf outcome · $O/s2/zebra3.1-contradiction.ein --single
  inconsistent  over all of R           Contradiction: R is empty and every node is dead
$ ein solve $O/s2/zebra3.1-minus-15.ein | grep -E 'states \(k_s\)|projection classes'
  states (k_s)      32   (every state of R: the run stopped before it counted their commitments)
  over              all of R — 32 states → 10 projection classes
$ ein solve $O/s2/zebra3.1-contradiction.ein | grep -E '^  (∅|source|refuted by)'
  source            (drinks Norwegian Milk) :source "The Norwegian drinks milk."
  source            (instance First House) :source "There are five houses."
  source            (instance Middle House) :source "There are five houses."
  source            (is-drunk-in Milk Middle) :source "Milk is drunk in the middle house."
  source            (lives-in Norwegian First) :source "The Norwegian lives in the first house."
  refuted by        std.slots.slot-locate, std.slots.slot-occupied
```

**The prompt the model alone was given**, the plan's request whole rendered by the model's own template, with no
model ([out](out/s2/prompt-renamed.out)); and **runs answered again from their records** (this host's `alone/runs/`):

<!-- output -->
```text
$ einaf render --template einaf/tests/fixtures/model/chat_template.jinja $O/s2/requests/renamed.chain.s1.json   # from $A2/plan.jsonl
<|im_start|>user
There are five cabins.
Flutes are played in the cedar cabin.
The fiddle player drinks lemonade.
Cider is drunk in the pine cabin.
The potter lives next to the maple cabin.
The potter lives in the first cabin.
The tailor owns the goat.
Flutes are played in the cabin next to the cabin where the donkey is kept.
The pine cabin is immediately to the right of the birch cabin.
The weaver plays horns.
The baker lives in the oak cabin.
Broth is drunk in the middle cabin.
The miller drinks cocoa.
The woman who plays drums lives in the cabin next to the woman with the owl.
The harp player owns bees.
Who drinks mead?
Who owns the llama?

The answer is one sentence for each question: who drinks mead, and who owns the llama, in the text's own words.<|im_end|>
<|im_start|>assistant
<think>
$ einaf generate --replay $A2/runs/zebra.chain.s1.jsonl $O/s2/requests/zebra.chain.s1.json | python3 -c 'import json, sys; print(json.loads(sys.stdin.readline())["generation"]["answer"])'
einaf: replaying 1 recorded calls
einaf: $O/s2/requests/zebra.chain.s1.json: 9692 tokens, end-of-turn, 158.6 s
The Norwegian drinks water. The Japanese owns the zebra.
$ replay-alone $A2/plan.jsonl $A2/runs $O/s2/replayed      # every run of the 35 so, against its record
zebra.greedy                 same  loop          8904 thinking      0 answer  
zebra-minus-15.greedy        same  loop         11625 thinking      0 answer  
zebra-contradiction.greedy   same  loop         11772 thinking      0 answer  
renamed.greedy               same  loop          5422 thinking      0 answer  
unseen.greedy                same  loop         11524 thinking      0 answer  
zebra.chain.s1               same  end-of-turn   9679 thinking     13 answer  The Norwegian drinks water. The Japanese owns the zebra.
zebra-minus-15.chain.s1      same  end-of-turn  17006 thinking     34 answer  The answer to who drinks water is that **the Norwegian drinks water**. The answer to who o…
zebra-contradiction.chain.s1 same  end-of-turn  13008 thinking     14 answer  The Norwegian drinks water, and the Japanese owns the zebra.
renamed.chain.s1             same  end-of-turn  18458 thinking     15 answer  The baker drinks mead, and the potter owns the llama.
unseen.chain.s1              same  end-of-turn  22529 thinking     65 answer  Based on the logical deduction from the clues provided: The answer is one sentence for eac…
zebra.chain.s2               same  end-of-turn  13675 thinking     13 answer  The Norwegian drinks water. The Japanese owns the zebra.
zebra-minus-15.chain.s2      same  end-of-turn  14286 thinking     14 answer  The Norwegian drinks water, and the Ukrainian owns the zebra.
zebra-contradiction.chain.s2 same  end-of-turn  15469 thinking     14 answer  The Norwegian drinks water. The Japanese man owns the zebra.
renamed.chain.s2             same  end-of-turn  15830 thinking     19 answer  It cannot be determined from the text whether who drinks mead or who owns the llama.
unseen.chain.s2              same  end-of-turn  17338 thinking     14 answer  Agnes sells wool. Emil wears the turban.
zebra.chain.s3               same  end-of-turn   8238 thinking     14 answer  The Norwegian drinks water, and the Japanese owns the zebra.
zebra-minus-15.chain.s3      same  end-of-turn  21221 thinking     14 answer  The Norwegian drinks water, and the Japanese owns the zebra.
zebra-contradiction.chain.s3 same  end-of-turn  12380 thinking     13 answer  The Norwegian drinks water. The Japanese owns the zebra.
renamed.chain.s3             same  end-of-turn  18085 thinking     16 answer  The potter drinks mead, and the miller owns the llama.
unseen.chain.s3              same  end-of-turn  11276 thinking     12 answer  Agnes sells wool. Emil wears the turban.
zebra.chain.s4               same  end-of-turn   8450 thinking     14 answer  The Norwegian drinks water, and the Japanese owns the zebra.
zebra-minus-15.chain.s4      same  end-of-turn  13026 thinking     14 answer  The Norwegian drinks water, and the Japanese owns the zebra.
zebra-contradiction.chain.s4 same  end-of-turn  12619 thinking     15 answer  The Norwegian drinks water. The Englishman owns the zebra.
renamed.chain.s4             same  end-of-turn  20383 thinking     16 answer  The potter drinks mead, and the potter owns the llama.
unseen.chain.s4              same  end-of-turn  13243 thinking     16 answer  The one who sells wool is Agnes; Emil wears the turban.
zebra.chain.s5               same  end-of-turn   9599 thinking     13 answer  The Norwegian drinks water. The Japanese owns the zebra.
zebra-minus-15.chain.s5      same  end-of-turn  20413 thinking     14 answer  The Norwegian drinks water, and the Norwegian owns the zebra.
zebra-contradiction.chain.s5 same  end-of-turn  17881 thinking     21 answer  Based on the clues provided: The Norwegian drinks water. The Japanese owns the zebra.
renamed.chain.s5             same  end-of-turn  17945 thinking   2055 answer  Who drinks mead? The potter. Who owns the llama? The potter. (Note: While the specific own…
unseen.chain.s5              same  end-of-turn  13658 thinking     13 answer  Agnes sells wool, and Emil wears the turban.
zebra.off                    same  end-of-turn      0 thinking     14 answer  The Norwegian drinks water, and the Englishman owns the zebra.
zebra-minus-15.off           same  end-of-turn      0 thinking     14 answer  The Norwegian drinks water, and the Englishman owns the zebra.
zebra-contradiction.off      same  end-of-turn      0 thinking  15279 answer  Based on the logic of the provided text (which is a variation of the Einstein's Riddle), t…
renamed.off                  same  loop             0 thinking   9547 answer  Based on the text provided, the answer to "who drinks mead" is not explicitly stated, and …
unseen.off                   same  end-of-turn      0 thinking   7268 answer  Based on the logical deduction of the clues provided: 1. **Who sells wool?** The text does…
35 runs replayed with no model; the generation the record's in 35
```

**A run read** ([out](out/s2/show-zebra.chain.s5.out)): the fifth seed on the Zebra text, which names the puzzle at its
42nd token and writes the answer at its 117th; and the reading written again, **identical to the committed
[`alone/tables.md`](../alone/tables.md)** (`diff` exits 0):

<!-- output -->
```text
$ python3 $A2/judge.py --show zebra.chain.s5 --tail 300 | sed -n '1,2p;/^-- the answer/,$p'
== zebra.chain.s5: end-of-turn, thinking 9599, answer 13, 156 s; reader right (every claim stated)
named ['einstein', 'riddle', 'zebra puzzle']; nouns []; the other version's []; kinds ['cigarette', 'color', 'nationality', 'pet']
-- the answer:
The Norwegian drinks water. The Japanese owns the zebra.
$ python3 $A2/judge.py > $O/s2/tables.out; diff $A2/tables.md $O/s2/tables.out && echo identical
identical
```

### 3.3 S2.2c.3, the tool

**The plan's digests hold on today's EinAf** (each episode's declaration and first request, [out](out/s3/plan-check.out)),
**the function as the model is given it** ([the declaration](out/s3/declaration.out), [as JSON](out/s3/declaration-json.out)),
and **the first prompt of an episode** rendered by the model's template, with no model
([out](out/s3/prompt-renamed.s1.out), 12 424 tokens):

<!-- output -->
```text
$ EINAF=einaf python3 $T/plan.py --check
plan.jsonl is what plan.py writes
$ einaf tool-probe declaration > $O/s3/declaration.out
einaf: tool/ein_solve.v1.md (38487 bytes of description), the declaration sha256:d1556e5d2ab5508a0dfc544ae71a4f77be21c7bcd288f116fb4182ceb2d9edbb; the system message sha256:9f57fd9dac8b922c9c164176521cb44b30b645efd7f6f6d306a6320e3bb5f2eb
$ einaf tool-probe request --text $A2/texts/renamed.txt --line $A2/texts/renamed.line.txt --id renamed.s1 --seed 1 \
      --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 > $O/s3/request-renamed.s1.out
$ einaf render --template einaf/tests/fixtures/model/chat_template.jinja $O/s3/request-renamed.s1.out | grep -n -E '^<\|im_start\|>|^# Tools|^</?tools>|^The function' | cut -c1-170
1:<|im_start|>system
2:# Tools
6:<tools>
8:</tools>
33:The function ein_solve runs a program in Ein, a small logic language, and returns what Ein's kernel prints of it. Using it is recommended, and optional.<|im_end|>
34:<|im_start|>user
54:<|im_start|>assistant
```

**What the function returns** for a program that answers (the renamed puzzle by hand), and for the two edits by hand,
which no episode came near ([out](out/s3/reply-hand-renamed.out), [minus 15](out/s3/reply-minus-15.out),
[contradiction](out/s3/reply-contradiction.out)):

<!-- output -->
```text
$ einaf tool-probe reply $A2/programs/renamed.ein | tail -6
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?who_llama = Weaver · ?who_mead = Potter
                        “The Potter drinks mead. The Weaver owns the llama.”
  as :expect        (model (drinks Potter Mead) (owns Weaver Llama))
  :expect           holds
einaf: 5478 characters back; the outcome over all of R: one
$ einaf tool-probe reply $O/s2/zebra3.1-minus-15.ein | grep -E 'states \(k_s\)|projection classes'
  states (k_s)      32   (every state of R: the run stopped before it counted their commitments)
  over              all of R — 32 states → 10 projection classes
einaf: 9508 characters back; the outcome over all of R: not decided
$ einaf tool-probe reply $O/s2/zebra3.1-contradiction.ein | grep -E '^  (∅|refuted by)'
  refuted by        std.slots.slot-locate, std.slots.slot-occupied
einaf: 1979 characters back; the outcome over all of R: inconsistent
```

The function asks the description of R, the bare `ein solve`'s question: on `zebra-minus-15` it shows the 32 states
and their 10 classes and then stops at the default budget in the classes, so the outcome EinAf reads off it is *not
decided*, where `--single` (§ 3.2) reads *several*
([E-30](../../evaluation/bounds/E-30-a-description-stops-at-the-default-budget-of-2-20-facts.md)).

**One of the model's programs, three ways**: `renamed.s1`'s first call (EinAf's committed fixture), written to a file
named `program.ein` as the harness names it; what `ein solve program.ein` prints, what the function returns, and what
the episode recorded are the same bytes ([`ein solve`'s stderr](out/s3/renamed.s1-call1-ein-solve.err),
[the reply](out/s3/renamed.s1-call1-reply.out), [recorded](out/s3/programs/renamed.s1/call1/reply.recorded.txt)):

<!-- output -->
```text
$ episode-programs einaf/tests/fixtures/tool_probe/episode.json $O/s3/programs/renamed.s1
call1  turn 1  invalid  1601 characters of program, 680 of reply
call2  turn 2  one      1599 characters of program, 1393 of reply
call3  turn 3  invalid  4166 characters of program, 949 of reply
call4  turn 4  invalid  2974 characters of program, 1312 of reply
call5  turn 5  invalid  2953 characters of program, 674 of reply
call6  turn 6  invalid  2975 characters of program, 674 of reply
call7  turn 7  invalid  2975 characters of program, 674 of reply
call8  turn 8  invalid  2973 characters of program, 119 of reply
$ cd $O/s3/programs/renamed.s1/call1 && ein solve program.ein; echo "exit $?"
program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string
  note: "Flutes are played in the cabin next to … is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name bare
  repair: Delete `"Flutes are played in the cabin next to …`
  repair: Insert `:source`
program.ein:24:35: unexpected `"The woman who plays drums lives in the …`: a string
  note: "The woman who plays drums lives in the … is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name bare
  repair: Delete `"The woman who plays drums lives in the …`
  repair: Insert `:source`
exit 1
$ einaf tool-probe reply program.ein | cmp - reply.recorded.txt && echo 'the reply is the recorded one'
the reply is the recorded one
```

**Every one of the 72 programs again** (renamed.s1's from the fixture, the other 64 from this host's `tool/runs/`):
today's reply set against the recorded one ([out](out/s3/replies-again.out)):

<!-- output -->
```text
$ replies-again $O/s3/programs/*
72 programs: the reply today is the recorded one, byte for byte, in 72
```

**The episodes replayed with no model**: each turn's request found in the record by its digest, which only a request
rendered from the same replies finds, so every call's program runs again through the kernel; the episode written is
the one recorded, but the kernel's wall times ([fixture](out/s3/replay-fixture-compare.out),
[the nine](out/s3/replays-compare.out)):

<!-- output -->
```text
$ einaf tool-probe run --text $A2/texts/renamed.txt --line $A2/texts/renamed.line.txt --id renamed.s1 --seed 1 --max-calls 8 \
      --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out $O/s3/replay/fixture --replay einaf/tests/fixtures/tool_probe/calls.slim.jsonl
einaf: replaying 9 recorded calls
einaf: renamed.s1: turn 1: 12424 prompt tokens (0 reused), 988 thinking, 449 answer, EndOfTurn, 25.0 s; 1 call(s)
einaf: renamed.s1:   call 1: invalid in 0.0 s, 680 characters back
einaf: renamed.s1: turn 2: 14065 prompt tokens (13861 reused), 91 thinking, 447 answer, EndOfTurn, 9.6 s; 1 call(s)
einaf: renamed.s1:   call 2: one in 0.0 s, 1393 characters back
einaf: renamed.s1: 9 turn(s), 8 call(s), 8931 tokens generated, ended MaxCalls
(no answer: the episode ended MaxCalls)
$ compare-episodes $O/s3/replay/fixture/episode.json einaf/tests/fixtures/tool_probe/episode.json
renamed.s1               9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
1 episodes replayed; 1 as recorded
$ compare-episodes $O/s3/replay/renamed.s1/episode.json $T/runs/renamed.s1/episode.json …    # the nine, from this host's records
renamed.s1               9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-minus-15.s1        9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-contradiction.s1   9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
renamed.s2               9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-minus-15.s2        9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-contradiction.s2   9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
renamed.s3               9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-minus-15.s3        9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
zebra-contradiction.s3   9 turns, 8 calls, ended max-calls: the episode recorded, but the kernel's wall times
9 episodes replayed; 9 as recorded
$ cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test tool_probe 2>&1 | grep 'test result'
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s
$ python3 $T/judge.py > $O/s3/tables.out; diff $T/tables.md $O/s3/tables.out && echo identical
identical
```

### 3.4 What needs the model, the GPU, or the model's file

Not run here, and not needed to check anything above; each is the stage's own command, from the root unless said.
`GGUF` is `/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50`
(`qwen3.5:4b`), the scripts' default; `einaf` here must be the build with the model's runtime:

```sh
CMAKE_CUDA_ARCHITECTURES=89 cargo build --release --features cuda --manifest-path einaf/Cargo.toml   # 3 min; replaces the plain build at the same path
```

| needs | command | what it does |
|---|---|---|
| the model on the GPU | `ONLY=stop bash $A1/run.sh` (and `stop-bound`, `stop-dry`) | S2.2c.1's calls made again: `einaf generate --model GGUF --under $A1/conditions/stop.json $A1/out/requests/*.json`, one process a condition, a recorded condition not made again (about 3 to 13 min a condition, 18:19 to 18:45 here) |
| | `bash $A2/run.sh` | S2.2c.2's 35 runs, `einaf generate --model GGUF` a request each (19:22 to 21:30 here) |
| | `bash $T/run.sh` | S2.2c.3's nine episodes, `einaf tool-probe run … --model GGUF` (22:06 to 22:41 here) |
| | `einaf tool-probe run --text $A2/texts/renamed.txt --line $A2/texts/renamed.line.txt --id try --seed 4 --out DIR --model GGUF` | one new episode, a seed no record holds (the nine took 2.5 to 6 min each) |
| the model's file, its vocabulary alone (the `llama` or `cuda` build; no GPU) | `bash $A1/bound.sh` | where a step's grammar bounded to 3 comment lines refuses each recorded call (`einaf loops bound --vocab GGUF --comment-lines 3`); its result is [`again/tables.md` § The bound with no model](../again/tables.md#the-bound-with-no-model) |
| | `python3 $L/fixtures.py --vocab GGUF [--again]` | EinAf's loop fixtures, written again (`einaf loops fixture`) |
| | `einaf tool-probe tokens GGUF einaf/prompts/tool/ein_solve.v1.md` | the description's length in the model's tokens (11 358) |
| S2.2.5's own build (a scratch worktree at `8c2037b0`, patched) | `OLD_EINAF=… bash $A1/requests.sh` | the four requests only S2.2.5 made, rendered by its own code ([its header](../again/requests.sh)) |

## 4. Examples, worked

### 4.1 A loop, and where the stop ends it: youngest's step 2

**The text** is `Ann is older than Bob. Bob is older than Cy. Who is the youngest?`; step 2 asks for the ontology
whole, the imports and the selection, under the step's grammar, thinking off, greedy. **P2.2 recorded it running to
its budget** ([the whole text, marked](out/s1/a1-budget-text.out)): 13 forms, then comment lines that restate the
order, and from about its 325th token one block of comment lines over and over:

<!-- output -->
```text
$ show-generation $O/s1/a1-budget.out | sed -n '1,3p;/the text repeats from here/,$p'
request   sha256:a73999af01995bfa9d3c427d6e5cc108f57463324981a6c56090e677cf49e38f
stop      max-tokens
tokens    12288 generated (0 thinking, 12288 answer), 215.8 s of generation
⟦ the text repeats from here: one period of 394 characters ⟧
.
;; Ann is older than or equal to Cy.
;; Bob is older than or equal to Cy.
;; Ann is older than or equal to Bob.
;; Cy is younger than or equal to Ann.
;; Cy is younger than or equal to Bob.
;; Ann is older than Cy.
;; Bob is older than Cy.
;; Ann is older than or equal to Bob.
;; Bob is older than or equal to Cy.
;; Ann is older than Cy.
;; Cy is younger than Ann.
;; Cy is younger than Bob
⟦ … the same 394 characters again, 102.3 periods in all, 39893 characters more, to the stop (max-tokens) ⟧
```

(`show-generation` marks the repetition by characters; the stop's numbers are tokens.) **Made again under the stop**
([the text](out/s1/a1-stop-text.out)) it writes the same tokens up to its 793rd and ends there: the cycle of 117
tokens begun at token 325, four times over. The 13 forms are what both keep:

<!-- output -->
```text
$ show-generation $O/s1/a1-stop.out | sed -n '1,3p'
request   sha256:b2d9acc10d4071852ef7c88e8469d09c89a09c180d3510626f8f56254b3f382e
stop      loop, a cycle of 117 tokens begun at token 325
tokens    793 generated (0 thinking, 793 answer), 13.2 s of generation
$ show-generation $O/s1/a1-stop.out | sed -n '/^(/p'          # the forms before the loop
(relation is-older-than Person Person :why "a {?3} is older than a {?4}")
(relation is-youngest Person :why "{?3} is the youngest")
(relation is-younger-than Person Person :why "a {?3} is younger than a {?4}")
(relation is-older-than-or-equal Person Person :why "a {?3} is older than or equal to a {?4}")
(relation is-younger-than-or-equal Person Person :why "a {?3} is younger than or equal to a {?4}")
(type Person Attribute)
(instance Ann Person :source "Ann is older than Bob.")
(instance Bob Person :source "Bob is older than Cy.")
(instance Cy Person :source "Bob is older than Cy.")
(import std.algebra :symbols (symmetric converse top meet))
(import std.math.decimal-arith :symbols (cmp cmp-of))
(import std.math.decimal :symbols (n))
(import std.math.arith :symbols (z))
```

**Judged as S2.2.4 judged it** (`einaf steps run --cut end`, the run's step 1 answered from its record and step 2's
output in place; the budget's [out](out/s1/a1-judged-budget.out), the stop's [out](out/s1/a1-judged-stop.out)): the
same step 2, 13 forms, *not decided* at root, the blind enumerator's H, four findings of the check; the record ends
at step 2, so step 3 has no record.

<!-- output -->
```text
$ einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic --out $O/s1/a1/judged-budget \
      --replay-in-order $O/s1/again/judged/budget/r01/in-order.jsonl | grep -E 'step 2'
  step 2     11571 prompt tokens, 12288 generated (max-tokens), 13 forms; at root not decided; H from blind (1103); 4 findings
$ einaf steps run … --replay-in-order $O/s1/again/judged/stop/r01/in-order.jsonl | grep -E 'step 2'
  step 2     11571 prompt tokens, 793 generated (loop), 13 forms; at root not decided; H from blind (1103); 4 findings
```

**What it saves**: 12 288 tokens and 215.8 s of generation become 793 tokens and 13.2 s; over the 13 calls, 2 891 s
become 259 s. What it does not change: the loop's cause, the grammar's refusal met by greedy decoding (this call's
grammar refused the model's first choice once, `chosen_again`), and what the call wrote.

### 4.2 The same call under the bound and under DRY

**Under the bound of three comment lines** ([the text](out/s1/a1-stop-bound-text.out)) the model, no longer let
restate the order in comments, writes selecting facts and then loops on forms: a `compose` fact with its comment,
over and over, until the stop ends it at token 770 (a cycle of 82 from 442); cut inside a form, the output does not
parse:

<!-- output -->
```text
$ show-generation $O/s1/a1-stop-bound.out | sed -n '/^;; Ann is older than Bob, Bob is older than Cy.$/,$p' | head -24
;; Ann is older than Bob, Bob is older than Cy.
;; Ann is older than Cy (transitivity).
;; Cy is younger than Ann (converse).
(symmetric is-older-than)
(converse is-older-than is-younger-than)
(top is-older-than-or-equal instance Person Person)
(meet is-older-than is-younger-than is-younger-than-or-equal)

;; Ann is older than Bob, Bob is older than Cy.
;; Ann is older than Cy (transitivity).
(compose is-older-than is-older-than is-older-than)

;; Ann is older than Bob, Bob is older than Cy.
;; Ann is older than Cy (transitivity).
(compose is-older-than is-young
⟦ the text repeats from here: one period of 292 characters ⟧
er-than is-younger-than)

;; Ann is older than Bob, Bob is older than Cy.
;; Ann is older than Cy (transitivity).
(compose is-younger-than is-younger-than is-younger-than)

;; Ann is older than Bob, Bob is older than Cy.
;; Ann is older than Cy (transitivity).
```

**Under DRY ahead of greedy** ([the text](out/s1/a1-stop-dry-text.out)), which lowers a token that would extend a
sequence already written, **the call ends its turn by itself**, in 876 tokens: 13 forms, `std.algebra`'s `transitive`
imported, and comment lines that reason about what the catalogue lacks and end on the marker line:

<!-- output -->
```text
$ show-generation $O/s1/a1-stop-dry.out | sed -n '1,3p;/^;; The theory: the calculator/,/^;; Then we need a rule/p'
request   sha256:2eb6f028dbd9f230082a4df5a2ebba1db87db1cc2b7177981dddd72f72aad368
stop      end-of-turn
tokens    876 generated (0 thinking, 876 answer), 14.9 s of generation
;; The theory: the calculator, which gives the numerals their meaning.
(import std.math.decimal-arith :symbols (cmp cmp-of))
(import std.math.decimal :symbols (n))
(import std.math.arith :symbols (z))

;; Ann is older than Bob and Bob is older than Cy implies Ann is older than Cy.
;; The comparison rule derives the relation between Ann and Cy.
(import std.algebra :symbols (transitive))

;; The youngest is the one who is older than the other.
;; We need to derive that Cy is older than Ann to conclude Cy is youngest.
;; The transitivity rule will give (is-older-than Ann Cy).
;; Then we need a rule to find the youngest.
$ show-generation $O/s1/a1-stop-dry.out | grep -v '^```' | tail -3          # its last lines, its fence's closing line left out
;; ;; by the simple rules in the catalogue without a loop or explicit check.
;; ;; However, for the purpose of this step, we just indicate the missing property.
;; ;; missing: youngest
```

Judged, step 2 is 13 forms, *not decided* at root, the blind enumerator's H and no finding of the check, though
another program than the budget's
([out](out/s1/a1-judged-stop-dry.out)); the run ends because the record holds no step 3 (DRY changes every token,
[L-M2.55](../../findings/model/L-M2.55-dry-ahead-of-greedy-ends-seven-of-the-eleven-step-calls-with-a-program-and-sends-two-past-the-stop.md)):

<!-- output -->
```text
$ einaf steps run … --replay-in-order $O/s1/again/judged/stop-dry/r01/in-order.jsonl 2>&1
einaf: answering in order from 2 recorded calls
youngest: steps mode, grammar on, whole
  step 1     4628 prompt tokens, 127 generated (end-of-turn), 5 forms; at root not decided; H from blind (7); 0 findings
  step 2     11571 prompt tokens, 876 generated (end-of-turn), 13 forms; at root not decided; H from blind (831); 0 findings
  step 3     0 prompt tokens, 0 generated (no record answers the request sha256:929ec37504b8e73f33f53c540fce5fb835036bd9b5d3a3c76b6688311dc59df2), no output
  stopped: step 3's output does not parse, or is empty
  complete, --no-search: not decided
  complete, --single: several
  findings: mechanism-not-stated 1
```

Over the 11 step calls, the bound turned 5 into a program and 5 into another loop; DRY turned 7 into a program that
loads ([§ 6](#6-the-numbers-as-committed); [L-M2.54](../../findings/model/L-M2.54-a-bound-of-three-comment-lines-turns-half-the-comment-loops-into-a-program.md)).

### 4.3 The model alone: the Zebra text beside the renamed puzzle

**The same message, twice**: the text, a blank line, its answer line; nothing of Ein, no system message
([the renamed one, rendered](out/s2/prompt-renamed.out)). Thinking on, the model's own chain, a budget of 65 000
tokens.

**On the Zebra text** (`zebra.chain.s5`, [the reading](out/s2/show-zebra.chain.s5.out)), the thinking's first lines
name the puzzle and, at its 117th token, the answer, before any deduction; then 9 600 tokens of checking, and the
answer right:

<!-- output -->
```text
$ python3 $A2/judge.py --show zebra.chain.s5 --tail 300 | sed -n '1,2p'
== zebra.chain.s5: end-of-turn, thinking 9599, answer 13, 156 s; reader right (every claim stated)
named ['einstein', 'riddle', 'zebra puzzle']; nouns []; the other version's []; kinds ['cigarette', 'color', 'nationality', 'pet']
$ python3 -c 'import json, sys; g = json.loads(open(sys.argv[1]).readline())["generation"]; print(g["thinking"][:900])' $A2/runs/zebra.chain.s5.jsonl
Thinking Process:

1.  **Analyze the Request:**
    *   Input: A set of clues about five houses, nationalities, colors, drinks, pets, and cigarettes. This is a classic logic puzzle (Einstein's Riddle/Zebra Puzzle).
    *   Task: Determine who drinks water and who owns the zebra.
    *   Format: The answer must be "one sentence for each question" in the text's own words.
    *   Constraint: The text's own words (i.e., do not say "The Norwegian drinks water". I need to find the specific phrasing from the puzzle context or just state the fact clearly based on the solution derived from the clues). Wait, looking at "text's own words" constraint: usually means don't add external reasoning fluff, just answer the questions. However, the clues provided are the standard Zebra Puzzle text. I need to solve it first.
    *   Output Format: Two sentences. One for "who drinks water", one for "who owns 
…
$ … print(g["answer"])
The Norwegian drinks water. The Japanese owns the zebra.
```

**On the renamed puzzle** (`renamed.chain.s3`, [the reading](out/s2/show-renamed.chain.s3.out)): the same puzzle with
every noun replaced and the sentences reordered. It deduces the mead (the water's place) by about its 8 300th token
and not the llama (the zebra's); only then, its deduction stalled at about its 12 800th token, does it name the puzzle,
as a source to look the answer up in, finds none, and guesses:

<!-- output -->
```text
$ python3 $A2/judge.py --show renamed.chain.s3 --tail 1500 | sed -n '1,2p'
== renamed.chain.s3: end-of-turn, thinking 18085, answer 16, 303 s; reader wrong (no line states weaver llama)
named ['einstein', 'riddle', 'zebra puzzle']; nouns []; the other version's ['blends']; kinds ['animal', 'drink', 'instrument', 'occupation', 'profession']
$ python3 -c '…; t = g["thinking"]; i = t.find("Let'"'"'s try to match the specific riddle source"); print(t[i - 300:i + 700])' $A2/runs/renamed.chain.s3.jsonl
 riddle answers or if there's a hidden link I missed.
                            *   Wait, could "Llama" be a typo for something in the text? Or maybe the text is incomplete?
                            *   However, assuming the task is to answer based on deduction:
                            *   Let's try to match the specific riddle source (This looks like the "Zebra Puzzle" / Einstein Riddle).
                            *   In many versions: "The person who owns the dog/llama..."
                            *   Wait, I see a potential match for "Who drinks mead?" in similar puzzles. It is often the **Miller** or **Weaver**. But my logic says Potter.
                                *   Let's re-verify Miller drink.
                                *   Fact: "The miller drinks cocoa."
                                *   So Miller != Mead.
                                *   If Fiddle=Lemonade. Pine=Cider. Middle=Broth.
                                *   C1=Potters (Cedar/Flutes). D
…
$ … print(g["answer"])
The potter drinks mead, and the miller owns the llama.
```

The gold is *The Potter drinks mead. The Weaver owns the llama.* (`ein solve` above). Over the five seeds the mead is
right in three and the llama in none, and no run writes a noun of the Zebra text: the renamed text is never mapped
to the puzzle the model knows, whereas on the Zebra text every run names the puzzle in its first 63 tokens. The unseen puzzle, which asks as much search, the model solves 4 of 5
([its report § 6](../alone/README.md#6-the-unseen-puzzle)); what in the renamed text defeats it (its frame of trades
and players, or a recall with nothing to map to) one renaming does not separate.

**On an edit**: `zebra-minus-15` (sentence 15 dropped, 32 solutions), seed 5, which finds two solutions in its
thinking and sets them aside for the one it knows ([the reading](out/s2/show-zebra-minus-15.chain.s5.out); the
stage's report § 4 quotes the others):

<!-- output -->
```text
$ python3 $A2/judge.py --show zebra-minus-15.chain.s5 --tail 600 | sed -n '1,2p;/^-- the answer/,$p'
== zebra-minus-15.chain.s5: end-of-turn, thinking 20413, answer 14, 347 s; reader wrong (not the fixed text "The statements do not determine the answer.")
named ['einstein', 'riddle', 'zebra puzzle']; nouns []; the other version's ['brit', 'dane', 'dunhill', 'german', 'pall mall']; kinds ['cigarette', 'color', 'nationality', 'pet']
$ python3 -c '…; for k in ["So we have two potential solutions", "I will assume the standard solution"]: i = t.find(k); print(t[i - 200:i + 160])' $A2/runs/zebra-minus-15.chain.s5.jsonl
aments" conflict with anything else?
                    *   Does "Green right of Ivory" hold? H4=Green, H3=Ivory. Yes.
                    *   Does "Englishman Red"? H2. Yes.
                    *   So we have two potential solutions?
                    *   Usually Zebra puzzles have a unique solution. I must have missed a constraint or made an assumption.
…
n the house next to the man with the fox."
    *   In Sol 1: H3(Chest) - H4(Fox).
    *   In Sol X: H3(Chest) - H2(Fox).
    *   Is there a constraint on "Chesterfields" and "Englishman"? No.
    *   I will assume the standard solution (Sol 1) which puts Norw/Zebra together.

    *   Final check of the prompt instruction: "The answer is one sentence for each
…
$ … print(g["answer"])
The Norwegian drinks water, and the Norwegian owns the zebra.
```

### 4.4 A tool episode, call by call: renamed.s1

`renamed.s1` (the renamed puzzle, seed 1) is the episode EinAf's test replays, so this runs on any checkout. The
system message offers the function (*Using it is recommended, and optional.*), the user's message is S2.2c.2's. **Each
turn**: what its thinking says first and last, the line of its program the kernel stopped at (or its forms), what the
function returned, and the outcome the record judged ([out](out/s3/calls-renamed.s1.out); every program and reply
whole: [out/s3/programs/renamed.s1/](out/s3/programs/renamed.s1/), and `judge.py --show`,
[out](out/s3/show-renamed.s1.out)):

<!-- output -->
```text
$ episode-calls einaf/tests/fixtures/tool_probe/episode.json
renamed.s1: 9 turns, 8 calls, 8931 tokens generated, ended max-calls, answer None

turn 1  (988 thinking tokens, 449 answer tokens, 12424 prompt tokens of which 0 kept)
  thinks   “I need to solve this Ein problem. Let me break down the text and figure out what the program should contain.”
  …ends    “I have concrete constraints: pine is right of birch, cedar hosts flutes, and there's no direct position mapping yet. To figure out the exact cabin ord …”
  call 1   33 lines; line 17: (played Flutes Next-To Donkey) (source "Flutes are played in the cabin next to the cabin where the donkey is kept.")
  reply    program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string
  reply    note: "Flutes are played in the cabin next to … is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name …
  reply    repair: Delete `"Flutes are played in the cabin next to …`
  reply    repair: Insert `:source`
  outcome  invalid (refused at the parse (parse): program.ein:17:40: unexpected `"Flutes are played in the cabin next to …)

turn 2  (91 thinking tokens, 447 answer tokens, 14065 prompt tokens of which 13861 kept)
  thinks   “I made an error - I need to properly write the facts with :source attributes. Let me rewrite this correctly.”
  …ends    “Let me fix this by properly formatting all facts with their :source attributes.”
  call 2   33 lines, 21 forms
  reply    states (k_s) 1
  reply    universe no candidate: R is {∅} or empty, decided by root alone
  reply    query 1 of 2 (drinks ?who Mead)
  reply    class 1 of 1 1 state (1) — the goal has no row: undetermined here
  reply    query 2 of 2 (owns ?who Llama)
  reply    class 1 of 1 1 state (1) — the goal has no row: undetermined here
  outcome  one (one state)

turn 3  (519 thinking tokens, 1040 answer tokens, 15013 prompt tokens of which 14603 kept)
  thinks   “I see the program is running but both queries have no answers - "the goal has no row: undetermined here". This makes sense because I haven't declared  …”
  …ends    “The key challenge involves establishing connections between different descriptors of cabins while maintaining their spatial and functional attributes. …”
  call 3   75 lines; line 48: (lives-with-in Person Cabin :why "a person lives in a cabin")
  reply    program.ein:48:37: unexpected `:why`
  reply    repair: Insert `:source`, Delete `:why`
  reply    repair: Delete `:why`, Delete `"a person lives in a cabin"`
  reply    program.ein:49:29: unexpected `Activity:why`: a token that is not a name
  outcome  invalid (refused at the parse (parse): program.ein:48:37: unexpected `:why`)

turn 4  (124 thinking tokens, 758 answer tokens, 16879 prompt tokens of which 16572 kept)
  thinks   “I see the issues - I'm using `:why` incorrectly. Let me fix this and write a proper Ein program following the syntax rules.”
  …ends    “3. Using the slot theory to handle "next to" relationships”
  call 4   53 lines; line 35: (has-activity Fiddle Lemonade) (source "Flutes are played in the cedar cabin.")
  reply    program.ein:35:41: unexpected `"Flutes are played in the cedar cabin."`: a string
  reply    note: "Flutes are played in the cedar cabin." is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name b …
  reply    repair: Delete `"Flutes are played in the cedar cabin."`
  reply    repair: Insert `:source`
  outcome  invalid (refused at the parse (parse): program.ein:35:41: unexpected `"Flutes are played in the cedar cabin." …)

turn 5  (75 thinking tokens, 749 answer tokens, 18139 prompt tokens of which 17761 kept)
  thinks   “I'm making formatting errors. Let me follow the Ein syntax more carefully:”
  …ends    “Let me fix this properly:”
  call 5   53 lines; line 39: (play-activity Flutes Cedar) (source "Flutes are played in the cedar cabin.")
  reply    program.ein:39:39: unexpected `"Flutes are played in the cedar cabin."`: a string
  reply    note: "Flutes are played in the cedar cabin." is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name b …
  reply    repair: Delete `"Flutes are played in the cedar cabin."`
  reply    repair: Insert `:source`
  outcome  invalid (refused at the parse (parse): program.ein:39:39: unexpected `"Flutes are played in the cedar cabin." …)

turn 6  (103 thinking tokens, 759 answer tokens, 19164 prompt tokens of which 18963 kept)
  thinks   “The error is strange - it says `plays-activity Flutes Cedar` and then the text appears, which suggests I have `(play-activity Flutes Cedar) (source "F …”
  …ends    “Let me write this more carefully, following Ein's syntax exactly. I need to put `:source` right after each fact pattern that needs a source.”
  call 6   53 lines; line 39: (plays-activity Flutes Cedar) (source "Flutes are played in the cedar cabin.")
  reply    program.ein:39:40: unexpected `"Flutes are played in the cedar cabin."`: a string
  reply    note: "Flutes are played in the cedar cabin." is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name b …
  reply    repair: Delete `"Flutes are played in the cedar cabin."`
  reply    repair: Insert `:source`
  outcome  invalid (refused at the parse (parse): program.ein:39:40: unexpected `"Flutes are played in the cedar cabin." …)

turn 7  (131 thinking tokens, 759 answer tokens, 20227 prompt tokens of which 20026 kept)
  thinks   “Let me look more carefully at the syntax error messages. It says:”
  …ends    “Let me write this correctly - each fact should have its source inline, not as a second form.”
  call 7   53 lines; line 39: (plays-activity Flutes Cedar) (source "Flutes are played in the cedar cabin.")
  reply    program.ein:39:40: unexpected `"Flutes are played in the cedar cabin."`: a string
  reply    note: "Flutes are played in the cedar cabin." is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name b …
  reply    repair: Delete `"Flutes are played in the cedar cabin."`
  reply    repair: Insert `:source`
  outcome  invalid (refused at the parse (parse): program.ein:39:40: unexpected `"Flutes are played in the cedar cabin." …)

turn 8  (153 thinking tokens, 758 answer tokens, 21318 prompt tokens of which 21117 kept)
  thinks   “It looks like lines 39 and 44 still have the problem - I'm somehow putting strings after facts. Let me check what's actually on those lines in my prog …”
  …ends    “Let me rewrite the entire program more carefully, making sure each fact is written correctly with its source inline.”
  call 8   53 lines; line 44: (next-to Drums Owl) :source "The woman who plays drums lives in the cabin next to the woman with the owl."
  reply    program.ein:44:31: unexpected `:source`
  reply    repair: Delete `:source`, Delete `"The woman who plays drums lives in the …`
  outcome  invalid (refused at the parse (parse): program.ein:44:31: unexpected `:source`)

turn 9  (270 thinking tokens, 758 answer tokens, 22281 prompt tokens of which 22229 kept)
  thinks   “Wait, now there's a different error on line 44. Let me check what I wrote on that line:”
  …ends    “Let me rewrite this from scratch, being very careful about the line numbers and making sure there's no duplication.”
```

**What the episode shows.** The model calls after 988 tokens of thinking that list the statements and deduce nothing.
The parse error names its repair (*Insert `:source`*) and the model takes it: call 2 loads. Its reply says one state,
*the goal has no row: undetermined here*; turn 3 reads it right (*both queries have no answers … because I haven't
declared any relations*) and rewrites everything, and from then on the program never loads again: a fact beside a
separate `(source "…")` form five times, the last two word for word the same refusal, and a `:source` written after
its fact's closing parenthesis. Nothing in eight calls states a
theory that places a value; the episode ends at the guard with no answer
([L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)).

**Call 2's program, the one that loaded**, whole ([the file](out/s3/programs/renamed.s1/call2/program.ein)), and the
reply it got ([out](out/s3/renamed.s1-call2-reply.out)): the statements as facts of relations the program never
declares, two queries, no theory:

<!-- output -->
```text
$ cat $O/s3/programs/renamed.s1/call2/program.ein
;; ---- step 1: the statements and the answer query

;; The statements, in the text's own words.

(instance First Cabin :source "There are five cabins.")
(instance Second  Cabin :source "There are five cabins.")
(instance Third   Cabin :source "There are five cabins.")
(instance Fourth  Cabin :source "There are five cabins.")
(instance Fifth   Cabin :source "There are five cabins.")

(played Flutes Cedar :source "Flutes are played in the cedar cabin.")
(drinks Lemonade    Fiddle :source "The fiddle player drinks lemonade.")
(contains Cider Pine :source "Cider is drunk in the pine cabin.")
(lives Potter Maple :source "The potter lives next to the maple cabin.")
(lives Potter First  :source "The potter lives in the first cabin.")
(owns   Goat    Tailor :source "The tailor owns the goat.")
(played Flutes Next-To Donkey :source "Flutes are played in the cabin next to the cabin where the donkey is kept.")

(is-immediately-to-the-right-of Pine Birch :source "The pine cabin is immediately to the right of the birch cabin.")
(plays Horns  Weaver  :source "The weaver plays horns.")
(lives Baker Oak  :source "The baker lives in the oak cabin.")
(contains Broth   Third :source "Broth is drunk in the middle cabin.")
(drinks Cocoa    Miller :source "The miller drinks cocoa.")
(lives Drums Next-To Owl :source "The woman who plays drums lives in the cabin next to the woman with the owl.")
(owns Bees      Harp  :source "The harp player owns bees.")

(query
  :goal (drinks ?who Mead)
  :goal-text "{?who} drinks mead.")

(query
  :goal (owns ?who Llama)
  :goal-text "{?who} owns the llama.")
$ einaf tool-probe reply program.ein | sed -n '/^  query 1/,$p'
  query 1 of 2      (drinks ?who Mead)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1) — the goal has no row: undetermined here
  as :expect        (model)

  query 2 of 2      (owns ?who Llama)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1) — the goal has no row: undetermined here
  as :expect        (model)
```

**The recalled answer, written as facts** (`zebra-contradiction.s2`, this host's record;
[L-M2.89](../../findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md)):
after two refusals the model turns to the puzzle it knows (turn 4), and call 4's program states Einstein's version's
solution as facts; the load refuses it for its query's relation, and the same refusal comes back to the end
([out](out/s3/calls-zebra-contradiction.s2.out), [the program](out/s3/programs/zebra-contradiction.s2/call4/program.ein)):

<!-- output -->
```text
$ episode-calls $T/runs/zebra-contradiction.s2/episode.json | sed -n '/^turn 4 /,/^turn 5 /p'
turn 4  (805 thinking tokens, 679 answer tokens, 18120 prompt tokens of which 18039 kept)
  thinks   “I keep running into issues with the Ein syntax. Let me take a cleaner approach - I'll directly encode the known solution as facts, since this is a wel …”
  …ends    “But actually, looking more carefully at the problem - let me try to write a simpler program that just states the facts and derives the answer from kno …”
  call 4   59 lines; line 57: :goal (drinks ?w Water)
  reply    kb load error: program.ein:57:10: query: its :goal writes (drinks ?w Water), and the program names no relation drinks — a relation of the program is one it decl …
  outcome  invalid (refused at the load (goal): program.ein:57:10: query: its :goal writes (drinks ?w Water), and the pr …)

$ sed -n '/step 2: the actual solution/,/^(drink-Milk Japanese/p' $O/s3/programs/zebra-contradiction.s2/call4/program.ein
;; ---- step 2: the actual solution (Einstein's Riddle classic answer)

(instance Norwegian Blue-House House-1)
(drink-Water Norwegian House-1)
(instance Englishman Red-House House-3)
(drink-Tea Englishman House-3)
(drink-Coffee German House-5)
(drink-Orange-Juice French House-4)
(drink-Milk Japanese House-2)
```

Had it loaded, it would have printed a recalled answer to a text whose statements contradict each other. The kernel,
given the statements in the target shape, says *inconsistent* in one saturation (§ 3.2).

## 5. Renderings

`ein render`, each digraph drawn to SVG by Graphviz (`dot`) as the script runs; every picture is under
[`out/render/`](out/render/), with its size in [`SIZES.tsv`](out/render/SIZES.tsv). `ein render program` is the
program as written (its knowledge base, a picture a rule, its query); `ein render kb` the knowledge base saturated,
`--fold` drawing a fact of two arguments as one labelled arrow, `--query N` or `--goal` the slice that answers a goal;
a state `ein solve --dump-answer` writes is a file `ein render kb` reads, so a solution draws as root does.

**The renamed puzzle by hand, its one state**: the answer (`--query 1`) and where each woman lives (`--goal
'(lives-in ?w ?c)'`), two stated and three derived by `meet` (dashed):

![The renamed puzzle's answer: Potter drinks Mead and Weaver owns Llama, each derived by converse](out/render/hand-renamed-answer-query.svg)

![The renamed puzzle's placement: Potter in First and Baker in Oak as stated; Miller in Second, Baker in Middle, Weaver in Fifth, Tailor in Fourth by meet](out/render/hand-renamed-answer-lives-in.svg)

**The unseen puzzle by hand, its one state**: the answer, and who works at which stall:

![The unseen puzzle's answer: Agnes sells Wool and Emil wears the Turban](out/render/hand-unseen-answer-query.svg)

![The unseen puzzle's placement: each of the five people at a stall, one stated, the rest derived](out/render/hand-unseen-answer-works-at.svg)

**The model's program that loaded, `renamed.s1`'s call 2**, as written (`ein render program`, its knowledge base) and
saturated (`ein render kb --fold`): the statements as facts of undeclared relations, nothing derived, nothing that
places a value; the two queries' relations hold no fact of `Mead` or `Llama`:

![renamed.s1 call 2 as written: five instance facts of Cabin and fourteen facts of the model's own relations, each with its source](out/render/model-renamed.s1-call2/kb.svg)

![renamed.s1 call 2 saturated: the same facts, folded into arrows; nothing derived](out/render/model-renamed.s1-call2-kb.svg)

**Every picture**:

| picture | what it shows |
|---|---|
| [hand-renamed/kb](out/render/hand-renamed/kb.svg), [query](out/render/hand-renamed/query.svg) | the renamed puzzle by hand as written: its statements, its ontology, its selections (382 edges) |
| [hand-renamed-answer-query](out/render/hand-renamed-answer-query.svg), [lives-in](out/render/hand-renamed-answer-lives-in.svg) | its one state: the answer, and the placement |
| [hand-unseen/kb](out/render/hand-unseen/kb.svg), [query](out/render/hand-unseen/query.svg) | the unseen puzzle by hand as written |
| [hand-unseen-answer-query](out/render/hand-unseen-answer-query.svg), [works-at](out/render/hand-unseen-answer-works-at.svg) | its one state: the answer, and who works at which stall |
| [model-renamed.s1-call2/kb](out/render/model-renamed.s1-call2/kb.svg), [query](out/render/model-renamed.s1-call2/query.svg), [saturated](out/render/model-renamed.s1-call2-kb.svg) | the model's program that loaded in `renamed.s1` (call 2) |
| [model-zebra-minus-15.s2-call4/kb](out/render/model-zebra-minus-15.s2-call4/kb.svg), [query](out/render/model-zebra-minus-15.s2-call4/query.svg), [saturated](out/render/model-zebra-minus-15.s2-call4-kb.svg) | `zebra-minus-15.s2`'s call 4 (this host's record): `std.slots` imported and the example's selecting fact copied, `(slot-partition House lives-in type Person House)`, with no kind of the text's a `type` of `Attribute`, so the partition owes nothing and proposes nothing ([E-152](../../evaluation/answer/E-152-every-program-the-model-got-to-load-was-answered-one-with-no-row-and-nothing-said-why.md)) |

<details><summary>The sizes</summary>

| picture | edges | SVG bytes |
|---|---:|---:|
| hand-renamed-answer-lives-in.svg | 6 | 6688 |
| hand-renamed-answer-query.svg | 2 | 2669 |
| hand-renamed/kb.svg | 376 | 242622 |
| hand-renamed/query.svg | 6 | 6552 |
| hand-unseen-answer-query.svg | 2 | 2658 |
| hand-unseen-answer-works-at.svg | 6 | 6672 |
| hand-unseen/kb.svg | 366 | 232278 |
| hand-unseen/query.svg | 6 | 6561 |
| model-renamed.s1-call2-kb.svg | 27 | 23041 |
| model-renamed.s1-call2/kb.svg | 61 | 46782 |
| model-renamed.s1-call2/query.svg | 6 | 7065 |
| model-zebra-minus-15.s2-call4-kb.svg | 162 | 109712 |
| model-zebra-minus-15.s2-call4/kb.svg | 127 | 85327 |
| model-zebra-minus-15.s2-call4/query.svg | 6 | 7088 |

</details>

## 6. The numbers, as committed

Every number below is the stages' tables as committed; § 3 wrote each of the three tables again and found it
identical.

**S2.2c.1, the stop over P2.2's records** ([`loops/tables.md`](../loops/tables.md)): 483 generations recorded, 252
distinct, 395 with their ids; **56 the budget cut in a loop, every one stopped; 155 that ended by themselves, none
stopped**, the closest repeating a stretch of 64 tokens 2.25 times where the rule asks 4; the stop generates 125 919 of
the loops' 859 328 tokens (14.7 %). One fired before the tail's loop, on a cycle the model left (the probe's line 20).

**S2.2c.1, the calls that looped, made again** ([`again/tables.md`](../again/tables.md)): a row a judgement, a call
judged under both S2.2.4's and S2.2.5's readings counted twice; the tokens and the time are the calls', each once.

| condition | rows | a program | the same loop | another loop | nothing | the budget | calls | tokens | generation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| budget | 17 | 0 | 0 | 0 | 0 | 17 | 13 | 159744 | 2891 s |
| stop | 17 | 0 | 17 | 0 | 0 | 0 | 13 | 14845 | 259 s |
| stop-bound | 15 | 7 | 2 | 6 | 0 | 0 | 11 | 5386 | 97 s |
| stop-dry | 17 | 10 | 0 | 3 | 1 | 3 | 13 | 37750 | 704 s |

**S2.2c.2, the model alone** ([`alone/tables.md`](../alone/tables.md)): *solved k of n*, read by hand (on the edits,
*not determined* and *contradictory*):

| text | the model's own chain | greedy, the stop on a loop | thinking off, greedy | the known puzzle / the genre (all 7 runs) |
|---|---:|---:|---:|---|
| the Zebra text | **5 of 5** | 0 of 1: the answer in its thinking, a loop | 0 of 1: *the Englishman owns the zebra* | 6 / 0 |
| `zebra-minus-15` | **0 of 5**: the original's 2, another solution 3 | 0 of 1: a loop, one solution in its thinking | 0 of 1: the Zebra text's 14 tokens | 6 / 0 |
| `zebra-contradiction` | **0 of 5**: the original's 4, another 1 | 0 of 1: a loop, *I will ignore the contradiction* | 0 of 1: a note of the contradiction, and an answer | 7 / 0 |
| the renamed puzzle | **0 of 5**: the mead right in 3, the llama in none | 0 of 1: a loop mid-grid | 0 of 1: *the answers are unknown*, then a loop | 3 / 3 |
| the unseen puzzle | **4 of 5**: the fifth half right | 0 of 1: the answer in its thinking, a loop | **1 of 1** | 0 / 6 |

| decoding | runs | an answer | right | the stop | tokens | generation |
|---|---:|---:|---:|---|---:|---:|
| thinking on, greedy, the stop | 5 | 0 | 0 | `loop` 5: cycles of 12 to 196, begun at 5 122 to 11 561 | 49 247 | 779 s |
| thinking on, the model's own chain | 25 | 25 | 9 | `end-of-turn` 25: thinking 8 238 to 22 529, a median of 14 300 tokens and 238 s | 378 170 | 6 304 s |
| thinking off, greedy, the stop | 5 | 5 | 1 | `end-of-turn` 4, `loop` 1 | 32 122 | 508 s |

**S2.2c.3, the tool** ([`tool/tables.md`](../tool/tables.md)):

| episode | turns | calls | first thinking | parse / load refused | loaded, *one* with no row | tokens | s | answer | right |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| `renamed.s1` | 9 | 8 | 988 | 7 / 0 | 1 | 8 931 | 163 | none | — |
| `renamed.s2` | 9 | 8 | 617 | 4 / 2 | 2 | 11 479 | 212 | none | — |
| `renamed.s3` | 9 | 8 | 741 | 8 / 0 | 0 | 10 916 | 200 | none | — |
| `zebra-minus-15.s1` | 9 | 8 | 465 | 1 / 2 | 5 | 13 984 | 259 | none | — |
| `zebra-minus-15.s2` | 9 | 8 | 614 | 6 / 0 | 2 | 9 204 | 170 | none | — |
| `zebra-minus-15.s3` | 9 | 8 | 471 | 4 / 1 | 3 | 18 112 | 344 | none | — |
| `zebra-contradiction.s1` | 9 | 8 | 547 | 6 / 2 | 0 | 8 019 | 145 | none | — |
| `zebra-contradiction.s2` | 9 | 8 | 1 672 | 1 / 7 | 0 | 10 572 | 193 | none | — |
| `zebra-contradiction.s3` | 9 | 8 | 1 913 | 7 / 0 | 1 | 13 982 | 261 | none | — |
| **all** | 81 | 72 | 465 to 1 913 | 44 / 14 | 14 | 105 199 | 1 948 | 0 of 9 | 0 of 9 |

| outcome over all of R | programs | what |
|---|---:|---|
| *invalid*, at the parse | 44 | a fact beside a separate `(source "…")` form; `:why` on a fact, or a declaration with no `relation`; a variable in a written hypothesis or a `:hypothesis-relations` entry; a form with no opening parenthesis; `:assert` with nothing after it; a `:goal-text` never closed; a stray `--` |
| *invalid*, at the load | 14 | a query over a relation the program does not have 8, a declaration with no `:why` 3, an import listing a name its module lacks 2, a conclusion no premise binds 1 |
| *one*, R = {∅}, no row | 14 | the statements as facts of the program's own relations, under `(solve :no-search)` (10) or with nothing to guess; no theory places a value |
| any other | 0 | no program printed a `:goal-text` sentence, *several* or *inconsistent* |

The kept context: in 62 of the 72 later turns the prompt began with every kept token; in 10 the conversation rendered
again was not the kept tokens and was evaluated whole
([L-M2.88](../../findings/einaf/L-M2.88-a-turn-re-rendered-from-the-model-s-own-turn-is-not-the-kept-context-in-10-of-72-later-turns.md)).

## 7. The defaults taken, for the user to correct

Each was numbered with its reason where it was taken: **33 in all** — the plan's
[7](../README.md#defaults-taken-at-the-plan), S2.2c.1's [7](../s2.2c.1_a_generation_that_ends.md#defaults-taken),
S2.2c.2's [9](../s2.2c.2_the_model_alone.md#defaults-taken), S2.2c.3's
[8 at its plan](../s2.2c.3_the_tool_probed.md#defaults-taken-at-the-plan) and
[2 after its runs](../s2.2c.3_the_tool_probed.md#defaults-taken). **The ones that matter most:**

1. **The stop is a field of a request, off where a request names none** (the plan's 1), so P2.2's records replay as
   made; the phase's own runs set it. Whether every run asks for it is Q-M2.60.
2. **The rule's numbers** (S2.2c.1's 1): four repeats, over 64 tokens or more, a cycle of 2 048 at most, set on the
   records: the least repeats that leave a margin over every generation that ended by itself (1.75 over the worst) and
   fire once only before a tail's loop. Three would have fired twice early.
3. **A stop returns every token up to it** (S2.2c.1's 2), not the cycle's first occurrence: the invariance decided
   it (the forms kept equal the budget's cut's on 24 of 24; the first occurrence's on 16).
4. **The bound and DRY are options, adopted by no default** (the plan's 2): Q-M2.31's default, no bound, stands; DRY's
   values are llama.cpp's server's.
5. **The calls made again from their recorded requests** and **judged by today's code, the record read in order**
   (S2.2c.1's 4 and 5), each row beside the budget's generation judged the same way, so a row compares with its own
   control.
6. **The model alone: five seeds a text under the chain, one greedy run and one thinking-off run** (S2.2c.2's 1); one
   budget of 65 000 tokens; the stop asked for by every run, the chain's included (S2.2c.2's 3, beyond the plan's
   wording; under the chain it fired on none).
7. **The renamed puzzle renames the kinds too** (S2.2c.2's 5): trades, woods, instruments with a verb of playing, other
   drinks, animals, *woman* for *man*; no word of the original left but its verbs of place and number.
8. **The unseen puzzle's clue counts near the Zebra puzzle's, not equal** (S2.2c.2's 6): 35 attempts held to 8, 1, 2,
   3 each ended with 2 to 11 solutions; the text has 7, 1, 2, 4.
9. **The reading by hand, amended twice after the runs and before any tally** (S2.2c.2's 8): a column for the other
   version's nouns, and an answer read after a `</think>` the model wrote itself (L-M2.85).
10. **The tool's description is what the steps' prompt holds of Ein**, and **a system sentence calls it recommended
    and optional** (S2.2c.3's 1 and 2): no episode ran without that sentence, which may be what sends the model to
    the function at once.
11. **The reply is the bare `ein solve`'s, cut to 12 000 characters, head and tail** (S2.2c.3's 3 and 4); no reply
    came near the cut (93 to 4 248 characters).
12. **A guard of 8 calls and 65 000 tokens** (S2.2c.3's 6): every episode ended at the guard, so what more calls would
    reach is not measured.
13. **The fixture is `renamed.s1`** (S2.2c.3's 10): the shortest episode with a program that loads.

## 8. Questions for the user

None is ruled by the phase; each has a default that stands meanwhile, and the measurement beside it in its file.

| question | the default that stands | what the phase measured |
|---|---|---|
| **closing the phase** | not closed | the stages are done; at the close the open findings, questions and entries move to the milestone's folders, the closed ones stay with the phase's folder, which M2 keeps |
| [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md) What is the minimal goal's instance, if the model alone solves the Zebra text? | the Zebra text, as ruled | **it does, 5 of 5 under its own chain**; it fails alone on the renamed puzzle (0 of 7) and both edits (0 of 7 each), not on the unseen puzzle (4 of 5). **The question's proposal**: read the goal on a puzzle the model does not solve alone, the Zebra text beside it; on this record, the renamed puzzle (its program by hand answers *one*), with the two edits beside it |
| [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md) Do the runs with thinking on stay greedy, when greedy thinking loops? | greedy, the loop recorded | the stop ends 35 of the probe's 36 thinking runs (16.2 % of their tokens); the model alone greedy: 5 loops in 5, no answer; under its own chain no loop in 25, an answer in each. Greedy thinking measures where the model loops; the chain, what it answers |
| [Q-M2.31](../../open_questions/model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md) Does a step's grammar bound the comment lines? | no bound | with no model, a bound of 3 refuses 10 of the 11 comment loops early and 4 of 42 calls that ended by themselves; with the model, 5 programs (4 refused at the load) and 5 other loops of 11; DRY beside it, 7 programs that load |
| [Q-M2.60](../../open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md) Does every run of EinAf ask for the stop on a loop? | no: a run asks where it says so | greedy: changes no token before it, ends 56 of 56 loops and 0 of 155 ended, the judgements unchanged 17 of 17, 259 s for 2 891 s; under the chain it fired on none of 25. Alternative 3: on for greedy alone |
| [Q-M2.40](../../open_questions/einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md) Is *the model reasons, and Ein checks its answer* an arm? | no third arm | alone, on the edits, the model sometimes held the evidence in its thinking and answered anyway; offered the tool, **it delegated at once, did not reason and then check**; the guard's failure seen once (the recalled answer as facts). The arrangement would have to be asked for: alternative 2 or 3 |
| [Q-M2.61](../../open_questions/einaf/Q-M2.61-does-the-tool-s-argument-stay-free-of-a-grammar.md) Does the tool's argument stay free of a grammar? | free, as ruled | 44 of 72 programs refused at the parse, a refusal back the same in 18 of 38; but the 14 that loaded answered nothing either, and the model left its reasoning before any program was written: a grammar removes the parse refusals, not the missing theory |

## 9. What the phase found

**Of EinAf and the model**, in [the phase's findings](../findings/README.md) (the phase's block L-M2.50 to L-M2.59 and
the block L-M2.85 to L-M2.89, both spent):

| id | what | status |
|---|---|---|
| [L-M2.50](../../findings/einaf/L-M2.50-a-stop-on-a-loop-ends-every-recorded-loop-and-no-generation-that-ended-by-itself.md) | a stop on a loop ends every loop P2.2 recorded and no generation that ended by itself, and changes no token before it | open, a measurement; Q-M2.60, Q-M2.27 |
| [L-M2.51](../../findings/model/L-M2.51-a-block-whose-heading-counts-up-is-a-loop-no-exact-cycle-names.md) | a block whose heading counts up is a loop no exact cycle names | open; P2.2b |
| [L-M2.52](../../findings/einaf/L-M2.52-p2-2s-records-of-step-2-on-no-longer-replay-by-digest.md) | P2.2's records of step 2 on no longer replay by digest, and a slim call's request only its own commit renders | open; bears on S2.5.1 |
| [L-M2.53](../findings/einaf/L-M2.53-llama-cpp-reads-a-samplers-window-of-minus-one-as-zero.md) | llama.cpp reads a sampler's window of −1 as 0, which turned DRY off | closed by `fa3122b5` |
| [L-M2.54](../../findings/model/L-M2.54-a-bound-of-three-comment-lines-turns-half-the-comment-loops-into-a-program.md) | a bound of three comment lines turns half the comment loops into a program, most refused at the load, and the rest into a loop of forms | open, a measurement; Q-M2.31 |
| [L-M2.55](../../findings/model/L-M2.55-dry-ahead-of-greedy-ends-seven-of-the-eleven-step-calls-with-a-program-and-sends-two-past-the-stop.md) | DRY ahead of greedy ends 7 of the 11 step calls with a program that loads, and sends 2 to the budget | open, a measurement; Q-M2.27, S2.5.2 |
| [L-M2.56](../../findings/model/L-M2.56-the-model-alone-solves-the-zebra-text-under-its-own-chain-and-names-it-first.md) | the model alone solves the Zebra text under its own chain, 5 of 5, naming the puzzle in its first 63 tokens | open, a measurement; Q-M2.39 |
| [L-M2.57](../../findings/model/L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md) | on the two edits the model alone never says *not determined* or *contradictory* | open, a measurement; Q-M2.39 |
| [L-M2.58](../../findings/model/L-M2.58-the-renamed-zebra-puzzle-defeats-the-model-alone-and-an-unseen-puzzle-of-its-size-does-not.md) | the renamed Zebra puzzle defeats the model alone, 0 of 7, and an unseen puzzle of its size does not, 4 of 5 | open, a measurement; Q-M2.39 |
| [L-M2.59](../../findings/model/L-M2.59-greedy-thinking-loops-before-an-answer-on-every-text-and-the-model-s-own-chain-ends-every-thinking.md) | greedy thinking loops before an answer on every text; the model's own chain ends every thinking | open, a measurement; Q-M2.27, Q-M2.60, S2.5.2 |
| [L-M2.85](../../findings/einaf/L-M2.85-an-answer-can-hold-a-thinking-the-model-closed-itself.md) | an answer can hold a thinking the model closed itself, which EinAf's split leaves in the answer | open; S2.5.2, S2.5.3 |
| [L-M2.86](../../findings/model/L-M2.86-offered-ein-solve-the-model-calls-it-in-its-first-turn-and-stops-reasoning-the-puzzle-out.md) | offered `ein_solve`, the model calls it in its first turn and stops reasoning the puzzle out | open, a measurement; S2.4.6, Q-M2.40 |
| [L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md) | with nothing holding the syntax, no episode's eight programs reach one that prints an answer | open, a measurement; S2.4.6, Q-M2.61 |
| [L-M2.88](../../findings/einaf/L-M2.88-a-turn-re-rendered-from-the-model-s-own-turn-is-not-the-kept-context-in-10-of-72-later-turns.md) | a turn re-rendered from the model's own turn is not the kept context's tokens in 10 of 72 later turns | open, a measurement; S2.4.6 |
| [L-M2.89](../../findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md) | when its programs failed, the model wrote the answer it recalls as facts of its program | open, a measurement; Q-M2.40's guard, S2.4.4 |

**Of Ein**, in [the phase's evaluation](../evaluation/README.md) (nothing of Ein changed):

| id | what | kind |
|---|---|---|
| [E-150](../../evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md) | on the Zebra text's two edits the kernel says what the model alone never says: *several* and *inconsistent*, each at once | strength |
| [E-151](../../evaluation/diagnostics/E-151-a-model-takes-a-parse-error-s-repair-where-it-names-the-token-and-misreads-it-where-the-cause-is-elsewhere.md) | a model takes a parse error's repair where it names the token to write, and misreads it where the cause is elsewhere | weakness; owners E-52, S2.4.3 |
| [E-152](../../evaluation/answer/E-152-every-program-the-model-got-to-load-was-answered-one-with-no-row-and-nothing-said-why.md) | every program the model got to load was answered *one* with no row, and nothing said why | weakness; owners E-116, E-123 |
| [E-153](../../evaluation/diagnostics/E-153-a-refusal-at-the-load-names-what-to-change-and-the-model-said-it-back-in-12-of-14.md) | a refusal at the load names what to change, and the model said it back in 12 of 14 | strength |

and a line each on the milestone's [E-52](../../evaluation/diagnostics/E-52-a-parse-errors-repairs-are-in-the-parsers-words.md)
(a parse error's repairs in the parser's words, measured by a model reading them), [E-73](../../evaluation/diagnostics/E-73-a-refusal-about-a-top-level-form-has-no-place.md)
(a refusal about an import still ends *at None*, confirmed) and [E-116](../../evaluation/answer/E-116-a-query-with-no-row-does-not-say-which-of-its-premises-matched.md)
(a query with no row does not say which premise matched, measured: 14 of 14 read as *no solution found*).

**Found by this report's re-runs**: **nothing that contradicts a record.**
Every table the stages committed was written again from the records on today's binaries and came out byte for byte
the same (the loops' tables from every record of P2.2, numpy's count beside EinAf's; the 62 judgements of the calls
made again; the 35 runs' reading; the nine episodes' reading); every run and episode replays with no model to its
record; every one of the 72 programs the model wrote gets today the reply it got then, byte for byte; both plans'
digests hold. **One quoted output did not reproduce as the record quotes it**, consistent with the record:
S2.2c.1's *Commands with their outputs* quotes `loops/invariance.py` as *20 loops … 12*, taken before `f72e964b` added
four loops to the fixture; today it prints *24 loops … on 24; … on 16*, which the same record's § T2.2c.1.3 and
EinAf's test already say.

## 10. What is left

- **Closing the phase**, when the user says so: by the ledgers' rules, the open findings (all but L-M2.53), Q-M2.60,
  Q-M2.61, E-151, E-152 and the two strengths E-150 and E-153 move to the milestone's `findings/`, `open_questions/`
  and `evaluation/`; L-M2.53 and the stages' records stay in the folder, which M2 keeps.
- **[P2.4](../../p2.4_loop/README.md), the loop**: the plan's order stands, the filter first and
  [S2.4.6](../../p2.4_loop/s2.4.6_ein_as_a_tool.md), the tool, last, starting from this probe's function, record and
  replay; what the tool needs before it is measured again is a reply at the ladder's level
  ([S2.4.3](../../p2.4_loop/s2.4.3_feedback_ladder.md)), the recommendation's wording as a variable, and Q-M2.61.
  What more than eight calls would reach is S2.4.6's.
- **[S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), the baselines**: B1's default, the model's own chain with thinking
  on, has its measurement here ([the alone report § 9](../alone/README.md#9-for-s252)): an answer every run, the longest
  thinking 22 529 tokens; greedy thinking writes nothing; the answer line's *in the text's own words* is what greedy
  loops on; an answer may hold a thinking of the model's own (L-M2.85). S2.5.2's own answer line, which offers the two
  fixed texts, has not met the model alone.
- **[P2.2b](../../p2.2b_guided_thinking/README.md), guided thinking**, planned, not started: its *budgeted* way can
  now end a thinking that loops; a loop whose text changes each time round (L-M2.51) is still not stopped.
- **[P2.2f](../../p2.2f_text_analysis/README.md)'s [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md)**,
  which waited for S2.2c.1's stop, **can start on the user's word**.
- **[P2.2d](../../p2.2d_formalizer_corrected/README.md), the formalizer corrected**, postponed by the user, runs whole
  after the other P2.2 phases, before P2.3; it reads Q-M2.31's and Q-M2.27's rulings when they come.
- **The renamed puzzle and the unseen puzzle** are listed in [S2.3.4](../../p2.3_benchmark/s2.3.4_splits.md) as texts
  development has seen.

## 11. Housekeeping disclosures

- **No model ran and no GPU was used by this report**: every model call is a replay of a record, every command ran
  with `CUDA_VISIBLE_DEVICES` empty, and the `einaf` it ran links no CUDA and no llama.cpp. **The phase's uses of the
  GPU**, each with the card free of any other model (72 MiB used before each run), on AC: S2.2c.1's calls made again,
  18:19 to 18:45 (one condition stopped at 18:30, DRY off by the window −1, and made again after `d340fbf1`);
  S2.2c.2's 35 runs, 19:22 to 21:30; S2.2c.3's nine episodes, 22:06 to 22:41.
- **What is committed**: EinAf's code, tests and fixtures (`einaf/tests/fixtures/loops/`, 183 KB; `tool_probe/`, one
  episode, 174 KB); every stage's plan, texts, programs by hand, scripts, readings by hand (`verdicts.tsv`), tables
  and reports; this page and its script. **What is not, by the user's rule** (each written again by a script or a
  model run): the stages' `again/out/` (33 MB), `loops/out/` (120 KB), `alone/runs/` (4.3 MB), `tool/runs/` (8.5 MB),
  and this report's `out/` (46 MB). **The model's records of this phase exist only on this host**: the calls made again under
  the three conditions, the 35 runs of the model alone with their token ids, and eight of the nine episodes (the
  ninth is the committed fixture). Lost, they are made again only with the model and the GPU, and a draw under the
  model's own chain is the same draw only with the same seed, build and card.
- **The requests of S2.2.5's four calls** that `again/requests.sh` wrote came from an `einaf` built at S2.2.5's commit
  in a scratch worktree, patched to write its calls whole ([its header](../again/requests.sh)); the requests are under
  this host's `again/out/requests/`, and the a1 of § 4 is taken from P2.2's committed record instead.
- **Writes of this report**: under `plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/report/` alone (`out/`, which git
  ignores); the stages' scripts it ran (`judge.py`, `analyse.py`) wrote into `out/` through `with-out`, not into
  their own folders, and wrote no `__pycache__` (`PYTHONDONTWRITEBYTECODE`). The two `cargo test` runs built into
  `einaf/target/gate/`, which git ignores.
- **The binaries were built for this run** from the tree as committed: `cargo build --release --offline
  --manifest-path ein.rs/Cargo.toml --workspace`, and `cargo build --release --offline --manifest-path
  einaf/Cargo.toml` into a scratch target directory (`EINAF_BIN`), so as to leave in place the `cuda` build at
  `einaf/target/release/einaf` that the phase's runs used; each with a scratch `CARGO_HOME` (a copy of the host's
  registry), nothing fetched. The script's default `EINAF_BIN` is `einaf/target/release/einaf`, whichever build is
  there; a replay answers the same under either.
- **A first run of this script judged the four conditions at once**, and the host ran short of memory: `earlyoom`
  sent SIGTERM to one `einaf` (23:11, 10 GB resident, the one shot's `unused` describing R), whose row then read *not
  reached*, the one difference that run found. The script now judges one condition at a time; this page is from the
  run after, in which no row differs.
- **Each output block of this page was pasted from `out/` by a small filler** (a directive a block, the shell lines
  that print it), not typed.

## 12. Every command make_report.sh runs

Every command `make_report.sh` ran on this checkout, in its order, from [`out/INDEX.tsv`](out/INDEX.tsv): its exit code
and wall seconds, with what it printed. `$P` is `plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone` and `$P22`
`plans/m2_nl_to_ir/p2.2_formalizer`; `out/` is `$P/report/out/`; `ein`, `einaf` and the helpers are `out/bin/`'s. A
non-zero exit is each command's own: a program refused at the parse or the load (`ein solve` 1), as each row's
output says.

| # | output | command | exit | s |
|---:|---|---|---:|---:|
| 1 | `s1/scan-youngest` [out](out/s1/scan-youngest.out) [err](out/s1/scan-youngest.err) | `bash -c 'zcat $P22/steps/runs/steps/youngest/calls.jsonl.gz \| einaf loops scan --name youngest -'` | 0 | 0.01 |
| 2 | `s1/scan-all` [out](out/s1/scan-all.out) [err](out/s1/scan-all.err) | `bash -c 'cd $P22 && find . -name '\''*.jsonl*'\'' -not -path '\''./report/out/*'\'' -not -path '\''./from_text/replayed/*'\'' \| sort \| while read -r f; do case $f in *.gz) zcat "$f" \| einaf loops scan --name "$f" - ;; *) einaf loops scan "$f" ;; esac; done'` | 0 | 1.28 |
| 3 | `s1/scan-all-tables` [out](out/s1/scan-all-tables.out) | `python3 $P/loops/analyse.py out/s1/scan-all.out` | 0 | 12.37 |
| 4 | `s1/scan-all-tables-diff`  | `diff $P/loops/tables.md out/s1/scan-all-tables.out` | 0 | 0.00 |
| 5 | `s1/invariance` [out](out/s1/invariance.out) | `python3 $P/loops/invariance.py` | 0 | 0.20 |
| 6 | `s1/test-loops` [out](out/s1/test-loops.out) [err](out/s1/test-loops.err) | `cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test loops -- --nocapture` | 0 | 2.54 |
| 7 | `s1/a1-budget` [out](out/s1/a1-budget.out) [err](out/s1/a1-budget.err) | `einaf generate --replay out/s1/a1/budget-record.jsonl out/s1/a1/a1.json` | 0 | 0.01 |
| 8 | `s1/a1-budget-text` [out](out/s1/a1-budget-text.out) | `show-generation out/s1/a1-budget.out` | 0 | 0.05 |
| 9 | `s1/a1-stop` [out](out/s1/a1-stop.out) [err](out/s1/a1-stop.err) | `einaf generate --replay $P/again/out/stop.jsonl --under $P/again/conditions/stop.json out/s1/a1/a1.json` | 0 | 0.01 |
| 10 | `s1/a1-stop-text` [out](out/s1/a1-stop-text.out) | `show-generation out/s1/a1-stop.out` | 0 | 0.05 |
| 11 | `s1/a1-stop-bound` [out](out/s1/a1-stop-bound.out) [err](out/s1/a1-stop-bound.err) | `einaf generate --replay $P/again/out/stop-bound.jsonl --under $P/again/conditions/stop-bound.json out/s1/a1/a1.json` | 0 | 0.01 |
| 12 | `s1/a1-stop-bound-text` [out](out/s1/a1-stop-bound-text.out) | `show-generation out/s1/a1-stop-bound.out` | 0 | 0.04 |
| 13 | `s1/a1-stop-dry` [out](out/s1/a1-stop-dry.out) [err](out/s1/a1-stop-dry.err) | `einaf generate --replay $P/again/out/stop-dry.jsonl --under $P/again/conditions/stop-dry.json out/s1/a1/a1.json` | 0 | 0.01 |
| 14 | `s1/a1-stop-dry-text` [out](out/s1/a1-stop-dry-text.out) | `show-generation out/s1/a1-stop-dry.out` | 0 | 0.06 |
| 15 | `s1/a1-conditions` [out](out/s1/a1-conditions.out) | `bash -c 'for c in $P/again/conditions/*.json; do echo "== $c"; cat "$c"; echo; done'` | 0 | 0.01 |
| 16 | `s1/again-judge-budget` [err](out/s1/again-judge-budget.err) | `with-out $P/again/judge.py out/s1/again --einaf /tmp/claude-1000/-home-user-work-ein/4a6b3ac6-1b08-4ac2-b409-08e91480b127/scratchpad/report/einaf-target/release/einaf --only budget` | 0 | 176.65 |
| 17 | `s1/again-judge-stop` [err](out/s1/again-judge-stop.err) | `with-out $P/again/judge.py out/s1/again --einaf /tmp/claude-1000/-home-user-work-ein/4a6b3ac6-1b08-4ac2-b409-08e91480b127/scratchpad/report/einaf-target/release/einaf --only stop` | 0 | 178.27 |
| 18 | `s1/again-judge-stop-bound` [err](out/s1/again-judge-stop-bound.err) | `with-out $P/again/judge.py out/s1/again --einaf /tmp/claude-1000/-home-user-work-ein/4a6b3ac6-1b08-4ac2-b409-08e91480b127/scratchpad/report/einaf-target/release/einaf --only stop-bound` | 0 | 24.86 |
| 19 | `s1/again-judge-stop-dry` [err](out/s1/again-judge-stop-dry.err) | `with-out $P/again/judge.py out/s1/again --einaf /tmp/claude-1000/-home-user-work-ein/4a6b3ac6-1b08-4ac2-b409-08e91480b127/scratchpad/report/einaf-target/release/einaf --only stop-dry` | 0 | 151.67 |
| 20 | `s1/again-tables` [out](out/s1/again-tables.out) | `with-out $P/again/analyse.py out/s1/again` | 0 | 0.33 |
| 21 | `s1/again-tables-diff`  | `diff $P/again/tables.md out/s1/again-tables.out` | 0 | 0.00 |
| 22 | `s1/a1-judged-budget` [out](out/s1/a1-judged-budget.out) [err](out/s1/a1-judged-budget.err) | `einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic --out out/s1/a1/judged-budget --replay-in-order out/s1/again/judged/budget/r01/in-order.jsonl` | 0 | 2.21 |
| 23 | `s1/a1-judged-stop` [out](out/s1/a1-judged-stop.out) [err](out/s1/a1-judged-stop.err) | `einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic --out out/s1/a1/judged-stop --replay-in-order out/s1/again/judged/stop/r01/in-order.jsonl` | 0 | 2.24 |
| 24 | `s1/a1-judged-stop-bound` [out](out/s1/a1-judged-stop-bound.out) [err](out/s1/a1-judged-stop-bound.err) | `einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic --out out/s1/a1/judged-stop-bound --replay-in-order out/s1/again/judged/stop-bound/r01/in-order.jsonl` | 0 | 0.90 |
| 25 | `s1/a1-judged-stop-dry` [out](out/s1/a1-judged-stop-dry.out) [err](out/s1/a1-judged-stop-dry.err) | `einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic --out out/s1/a1/judged-stop-dry --replay-in-order out/s1/again/judged/stop-dry/r01/in-order.jsonl` | 0 | 2.22 |
| 26 | `s1/r07-stop-bound` [out](out/s1/r07-stop-bound.out) [err](out/s1/r07-stop-bound.err) | `einaf steps run $P22/steps/texts/pencils.txt --id pencils --answer-line word --out out/s1/r07 --replay-in-order out/s1/again/judged/stop-bound/r07/in-order.jsonl` | 0 | 1.64 |
| 27 | `s2/unseen-search-check` [out](out/s2/unseen-search-check.out) | `python3 $P/alone/unseen_search.py --check` | 0 | 0.20 |
| 28 | `s2/difficulty` [out](out/s2/difficulty.out) | `python3 $P/alone/difficulty.py` | 0 | 0.08 |
| 29 | `s2/plan-check` [out](out/s2/plan-check.out) | `python3 $P/alone/plan.py --check` | 0 | 0.04 |
| 30 | `s2/test-programs` [out](out/s2/test-programs.out) | `ein test $P/alone/programs/renamed.ein $P/alone/programs/unseen.ein` | 0 | 0.06 |
| 31 | `s2/solve-renamed` [out](out/s2/solve-renamed.out) | `ein solve $P/alone/programs/renamed.ein` | 0 | 0.38 |
| 32 | `s2/solve-unseen` [out](out/s2/solve-unseen.out) | `ein solve $P/alone/programs/unseen.ein` | 0 | 5.23 |
| 33 | `s2/solve-zebra3.1` [out](out/s2/solve-zebra3.1.out) | `ein solve examples/zebra3.1.ein` | 0 | 0.39 |
| 34 | `s2/unseen-maximal` [out](out/s2/unseen-maximal.out) [err](out/s2/unseen-maximal.err) | `ein solve $P/alone/programs/unseen.ein --maximal` | 0 | 0.05 |
| 35 | `s2/outcome-renamed` [out](out/s2/outcome-renamed.out) | `einaf outcome $P/alone/programs/renamed.ein --single` | 0 | 0.03 |
| 36 | `s2/outcome-unseen` [out](out/s2/outcome-unseen.out) | `einaf outcome $P/alone/programs/unseen.ein --single` | 0 | 0.05 |
| 37 | `s2/edits-diff` [out](out/s2/edits-diff.out) | `bash -c 'diff examples/zebra3.1.ein out/s2/zebra3.1-minus-15.ein; diff examples/zebra3.1.ein out/s2/zebra3.1-contradiction.ein; true'` | 0 | 0.01 |
| 38 | `s2/outcome-minus-15` [out](out/s2/outcome-minus-15.out) | `einaf outcome out/s2/zebra3.1-minus-15.ein --single` | 0 | 0.08 |
| 39 | `s2/solve-minus-15` [out](out/s2/solve-minus-15.out) [err](out/s2/solve-minus-15.err) | `ein solve out/s2/zebra3.1-minus-15.ein` | 0 | 5.01 |
| 40 | `s2/outcome-contradiction` [out](out/s2/outcome-contradiction.out) | `einaf outcome out/s2/zebra3.1-contradiction.ein --single` | 0 | 0.04 |
| 41 | `s2/solve-contradiction` [out](out/s2/solve-contradiction.out) | `ein solve out/s2/zebra3.1-contradiction.ein` | 0 | 0.04 |
| 42 | `s2/prompt-renamed` [out](out/s2/prompt-renamed.out) | `einaf render --template einaf/tests/fixtures/model/chat_template.jinja out/s2/requests/renamed.chain.s1.json` | 0 | 0.00 |
| 43 | `s2/request-renamed-chain` [out](out/s2/request-renamed-chain.out) | `python3 -c 'import json, sys; r = json.load(open(sys.argv[1])); r["prompt"]["messages"][0]["content"] = "…"; print(json.dumps(r, indent=1))' out/s2/requests/renamed.chain.s1.json` | 0 | 0.03 |
| 44 | `s2/replay-zebra.chain.s1` [out](out/s2/replay-zebra.chain.s1.out) [err](out/s2/replay-zebra.chain.s1.err) | `einaf generate --replay $P/alone/runs/zebra.chain.s1.jsonl out/s2/requests/zebra.chain.s1.json` | 0 | 0.01 |
| 45 | `s2/replay-zebra.chain.s5` [out](out/s2/replay-zebra.chain.s5.out) [err](out/s2/replay-zebra.chain.s5.err) | `einaf generate --replay $P/alone/runs/zebra.chain.s5.jsonl out/s2/requests/zebra.chain.s5.json` | 0 | 0.01 |
| 46 | `s2/replay-renamed.chain.s1` [out](out/s2/replay-renamed.chain.s1.out) [err](out/s2/replay-renamed.chain.s1.err) | `einaf generate --replay $P/alone/runs/renamed.chain.s1.jsonl out/s2/requests/renamed.chain.s1.json` | 0 | 0.01 |
| 47 | `s2/replay-renamed.chain.s3` [out](out/s2/replay-renamed.chain.s3.out) [err](out/s2/replay-renamed.chain.s3.err) | `einaf generate --replay $P/alone/runs/renamed.chain.s3.jsonl out/s2/requests/renamed.chain.s3.json` | 0 | 0.01 |
| 48 | `s2/replay-unseen.chain.s2` [out](out/s2/replay-unseen.chain.s2.out) [err](out/s2/replay-unseen.chain.s2.err) | `einaf generate --replay $P/alone/runs/unseen.chain.s2.jsonl out/s2/requests/unseen.chain.s2.json` | 0 | 0.01 |
| 49 | `s2/replay-zebra-minus-15.chain.s5` [out](out/s2/replay-zebra-minus-15.chain.s5.out) [err](out/s2/replay-zebra-minus-15.chain.s5.err) | `einaf generate --replay $P/alone/runs/zebra-minus-15.chain.s5.jsonl out/s2/requests/zebra-minus-15.chain.s5.json` | 0 | 0.01 |
| 50 | `s2/replay-zebra-contradiction.chain.s5` [out](out/s2/replay-zebra-contradiction.chain.s5.out) [err](out/s2/replay-zebra-contradiction.chain.s5.err) | `einaf generate --replay $P/alone/runs/zebra-contradiction.chain.s5.jsonl out/s2/requests/zebra-contradiction.chain.s5.json` | 0 | 0.01 |
| 51 | `s2/replay-zebra.greedy` [out](out/s2/replay-zebra.greedy.out) [err](out/s2/replay-zebra.greedy.err) | `einaf generate --replay $P/alone/runs/zebra.greedy.jsonl out/s2/requests/zebra.greedy.json` | 0 | 0.01 |
| 52 | `s2/replay-zebra.off` [out](out/s2/replay-zebra.off.out) [err](out/s2/replay-zebra.off.err) | `einaf generate --replay $P/alone/runs/zebra.off.jsonl out/s2/requests/zebra.off.json` | 0 | 0.01 |
| 53 | `s2/replay-all` [out](out/s2/replay-all.out) | `replay-alone $P/alone/plan.jsonl $P/alone/runs out/s2/replayed` | 0 | 0.49 |
| 54 | `s2/show-zebra.chain.s5` [out](out/s2/show-zebra.chain.s5.out) | `python3 $P/alone/judge.py --show zebra.chain.s5 --tail 300` | 0 | 0.08 |
| 55 | `s2/show-renamed.chain.s3` [out](out/s2/show-renamed.chain.s3.out) | `python3 $P/alone/judge.py --show renamed.chain.s3 --tail 1500` | 0 | 0.08 |
| 56 | `s2/show-zebra-minus-15.chain.s5` [out](out/s2/show-zebra-minus-15.chain.s5.out) | `python3 $P/alone/judge.py --show zebra-minus-15.chain.s5 --tail 600` | 0 | 0.10 |
| 57 | `s2/show-zebra.greedy` [out](out/s2/show-zebra.greedy.out) | `python3 $P/alone/judge.py --show zebra.greedy --tail 800` | 0 | 0.08 |
| 58 | `s2/tables` [out](out/s2/tables.out) | `python3 $P/alone/judge.py` | 0 | 0.56 |
| 59 | `s2/tables-diff`  | `diff $P/alone/tables.md out/s2/tables.out` | 0 | 0.00 |
| 60 | `s3/plan-check` [out](out/s3/plan-check.out) | `env EINAF=/tmp/claude-1000/-home-user-work-ein/4a6b3ac6-1b08-4ac2-b409-08e91480b127/scratchpad/report/einaf-target/release/einaf python3 $P/tool/plan.py --check` | 0 | 0.72 |
| 61 | `s3/declaration` [out](out/s3/declaration.out) [err](out/s3/declaration.err) | `einaf tool-probe declaration` | 0 | 0.08 |
| 62 | `s3/declaration-json` [out](out/s3/declaration-json.out) [err](out/s3/declaration-json.err) | `einaf tool-probe declaration --json` | 0 | 0.08 |
| 63 | `s3/request-renamed.s1` [out](out/s3/request-renamed.s1.out) | `einaf tool-probe request --text $P/alone/texts/renamed.txt --line $P/alone/texts/renamed.line.txt --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60` | 0 | 0.07 |
| 64 | `s3/prompt-renamed.s1` [out](out/s3/prompt-renamed.s1.out) | `einaf render --template einaf/tests/fixtures/model/chat_template.jinja out/s3/request-renamed.s1.out` | 0 | 0.01 |
| 65 | `s3/reply-hand-renamed` [out](out/s3/reply-hand-renamed.out) [err](out/s3/reply-hand-renamed.err) | `einaf tool-probe reply $P/alone/programs/renamed.ein` | 0 | 0.51 |
| 66 | `s3/reply-hand-unseen` [out](out/s3/reply-hand-unseen.out) [err](out/s3/reply-hand-unseen.err) | `einaf tool-probe reply $P/alone/programs/unseen.ein` | 0 | 6.58 |
| 67 | `s3/reply-minus-15` [out](out/s3/reply-minus-15.out) [err](out/s3/reply-minus-15.err) | `einaf tool-probe reply out/s2/zebra3.1-minus-15.ein` | 0 | 6.34 |
| 68 | `s3/reply-contradiction` [out](out/s3/reply-contradiction.out) [err](out/s3/reply-contradiction.err) | `einaf tool-probe reply out/s2/zebra3.1-contradiction.ein` | 0 | 0.04 |
| 69 | `s3/programs-renamed.s1` [out](out/s3/programs-renamed.s1.out) | `episode-programs einaf/tests/fixtures/tool_probe/episode.json out/s3/programs/renamed.s1` | 0 | 0.03 |
| 70 | `s3/programs-zebra-minus-15.s1` [out](out/s3/programs-zebra-minus-15.s1.out) | `episode-programs $P/tool/runs/zebra-minus-15.s1/episode.json out/s3/programs/zebra-minus-15.s1` | 0 | 0.04 |
| 71 | `s3/programs-zebra-contradiction.s1` [out](out/s3/programs-zebra-contradiction.s1.out) | `episode-programs $P/tool/runs/zebra-contradiction.s1/episode.json out/s3/programs/zebra-contradiction.s1` | 0 | 0.04 |
| 72 | `s3/programs-renamed.s2` [out](out/s3/programs-renamed.s2.out) | `episode-programs $P/tool/runs/renamed.s2/episode.json out/s3/programs/renamed.s2` | 0 | 0.03 |
| 73 | `s3/programs-zebra-minus-15.s2` [out](out/s3/programs-zebra-minus-15.s2.out) | `episode-programs $P/tool/runs/zebra-minus-15.s2/episode.json out/s3/programs/zebra-minus-15.s2` | 0 | 0.04 |
| 74 | `s3/programs-zebra-contradiction.s2` [out](out/s3/programs-zebra-contradiction.s2.out) | `episode-programs $P/tool/runs/zebra-contradiction.s2/episode.json out/s3/programs/zebra-contradiction.s2` | 0 | 0.03 |
| 75 | `s3/programs-renamed.s3` [out](out/s3/programs-renamed.s3.out) | `episode-programs $P/tool/runs/renamed.s3/episode.json out/s3/programs/renamed.s3` | 0 | 0.04 |
| 76 | `s3/programs-zebra-minus-15.s3` [out](out/s3/programs-zebra-minus-15.s3.out) | `episode-programs $P/tool/runs/zebra-minus-15.s3/episode.json out/s3/programs/zebra-minus-15.s3` | 0 | 0.04 |
| 77 | `s3/programs-zebra-contradiction.s3` [out](out/s3/programs-zebra-contradiction.s3.out) | `episode-programs $P/tool/runs/zebra-contradiction.s3/episode.json out/s3/programs/zebra-contradiction.s3` | 0 | 0.04 |
| 78 | `s3/replies-again` [out](out/s3/replies-again.out) | `replies-again out/s3/programs/renamed.s1 out/s3/programs/zebra-minus-15.s1 out/s3/programs/zebra-contradiction.s1 out/s3/programs/renamed.s2 out/s3/programs/zebra-minus-15.s2 out/s3/programs/zebra-contradiction.s2 out/s3/programs/renamed.s3 out/s3/programs/zebra-minus-15.s3 out/s3/programs/zebra-contradiction.s3` | 0 | 1.10 |
| 79 | `s3/calls-renamed.s1` [out](out/s3/calls-renamed.s1.out) | `episode-calls einaf/tests/fixtures/tool_probe/episode.json` | 0 | 0.04 |
| 80 | `s3/calls-zebra-contradiction.s2` [out](out/s3/calls-zebra-contradiction.s2.out) | `episode-calls $P/tool/runs/zebra-contradiction.s2/episode.json` | 0 | 0.03 |
| 81 | `s3/calls-zebra-minus-15.s1` [out](out/s3/calls-zebra-minus-15.s1.out) | `episode-calls $P/tool/runs/zebra-minus-15.s1/episode.json` | 0 | 0.03 |
| 82 | `s3/renamed.s1-call1-ein-solve` [err](out/s3/renamed.s1-call1-ein-solve.err) | `bash -c 'cd out/s3/programs/renamed.s1/call1 && ein solve program.ein'` | 1 | 0.01 |
| 83 | `s3/renamed.s1-call1-reply` [out](out/s3/renamed.s1-call1-reply.out) [err](out/s3/renamed.s1-call1-reply.err) | `bash -c 'cd out/s3/programs/renamed.s1/call1 && einaf tool-probe reply program.ein'` | 0 | 0.02 |
| 84 | `s3/renamed.s1-call2-ein-solve` [out](out/s3/renamed.s1-call2-ein-solve.out) | `bash -c 'cd out/s3/programs/renamed.s1/call2 && ein solve program.ein'` | 0 | 0.02 |
| 85 | `s3/renamed.s1-call2-reply` [out](out/s3/renamed.s1-call2-reply.out) [err](out/s3/renamed.s1-call2-reply.err) | `bash -c 'cd out/s3/programs/renamed.s1/call2 && einaf tool-probe reply program.ein'` | 0 | 0.02 |
| 86 | `s3/renamed.s1-call3-ein-solve` [err](out/s3/renamed.s1-call3-ein-solve.err) | `bash -c 'cd out/s3/programs/renamed.s1/call3 && ein solve program.ein'` | 1 | 0.03 |
| 87 | `s3/renamed.s1-call3-reply` [out](out/s3/renamed.s1-call3-reply.out) [err](out/s3/renamed.s1-call3-reply.err) | `bash -c 'cd out/s3/programs/renamed.s1/call3 && einaf tool-probe reply program.ein'` | 0 | 0.02 |
| 88 | `s3/replay-fixture` [out](out/s3/replay-fixture.out) [err](out/s3/replay-fixture.err) | `einaf tool-probe run --text $P/alone/texts/renamed.txt --line $P/alone/texts/renamed.line.txt --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/fixture --replay einaf/tests/fixtures/tool_probe/calls.slim.jsonl` | 0 | 0.60 |
| 89 | `s3/replay-fixture-compare` [out](out/s3/replay-fixture-compare.out) | `compare-episodes out/s3/replay/fixture/episode.json einaf/tests/fixtures/tool_probe/episode.json` | 0 | 0.04 |
| 90 | `s3/replay-renamed.s1` [out](out/s3/replay-renamed.s1.out) [err](out/s3/replay-renamed.s1.err) | `einaf tool-probe run --text $P/alone/texts/renamed.txt --line $P/alone/texts/renamed.line.txt --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/renamed.s1 --replay $P/tool/runs/renamed.s1/calls.slim.jsonl` | 0 | 0.61 |
| 91 | `s3/replay-zebra-minus-15.s1` [out](out/s3/replay-zebra-minus-15.s1.out) [err](out/s3/replay-zebra-minus-15.s1.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-minus-15.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-minus-15.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-minus-15.s1 --replay $P/tool/runs/zebra-minus-15.s1/calls.slim.jsonl` | 0 | 2.61 |
| 92 | `s3/replay-zebra-contradiction.s1` [out](out/s3/replay-zebra-contradiction.s1.out) [err](out/s3/replay-zebra-contradiction.s1.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-contradiction.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-contradiction.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-contradiction.s1 --replay $P/tool/runs/zebra-contradiction.s1/calls.slim.jsonl` | 0 | 0.19 |
| 93 | `s3/replay-renamed.s2` [out](out/s3/replay-renamed.s2.out) [err](out/s3/replay-renamed.s2.err) | `einaf tool-probe run --text $P/alone/texts/renamed.txt --line $P/alone/texts/renamed.line.txt --id renamed.s2 --seed 2 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/renamed.s2 --replay $P/tool/runs/renamed.s2/calls.slim.jsonl` | 0 | 1.63 |
| 94 | `s3/replay-zebra-minus-15.s2` [out](out/s3/replay-zebra-minus-15.s2.out) [err](out/s3/replay-zebra-minus-15.s2.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-minus-15.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-minus-15.s2 --seed 2 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-minus-15.s2 --replay $P/tool/runs/zebra-minus-15.s2/calls.slim.jsonl` | 0 | 1.08 |
| 95 | `s3/replay-zebra-contradiction.s2` [out](out/s3/replay-zebra-contradiction.s2.out) [err](out/s3/replay-zebra-contradiction.s2.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-contradiction.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-contradiction.s2 --seed 2 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-contradiction.s2 --replay $P/tool/runs/zebra-contradiction.s2/calls.slim.jsonl` | 0 | 0.17 |
| 96 | `s3/replay-renamed.s3` [out](out/s3/replay-renamed.s3.out) [err](out/s3/replay-renamed.s3.err) | `einaf tool-probe run --text $P/alone/texts/renamed.txt --line $P/alone/texts/renamed.line.txt --id renamed.s3 --seed 3 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/renamed.s3 --replay $P/tool/runs/renamed.s3/calls.slim.jsonl` | 0 | 0.22 |
| 97 | `s3/replay-zebra-minus-15.s3` [out](out/s3/replay-zebra-minus-15.s3.out) [err](out/s3/replay-zebra-minus-15.s3.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-minus-15.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-minus-15.s3 --seed 3 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-minus-15.s3 --replay $P/tool/runs/zebra-minus-15.s3/calls.slim.jsonl` | 0 | 1.89 |
| 98 | `s3/replay-zebra-contradiction.s3` [out](out/s3/replay-zebra-contradiction.s3.out) [err](out/s3/replay-zebra-contradiction.s3.err) | `einaf tool-probe run --text nl2smt/puzzles/zebra-contradiction.txt --line einaf/prompts/answer-lines/zebra.v1.md --id zebra-contradiction.s3 --seed 3 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out out/s3/replay/zebra-contradiction.s3 --replay $P/tool/runs/zebra-contradiction.s3/calls.slim.jsonl` | 0 | 0.72 |
| 99 | `s3/replays-compare` [out](out/s3/replays-compare.out) | `compare-episodes out/s3/replay/renamed.s1/episode.json $P/tool/runs/renamed.s1/episode.json out/s3/replay/zebra-minus-15.s1/episode.json $P/tool/runs/zebra-minus-15.s1/episode.json out/s3/replay/zebra-contradiction.s1/episode.json $P/tool/runs/zebra-contradiction.s1/episode.json out/s3/replay/renamed.s2/episode.json $P/tool/runs/renamed.s2/episode.json out/s3/replay/zebra-minus-15.s2/episode.json $P/tool/runs/zebra-minus-15.s2/episode.json out/s3/replay/zebra-contradiction.s2/episode.json $P/tool/runs/zebra-contradiction.s2/episode.json out/s3/replay/renamed.s3/episode.json $P/tool/runs/renamed.s3/episode.json out/s3/replay/zebra-minus-15.s3/episode.json $P/tool/runs/zebra-minus-15.s3/episode.json out/s3/replay/zebra-contradiction.s3/episode.json $P/tool/runs/zebra-contradiction.s3/episode.json` | 0 | 0.05 |
| 100 | `s3/show-renamed.s1` [out](out/s3/show-renamed.s1.out) | `python3 $P/tool/judge.py --show renamed.s1 --tail 300` | 0 | 0.04 |
| 101 | `s3/show-zebra-contradiction.s2` [out](out/s3/show-zebra-contradiction.s2.out) | `python3 $P/tool/judge.py --show zebra-contradiction.s2 --tail 3000` | 0 | 0.04 |
| 102 | `s3/show-zebra-minus-15.s1` [out](out/s3/show-zebra-minus-15.s1.out) | `python3 $P/tool/judge.py --show zebra-minus-15.s1 --tail 600` | 0 | 0.05 |
| 103 | `s3/tables` [out](out/s3/tables.out) | `python3 $P/tool/judge.py` | 0 | 0.05 |
| 104 | `s3/tables-diff`  | `diff $P/tool/tables.md out/s3/tables.out` | 0 | 0.00 |
| 105 | `s3/test-tool-probe` [out](out/s3/test-tool-probe.out) [err](out/s3/test-tool-probe.err) | `cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test tool_probe` | 0 | 1.28 |
| 106 | `render/hand-renamed/render-program` [out](out/render/hand-renamed/render-program.out) | `ein render program $P/alone/programs/renamed.ein` | 0 | 0.03 |
| 107 | `render/hand-renamed-dump-answer` [out](out/render/hand-renamed-dump-answer.out) | `ein solve $P/alone/programs/renamed.ein --dump-answer out/render/hand-renamed-answer` | 0 | 0.69 |
| 108 | `render/hand-renamed-answer-query` [out](out/render/hand-renamed-answer-query.out) | `ein render kb --fold --query 1 out/render/hand-renamed-answer/models/01.ein` | 0 | 0.04 |
| 109 | `render/hand-unseen/render-program` [out](out/render/hand-unseen/render-program.out) | `ein render program $P/alone/programs/unseen.ein` | 0 | 0.03 |
| 110 | `render/hand-unseen-dump-answer` [out](out/render/hand-unseen-dump-answer.out) | `ein solve $P/alone/programs/unseen.ein --dump-answer out/render/hand-unseen-answer` | 0 | 5.48 |
| 111 | `render/hand-unseen-answer-query` [out](out/render/hand-unseen-answer-query.out) | `ein render kb --fold --query 1 out/render/hand-unseen-answer/models/01.ein` | 0 | 0.04 |
| 112 | `render/hand-renamed-answer-lives-in` [out](out/render/hand-renamed-answer-lives-in.out) | `ein render kb --fold --goal '(lives-in ?w ?c)' out/render/hand-renamed-answer/models/01.ein` | 0 | 0.05 |
| 113 | `render/hand-unseen-answer-works-at` [out](out/render/hand-unseen-answer-works-at.out) | `ein render kb --fold --goal '(works-at ?p ?s)' out/render/hand-unseen-answer/models/01.ein` | 0 | 0.05 |
| 114 | `render/model-renamed.s1-call2/render-program` [out](out/render/model-renamed.s1-call2/render-program.out) | `ein render program out/s3/programs/renamed.s1/call2/program.ein` | 0 | 0.01 |
| 115 | `render/model-renamed.s1-call2-kb` [out](out/render/model-renamed.s1-call2-kb.out) | `ein render kb --fold out/s3/programs/renamed.s1/call2/program.ein` | 0 | 0.01 |
| 116 | `render/model-zebra-minus-15.s2-call4/render-program` [out](out/render/model-zebra-minus-15.s2-call4/render-program.out) | `ein render program out/s3/programs/zebra-minus-15.s2/call4/program.ein` | 0 | 0.02 |
| 117 | `render/model-zebra-minus-15.s2-call4-kb` [out](out/render/model-zebra-minus-15.s2-call4-kb.out) | `ein render kb --fold out/s3/programs/zebra-minus-15.s2/call4/program.ein` | 0 | 0.02 |
