# The tool, probed

**Ein offered to the model as one function, in a conversation the model leads**: the model reads a problem, reasons,
and may call `ein_solve` with a program, as often as it likes, before it answers; nothing holds the syntax it writes,
and what comes back is what `ein solve` prints of the program. It is a probe of that arrangement and not the
arrangement: one function, one argument, the kernel's reply as the binary prints it, cut to a stated size; no level of
a ladder, no fixed text, no judge of the model's program between them. The code is
[`einaf::tool_probe`](../../einaf/src/tool_probe.rs), its command [`tool_probe_cmd.rs`](../../einaf/src/tool_probe_cmd.rs),
and the text the kernel prints [`einaf::kernel::solve`](../../einaf/src/kernel/printed.rs).

| section | what |
|---|---|
| [1. The function](#1-the-function) | its name, its argument, its description |
| [2. The reply](#2-the-reply) | what `ein solve` prints, through the bounded call, and its cut |
| [3. An episode](#3-an-episode) | the turns, the calls, the five ends, what a call is judged by |
| [4. The record](#4-the-record) | what a run writes, and replay |
| [5. The commands](#5-the-commands) | `einaf tool-probe` |
| [6. Held by](#6-held-by) | the tests |

## 1. The function

**`ein_solve`, one parameter, `program`**, a string: the whole Ein program, as a file would hold it. It is declared
to the model through its chat template as the chat API writes a function ([the model's runtime
§ 5](05-model.md#5-the-chat-template)), and the template asks the model to call it in its native form, a
`<tool_call>` block with `<function=ein_solve>` and `<parameter=program>`.

**Its description** is the template [`einaf/prompts/tool/ein_solve.v1.md`](../../einaf/prompts/tool/ein_solve.v1.md):
a paragraph on what the function does, then **what the steps' prompt holds of Ein**, rendered as the whole program in
one call renders it ([the steps § 2](07-steps.md#2-the-prompts)): the excerpt of the reference, the whole catalogue,
and the three examples, each text with its whole program; nothing of the contract's steps. It is 38 487 bytes, 11 358
of the model's tokens (`einaf tool-probe declaration`, then `einaf tool-probe tokens`). **The system message**,
[`einaf/prompts/tool/system.v1.md`](../../einaf/prompts/tool/system.v1.md), offers the function in one sentence:
using it is recommended, and optional. The template writes it after the functions' block.

## 2. The reply

**What `ein solve program.ein` prints of the program**: the bounded call ([the feedback
object](03-feedback.md)) asks the description of R, the bare `ein solve`'s question, and
`einaf::kernel::solve` renders what the binary prints from the same run, as a terminal shows it: stdout, then each line
of stderr. So a parse error is its lines with their notes and repairs, a refusal at the load its `kb load error:` line,
and an answer the read-out, the answer query's classes with their `:goal-text` among it; nothing is said that the
binary would not print. The program is named `program.ein` in every message; it imports no local module.

**The bounds** are the kernel's defaults, the facts budget 2²⁰ and the cap on a saturation's firings, and a clock of
60 seconds, after which the reply is the line `ein solve -T 60` prints. **One difference from the binary**: a program
the static check flags is asked under a limit of 0, as the bounded call asks every question that needs the cube of
such a program, so its reply is what `ein solve --region-limit 0` prints.

**The cut**: a reply longer than 12 000 characters keeps its first lines that fit in 6 000 and its last that fit in
6 000, and between them one line of EinAf's, `[… N characters of the output are not shown here …]`. The read-out's
first rows and the answer query's classes, which come last, both survive the cut.

**A call the harness cannot read** (another function, no `program` parameter, a call never closed, a block that is not
the native form) is answered by EinAf's own line, `EinAf could not read this call: …`, in words none of the kernel's,
and counted apart.

## 3. An episode

**One conversation on one context**: the system message, the function declared, and the user's message, the problem's
text and its answer line after a blank line. **A turn** is one generation, its request the conversation so far with
the function declared ([the model's runtime § 3](05-model.md#3-a-request-and-a-generation)), on the context the turn
before it kept (`keep`, [§ 7](05-model.md#7-a-kept-context)). Each call its answer holds, read after the thinking, is
run and its reply appended as the function's turn, the model's turn before it with its thinking; then the model is
asked again. **The episode ends** at:

| end | when | its answer |
|---|---|---|
| `answer` | a turn ended by the model whose answer holds no call | that answer |
| `max-calls` | a call past the guard, 8 by default | none |
| `budget` | the episode's generated tokens, every turn's thinking included, reach its budget, 65 000 by default | none |
| `stopped` | a turn stopped otherwise than at its end: the stop on a loop, a full context | none |
| `failure` | the runtime failed | none |

**What a call is judged by**, for the record and never shown to the model: its parse (`einaf::kernel::parse`, the
count of forms or every error); its outcome among the seven over all of R under the description the reply asked, and
the line it was read from ([the outcomes](01-outcomes.md)); and the contract's check on it as a complete program
([the steps § 4](07-steps.md#4-the-contracts-check)), against the problem's text and the whole catalogue.

## 4. The record

`einaf tool-probe run … --out DIR` writes:

| file | what |
|---|---|
| `calls.jsonl` | every turn's call of the model, whole, `einaf-generation/1` |
| `calls.slim.jsonl` | the same calls slim, `einaf-call/1` ([the model's runtime § 9](05-model.md#9-replay)) |
| `episode.json` | the episode, `einaf-tool-episode/1`: its options; the digests of the description's template, the declaration, the system message's template, the text and the answer line; each turn (its request's digest, its prompt's tokens and how many the kept context held, its thinking's and its answer's tokens, its stop, its time, its thinking and its answer, its count of calls, whether its thinking held a call's text); each call (the turn it was written in, the call as read, the parse, the outcome and why, the check, the reply and how much the cut left out, the kernel's wall time); how it ended, its answer, its generated tokens |

**An episode replays**: `--replay DIR/calls.slim.jsonl` (or the whole calls) answers each turn's request by its
digest. A turn's request holds the replies of the calls before it, so a replay that answers every turn has run every
call again through the kernel and got the replies it recorded.

## 5. The commands

```sh
einaf tool-probe run --text FILE --line FILE --out DIR (--model PATH | --replay FILE) [--ctx N] [--id ID]
     [--seed N] [--max-calls N] [--budget N] [--reply-chars N] [-T SECONDS]
     [--greedy] [--thinking-off] [--no-loop-stop] [--no-keep] [--no-system]
einaf tool-probe reply PROGRAM [--reply-chars N] [-T SECONDS]     # what the function returns for a program
einaf tool-probe declaration [--json]                             # the function as the model is given it
einaf tool-probe request --text FILE --line FILE [the options of run]   # the first turn's request, for einaf render
einaf tool-probe tokens MODEL FILE...                             # a text's length in the model's tokens (llama)
```

By default a run thinks, samples under the model's own chain (`Sampler::model_default()`), seed 1, and asks every
request for the stop on a loop (`LoopStop::STAGE`). `run` prints the answer on stdout, or the end that left none, and
a line a turn and a call on stderr.

## 6. Held by

[`einaf/tests/tool_probe.rs`](../../einaf/tests/tool_probe.rs), with no model: **the reply is what `ein solve`
prints**, stdout and stderr byte for byte, against the binary the gate built, on programs of the corpus, a parse error
and a refusal at the load; a reply past its cap keeps the read-out's first row and the answer query's class; and **an
episode** under a runtime that answers each turn with a text of the test's: a call the harness cannot read answered by
its own line, a call run and its reply the function's turn, each request the conversation so far on the kept context
with what the budget leaves, the answer that ends it, and the guard on the calls that ends one with none; and **a
recorded episode replays as recorded**, nine turns and eight calls of the model, its calls answered from
[`einaf/tests/fixtures/tool_probe/`](../../einaf/tests/fixtures/tool_probe/) (`calls.slim.jsonl`, the text and its
answer line in `input.json`), every turn's request found by its digest, so every call's program ran again through the
kernel and gave the reply recorded, and the episode the one in `episode.json` but the kernel's wall times. The reading
of a call, the cut, and the declaration's parts are unit tests of [`tool_probe.rs`](../../einaf/src/tool_probe.rs).
