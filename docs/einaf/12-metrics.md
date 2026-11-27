# The metrics

**What a record is evaluated to**: four layers of metrics, each defined once and computed from the record's files
alone by `einaf evaluate`, into `metrics.json`, `einaf-metrics/1`; the answer read for what it states, the rule
`stated/1`, which every arm's answer is scored by; the readings of *certified*, each kept, since what certifies an
answer is open; and the kernel's own cost, taken by replay in a process that holds no model. The code is
[`einaf::metrics`](../../einaf/src/metrics.rs) with [`einaf::metrics::stated`](../../einaf/src/metrics/stated.rs),
[`einaf::readings`](../../einaf/src/readings.rs) and [`einaf::kernel_cost`](../../einaf/src/kernel_cost.rs); the record
they read is [the experiment record](11-record.md).

| section | what |
|---|---|
| [1. A metric](#1-a-metric) | defined once, a function of the record; a share, its families and the macro-average; `n/a` |
| [2. The answer rule](#2-the-answer-rule) | the short text an arm with a program is scored as, from what the kernel found |
| [3. The answer, read for what it states](#3-the-answer-read-for-what-it-states) | `stated/1`: the gold's values by their places, an answer's values read off its rows or by recognition; exact match and containment beside it; the stand-in kept |
| [4. The readings of certified](#4-the-readings-of-certified) | `readings.jsonl`: three questions of each final program, the class each says, the shape, the gold claim |
| [5. The kernel's cost, by replay](#5-the-kernels-cost-by-replay) | `kernel_cost.jsonl`: each question asked again alone, its work held to the record's |
| [6. The layers](#6-the-layers) | every metric, by layer |
| [7. The commands](#7-the-commands) | `readings`, `kernel-cost`, `evaluate`, `report --by --episodes` |
| [8. Held by](#8-held-by) | the fixture worked by hand, and the tests |

## 1. A metric

**Every metric is defined once**, in `einaf::metrics::DEFINITIONS`, by its name, its layer and what it counts, and
every evaluation lists every metric in that order. A metric is `{name, layer, value, numerator, denominator, na,
wall, average, by}`: a count of nothing is `0`, and **a metric that cannot be taken on a record is `n/a` with its
reason**, never `0`, a reason that names what is missing (*the record has no readings.jsonl: einaf readings writes
it*).

**A share of `h1`, `h2` and `certified` is counted per family, and its value is the mean of the families' shares**
(`average: "macro"`): the claim is about reasoning families, which differ in size. Its numerator and denominator stay
the record's counts, and each family's share is in `by`, keyed `family=NAME`; a family that counts nothing is in no
mean. A conditional probability is also keyed by each value of the shape (§ 4): `class=`, `writer=`, `owes=`,
`universe=`. A table writes such a cell `n/d (macro x)`.

**Each episode's scores are kept beside the metrics** (`episodes`): its family and gold class, `--single`'s outcome,
whether it parsed and loaded, the answer's case and text, the class the answer rule says, `stated/1`'s verdict and
why, the verdict under the rule's other value, exact match and containment, the stand-in's verdict, the class each
reading says, the readings it is certified under, the gold claim's verdict and the shape. `metrics.json` names the
rules it was taken under (`rules`): the answer's reading, the answer rule, the aggregate, the readings.

## 2. The answer rule

**What short text an arm with a program is scored as** is read off the outcome and the answer query's classes, as
[the one shot's answer](08-from-text.md#2-the-answer) prints it (`einaf::answer::read`), which is the rule:

| the kernel found | scored as | the class it says |
|---|---|---|
| a state in R, and the answer query one class with a row over a complete set | the rows, a line each, through the `:goal-text` and EinAf's formatters | one |
| a state in R, and one class with a row over the states one question listed | what the description says, asked for it; *not decided* where that is not decided either | as it says |
| a state in R, and two classes or more | the undetermined text | ambiguous |
| a state in R, and one class with no row | the undetermined text | ambiguous |
| *inconsistent* | the contradiction's text | unsatisfiable |
| *incomplete* | **no answer**; under the rule's other value, the contradiction's text, and both are reported | none |
| *not decided*, *flagged*, *invalid* | no answer | none |

**A class with several rows is printed as its lines**, a line a row, and scored as such: a program whose rule reads
what it concludes answers a question of one value with a row a pass, and its other values are other values in the
place. **The class a reading's word says** (§ 4) stands beside the rule's: the two differ exactly where the word is
not the class, as a program with one state and no row of the answer query shows.

## 3. The answer, read for what it states

**The gold**, a field of an instance ([the plan](11-record.md#2-the-plan), `gold`): `sentence`, what the canonical
program prints; `values`, each value the sentence binds with the words of its place, `{"of": "first chair", "value":
"Ann"}`, `of` empty where the question asks for that one value; `domain`, the names a question of *who* or *which*
ranges over; and `class`. Where `values` is absent, the stand-in's gold short answer is read as values: a claim's
numerals are its values and its other words their place, a claim with no numeral has its first word as its value
(`Norwegian water|Japanese zebra` is *Norwegian* in the place *water* and *Japanese* in *zebra*; `Bob 3|Alice 6|9` is
3 for Bob, 6 for Alice, and 9 for the question). An instance of no single answer is held to its class's fixed text.

**Words.** A text is read as tokens: runs of ASCII letters and digits, case aside, a numeral keeping a `-` before it
and a `.` or `/` between its digits. **A clause** is a stretch of the answer between two of `;`, a new line, or a
`.`, `!` or `?` that ends a sentence; a comma does not end one. A value is a **number** where it is one numeral, else
a **name**.

**An answer's values.** **An arm with a program is read off its rows**: each line of the program's answer is split
into clauses, and the values of a clause are the values of the line's row, as EinAf printed them, that stand in it; a
word of the `:goal-text` is never a value, whatever it looks like. **A free text is read by recognition**: a clause's
values are its numerals and every name of the domain (the gold's names and the instance's `domain`) it holds.

**The rule, `stated/1`.** A clause is *in the place* of a gold value where it holds every word of the place. The
answer **states** a gold value where a clause in its place has it; it **puts another value in the place** where such
a clause has a value of the same kind (a numeral for a number, a name of the domain for a name) that is not the gold
value and not the gold value of another place the clause is also in. **The answer is right where it states every
gold value and puts no other in any of their places**; a fixed text is right against its class's gold alone; values
against a fixed text's gold, and a fixed text against values, are wrong; a printed text that is no answer is *no
answer*, counted apart.

| the answer | the gold | `stated/1` | why |
|---|---|---|---|
| *Ann sits in the first chair.* | Ann, in *first chair* | right | |
| *Bob sits in the first chair; Ann sits in the second chair.* | Ann, in *first chair* | wrong | the clause in the place states Bob; the stand-in reads it right, *Ann* and *first* in one line |
| *Bob has 1 apples. / Bob has 3 apples. / Bob has 5 apples.* | 3 | wrong | 1 and 5 in the place of 3 |
| *Bob has 3 apples at t1 in room 2.*, a program's, the row 3 | 3 | right | *2* is a word of the `:goal-text`; read as a free text it is a value, and the answer wrong |
| *The Norwegian drinks water and the Japanese owns the zebra.* | Norwegian in *water*, Japanese in *zebra* | right | Japanese is the value of a place the clause is also in |

**Beside it**, and not the score: **exact match**, the answer's tokens the gold sentence's; and **containment**, the
gold sentence a run of whole tokens of a one-line answer that names no member of the domain the sentence does not.
**The stand-in reader** (`einaf::answer::score`) is kept beside the rule, its three verdicts and `stand-in.agrees`,
the share of episodes the two read alike.

## 4. The readings of certified

**What *Ein certifies a unique model* means on R is open, and the user's**, to be decided on the tables these make;
no metric fixes it. So `einaf readings` asks each episode's final program three questions, each a reading, under the
bounds the episode's questions were asked under, and writes `readings.jsonl`, a derived file of the record, a line an
episode. **A question the episode asked is not asked again**: its object is the record's (`from: "record"`), and an
object asked here is kept in the line (`asked`). `einaf run` takes the readings at its end.

| reading | the question | certified where |
|---|---|---|
| `single` | `--single`, over all of R | the outcome is *one*: `Solution` |
| `maximal` | `--maximal --single`, over the maximal line | the outcome is *one*: `Solution` |
| `described` | a bare solve, R described | the outcome is *one*: `k_s = 1` and the run exhausted; `k_c` beside it |

Each reading keeps its outcome, `--single`'s word, the description's `k_s`, `k_c`, the maximal line's states and
`exhausted`, **the class its outcome says** (*one* `one`, *several* `ambiguous`, *inconsistent* `unsatisfiable`,
*incomplete* `incomplete`), and its work. A reading a bound stopped is *not decided* and certifies nothing; **a
flagged program is certified under no reading** (`flagged`). **The readings of one program are held to each other**:
where `--single` and the description decided over all of R, or `--maximal --single` and the description over the
maximal line, they agree, as the kernel promises its commands agree, and a disagreement is written in the line
(`disagree`), a wrong answer of the kernel's.

**The shape**, which the tables are cut by: the instance's family and gold class, from the plan; and from root, as
the complete program's judgement found it, H's size (`universe=`: `0`, nothing hypothesised; `1-16`, up to the
cube's default limit; `17+`), whether root owes, and the writer of H, as `ein show hyps` names it. **The answer
query's classes** under the description: the rows of each, and whether they are over a complete set.

**The gold claim**, where the instance carries one (`gold.claim`, a `(query :goal … :expect …)` form): put after the
program's forms and described under the same bounds, its `:expect` read. **Held**, **refuted**, or **not
comparable**: the program and the claim refused together, which is how the kernel says the claim names a relation
the program lacks; or the claim refuted while it names a word the program does not write and no module of the library
or of the record's module directory writes, which is how the kernel reports an atom the program lacks. A refused or
flagged program, or a description not decided, is **not decided**; not comparable is counted apart, never as wrong.
The claim's verdict and `stated/1`'s are two instruments on one answer, and their two-by-two table is reported.

## 5. The kernel's cost, by replay

**A time taken during a run is the episode's latency, with the model in the same process.** `einaf kernel-cost`
takes the kernel's own: **each question of `kernel.jsonl` and each of the readings' is asked again of its recorded
program, one question a process, a process that holds no model** (the same binary, `einaf kernel-cost --one`), under
the recorded bounds. Each line of `kernel_cost.jsonl`: the episode, the step, the program, the question, the load's
wall and the question's, **the process's peak resident memory** (`VmHWM`), the work, the power source, the
processors the replay could run on, and the load average. **The replay's work is held equal to the record's**: the
kernel is deterministic, so a difference in `saturations` or `facts` is a finding and no file is written over it; a
question a clock stopped is not compared, and says `clock`. **A replay on battery is refused.** The gold claim's
question is not replayed: it is of the program with the claim after it.

## 6. The layers

| layer | metrics |
|---|---|
| `census` | `episodes`, `instances`, `gold.answers`, `programs.complete`; `answer.*`, each case of the answer and `answer.given`; `record.dirty`, `record.replayed`, `record.on-battery` |
| `h1`, the final task | **`h1.accuracy`, the score** (`stated/1`), `h1.wrong`, `h1.no-answer`; `h1.accuracy.incomplete-unsatisfiable`, the rule's other value; `h1.exact-match`, `h1.containment`; `h1.accuracy.one`; `h1.ambiguity.precision`, `.recall`, `h1.contradiction.precision`, `.recall`, of the rule's class against the gold's; `h1.right-for-its-reason`, a slot; `h1.claim.held`, `.refuted`, `.not-comparable`, `.not-decided`, and `h1.claim-rule.*`, the two instruments' table; `h1.outcome.CLASS.OUTCOME`, `--single`'s outcome by the gold class; `h1.READING.ambiguity.*`, `.contradiction.*` and `.differs`, the class each reading says against the gold's and the rule's |
| `h2`, formalization | `h2.parse`, `h2.load` (a refusal's stage is its diagnostics' kinds), `h2.acceptance` (inconsistent, incomplete, several, one); `outcome.*`, `--single`'s seven and `no-program`, **`outcome.flagged` the flagged column** |
| `h4`, the system | `calls`, `calls.failed`; `tokens.prompt`, `tokens.generated`, `tokens.thinking`; `stop.*`; `wall.model`, `wall.kernel.load`, `wall.kernel.ask` (EinAf's clock during the run); `kernel.questions`, `kernel.faults`, `kernel.saturations`, `kernel.facts`, `kernel.layers`; `kernel.replay.questions`, `.load`, `.ask`, `.peak-kib` (§ 5); **`cost.tokens-per-right`**, `cost.calls-per-right`, `cost.saturations-per-right`, each over the answers right, the kernel's work never added to the tokens |
| `certified` | for each reading, `certified.READING` and `.not-decided`, **`.p-correct`, P(answer right \| certified)**, `.p-faithful`, `n/a` until faithfulness is measured; `certified.flagged`; `certified.disagree` |
| `stand-in` | `stand-in.right`, `.wrong`, `.no-answer`, `.agrees` |

**Repair and faithfulness are not here yet**: they are folds over the loop's transcript and its faithfulness events,
which no arm writes today.

## 7. The commands

```sh
einaf readings RECORD...                               # readings.jsonl: the three readings, the shape, the classes, the gold claim
einaf kernel-cost RECORD...                            # kernel_cost.jsonl: every question replayed alone; refused on battery
einaf evaluate RECORD...                               # metrics.json, from the record's files alone
einaf report RECORD... [--by] [--episodes] [--out FILE] [--allow-mixed]   # the table; --by a row a family and a shape, --episodes a row an episode
```

A `RECORD` is an experiment's folder or its `out/`. `einaf run` takes the readings and evaluates at its end;
`kernel-cost` is asked for, since it is a measurement of the machine.

## 8. Held by

[`einaf/tests/metrics.rs`](../../einaf/tests/metrics.rs), in EinAf's gate step, with no model, over **the fixture**
[`einaf/tests/fixtures/metrics/`](../../einaf/tests/fixtures/metrics/README.md): twelve programs written for their
outcomes, three families and the three classes, each the answer of one call; among them one for each row of the
answer rule, one whose three readings differ, one flagged, one the stand-in reads right and `stated/1` wrong, and
four gold claims, held, refuted and not comparable twice. Its page works every value out by hand, and the test holds
each: every metric defined once and present in order; each episode's verdicts; each share with its families' and its
macro-average; the readings asked once and held to each other; two evaluations one text, and a copy of the record
evaluated alone; each taken file removed in turn refused by name, each derived file removed leaving its metrics `n/a`
naming the command that writes it; and the replay, every question with the record's work. `stated/1`'s reading is
the unit tests of `einaf::metrics::stated`.
