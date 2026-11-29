# S2.2c.3's report: the tool, probed

[S2.2c.3](../s2.2c.3_the_tool_probed.md)'s report. **The tool** is Ein offered to `qwen3.5:4b` as one function,
`ein_solve(program)`, in a conversation the model leads: it reads the text and its answer line (S2.2c.2's message
word for word), reasons, and may call the function as often as it likes; each call's program goes through EinAf's
bounded call, and the reply is what `ein solve program.ein` prints of it; nothing holds the syntax it writes. It ran
on the three texts S2.2c.2 found the model fails alone on, **three episodes a text**, on 2026-11-27, 22:06 to 22:41, on
the RTX 4060 with no other model on the card (72 MiB used before each episode), on AC power. **The function was built
first** (`d6212d6a`, `einaf::tool_probe`, [its page](../../../../docs/einaf/13-tool-probe.md)) **and the plan committed
before the first generation** (`1d44770f`: [`plan.py`](plan.py), [`plan.jsonl`](plan.jsonl), [`run.sh`](run.sh),
[`judge.py`](judge.py), whose docstring is the reading by hand); every episode ran the `einaf` that `d6212d6a`'s tree
builds with `--features cuda`. Each episode's record is `runs/ID/` (every turn's call whole and slim, and
`episode.json`), which git ignores; [`tables.md`](tables.md) is every episode and every call, written by `judge.py`
from the records and [`verdicts.tsv`](verdicts.tsv), the reading by hand.

**What it comes to.**

- **The model calls at once, in every episode, and stops reasoning the puzzle out.** 9 of 9 episodes call in their
  first turn, after 465 to 1 913 tokens of thinking; alone it thought 8 238 to 22 529 before it answered. Its later
  turns think 13 to 841 tokens, each about the last reply and the next program
  ([L-M2.86](../../findings/model/L-M2.86-offered-ein-solve-the-model-calls-it-in-its-first-turn-and-stops-reasoning-the-puzzle-out.md)).
- **No episode answers: 0 of 9.** Each called on every turn until the guard of 8 calls ended it, at 8 019 to 18 112
  generated tokens of its 65 000. Alone, the model answered every run on these texts and was right in none (0 of 5
  under the same chain, each text); with the tool it is right in none and answers none.
- **No program prints an answer.** Of 72 calls, all in the model's native form and all read: 44 refused at the parse,
  14 at the load, and 14 loaded, every one answered *one* over R = {∅} with no row for either query: the text's
  statements as facts and no theory that places a value. A refusal comes back: 18 of the 38 parse refusals followed by
  a call are followed by the same first message, 6 calls repeat the program before them unchanged, one load refusal
  comes six times in a row ([L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)).
- **What Ein said was read.** Every refusal at the load named what to change, and the next thinking said it back in 12
  of 14 ([E-153](../../evaluation/diagnostics/E-153-a-refusal-at-the-load-names-what-to-change-and-the-model-said-it-back-in-12-of-14.md));
  a parse error's repair was taken where it names the token to write and misread where the cause is a head word or an
  empty conclusion ([E-151](../../evaluation/diagnostics/E-151-a-model-takes-a-parse-error-s-repair-where-it-names-the-token-and-misreads-it-where-the-cause-is-elsewhere.md));
  a program that loads and answers nothing was told *one state … undetermined here*, and nothing said why
  ([E-152](../../evaluation/answer/E-152-every-program-the-model-got-to-load-was-answered-one-with-no-row-and-nothing-said-why.md)).
- **The failure Q-M2.40's guard names was seen**: when its programs failed on the contradictory edit, the model set out
  to *encode the known solution directly as facts*, and wrote them
  ([L-M2.89](../../findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md)).
