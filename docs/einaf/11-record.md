# The experiment record

**A run of an arm over a set of instances is one directory, written once**, so that every number a table shows is a
function of a record and names what it came from: the model by its file's digest, the kernel by the repository's
commit and the library's manifest, the prompts by their digests, the machine, the instances with their texts and
gold answers, every call of the model, every program, every question asked of the kernel with the feedback object
that answered it, and every answer. A table is made from records and nothing else. The code is
[`einaf::record`](../../einaf/src/record/mod.rs), the metrics [`einaf::metrics`](../../einaf/src/metrics.rs) (their
page is [the metrics](12-metrics.md)), the commands [`record_cmd.rs`](../../einaf/src/record_cmd.rs).

| section | what |
|---|---|
| [1. An experiment](#1-an-experiment) | registered, run, evaluated, tabled; what is committed and what is not |
| [2. The plan](#2-the-plan) | `einaf-plan/1`: the arm, the formalization, the model, the runtime, the split, the instances |
| [3. The record](#3-the-record) | the layout, file by file; taken and derived |
| [4. What was run](#4-what-was-run) | `config.json`, `einaf-record/1`, key by key; the fields a record must hold |
| [5. The code a record names](#5-the-code-a-record-names) | the commit, the code trees, the build against the checkout, the library against its manifest |
| [6. The machine](#6-the-machine) | `machine.json` |
| [7. The metrics](#7-the-metrics) | `metrics.json`, `einaf-metrics/1`: a function of the record |
| [8. The table](#8-the-table) | `einaf report`: records only, a footer, what it refuses |
| [9. The commands](#9-the-commands) | `register`, `run`, `evaluate`, `report`, `identity` |
| [10. Held by](#10-held-by) | the tests |

## 1. An experiment

**An experiment is registered before it runs.** `einaf register PLAN.json` checks the plan (§ 2), gives it the next
id, `exp-0001` and on, and writes its folder under [`einaf/experiments/`](../../einaf/experiments/README.md): the plan
as registered, `plan.json`, each text's digest filled from the file as it stands; and **its pre-registration**,
`README.md`, what the record is evidence for and the reading each outcome has, from the plan's own words. It adds the
experiment's line to the index, the folder's `README.md`: adding the line is what allocates the id, and **an id is
never reused**, the next one past the highest the index lists or the folder holds. A run that was never registered
has no id.

**`einaf run exp-NNNN` writes the record under the experiment's `out/`**, once: a folder that exists is refused, and a
run again is a new id. An index line's last cell is the experiment's status: `registered`, `recording` while it runs,
`recorded at` the commit (and `dirty`, § 5), or `abandoned` and why, which stays.

**What is committed is the experiment's inputs**: the plan, the pre-registration and the index line, before the run,
and a table a stage reads as its result. **The record is not**: it is what a run writes and writes again from the
plan, with the model or from recorded calls, and `out/` is ignored by git. It is kept on the host that ran it.

## 2. The plan

`einaf-plan/1` ([`einaf::record::plan`](../../einaf/src/record/plan.rs)):

| key | what |
|---|---|
| `title`, `evidence_for`, `readings` | what is run, what the record is evidence for, and a sentence a reading each outcome has: the pre-registration's text |
| `arm`, `variant` | `B0` to `B6`, and a condition beside the arm's own by name (`null` in a main arm) |
| `arrangement`, `strategy`, `level`, `thinking` | `none`, `filter` or `tool`; `none`, `one-shot`, `repair` or `tool`; `F0` to `F8` or `null`; whether the model thinks |
| `formalization` | the one shot's `options` as [`einaf from-text`](08-from-text.md#5-the-command) takes them (mode, grammar, request, catalogue, budget of a call, clock of a kernel call, cut, the stop on a loop, comment lines), `module_dir` and `format` |
| `seeds` | an episode is an instance under a seed |
| `model` | `name`, for people, and `file_sha256` where the plan pins the file: a call that comes back from another file abandons the run |
| `runtime` | `model`: the file given to `einaf run`; `replay`: each instance's `replay`, recorded calls, a request answered by the call of its digest; `replay-in-order`: the same calls in their order, whatever the requests are ([the model's runtime § 9](05-model.md#9-replay)), for calls recorded under prompts that have changed since: each generation as the model wrote it then, judged by today's kernel |
| `benchmark` | `version`, `split`, and `opens_test`, the reason a run reads the split `test`, without which it does not |
| `instances[]` | `id`, a folder's name; `text`, a file from the repository's root, and `text_sha256`, filled at registration; `answer_line`; `gold`: `answer` (the stand-in reader's gold short answer, [§ 2 of the one shot](08-from-text.md#2-the-answer)), `class` (`one`, `ambiguous` or `unsatisfiable`), and where the instance has them `sentence`, `values` (each `{of, value}`), `domain` and `claim` ([the metrics § 3, § 4](12-metrics.md#3-the-answer-read-for-what-it-states)), left out where `null`; `family`; `replay` |

**An arm's name is derived from its fields and checked** (`einaf::record::plan::arm_of`): B0 the model alone,
thinking off, B1 thinking; B2 the filter, one shot; B3, B4 and B5 the filter repairing at F0, F2 and F8; B6 the tool. A
plan whose `arm` its fields do not make is refused, and so is an arm this EinAf does not run: **it runs B2**, the one
shot of [from a text to a short answer](08-from-text.md).

## 3. The record

| file | what | taken or derived |
|---|---|---|
| `config.json` | what was run, `einaf-record/1` (§ 4), written when the run ends | taken |
| `machine.json` | the machine as the run found it (§ 6) | taken |
| `instances.jsonl` | an instance a line, `einaf-instance/1`: its text whole with its path and digest, its answer line and its digest, its gold, its family, the recorded calls that answered it | taken |
| `generations.jsonl` | every call of the model, a line each, its `episode` and its `step` beside the call: **whole** (`einaf-generation/1`, the request beside what came back, [the model's runtime § 4](05-model.md#4-the-envelope)), or **slim** under `--calls slim` (`einaf-call/1`); replay reads either | taken |
| `programs/INSTANCE/SEED/` | each step's program as assembled, `stepN.ein`, and the complete program, `program.ein`, with its sidecar, `program.sidecar.json` (the categories, the check's findings and the writer of H by step) | taken |
| `kernel.jsonl` | every question asked of the kernel, a line each and once, `einaf-kernel-line/1`: `instance`, `seed`, `episode`, `step` (`1`, `2`, `2b`: a step's program at root; `complete`: the complete program, whose judgement is the last step's, one call; `answer`: a question the answer needed), `program`, its path in the record, and the feedback object ([the feedback object](03-feedback.md)), whose `kernel.commit` the record sets | taken |
| `answers.jsonl` | an episode's answer, `einaf-answer-line/1`: its case, whose words, the text scored, the kernel's lines, the answer whole ([§ 2 of the one shot](08-from-text.md#2-the-answer)) | taken |
| `episodes.jsonl` | each episode whole, `einaf-episode/1`: the one shot's run, `einaf-from-text/1` | taken |
| `readings.jsonl` | an episode a line, `einaf-reading/1`: its final program's three readings of *certified*, the shape, the answer query's classes, the gold claim's verdict, and the objects of the questions asked for them ([the metrics § 4](12-metrics.md#4-the-readings-of-certified)) | derived, by `einaf readings`, which `einaf run` calls at its end |
| `kernel_cost.jsonl` | a question a line, `einaf-kernel-cost/1`: each question replayed alone, its walls and its peak memory ([the metrics § 5](12-metrics.md#5-the-kernels-cost-by-replay)) | derived, by `einaf kernel-cost` |
| `metrics.json` | `einaf-metrics/1` (§ 7) | derived, by `einaf evaluate` |

**The taken files are written once.** `einaf run` writes `machine.json` and `instances.jsonl` first, each episode's
lines as the episode ends, and `config.json` last, from the plan and from what the calls and the kernel said; then it
takes the readings and evaluates the record. A **derived** file is a function of the taken ones (and, for the
readings and the replay, of the kernel at the commit that takes them), written only by the command that owns it,
which names its own commit in it.

## 4. What was run

`config.json`, `einaf-record/1` ([`config.rs`](../../einaf/src/record/config.rs)). **A record whose `config.json`
lacks a field of `einaf::record::config::REQUIRED` is refused by every reader**, the first missing field named
(*config.json lacks the field kernel.stdlib_manifest_sha256*), and so is a schema this EinAf does not read. A field
that does not apply is `null`, never left out. **The number moves** where a field is removed or renamed, or changes
its meaning; a field added that a reader may lack keeps it.

| key | what |
|---|---|
| `id`, `title`, `plan_sha256` | the experiment, and the digest of its `plan.json` as the run read it |
| `arm`, `variant`, `arrangement`, `level`, `strategy`, `thinking` | the plan's |
| `grammar` | `steps` (a step's grammar rendered for each request), `whole` or `none`; each call's envelope names its grammar by digest |
| `formalization` | the plan's |
| `budget` | `generated_tokens_per_call`; `generated_tokens`, an instance's over its calls, `null` where only a call is bounded; `iterations`, the programs an episode may write; `tool_calls`, `null` where Ein is no tool |
| `repository` | § 5 |
| `kernel` | `version` and `protocol` as `ein --version` prints them; `stdlib_manifest_sha256`, `stdlib_from` (`override`, `checkout` or `embedded`), `stdlib_dir`, `stdlib_differ` (§ 5); `config`, the two flags at their defaults; `questions` (`each_step`, `complete`, `answer`), as `ein solve`'s flags; `region_budget`, `region_limit`, `max_steps`, `deadline_s`, the bounds of every call; `worker`, `null` (every call in EinAf's process); `jobs`; `allocator`, EinAf's build's (`system`: a wall or a peak taken in EinAf's process is not the `ein` binary's, which links snmalloc); `debug_assertions`, the build's |
| `model` | `name`; `answered_by`, `model`, `replay` or `replay-in-order`, and `replayed`, each recorded file by path and digest; from the first call's envelope `file_sha256`, `architecture`, `size_label`, `quantization`, `binding`, `binding_version`, `llama_cpp`, `backend`, `device`, `gpu_layers`, `context`, `chat_template`; `calls_agree`, every call's envelope naming the same model, runtime, context and template |
| `sampler` | the `chain` of the first call, the `seeds`, `max_tokens` |
| `prompts` | every text a prompt was made from, by digest: each template rendered, the excerpt, the catalogue, each answer line |
| `benchmark` | `version`, `split`, `split_digest` (of `instances.jsonl` as written), `instances`, `opens_test` |
| `calls` | `whole` or `slim` |

## 5. The code a record names

**One commit names the kernel, the library and EinAf**: EinAf links the kernel by path in one repository, and neither
the `ein` binary nor the library states a commit, so git does. **The record's commit is the one EinAf was built
at**, taken by the build script ([`build.rs`](../../einaf/build.rs)) through
[`src/record/git.rs`](../../einaf/src/record/git.rs), which `einaf run` reads the checkout with: the commit, **the
code trees** (`ein.rs`, `stdlib` and `einaf/` less `einaf/experiments/`, each tree's object at the commit) and every
path of them the working tree differs in.

**A record is clean** where the build names a commit, neither the build's tree nor the checkout's differs from its
commit in a code tree, and the two hold the same code trees (a later commit that changed none is the same code).
**`einaf run` refuses anything else**, each reason a sentence, unless `--allow-dirty`, and then `repository.dirty` is
`true` and `repository.why` says why. `repository.checkout` is what the run found: its commit, its code's digest, the
paths that differ.

**The library is read file by file against its manifest** (`einaf::kernel::stdlib_id`). Ein's load tests that the
manifest is there, not that it is current, so a library edited and its manifest not written again keeps its digest;
`kernel.stdlib_differ` lists each file the manifest lists whose digest is not the one it lists, and a library that
differs is a reason the record is dirty. Where the library is the checkout's and the record clean, the commit names
it; under `$EIN_STDLIB` (`stdlib_from` `override`) its manifest's digest does.

## 6. The machine

`machine.json`, `einaf-machine/1` ([`machine.rs`](../../einaf/src/record/machine.rs)), taken when the run starts: when
(`taken_at`, `taken_at_utc`); the operating system's release; the processor (`model`, `threads`, the processors the
process may run on, `allowed` and `allowed_count`, a hybrid processor's `p_cores` and `e_cores`, the `governors`,
`turbo`, the `load`); the memory; **the power**, `source` `ac`, `battery` or `unknown` (no mains supply listed), and
each supply; and **each GPU** as `nvidia-smi` lists it, its driver and its memory total, used and free, `null` where
`nvidia-smi` is not at hand. What [`utils/bench_env.sh`](../../utils/bench_env.sh) prints of the processor and the
power, and the GPU, which it has no line for. **A record taken on battery has no wall clock in a table** (§ 8).

## 7. The metrics

`metrics.json`, `einaf-metrics/1` ([`einaf::metrics`](../../einaf/src/metrics.rs)), written by `einaf evaluate` from
the record's files alone: **two evaluations of one record are the same bytes**. It names the record, the digest of
its `config.json`, the build that evaluated it (`evaluated_by`) and the rule each reading was taken under (`rules`).
**Every metric is defined once**, in `einaf::metrics::DEFINITIONS`, by its name, its layer and what it counts, and
every evaluation lists every metric in that order: a count of nothing is `0`, and a metric that cannot be taken on a
record is `n/a` with its reason (`na`), never `0`. A metric is `{name, layer, value, numerator, denominator, na,
wall}`.

**The layers, the answer read for what it states, the readings of *certified* and the kernel's cost by replay are
[the metrics](12-metrics.md)**: `census`, `h1`, `h2`, `h4`, `certified` and `stand-in`; a share per family, its value
the families' mean; each episode's scores beside the metrics (`episodes`). `wall.model` is `n/a` where the calls were
replayed: their times are the recorded run's.

## 8. The table

`einaf report RECORD…` ([`report.rs`](../../einaf/src/record/report.rs)) writes a markdown table, a row a metric and a
column a record (`--by`: a row for each family's share and each shape's; `--episodes`: after it, each record's
episodes, a row each), from each record's `metrics.json` and `config.json` and nothing else: **there is no way to hand it a
number**. A record with no `metrics.json`, or one evaluated from another `config.json`, is refused. **Its footer names
each record**: the id, the digest of its `config.json`, its commit, its arm and its split with the split's digest.
**A dirty record, or records of more than one commit, are refused** unless `--allow-mixed`, and then the caption says
so; **a record taken on battery shows no wall clock**, a dash in its cell and the caption saying why. The same records
give the same table, byte for byte.

## 9. The commands

```sh
einaf register PLAN.json [--experiments DIR]          # the next id on stdout; the plan, the pre-registration, the index line
einaf run ID [--experiments DIR] [RUNTIME] [--allow-dirty] [--calls whole|slim]   # the record under ID/out/; its path on stdout
einaf readings RECORD...                              # readings.jsonl of each record: the readings of certified
einaf kernel-cost RECORD...                           # kernel_cost.jsonl: each question replayed alone; refused on battery
einaf evaluate RECORD...                              # metrics.json of each record; its path on stdout
einaf report RECORD... [--title T] [--out FILE] [--allow-mixed] [--by] [--episodes]   # the table, on stdout or in FILE
einaf identity                                        # what a record made now would name: the repository, the kernel, the machine, as JSON
```

`--experiments` is `einaf/experiments` by default, and the plan's paths are from the repository's root, where the
commands are run. A `RECORD` is an experiment's folder or its `out/`. `RUNTIME` is the model's file
([the model's runtime § 2](05-model.md#2-giving-a-run-the-model)), and only where the plan's runtime is `model`; a
replay plan takes none. `einaf run` prints a line an episode on stderr, its answer's case, its calls and its time. A
usage error exits 2; a refusal, or a record not written, 1.

The test's plan, on a checkout that is the code of its commit (so no `--allow-dirty`), into a scratch folder:

<!-- output -->
```text
$ einaf register einaf/tests/fixtures/record/plan.json --experiments /tmp/x
exp-0001
$ einaf run exp-0001 --experiments /tmp/x
einaf run: episode zebra-contradiction/1: inconsistent (3 calls), 4.7 s
einaf run: episode bob1/1: lines (3 calls), 2.2 s
/tmp/x/exp-0001/out
$ einaf report /tmp/x/exp-0001 | grep -E 'stand-in|^Records'
| stand-in.right | stand-in | 1/2 (0.5) |
| stand-in.wrong | stand-in | 1/2 (0.5) |
| stand-in.no-answer | stand-in | 0/2 (0.0) |
Records: `exp-0001` (config `sha256:52cee551…`, commit `cbca712a…`, arm B2, split fixture `sha256:275e2b5c…`). Written by `einaf report` from the records alone.
```

## 10. Held by

[`einaf/tests/record.rs`](../../einaf/tests/record.rs), in EinAf's gate step, with no model, over the plan
[`einaf/tests/fixtures/record/plan.json`](../../einaf/tests/fixtures/record/plan.json), two one shots recorded before,
replayed: a plan is checked before it is registered, each refusal named; ids are allocated in order and never reused,
a folder gone or a plan refused alike; a record is written once (a second run refused, writing nothing), its layout,
its config's fields, every feedback object naming the record's commit, two evaluations one text and the one the run
wrote, each metric's value as worked from the two recordings, a slim call written again from a replay keeping its
digest, each required field removed in turn named, an unknown schema refused, two copies of one record one table, the
refusals of a dirty record and of two commits and their captions, no wall clock on battery, a table refused without
metrics or over stale ones; a run whose calls come back from another model than the plan pins is abandoned, its line
saying why, and its folder stays; and `einaf identity`. The build's and the checkout's identity, and the machine's
power and date, are unit tests of [`identity.rs`](../../einaf/src/record/identity.rs) and
[`machine.rs`](../../einaf/src/record/machine.rs).
