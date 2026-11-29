# Guided thinking

**The model's thinking spent on deciding what a text is made of, and not on solving it**, which is the kernel's: the
questions a thinking answers before a step writes its part, the four ways EinAf guides a thinking, the grammar a
thinking is held to, and how a thinking is read and held to what its step wrote. The code is
[`einaf::thinking`](../../einaf/src/thinking.rs) and [`einaf::grammar::thinking`](../../einaf/src/grammar/thinking.rs);
the request modes are [the steps'](07-steps.md#3-a-run), the prefill and the budget [the runtime's](05-model.md#3-a-request-and-a-generation).

| section | what |
|---|---|
| [1. The questions](#1-the-questions) | the files, a heading a question, and what each decides |
| [2. The four ways](#2-the-four-ways) | instructed, scaffolded, held to the grammar, budgeted; the guide and the scaffold |
| [3. The thinking's grammar](#3-the-thinkings-grammar) | the sections in order, their bounds, joined to a step's grammar |
| [4. A thinking read](#4-a-thinking-read) | its sections, its lines read as the questions ask them, held to a program |
| [5. The analyses by hand](#5-the-analyses-by-hand) | the contract's six texts' and the examples' |
| [6. The record](#6-the-record) | what a step's record keeps of its thinking |
| [7. The commands](#7-the-commands) | `einaf thinking`, and the options of a run |
| [8. Held by](#8-held-by) | the tests |

## 1. The questions

**A versioned file a step**, under [`einaf/prompts/thinking/`](../../einaf/prompts/thinking/): a line that begins
with `## ` is a heading, the lines under it the question, what a line of its section is, and the part of the program
it decides; a `%%` line is the file's note. A section answered with nothing is the line `none`. **The one call** asks
all three files' questions, in order; **step 2's second call**, the rules after a marker, asks step 3's.

| file | the headings | they decide |
|---|---|---|
| [`step1.v1.md`](../../einaf/prompts/thinking/step1.v1.md) | Sentences, Things, Kinds, Relations, Properties, Attributes, Quantities, Changes, Question | the statements, their `:source`, a denial's stored negation; the names, and which words are one name; the memberships; the declarations; the values' kinds; the numerals and the calculator's requests; the moments; the answer query |
| [`step2.v1.md`](../../einaf/prompts/thinking/step2.v1.md) | Groups, Orders, One to one, Dependencies, Selections | a partition and the verbs that are its parts; an order, its properties and the facts of a row no sentence states; the one-to-one; the selections and the markers; the imports and the selecting facts |
| [`step3.v1.md`](../../einaf/prompts/thinking/step3.v1.md) | Read-back, Rules, Left open, Mechanism | the rest of the selection; each rule of the program's own after its marker; whether the kernel searches; the hypothesis mechanism |

**A thing is written as the name the program will spell it**, the text's words beside it in quotes; a form, a
numeral and a goal as the program writes them; so an analysis is held to a program mechanically (§ 4).

## 2. The four ways

EinAf renders the chat template and owns the loop over tokens ([the runtime](05-model.md)), so a thinking is guided
four ways, each a **request mode** of a run ([the steps § 3](07-steps.md#3-a-run)), the three guided ones each the one
before it and more:

| mode | the user message | the assistant's turn | the grammar |
|---|---|---|---|
| `thinking-off` | the step's | closed empty by the template | the step's, from the first token, in its fence |
| `thinking-alone` | the step's | the template's `<think>` | the step's, begun at the model's `</think>` |
| `thinking-instructed` | the step's, then **the guide** | the template's `<think>` | the step's, begun at `</think>` |
| `thinking-scaffolded` | the step's, then the guide | `<think>`, then **the scaffold** | the step's, begun at `</think>` |
| `thinking-held` | the step's, then the guide | `<think>`, then the scaffold | **the thinking's grammar** from the first generated token, `</think>`, the step's in its fence (§ 3) |

**The guide** ([`guide.v1.md`](../../einaf/prompts/thinking/guide.v1.md), `einaf::thinking::guide`) says what the
thinking is for and what it is not, *decide what the text is made of; who or what the answer is, Ein decides from the
program*, then the step's questions, then the thinking a formalizer wrote by hand for each of the prompt's three
examples before that example's part shown above it (§ 5), each in a block of its own. **The scaffold**
([`scaffold.v1.md`](../../einaf/prompts/thinking/scaffold.v1.md), `einaf::thinking::scaffold`) is the text the
assistant's turn is begun with after the template's `<think>`: one sentence, *I decide what the text is made of,
question by question, and do not solve it*, and the first heading of the step's questions; the model continues it
([the runtime's prefill](05-model.md#3-a-request-and-a-generation)).

**The guide's second version** ([`guide.v2.md`](../../einaf/prompts/thinking/guide.v2.md), `--guide 2`,
`einaf::thinking::guide_of`) writes the questions as a numbered list, each by its name alone
(`einaf::thinking::questions_list`), and says to write under each heading the answers and never the question: under
the first version a thinking held to the grammar copied, under each heading the scaffold began, the question the guide
wrote under that heading.

**The budget** (`--think-budget N`), beside any mode with thinking on: where the thinking has not closed by `N`
generated tokens, the runtime writes `</think>` itself, and the step's grammar begins there
([the runtime](05-model.md#3-a-request-and-a-generation)).

## 3. The thinking's grammar

**The thinking is the questions' headings in their order, each followed by one line or more** (`einaf::grammar::thinking::rules`):

- at most `lines` lines a section and `chars` characters a line, **forty and two hundred**
  (`einaf::grammar::thinking::Bounds::STAGE`), which cost no analysis by hand a line: those are at most 30 lines a
  section and 176 characters a line (§ 8 holds both);
- a line's text is free but for the line break, `<`, `>`, `|` and the backtick ([the grammars § 1](06-grammars.md#1-the-whole-grammar)),
  so that no marker of the chat template is written in the thinking, and a `#` at its start, which only a heading
  begins with;
- a blank line before a heading.

**Joined to a step's grammar** (`einaf::grammar::thinking::joined`): the root `guided` is the thinking, the closing
tag `</think>`, at most two line breaks, and the step's program in its fence, from the first generated token, a token
held to it by the chain's choice first. **The grammar begins after the scaffold**: with thinking on, the template's
`<think>` is the prompt's, and the scaffold's last line is the first heading, so a request begun with it carries the
grammar whose first section is that heading's lines (`Begun::AtFirstLines`); `einaf grammar render STEP --thinking`
writes it from the first heading, `--thinking-begun` from its lines. A bounded section has nowhere to loop but in its
own lines.

## 4. A thinking read

**A thinking is cut at its headings** (`einaf::thinking::Analysis::parse`), a line's leading `-` or `*` dropped, and
its **shape** read against the questions' headings: every heading written once, in order, and no other; how many
sections are answered `none`; how many lines.

**Step 1's sections are read as the questions ask them** (`read1`): a sentence after `states:`, `denies:` or
`asks:`; a thing's name before its colon and its quoted phrases; a kind and its members; a relation or a property, its
name and labels before the colon; a number, a numeral or digits; the operations after `asks:`; a moment's name; the
goal, read as a query's, and the answer sentence. **A step-1 program is read for the same parts** (`program1`): the
`:source` of each fact (a question's aside) under its polarity, the names its facts and its goal write (a numeral's
aside), the memberships (`(instance THING KIND)`, or a fact of one place, its relation the kind), the declarations of
what is not a membership with their counts, the numerals' values, the relations the answer query's goal reads.
**`compare1` holds the two to each other in both directions**, a part each: what the analysis lists that the program
does not write, and what the program writes that the analysis does not list.

**A step 2's or a step 3's analysis is read for the forms its lines begin with** (`read_selected`): an import or a
selecting fact, by its canonical text, and the facts of a row; the Rules section's markers and rules' names; the
Mechanism's word, `no-search`, `obligations`, `hypothesis-relations` or `hypothesis-rules`. **A step's own part is
read the same way** (`part_selected`): its imports, its facts with no `:source` but a membership and a `type`, its
markers, its rules, and the mechanism its forms state; where they state none, the writer of H the kernel reports
answers for the selection's obligations (`compare_selected`).

**Two writers held to each other**, a model's analysis to the hand's and a model's step 1 to the hand's
(`compare1_analyses`, `compare1_programs`), fold a name to its letters and digits in lower case, so that `Old_Gold`
and `OldGold` are one; the words that name one thing are held as a set a thing.

## 5. The analyses by hand

**Each of the contract's six texts has an analysis by hand before each step**, `einaf/contract/TEXT/thinking1.txt`
to `thinking3.txt` beside the steps by hand ([the contract § 7](04-contract.md#7-the-steps-by-hand)), and so does each
of the prompts' three examples, `einaf/prompts/examples/ID/thinking1.txt` to `thinking3.txt`, which the guide shows
(`einaf::prompts::Example::thinking`). **Each determines its step**: step 1's analysis lists every name, membership,
declaration, numeral and sentence its step 1 writes, and step 1 writes every thing, kind and relation it lists; a step
2's and a step 3's analysis name every form the step selects with, every marker and rule, and the mechanism the kernel
reports, and the step selects with every form they name.

## 6. The record

A step whose request had the model think carries **`thinking`** in the run's record
([the steps § 5](07-steps.md#5-the-record)), `einaf::formalize::Thought`: the mode; whose questions it was asked and
the digest of the question files, the guide and the scaffold (`einaf::thinking::digest`); the scaffold; the budget and
the generated token at which the runtime closed the thinking, where it did; whether the thinking closed; its tokens;
and **its text**, the scaffold and what the model wrote up to `</think>`. A run's `quoted` lists the examples'
thinking files its guide showed. A step with thinking off carries none, and its record is as it was.

## 7. The commands

```sh
einaf steps run TEXT … --request-mode thinking-off|thinking-alone|thinking-instructed|thinking-scaffolded|thinking-held [--think-budget N] [--guide 1|2]
einaf from-text TEXT … --request-mode MODE [--think-budget N] [--guide 1|2]
einaf thinking questions 1|2|3|whole [--guide | --guide2 | --scaffold | --headings]   # the questions as a prompt shows them, a guide, the scaffold
einaf thinking read RUN [--hand DIR]          # each thinking step of a recorded run: its shape, held to its own output; and to the hand's analysis and step 1
einaf thinking check ANALYSIS PART --step 1|2|3 [--writer WRITER]   # an analysis held to a step's part, a line a part
einaf grammar render 1|2|2b|3 --text T [--program P] --thinking|--thinking-begun   # the joined grammar a held request carries
```

## 8. Held by

[`einaf/tests/thinking.rs`](../../einaf/tests/thinking.rs), in EinAf's gate step, with no model:

| test | what it holds |
|---|---|
| `the_question_files_the_guide_and_the_scaffold_are_held_by_their_digests` | each file's digest pinned, both guides'; the headings of each step's questions; the scaffold ending with the first heading; the second guide holding no heading line |
| `each_analysis_by_hand_determines_its_step_1_in_both_directions` | § 5's step 1, on the six texts and the three examples: the shape, every line read, the sentences that ask the text's questions, and `compare1` agreeing on every part |
| `each_analysis_by_hand_names_what_its_steps_2_and_3_select` | § 5's steps 2 and 3: `compare_selected` agreeing on every part, the mechanism against the writer of H the kernel reports |
| `each_analysis_by_hand_joined_to_its_step_is_accepted_by_the_joined_grammar` | each analysis by hand, `</think>`, and its step's part in its fence, accepted by the joined grammar rendered as a run renders it, from the first heading and after the scaffold; a heading out of order refused |
| `the_bounds_cost_no_analysis_by_hand_a_line` | the analyses' longest section and line against the bounds |
| `texts_sampled_from_a_joined_grammar_are_analyses_and_their_programs_parse` | texts sampled from the joined grammars of three texts' steps: of the questions' shape, none of `<`, `>`, `|` or a backtick in the thinking, the program parsing |
| `a_guided_request_ends_with_the_guide_and_is_begun_with_the_scaffold` | each mode's request as the formalizer makes it: the user message, the prefill, the grammar's root, the budget, the record's `thinking`, the quoted thinking files; thinking off writes neither new field |

And [`einaf/tests/steps.rs`](../../einaf/tests/steps.rs)'s `a_recorded_run_replays_to_the_run_it_recorded` replays two
runs of the model with thinking on, recorded under [`einaf/tests/fixtures/steps/`](../../einaf/tests/fixtures/steps/):
`apples-held-guide2` (step 1 held to the grammar under the second guide) and `youngest-budget` (step 1's thinking
left alone and closed by the runtime at 2 048 tokens), each step's requests, output, judgement and thinking as recorded.

**llama.cpp's reading of a joined grammar** is a measurement by hand with the model's vocabulary, `einaf grammar
llama --special`, as [the grammars § 2](06-grammars.md#2-held-to-the-parser)'s third test is.