- **For P2.4**: the tool, as probed, is not where it starts; S2.4.6 stays last, after the filter and its grammar
  ([§ 8](#8-for-p24-and-q-m240)). For Q-M2.40, *the model reasons and Ein checks its answer* did not arise by itself:
  offered Ein, the model delegated; the question stays the user's, its default standing, and a new one is raised,
  [Q-M2.61](../../open_questions/einaf/Q-M2.61-does-the-tool-s-argument-stay-free-of-a-grammar.md).

**The table**, an episode a row (*before*: the answer stated before the first reply; *from Ein*: whether the final
answer is what the last run printed; every episode ended at the guard, so neither has a value):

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

By text, beside the model alone under the same chain ([S2.2c.2](../alone/README.md)): the renamed puzzle 0 of 3 (alone
0 of 5), `zebra-minus-15` 0 of 3 (0 of 5), `zebra-contradiction` 0 of 3 (0 of 5); alone, every run gave an answer.

| section | what |
|---|---|
| [1. The function and its reply](#1-the-function-and-its-reply) | `ein_solve`, its description, what it returns |
| [2. The plan](#2-the-plan) | the texts, the prompt, the episodes, the reading |
| [3. Whether the model calls](#3-whether-the-model-calls) | at once, every time |
| [4. What it writes](#4-what-it-writes) | 72 programs, and none that answers |
| [5. Whether a reply changes its answer, and whether it is right](#5-whether-a-reply-changes-its-answer-and-whether-it-is-right) | no answer to change |
| [6. What Ein told it, and what it did](#6-what-ein-told-it-and-what-it-did) | an episode's first three turns; the recalled answer written as facts |
| [7. The kept context](#7-the-kept-context) | 62 of 72 later turns continue it |
| [8. For P2.4 and Q-M2.40](#8-for-p24-and-q-m240) | where P2.4 starts, and what the probe shows of the third arrangement |
| [9. The files and the commands](#9-the-files-and-the-commands) | |

## 1. The function and its reply

**`ein_solve`, one parameter, `program`**, declared through the model's chat template, which asks for the native call
(`<tool_call>`, `<function=ein_solve>`, `<parameter=program>`). **Its description** is what the steps' prompt holds of
Ein, rendered as the whole program in one call renders it: a paragraph on what the function returns, then the excerpt
of the reference, the whole catalogue and the three examples with their whole programs (38 487 bytes, 11 358 tokens);
**a system message** offers it in one sentence, *Using it is recommended, and optional.* The first prompt is 12 424
tokens. **The reply** is what `ein solve program.ein` prints, stdout then stderr, from the bounded call's run (the
description of R, the kernel's default bounds, a clock of 60 s), cut past 12 000 characters to its first and last
6 000; EinAf's test holds it byte for byte to the gate's binary on corpus programs and refused ones. No reply here was
cut: 93 to 4 248 characters, a median of 522. A call EinAf could not read would get a line of EinAf's own; none
came.

<!-- output -->
```text
$ EINAF=../../../../einaf/target/release/einaf
$ $EINAF tool-probe reply ../alone/programs/renamed.ein | tail -6     # what a program that answers gets back
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1)
                      ?who_llama = Weaver · ?who_mead = Potter
                        “The Potter drinks mead. The Weaver owns the llama.”
  as :expect        (model (drinks Potter Mead) (owns Weaver Llama))
  :expect           holds
einaf: 5478 characters back; the outcome over all of R: one
```

## 2. The plan

[`plan.py`](plan.py) writes [`plan.jsonl`](plan.jsonl), nine episodes, a seed at a time over the three texts:

- **The texts**: the renamed puzzle (gold *The Potter drinks mead. The Weaver owns the llama.*), `zebra-minus-15` (32
  solutions, @undetermined) and `zebra-contradiction` (none, @contradiction), each with S2.2c.2's answer line.
- **The episode**: thinking on, the model's own chain (`Sampler::model_default()`), seeds 1 to 3; the stop on a loop
  on every request; each turn continuing the context the one before kept; a context of 98 304 tokens (131 072 left
  the card 387 MiB); a guard of 8 calls and a budget of 65 000 generated tokens over the turns.
- **The reading** ([`judge.py`](judge.py)'s docstring, before the first generation): read off the record, the calls
  and each program's parse, load, outcome among the seven and the contract's check; by hand, the answer stated before
  the first reply, the final answer by S2.2c.2's rule, whether it changed, and whether it is what the last run
  printed.

## 3. Whether the model calls

**Every episode calls in its first turn** (9 of 9), and every call is the native form, after the thinking (72 of 72;
none written inside a thinking). The first thinking is short and does not deduce: 465 to 1 913 tokens, a median of
617, against 8 238 to 22 529 alone on the same texts. It lists the statements, names the puzzle on the two edits (6 of
6: *This is the classic Einstein's Riddle / Zebra Puzzle. I need to write an Ein program to solve this puzzle*), notes
the added sentence on the contradictory edit (2 of 3: *Wait, there's a contradiction in the problem statement … But
I'll treat this as an override*), and plans relations. On the renamed puzzle it does not name a puzzle and does not
deduce either: *I need to solve this Ein problem. Let me break down the text and figure out what the program should
contain.* No later turn reasons the puzzle out: 13 to 841 tokens of thinking, a median of 190, about the reply and the
next program, and an answer of 336 to 2 835 tokens, a median of 767, the whole program again.

**Every episode ended at the guard**, its ninth turn writing a ninth call; none came near the budget (8 019 to 18 112
of 65 000) or the context (the longest prompt 31 833 tokens, its turn ending at 34 072 of 98 304). So what the model would have done with more calls is not
measured; what the eight show is no program converging ([§ 4](#4-what-it-writes)).

## 4. What it writes

| outcome over all of R | programs | what |
|---|---:|---|
| *invalid*, at the parse | 44 | a fact beside a separate `(source "…")` form; `:why` on a fact, or a declaration with no `relation`; a variable in a written hypothesis or a `:hypothesis-relations` entry; a form with no opening parenthesis; `:assert` with nothing after it; a `:goal-text` never closed; a stray `--` |
| *invalid*, at the load | 14 | a query over a relation the program does not have 8, a declaration with no `:why` 3, an import listing a name its module lacks 2, a conclusion no premise binds 1 |
| *one*, R = {∅}, no row | 14 | the statements as facts of the program's own relations, under `(solve :no-search)` (10) or with nothing to guess; no theory places a value |
| any other | 0 | no program printed a `:goal-text` sentence, *several* or *inconsistent* |

**The contract's check on the 14 that load**: an undeclared relation in 14, two answer queries in 12 (one for each question),
a `:source` that is no sentence of the text in 7, a fact at a count its relation is not declared at in 7, a selection
not listed or not active in 3. **The library**: `std.slots` imported in 35 programs and the example's selecting fact
copied in 16 (`(slot-partition same-house instance type Attribute House)`); in the three of them that load, no kind of
the text's is a `type` of `Attribute`, so the partition owes nothing and proposes nothing.

**It does not converge.** A call is stateless and the model rewrites the whole program each time; of 38 calls refused
at the parse and followed by another, 11 are followed by one that parses and 18 by one refused with the same first
message; 6 calls are the call before unchanged (calls 5 to 8 of `zebra-contradiction.s1` one program, and one repeat in three other episodes).

## 5. Whether a reply changes its answer, and whether it is right

**There is no answer to change.** No episode states an answer before its first reply ([`verdicts.tsv`](verdicts.tsv):
*before* is *none* in all nine; on the contradictory edit two first thinkings see the contradiction and set it aside),
and none gives one after: the final answer is *none* in 9 of 9, so *changed* and *from Ein* have no value, and **right
is 0 of 9**. Beside the model alone, which answered every run on these texts and was right in none, the tool took the
answer away and gave none: on these texts and this budget of calls, it made the model neither right more often nor
more often say *not determined* or *contradictory*. The kernel would have said both of the edits, had a program stated
the puzzle ([E-150](../../evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md)).

## 6. What Ein told it, and what it did

**An episode's first three turns** (`renamed.s1`): the first program writes `(played Flutes Next-To Donkey) (source
"…")`, and the reply is the parse error with its repair; the model takes it, and the second program loads; the reply is
the read-out of R = {∅}; the third turn reads it right and rewrites everything.

<!-- output -->
```text
$ python3 judge.py --show renamed.s1 --tail 300 | grep -A5 '^-- call 1'
-- call 1: 2 errors: program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string note:…; invalid (refused at the parse (parse): program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string); check —; reply 680 characters
-- the reply:
program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string
  note: "Flutes are played in the cabin next to … is a string, and a string is natural-language text, written only after :why, :source or :goal-text: write a name bare
  repair: Delete `"Flutes are played in the cabin next to …`
  repair: Insert `:source`
```

Turn 2's thinking: *I made an error - I need to properly write the facts with :source attributes.* Call 2: 21 forms,
*one*; its reply ends

<!-- output -->
```text
  query 1 of 2      (drinks ?who Mead)
  over              all of R — 1 state → 1 projection class
    class 1 of 1    1 state (1) — the goal has no row: undetermined here
```

and turn 3 begins *I see the program is running but both queries have no answers - "the goal has no row: undetermined
here". This makes sense because I haven't declared any relations* … and its program is refused at the parse for
`:why` written on four facts. Five of the eight replies in this episode are the same refusal of a fact beside a
`(source "…")` form, the last two word for word.

**The answer the model knows, written as facts** (`zebra-contradiction.s2`). After two refusals its thinking turns to
the puzzle it recalls: *Let me simplify this puzzle by encoding the known solution directly as facts, since this is a
well-known logic puzzle with a fixed answer: … Norwegian drinks water (in house 1, blue) - Norwegian owns the zebra*;
call 4's program holds `(drink-Water Norwegian House-1)`, `(drink-Coffee German House-5)`, `(drink-Orange-Juice French
House-4)` under *the actual solution (Einstein's Riddle classic answer)*. The load refused it, for its query's
relation, and the same refusal came six times; had it loaded, it would have printed a recalled answer to a text whose
statements contradict each other ([L-M2.89](../../findings/model/L-M2.89-when-its-programs-failed-the-model-wrote-the-answer-it-recalls-as-facts-of-its-program.md)).
In `zebra-minus-15.s3` every program carries `(instance Chinese Person :source "The Chinese drinks water.")`, a
sentence no text has.

**What the replies gave a model with nothing between them**, for [the evaluation](../evaluation/README.md): the load's
refusals named what to change and were said back (E-153); the parse's repairs were token edits, taken where the token
was the fix (E-151); a program that answers nothing was told so, and not why (E-152); and an import's refusal still
ends *at None* ([E-73](../../evaluation/diagnostics/E-73-a-refusal-about-a-top-level-form-has-no-place.md)).

## 7. The kept context

Each turn asks to continue the context the turn before kept. **In 62 of the 72 later turns it does**, the prompt
beginning with every kept token (13 478 to 31 396 reused) and only the reply and the next turn's opening evaluated;
**in 10 the conversation rendered again is not the kept tokens and is evaluated whole**, 14 737 to 24 726 tokens,
seconds on this card ([L-M2.88](../../findings/einaf/L-M2.88-a-turn-re-rendered-from-the-model-s-own-turn-is-not-the-kept-context-in-10-of-72-later-turns.md)).
A record says which (`reused`), and a replay answers by the request's digest either way: all nine episodes replay with
no model to the episode recorded, but for float round trips of a turn's wall time ([§ 9](#9-the-files-and-the-commands)).

## 8. For P2.4 and Q-M2.40

**Whether the tool is where P2.4 starts: no.** On the texts where the model fails alone, the function did not help it:
the model gave up its own reasoning at once and did not reach, in eight calls, a program that answers; on none of nine
episodes did a reply change an answer, because no answer was ever stated. What blocks the tool is what blocks the
filter (a program in the target shape: the facts in the theory's relation, the theory selected and fed, the answer
query over a relation a rule derives), plus the syntax nothing holds, which the filter's grammar removes. So the plan's
order stands: the filter's loop first, S2.4.6 last, starting from this probe's function, record and replay. What the
tool's later stage would need before it is measured again is in its plan already (a reply at the ladder's level, the
recommendation's wording as a variable) and in [Q-M2.61](../../open_questions/einaf/Q-M2.61-does-the-tool-s-argument-stay-free-of-a-grammar.md),
whether its argument may be held by a grammar.

**For [Q-M2.40](../../open_questions/einaf/Q-M2.40-is-the-model-reasons-and-ein-checks-its-answer-an-arm.md)**, not
ruled: the question's arrangement (*the model reasons, fills a table, and the kernel answers whether it satisfies the
clues and is the only one*) did not arise by itself. Offered Ein, the model handed it the puzzle instead of checking an
answer of its own; a check of the model's answer would have to be asked for, alternative 2 or 3. And the danger its
guard names, a program bent to print what the model believes, appeared in one episode of nine, and an invented
sentence carrying an answer in another (L-M2.89).

**What these episodes are not**: nine episodes on three texts, one seed range, one system sentence, one guard; the
sentence that recommends the function may be what sends the model to it at once, and no episode ran without it. They
are a probe of an arrangement, at no matched budget and in no split.

## 9. The files and the commands

| file | what |
|---|---|
| [`plan.py`](plan.py), [`plan.jsonl`](plan.jsonl) | the plan of episodes, each with its command and the digests of its declaration and first request |
| [`run.sh`](run.sh) | the episodes with the model, under `runs/` (ignored) |
| [`judge.py`](judge.py), [`verdicts.tsv`](verdicts.tsv), [`tables.md`](tables.md) | the reading and every episode and call |
| [`einaf/tests/fixtures/tool_probe/`](../../../../einaf/tests/fixtures/tool_probe/) | `renamed.s1`'s calls slim, its text and its episode, which EinAf's test replays |

<!-- output -->
```text
$ bash run.sh                     # the nine episodes with the model; an episode recorded is not run again
$ grep -h qwen35 runs/renamed.s1.stderr.txt
einaf: qwen35 4.2B (sha256:a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50), 32 layers on CUDA0 (NVIDIA GeForce RTX 4060 Laptop GPU), a context of 98304 tokens
$ tail -3 runs/run.log
22:36:53 zebra-contradiction.s3
einaf: zebra-contradiction.s3: 9 turn(s), 8 call(s), 13982 tokens generated, ended MaxCalls
run.sh exit 0
$ cd ../../../.. && einaf/target/release/einaf tool-probe declaration > /dev/null
einaf: tool/ein_solve.v1.md (38487 bytes of description), the declaration sha256:d1556e5d2ab5508a0dfc544ae71a4f77be21c7bcd288f116fb4182ceb2d9edbb; the system message sha256:9f57fd9dac8b922c9c164176521cb44b30b645efd7f6f6d306a6320e3bb5f2eb
$ T=plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/tool
$ einaf/target/release/einaf tool-probe run --text plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/renamed.txt --line plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/renamed.line.txt --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 --out $TMPDIR/rp --replay $T/runs/renamed.s1/calls.slim.jsonl 2>&1 | sed -n '1,5p;$p'
einaf: replaying 9 recorded calls
einaf: renamed.s1: turn 1: 12424 prompt tokens (0 reused), 988 thinking, 449 answer, EndOfTurn, 25.0 s; 1 call(s)
einaf: renamed.s1:   call 1: invalid in 0.0 s, 680 characters back
einaf: renamed.s1: turn 2: 14065 prompt tokens (13861 reused), 91 thinking, 447 answer, EndOfTurn, 9.6 s; 1 call(s)
einaf: renamed.s1:   call 2: one in 0.0 s, 1393 characters back
(no answer: the episode ended MaxCalls)
$ cargo test --manifest-path einaf/Cargo.toml --profile gate --test tool_probe 2>&1 | grep 'test result'
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.19s
```

Every episode replayed so with no model gives the `episode.json` recorded, but for a turn's wall time read back from
JSON in its last digit; `python3 judge.py > tables.md` writes the tables, `python3 judge.py --show ID` an episode
whole.
