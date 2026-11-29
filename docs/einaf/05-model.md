# The model's runtime

**The model runs inside EinAf's process**, through a Rust binding to llama.cpp: no server, no HTTP between the
harness and the model. One trait, `einaf::model::Runtime`, takes a request and returns a generation with its
envelope, or a typed failure; two implementations exist, **the binding** (`einaf::model::llama::Llama`, behind a
Cargo feature) and **replay** (`einaf::model::replay::Replay`, always built), which answers from a record and needs
no model. The code is [`einaf/src/model/`](../../einaf/src/model/mod.rs).

| section | what |
|---|---|
| [1. Building with the model](#1-building-with-the-model) | the feature, the toolchain, the llama.cpp the binding builds |
| [2. Giving a run the model](#2-giving-a-run-the-model) | the file, by an option or a variable; the context |
| [3. A request and a generation](#3-a-request-and-a-generation) | what a call takes and returns; the thinking apart from the answer; [the stop on a loop](#the-stop-on-a-loop) and a call made again |
| [4. The envelope](#4-the-envelope) | what every call returns and every record keeps |
| [5. The chat template](#5-the-chat-template) | rendered by EinAf, the thinking switch, a declared function |
| [6. A grammar, and where it begins](#6-a-grammar-and-where-it-begins) | from the first token, or after a trigger |
| [7. A kept context](#7-a-kept-context) | a second call pays for its new tokens only |
| [8. Failures](#8-failures) | each a value |
| [9. Replay](#9-replay) | a record answers a request |
| [10. The commands](#10-the-commands) | `render`, `generate`, `grammar`, `model`, `probe` |
| [11. Held by](#11-held-by) | the tests |

## 1. Building with the model

**The runtime is a feature of the `einaf` package, off by default.** Without it EinAf builds and its tests pass with
no llama.cpp and no model, which is what its step of the gate runs; replay, the envelope and the template are built
either way.

```sh
cargo build --release --manifest-path einaf/Cargo.toml                      # no model: replay only
CMAKE_CUDA_ARCHITECTURES=89 \
  cargo build --release --features cuda --manifest-path einaf/Cargo.toml    # the binding, on the GPU
cargo build --release --features llama --manifest-path einaf/Cargo.toml     # the binding, on the CPU
```

| feature | what it adds |
|---|---|
| `llama` | the binding, `llama-cpp-2` 0.1.161, and the llama.cpp it builds: CMake and a C++ compiler |
| `cuda` | `llama`, with llama.cpp's CUDA backend: the CUDA toolkit (`nvcc`, `CUDA_PATH`); `CMAKE_CUDA_ARCHITECTURES` set to the device's compute capability (`89` for an RTX 40 series) builds one architecture, not all |

**The binding builds a llama.cpp of its own**, the one its crate vendors, commit
`d81235049384534c167caea52b85a694f6103d14`, statically into the `einaf` binary; it does not link a llama.cpp the
host has installed. The envelope names it (`runtime.llama_cpp`).

## 2. Giving a run the model

A run is given **the model's file**, by `--model PATH` or, where none is given, `$EINAF_MODEL`. **The path is never
the model's identity**: the file is hashed when it is loaded, and its SHA-256 is the envelope's `model.sha256`.
`--ctx N` is the context's length in tokens, 65 536 by default; the whole model is put on the device. The vision
projector a multimodal model's store holds beside it is a file of its own and is never loaded.

```sh
export EINAF_MODEL=/path/to/model.gguf
einaf/target/release/einaf model                 # the model loaded: its pin, the runtime, the context, as JSON
```

## 3. A request and a generation

A request (`einaf::model::Request`), as JSON:

| field | what |
|---|---|
| `prompt` | `{"kind": "chat", "messages": [{role, content, reasoning_content?}…], "tools": […]}`, rendered through the model's own template; or `{"kind": "text", "text": …}`, tokenised as it stands |
| `thinking` | whether the model thinks before it answers: the template opens the thinking block, or closes it empty |
| `grammar` | `null`, or `{text, root, start, check}`: a GBNF grammar, its root, where it begins (§ 6), and how a token is held to it, `check` (absent, `every-token`) |
| `sampler` | the chain, in order, each sampler with its parameters: `greedy`, `penalties`, `top-k`, `top-p`, `min-p`, `temp`, `dist`, `dry` |
| `seed` | the seed of a `dist` sampler |
| `max_tokens` | the budget of generated tokens, the thinking included |
| `logprobs` | `null`, or how many alternatives each generated token's log-probability is returned with |
| `keep` | `null`, or the name of a kept context the call continues (§ 7) |
| `loop_stop` | absent, or `{repeats, min_tokens, max_period}`: **the stop on a loop** ([below](#the-stop-on-a-loop)); absent, the request is as one was before the field, its digest the same |
| `prefill` | absent, or **the assistant's turn begun**: a text written after the template's generation prompt (with thinking on, after its `<think>`), which the model continues; its tokens are the prompt's. Absent, the digest is as before the field ([guided thinking § 2](14-thinking.md#2-the-four-ways)) |
| `think_budget` | absent, or **the thinking's budget**: with thinking on, where the thinking has not closed by this many generated tokens, the runtime writes `</think>`, one token of the model's, as the next token, fed to the grammar and the chain as a generated token is, and the generation goes on, a grammar that waits for the tag beginning there. Absent, the digest is as before the field |

`Sampler::greedy()` is greedy decoding; `Sampler::model_default()` is the model's card's chain: a presence penalty of
1.5, top-k 20, top-p 0.95, temperature 1, then a draw. **Against repetition** the binding exposes llama.cpp's
`penalties` (a repeat, frequency and presence penalty over the last tokens) and `dry` (*don't repeat yourself*: a token
that would extend a sequence already written, longer than `allowed_length`, loses `multiplier · base^(length −
allowed_length)` of its logit, a sequence breaker ending the match); `Sampler::dry_greedy()` is DRY at the values
llama.cpp's server documents for it (multiplier 0.8, base 1.75, allowed length 2, the whole context, the breakers
`\n`, `:`, `"` and `*`) ahead of greedy decoding, still one run a request. The chain is fed the generated tokens
alone, never the prompt's. **A window of `-1`** (`penalties`' `last_n`, `dry`'s `penalty_last_n`) is the context's
length, which the binding gives llama.cpp as llama.cpp's server does: the library itself reads a negative window as
0, which turns either sampler off.

**A generation keeps the thinking apart from the answer**: with thinking on, what the model wrote up to its first
`</think>` is `thinking`, and what follows, white space at its start removed, is `answer`; a generation that never
closes its thinking is all thinking. Each token's log-probability is the model's, from its logits before the
grammar and the chain. **Reaching the budget is a stop, not a failure**: `end-of-turn`, `max-tokens`,
`context-full`, or `loop` where the request asks for the stop on a loop ([below](#the-stop-on-a-loop)).

### The stop on a loop

**Greedy decoding that has entered a cycle stays in it**, and a grammar holds every token to a text that can still
become a program without ending one, so such a call runs to its budget. **A request that names `loop_stop` is ended
where the tail of its generation repeats one cycle**: the same `period` tokens, `period` at most `max_period`, the
tail `period`-periodic over at least `repeats` periods and at least `min_tokens` tokens; the shortest period that
holds is the one named. The stop is `loop`, and the envelope's `generation.cycle` says where the repeated tail
`began_at` (a generated token's index) and its `period`. **What comes back is every token generated up to the stop**:
the stop changes no token before it, and read as a cut by the budget is read, the output keeps the forms the
budget's cut keeps ([the steps § 3](07-steps.md#3-a-run)). The rule is over tokens and nothing else: a list of facts
of one relation repeats a shape and not a cycle, and a block whose heading counts up is no cycle either.

**The detector** (`einaf::model::Detector`, `einaf::model::find_loop`) is fed each generated token once it is
evaluated; for each period up to the longest it keeps how many tokens in a row, ending at the last, equal the token
that period before, `max_period` comparisons a token. **`LoopStop::STAGE`**, four repeats over 64 tokens or more, of a
cycle of 2 048 tokens at most, is the rule the records set: on every generation recorded with its ids it stops each
one the budget cut in a cycle, and none that ended by itself, the closest of which repeats a stretch two times and a
quarter; `einaf steps run --loop-stop` and `einaf from-text --loop-stop` ask every request for it.

**A call made again** (`einaf::model::again::Condition`, `einaf generate --under CONDITION.json`): a recorded request
with a condition's fields in place, `loop_stop`, `comment_lines` (its step grammar bounded,
[the grammars § 3](06-grammars.md#3-a-grammar-a-step)) and `sampler`, its prompt as it was; so a call whose prompt a
run can no longer render is asked again as it was asked.

## 4. The envelope

What every call returns, beside the generation, and every record keeps:

| part | the fields |
|---|---|
| `model` | `sha256`, the file's; from its header `architecture`, `size_label`, `quantization`, `trained_context`, `layers`, `vocabulary`; `parameters` as llama.cpp counts them |
| `runtime` | `binding` and `binding_version`; `llama_cpp`, the commit the binding built; `backend` (`CUDA0`, `CPU`) and `device`; `gpu_layers`, the layers on the device |
| `context` | `n_ctx`, `n_batch`, `n_ubatch`, `flash_attention`; the device's free memory before the model was loaded and once the context was made, and its total, in MiB |
| `template` | `sha256` of the template's text, the `renderer`, `thinking`, how many `tools` were declared; `null` for a text prompt |
| `prompt` | `text_sha256` of the rendered text, `tokens_sha256` of its token ids (one a line, in decimal), their count, and how many a kept context `reused` |
| `sampler` | the `chain` in order, and the `seed` |
| `grammar` | `sha256` of its text, its `root`, where it was asked to `start`, the generated token it `began_at`; `build_ms`, the wall time of its sampler's making; its `check`, and under `chosen-first` `chosen_again`, the tokens whose first choice it refused |
| `generation` | the generated `tokens`, the thinking's included and the end of turn not; the counts of `thinking` and `answer` tokens; why it `stop`ped, and under `loop` the `cycle`, `{began_at, period}`; `closed_at`, the generated token the runtime wrote `</think>` at, where a budget closed the thinking; the wall time of the prompt's evaluation and of the generation, in milliseconds |

A record is JSON lines, a call a line, `einaf::model::Recorded`: the schema `einaf-generation/1`, the request's
`digest` (SHA-256 of the request as JSON), the request, and the generation or the failure.

## 5. The chat template

**The model's file carries its chat template as a Jinja text**, and llama.cpp's own C renderer knows a fixed list of
templates and no Jinja. So **EinAf renders the template's text itself**, `einaf::model::template::render`, with
`minijinja`, as Hugging Face's renderer and llama.cpp's server render a template: blocks trimmed, Python's string
methods, `raise_exception`, and `tojson` writing as Python's `json.dumps` does, keys in the order given. The
template reads `messages`, `tools` (absent where none is declared), `add_generation_prompt` and `enable_thinking`,
which is the request's `thinking`. A request's `prefill` is written after the rendered text
(`einaf::model::template::render_request`). The rendered text is tokenised with the special tokens parsed. A declared
function (`einaf::model::ToolDecl`, its parameters strings, every one required) is written as the chat API writes
it, `{"type": "function", "function": {…}}`; the model's call comes back in the answer as the model wrote it.

## 6. A grammar, and where it begins

A grammar is GBNF. **Under `every-token`** (a request that names no `check`) it is applied to every candidate before
the request's chain, so that a grammar that leaves no token is seen as such (§ 8); **under `chosen-first`** the chain
chooses first and its choice alone is offered to the grammar, which is applied to every candidate only where it
refuses that choice. Under greedy decoding the two choose the same tokens, and the second reads the vocabulary once
where the first reads it at every token ([the grammars § 5](06-grammars.md#5-how-a-token-is-held-to-a-grammar)).
**From the first token**, `{"at": "first"}`, it holds the whole output, **the thinking too**: with thinking on, a
grammar from the first token writes its text where the thinking goes, and the answer is empty. **Lazily**,
`{"at": "patterns", "patterns": [P…]}`, it begins where the generated text first matches a pattern whole, and is
fed the text from the pattern's first group on; llama.cpp feeds it the whole text where that group is empty, so
**the trigger is the grammar's own first text**: to begin after the thinking, the pattern is
`[\s\S]*?(</think>)[\s\S]*` and the grammar begins with `"</think>"`, the white space after it bounded, or greedy
decoding can write white space for ever. llama.cpp matches the whole text generated so far against each pattern at
every token, which a long thinking pays for. **Lazily at a token**, `{"at": "token", "text": T}`, it begins where the
model generates the one token `T` is (its special tokens parsed; a text of more tokens is the failure `engine`), and
is fed that token's text, with no pattern matched while it waits: `</think>` is one token of the model's. The
envelope's `grammar.began_at` is the first generated token the grammar
constrained. The grammars EinAf writes, and the grammar a request carries, are [the grammars](06-grammars.md)'.

## 7. A kept context

A request with `keep: K` continues the context kept under the name `K`: where the prompt begins with every token
that context holds (its last prompt and what was generated after it), only the rest is evaluated, and the
envelope's `prompt.reused` counts the tokens it did not evaluate again. A conversation that adds a turn to the last
one is such a prompt, a function's call and its response among it. Any other prompt is evaluated whole: a model
with recurrent layers keeps no state it can cut back to an earlier token. **The tokens a kept context holds were
evaluated one at a time as they were generated**, and the same prompt evaluated whole is evaluated in one batch;
the two can differ in the last bits of a logit, and greedy decoding can then part.

## 8. Failures

Each is a value, `einaf::model::Failure`, recorded as a call's result; there is no transport, so nothing is retried.

| failure | when |
|---|---|
| `model-load` | the model's file does not load: with the file's path and llama.cpp's word |
| `template` | the template does not render the messages: its `raise_exception`'s message, or a Jinja error |
| `prompt-too-long` | the prompt's tokens do not fit the context: both lengths |
| `grammar-parse` | the grammar's text does not parse from its root |
| `grammar-dead-end` | the grammar leaves no token at a generated token, its index: a bug of the grammar, never retried |
| `not-recorded` | replay holds no call for the request: its digest |
| `engine` | llama.cpp refused a step of the call |

## 9. Replay

**A record answers a request**: `einaf::model::replay::Replay` reads JSON lines, each a recorded call at the top of
the line or under its `recorded` key, and answers a request with the generation or the failure of the call whose
digest is the request's, field for field. So a run replayed asks the model nothing, and a record is the input of a
second run: `--replay FILE` in place of `--model PATH`, on every command that makes a call. **In order**
(`einaf::model::replay::InOrder`, `--replay-in-order FILE`), a record answers the first request with its first call,
the second with its second, whatever the requests are, and a request past its last is `not-recorded`: a run whose
prompts are no longer the ones its record was made with (a catalogue changed since) reads its generations as they
were and judges each step's program as it judges any; with a call's generation put in its place and the record cut
after it, the run judges what a call made again gives its step.

**A call as a committed record keeps it is slim** (`einaf::model::Slim`, `einaf-call/1`, written by
`Recorded::slim`): the request's digest and the generation or the failure, with **no request body**, and the
generated tokens' ids replaced by their digest, `generation.tokens_sha256` (the prompt's tokens are already a digest
of the envelope's). Replay reads a slim line as it reads a whole one: the request is rendered again from the
versioned prompts by the run that replays, and found by its digest. A generation's count of tokens is its ids' where
they are kept, and its thinking's and its answer's where they are not (`GenerationId::count`). `einaf from-text`
writes its calls slim ([from a text to a short answer § 4](08-from-text.md#4-the-record)).

## 10. The commands

```sh
einaf render --template TEMPLATE REQUEST.json        # the prompt a request renders to, as text; no model
einaf generate --model PATH REQUEST.json...          # a call a request, in order, in one process: a record line each
einaf generate --replay RECORD.jsonl REQUEST.json    # the same, answered by a record
einaf generate --model PATH --under CONDITION.json REQUEST.json...   # each request made again under a condition
einaf loops scan [RULE] RECORD...                    # where the stop on a loop ends each recorded generation; no model
einaf loops fixture --vocab PATH [RULE] RECORD...    # each loop the budget cut, its tokens to the stop and its cycle's pieces (`llama`)
einaf loops bound --vocab PATH --comment-lines N RECORD...   # where a step's grammar bounded to N comment lines refuses each (`llama`)
einaf grammar --json-schema SCHEMA.json              # the GBNF llama.cpp writes for a JSON schema (`llama`); the other `grammar` commands are [the grammars § 6](06-grammars.md#6-the-commands)'s
einaf model --model PATH                             # the model's pin, the runtime and the context, as JSON (`llama`)
einaf probe plan --out PLAN.jsonl                    # every run of the probe of Ein written with no grammar, its request whole
einaf probe run --plan PLAN.jsonl --out RECORD.jsonl --model PATH [--only PREFIX]...
einaf probe run --plan PLAN.jsonl --out AGAIN.jsonl --replay RECORD.jsonl
```

**The probe** (`einaf::probe`) asks the model for Ein with no grammar, under a few conditions of what the prompt
holds, and judges each answer through [the kernel](README.md#what-it-depends-on), read whole and by its first fenced
block: `einaf::kernel::parse` (every error with its kind and place), and for a text that parses the bounded call,
`--no-search` and `--single`, under a clock of 30 seconds, and its forms set against the program the item is
measured from. Its prompts are files of EinAf's, [`einaf/prompts/`](../../einaf/prompts/), each named with its
version: the excerpt of Ein every prompt holds, Ein in a paragraph, the word theory's vocabulary and the statement
of step 1 ([the contract § 3.1](04-contract.md#31-each-step)). `probe run` appends a line a run, and does not make a
run its output already holds. With `--replay` every call is answered from the record and every answer judged again.

## 11. Held by

[`einaf/tests/model.rs`](../../einaf/tests/model.rs), over calls the binding made and recorded under
[`einaf/tests/fixtures/model/`](../../einaf/tests/fixtures/model/): each recorded call replayed field for field, and
a request no call holds `not-recorded`; each envelope written and read back as itself, its template the record's
file and its prompt the one EinAf renders offline over the request; each failure of § 8 but `not-recorded` and
`engine`, replayed from its recorded cause; and a line of the probe's record, replayed and judged again through the
kernel, judged as it was. [`einaf/tests/prompts.rs`](../../einaf/tests/prompts.rs): every program the excerpt shows
loads, and every program the probe's plan quotes; and `einaf::kernel::parse` on a fenced answer, read whole two
errors at the fence's lines, each with its place and its repair, and by its block a program that parses. The template's rendering of the thinking switch, of a system
message beside a declared function and of a chat with no question, and the readings of an answer, are unit tests of
[`template.rs`](../../einaf/src/model/template.rs) and [`mod.rs`](../../einaf/src/model/mod.rs), with the detector's.
[`einaf/tests/loops.rs`](../../einaf/tests/loops.rs), over the loops recorded with their ids under
[`einaf/tests/fixtures/loops/`](../../einaf/tests/fixtures/loops/): the stop ends each at the token the fixture names;
the generation the budget cut is its tokens to the stop and then the cycle again, held to the record's digest of its
ids and of its text; the forms the one shot keeps of the output up to the stop are those it keeps of the budget's; it
ends none of the generations that ended by themselves the gate holds; and a run asks every request for the stop and
reads a stop on a loop as a cut by the budget. That the binding
renders and tokenises a prompt as llama.cpp's server does, and generates the same tokens, is a measurement by hand,
not a test: the gate has no model.
