# Step 1 read off a parse by rules

**How far a parse alone goes toward step 1, with Ein rules and no model.** A text's recorded analysis
([the text's analysis](09-analysis.md)) holds two parses EinAf reads: each sentence's AMR graph, and a dependency
parse of every word. Each is written as Ein facts; rules over those facts read step 1's statements, its denials, its
answer query and its things' kinds; and EinAf's pass makes the relations and the names the rules ask for and writes
the step-1 program they come to, which the kernel loads and the contract's check reads as it reads any step 1. **A
rule names only its parse's closed vocabulary**, AMR's roles and special concepts or the label sets of the parser's
model, held to it by a check; a concept, a word and a lemma are carried as data and never matched. The code is
[`einaf::by_rules`](../../einaf/src/by_rules/mod.rs); the rules and the vocabularies are under
[`einaf/rules/`](../../einaf/rules/), EinAf's files and no module of Ein's library.

| section | what |
|---|---|
| [1. The dependency parse as facts](#1-the-dependency-parse-as-facts) | the recorded parse and its vocabulary |
| [2. The closed vocabularies and the check](#2-the-closed-vocabularies-and-the-check) | what a rule may name, where each list comes from, what the check holds |
| [3. The reading](#3-the-reading) | the vocabulary every parse's rules conclude, and what each rule set reads |
| [4. The pass](#4-the-pass) | the requests, the spelling, the step-1 program, the program again and its activators |
| [5. The commands](#5-the-commands) | `einaf rules run`, `einaf rules check`, `einaf analysis show --dependencies` |
| [6. Held by](#6-held-by) | the tests |

## 1. The dependency parse as facts

The recorded analysis's key `dependencies` ([the text's analysis § 1](09-analysis.md#1-the-recorded-analysis)) is
the parser's whole parse, a sentence's tokens each: a token's position from 1, its word, its lemma, its coarse tag
(Universal Dependencies' part of speech) and its fine tag (the parser's own), its morphological features, its head's
position (0 at the root) and its label, and its place in an entity. The six texts' files hold spaCy's
(`en_core_web_trf`, its own dependency labels, which are not UD's). `einaf analysis show FILE --dependencies` writes
it as Ein facts in the vocabulary [`dependencies.v1.ein`](../../einaf/prompts/analysis/dependencies.v1.ein), each
fact quoting its sentence as its `:source`, and `(solve :no-search)` last, as the AMR facts end:

| the parse | the fact |
|---|---|
| token `k` of sentence `n` | `(dep-token Sn sn-tk k)` |
| the token after it | `(dep-next sn-tk sn-tk+1)` |
| its word and its lemma | `(dep-word s8-t1 Kools)`, `(dep-lemma s8-t1 kool)` |
| its coarse and fine tags | `(dep-pos s8-t1 NOUN)`, `(dep-tag s8-t1 NNS)` |
| a feature `VerbForm=Part` | `(dep-feature s8-t3 VerbForm Part)` |
| its head and its label | `(dep-arc s8-t3 nsubjpass s8-t1)`, the head first, as AMR's role is written |
| the root | `(dep-root S8 s8-t3)` |
| its entity, `B-PRODUCT` | `(dep-entity s7-t2 PRODUCT B)` |

A word, a lemma, a tag, a label, a feature and a value are written by EinAf's spelling of a parse in Ein's names
([the text's analysis § 3](09-analysis.md#3-the-forms)): `PRP$` is `PRP_`, a comma `__`. No form of step 1's prompt
shows the dependency parse; it is the rules' input.

## 2. The closed vocabularies and the check

| parse | the list | where it comes from |
|---|---|---|
| AMR | [`vocabulary/amr.txt`](../../einaf/rules/vocabulary/amr.txt) | the AMR 1.2.6 specification's roles (`:ARG0` to `:ARG5`, the non-core roles, the date-entity roles, `:op1` on, the `:prep-X` roles), its special concepts (`and`, `or`, `amr-unknown`, `name`, the reified `-91` frames, `date-entity`, `ordinal-entity`) and the values of `:polarity` and `:mode`. The named-entity types are left out: each is also an English word |
| the dependency parse | [`vocabulary/spacy.txt`](../../einaf/rules/vocabulary/spacy.txt) | the label sets the parser's model declares, each read off its component and generated: the parser's 45 labels, the tagger's 49 fine tags, the 18 coarse tags and the 46 features the attribute ruler assigns, the recognizer's 18 entity types, and `B` and `I` |

**The check** (`einaf::by_rules::vocabulary_check`) reads each rule file's forms and holds every name a rule, a
macro or a fact of the file writes to: an item of its parse's list, spelled as the parse's facts spell it (a role
without its colon, `and` as `and_`, `Feature=Value` as two names); a name EinAf declares (the relations of the
analysis's two vocabularies and of the reading's, the relations, rules and macros the file declares itself, and the
reading's constant `unknown`); or a word of Ein's language a rule writes (`and`, `or`, `absent`, `not`, `neq`, `eq`,
`open`, `false`). A variable, a keyword, a string and a declaration's labels are no names it reads. A rule that
matches a word, `(dep-lemma ?q with)`, or a concept, `(amr-node ?s ?n drink-01)`, is an offence; `einaf rules check`
prints every offence and exits 1 where there is one. **A case a rule would have to name a word for is not written**:
*lives in* and *lives next to* differ by words alone, so their difference is carried into the relation's name, never
matched.

## 3. The reading

[`reading.v1.ein`](../../einaf/rules/reading.v1.ein) is what every parse's rules conclude:

| fact | what |
|---|---|
| `(statement Sn K a …)`, `(denial Sn K a …)`, `(question Sn K a …)` | what sentence `n` states, denies or asks, under a key `K`, of things in order (one to five); `unknown` is what a question asks |
| `(called T N)` | the thing `T` (a node or a token) is called `N`, a name the parse holds or a phrase |
| `(kind Sn T K)` | in sentence `n` the thing `T` is of the kind `K` |
| `(phrase p …)`, `(via R C)` | a key or a name made of the parse's words, concepts or roles, in order; a part reached through a node of its own |
| `(defrel K)`, `(defname P)`, `(defnum V)` | the requests: a key is a relation to make, a phrase a name to make, a value a number |

**The rules over AMR** ([`amr.v1.ein`](../../einaf/rules/amr.v1.ein)) state a graph's top where it is an event (a
node with an argument role), each event a top `and` joins, or an event no node holds that holds a top which is no
event. A statement's key is the event's concept and its roles in a fixed order, a role reached through a node with an
`:op1` (`next-to`) or a degree frame's attribute and degree written with that node's concept; its things are the
fillers in the same order, an `and` distributed, a quantity a number before its thing, `amr-unknown` asked; `:polarity
-` makes it a denial. A thing is called by its `:name`, else by a modifier and its concept, else, where an event no
node holds describes it, by that event's other thing, else by its concept; its kind is its concept.

**The rules over the dependency parse** ([`spacy.v1.ein`](../../einaf/rules/spacy.v1.ein)) state each sentence's
root. Its key is the words that make the verb in the sentence's voice, in a fixed order of labels: a passive
auxiliary's lemma, the root's lemma (its word where it is a participle or no verb), a complement and the preposition
under it, an adjectival attribute, an adverb and its preposition, the root's preposition and a preposition the noun
it governs governs. Its things, in an order of labels: the subject, a nominal attribute, the object, the objects of
the prepositions; `conj` distributed, a cardinal before what it counts, a wh-pronoun and what a wh-adverb asks
unknown; a `neg` makes it a denial. A thing is called by its modifiers' words and its head word (a noun's lemma), else,
described by a relative clause, by the clause's object; its kind is a noun's lemma or an entity type.

**Every `absent` reads a written fact or a relation the rules derive with no `absent` of their own**: the kernel
admits the firings that wait on an `absent` in the agenda's order, not stratum by stratum, so a guard over a
relation another guarded rule concludes can be judged before its producer
([NAF](../ein/reasoning/02-kb-evolution/03-absent-and-naf.md)). The rules read a statement's roles or labels by a
walk over a fixed order, each step adding to the key and the things or passing where the parse has nothing, and say
*no other* with an `absent` over the parse's own facts.

## 4. The pass

**Root's fixpoint holds the reading** (`einaf::kernel::derived`, the facts root's firings derived). The pass spells
what the requests ask for by EinAf's spelling: a key's parts joined by `_`, the reading's own heads left out
(`(phrase be drunk in)` is `be_drunk_in`, `(phrase live-01 ARG0 (via location next-to))` is
`live-01_ARG0_location_next-to`); a phrase a thing is called the same way; a value of digits the calculator's
numeral (`12` is `(n (n z 1) 2)`), and a number written as a word left as it is, since no rule may name *five*. It
writes two texts:

- **The step-1 program**: each statement a fact and each denial a stored negation, under the relation of its key,
  quoting its sentence; the questions as one answer query, an unknown a variable `?xn` of its sentence, the
  `:goal-text` the questions each with its variables; a declaration a relation and a count of places, its labels
  `Thing`, its `:why` the key's words between the places; and `(instance N K)` for each thing's name and kind once,
  quoting the first sentence that names it. It states no mechanism.
- **The pass's part of the program again**: the same declarations, a `(named T N)` fact for each thing and number,
  and an activator for each relation and count of places, `(make-statement-2 be_drunk_in (phrase be drunk in))` (or
  `make-denial-n`). A rule cannot write a fact whose relation a `:match` bound, only one its activator binds, so a
  relation made from a parse's words needs the activator the pass writes; the reading's rules `make-statement-1` to
  `-5` and `make-denial-1` to `-4` then write each statement under its relation at root. **The program again derives,
  under the relations the pass made, exactly the facts the step-1 program states.**

Sentence 4 of the Zebra puzzle, *Coffee is drunk in the green house.*, through each parse:

| | AMR (SPRING) | the dependency parse |
|---|---|---|
| the parse | `drink-01 :ARG1 coffee :location (house :mod green)` | `is` the root, `Coffee` its `nsubj`, `drunk` its `acomp` (an adjective), `in` its `prep`, `house` the `pobj`, `green` its `amod` |
| the reading | `(statement S4 (phrase drink-01 ARG1 location) s4-z2 s4-z3)` | `(statement S4 (phrase be drunk in) s4-t1 s4-t7)` |
| the names | `(called s4-z2 coffee)`, `(called s4-z3 (phrase green house))` | `(called s4-t1 coffee)`, `(called s4-t7 (phrase green house))` |
| step 1 | `(drink-01_ARG1_location coffee green_house :source "…")` | `(be_drunk_in coffee green_house :source "…")` |

The parser read *drunk* as an adjective; the rules carry the sentence's words in its voice, so the step-1 fact is the
one a step 1 by hand writes, `(is-drunk-in Coffee Green)`, spelt otherwise.

## 5. The commands

```sh
einaf rules run FILE [--parse spring|xfm|ibm|spacy] [--out DIR]
einaf rules check
einaf analysis show FILE --dependencies
```

`run` reads the recorded analysis, runs the rules on the parse named (SPRING's graphs by default), the pass and the
program again, and judges the step-1 program: at root (`--no-search`), under `--single`, and by the contract's check
at step 1 ([the steps § 4](07-steps.md#4-the-contracts-check)). It prints the step-1 program, and a summary on
stderr; with `--out DIR` it writes `reading.ein` (the rules' program), `again.ein`, `step1.ein` and `summary.json`,
and prints the summary.

<!-- output -->
```text
$ einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy --out DIR
einaf rules · zebra · spacy
  the program      1184 facts of the parse, the reading's vocabulary and spacy.v1.ein; root alive, 791 facts derived, 62 ms
  the reading      18 statements, 0 denials, 2 questions, of 34 things; 0 uncalled, 0 called two ways
  the pass         11 relations (11 declarations), 10 names, 0 numerals, 1 numbers as words, 32 memberships
  again            derives the 18 facts the step-1 program states: yes; 54 ms
  step 1           loads; --no-search: not decided; --single: several; H from blind (14242 candidates)
  the check        0 findings at step 1
$ einaf rules check
einaf/rules/amr.v1.ein: 0 names outside einaf/rules/vocabulary/amr.txt
einaf/rules/spacy.v1.ein: 0 names outside einaf/rules/vocabulary/spacy.txt
einaf/rules/reading.v1.ein: 0 names outside EinAf's names
```

A step-1 program states no mechanism, so H is the blind enumerator's, as a step 1 by hand's is
([the contract § 7.1](04-contract.md#71-each-steps-program-judged)).

## 6. Held by

In EinAf's gate step, with no parser and no model, [`by_rules.rs`](../../einaf/tests/by_rules.rs):

| test | what it holds |
|---|---|
| `every_recorded_dependency_parse_reads_and_loads_as_facts` | each of the six files' parse a sentence's tokens a sentence, positions from 1, one root, every token a fine tag; its facts judged at root alone with no diagnostic, every `:source` a sentence |
| `the_rule_files_name_only_their_parses_closed_vocabulary` | the three files keep to their lists and parse; a rule naming a preposition's word or a concept is an offence |
| `the_rules_read_every_text_under_every_parse_into_a_step_1_program` | the six texts under SPRING, XFM, IBM and the dependency parse: the program monotone and judged at root alone; every thing called one name; the program again derives exactly the step-1 program's facts; the step-1 program *not decided* at root, *several* under `--single`, H the blind enumerator's, no finding of the contract's check; each count pinned |
| `the_cases_the_record_reads_are_in_the_programs` | the facts a reading of the failure classes turns on: the passive of *drink*, *next to*, a denial, a numeral and a number word, a multi-word name, the two questions |
| `einaf_rules_run_and_check_end_to_end` | the command's two subcommands and `einaf analysis show --dependencies` |
| `the_reading_program_is_judged_at_root_alone` | the rules' program, *not decided* at root and *one* under `--single` |
