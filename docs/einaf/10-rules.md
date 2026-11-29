# Step 1 read off a parse by rules

**How far a parse alone goes toward step 1, with Ein rules and no model.** A text's recorded analysis
([the text's analysis](09-analysis.md)) holds two parses EinAf reads: each sentence's AMR graph, and a dependency
parse of every word. Each is written as Ein facts; rules over those facts read step 1's statements, its denials, its
answer query and its things' kinds, **one fact a sentence**, each thing written as the text names it: a name, a head
with its modifiers, or a description the parse makes of it, `(the man (smoke Chesterfields))`; and EinAf's pass
makes the relations, the names and the descriptions the rules ask for and writes the step-1 program they come to,
which the kernel loads and the contract's check reads as it reads any step 1. **A
rule names only its parse's closed vocabulary**, AMR's roles and special concepts or the label sets of the parser's
model, held to it by a check; a concept, a word and a lemma are carried as data and never matched. The code is
[`einaf::by_rules`](../../einaf/src/by_rules/mod.rs); the rules and the vocabularies are under
[`einaf/rules/`](../../einaf/rules/), EinAf's files and no module of Ein's library. **Whether the step-1 program
carries its text** is asked of its answer: the program completed by a theory written once after it, none of its facts
edited, and solved ([§ 5](#5-the-step-1-program-completed-by-a-theory)).

| section | what |
|---|---|
| [1. The dependency parse as facts](#1-the-dependency-parse-as-facts) | the recorded parse and its vocabulary |
| [2. The closed vocabularies and the check](#2-the-closed-vocabularies-and-the-check) | what a rule may name, where each list comes from, what the check holds |
| [3. The reading](#3-the-reading) | the vocabulary every parse's rules conclude, how a thing is written, what each rule set reads, the first rules |
| [4. The pass](#4-the-pass) | the requests, the spelling, the descriptions, the step-1 program, the program again and its activators |
| [5. The step-1 program completed by a theory](#5-the-step-1-program-completed-by-a-theory) | a theory written once after the step-1 program, none of its facts edited; what it brings; the six texts' answers over both parses |
| [6. The commands](#6-the-commands) | `einaf rules run`, `einaf rules check`, `einaf analysis show --dependencies` |
| [7. Held by](#7-held-by) | the tests |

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
analysis's two vocabularies and of the readings', the relations, rules and macros the file declares itself, and the
reading's constant `unknown`); or a word of Ein's language a rule writes (`and`, `or`, `absent`, `not`, `neq`, `eq`,
`open`, `false`). A variable, a keyword, a string and a declaration's labels are no names it reads. A rule that
matches a word, `(dep-lemma ?q with)`, or a concept, `(amr-node ?s ?n drink-01)`, is an offence; `einaf rules check`
prints every offence and exits 1 where there is one. **A case a rule would have to name a word for is not written**:
*lives in* and *lives next to* differ by words alone, so their difference is carried into the relation's name, never
matched.

## 3. The reading

[`reading.v2.ein`](../../einaf/rules/reading.v2.ein) is what every parse's rules conclude:

| fact | what |
|---|---|
| `(statement Sn K a …)`, `(denial Sn K a …)`, `(question Sn K a …)` | what sentence `n` states, denies or asks, under a key `K`, of things in order (one to five); `unknown` is what a question asks. **One a sentence**, but where the sentence joins things or events by a conjunction: a fact a conjunct |
| `(called T N)` | the thing `T` (a node or a token) is called `N`, a name the parse holds, or a head with its modifiers as a phrase |
| `(described T H)` | the thing `T` is described, its head `H`, a word or a phrase (its modifiers and its word) |
| `(clause T K a …)` | `T` is described by a clause under a key `K`, of the clause's other things in order (none to three), `T`'s own place left out |
| `(kind Sn T K)` | in sentence `n` the thing `T` is of the kind `K` |
| `(phrase p …)`, `(via R C)` | a key or a name made of the parse's words, concepts or roles, in order; a part reached through a node of its own |
| `(defrel K)`, `(defname P)`, `(defnum V)` | the requests: a statement's or a clause's key is a relation to make, a phrase a name to make, a value a number |

**A thing is written as the text names it**, by both rule sets, in this order:

- **described**, where the parse describes it: by a relative clause, a preposition or an adverb with a preposition
  (the dependency parse), by an event no node holds, which holds it in an argument role while another node holds it
  too (`:ARG0-of`, `:location-of`), or by a role of its own, `:location`, `:consist-of`, `:part`, `:poss`,
  `:accompanier` or `:source` (AMR). Its head is its name, below; each describing part is a clause;
- **described by its word alone**, `(the dog)`, where it is a common noun (a concept, in AMR) with no name, no
  modifier and nothing describing it: no two things share the atom of a noun;
- **called by its name, the kind counted**, where a number counts it: `(be five house)`, `(have Bob (n z 5) apple)`;
  and AMR's quantity's node by its concept;
- **called** otherwise: by its name, else by its modifiers and its word (`amod`, `compound`; `:mod`, `:ord`, an
  event of one `:ARG1` filler that holds it), `red_house`, `orange_juice`, `Old_Gold_smoker`.

No rule writes a fact of a preposition, an adverb or a relative clause of its own, and no thing is called by its
clause's object.

**The rules over AMR** ([`amr.v2.ein`](../../einaf/rules/amr.v2.ein)) state a graph's top where it is an event (a
node with an argument role), each event a top `and` joins, or an event no node holds that holds a top which is no
event. A fact's key is the event's concept and its roles in a fixed order, a role reached through a node with an
`:op1` (`next-to`) or a degree frame's attribute and degree written with that node's concept; its things are the
fillers in the same order, an `and` distributed, a quantity a number before its thing, `amr-unknown` asked;
`:polarity -` makes it a denial. A clause an event makes is read by the same walk, the described thing's role passed:
*the man who smokes Chesterfields* is `man :ARG0-of (smoke-02 :location Chesterfields)`, the clause `(clause s11-z2
(phrase smoke-02 location) s11-z4)`. A clause a role makes is the role and its filler, through a node with an
`:op1` its concept too. A thing's kind is its concept.

**The rules over the dependency parse** ([`spacy.v2.ein`](../../einaf/rules/spacy.v2.ein)) state each sentence's
root. A predicate is the root, or the verb of a relative clause (`relcl`) of a thing the sentence speaks of. Its key
is the words that make the verb in the sentence's voice, in a fixed order of labels: a passive auxiliary's lemma, the
verb's lemma (its word where it is a participle or no verb), a complement and the preposition under it, an
adjectival attribute, an adverb and its preposition, the verb's preposition. Its things, in an order of labels: the
subject, a nominal attribute, the object, the objects of the prepositions; `conj` distributed, a cardinal before
what it counts, a wh-pronoun and what a wh-adverb asks unknown; a `neg` makes it a denial. In a relative clause a
wh-pronoun (`WP`, `WDT`) is the place of the thing the clause describes, and is left out. A preposition's clause is its
word (the adverb's before it) and its object. A thing's kind is a noun's lemma or an entity type.

**Every `absent` reads a written fact or a relation the rules derive with no `absent` of their own**: the kernel
admits the firings that wait on an `absent` in the agenda's order, not stratum by stratum, so a guard over a
relation another guarded rule concludes can be judged before its producer
([NAF](../ein/reasoning/02-kb-evolution/03-absent-and-naf.md)). The rules read a predicate's roles or labels by a
walk over a fixed order, each step adding to the key and the things or passing where the parse has nothing, and say
*no other*, *no modifier* and *nothing describes it* with an `absent` over the parse's own facts.

**The first rules** ([`reading.v1.ein`](../../einaf/rules/reading.v1.ein),
[`amr.v1.ein`](../../einaf/rules/amr.v1.ein), [`spacy.v1.ein`](../../einaf/rules/spacy.v1.ein); `einaf rules run
--rules v1`) read a thing's preposition, its adverb with a preposition and AMR's role of its own into a statement of
its own, call a thing a relative clause describes by the clause's object, and call a bare noun by its word: *The man
who smokes Chesterfields lives in the house next to the man with the fox.* is three facts over the dependency parse,
`(live_in Chesterfields house)`, `(next_to house man)`, `(with man fox)`, of which none carries what the sentence
states and `house` and `man` are one name each across the text. Every thing's kind is a membership, a noun's lemma
its own kind among them.

## 4. The pass

**Root's fixpoint holds the reading** (`einaf::kernel::derived`, the facts root's firings derived). The pass spells
what the requests ask for by EinAf's spelling: a key's parts joined by `_`, the reading's own heads left out
(`(phrase be drunk in)` is `be_drunk_in`, `(phrase live-01 ARG0 (via location next-to))` is
`live-01_ARG0_location_next-to`); a phrase a thing is called or described by the same way; a value of digits the
calculator's numeral (`12` is `(n (n z 1) 2)`), and a number written as a word left as it is, since no rule may name
*five*. **A described thing is a nested term**, `(the H C …)`: its head spelled, and each clause a fact of its key's
relation over its things, each written the same way, so a description nests as the parse nests it; with no clause,
`(the H)`. A description that holds itself, or nests deeper than eight, is cut to its head (`einaf::by_rules::MAX_DEPTH`).
It writes two texts:

- **The step-1 program**: each sentence's fact a fact and each denial a stored negation, under the relation of its
  key, quoting its sentence; the questions as one answer query, an unknown a variable `?xn` of its sentence, the
  `:goal-text` the questions each with its variables; a declaration a relation and a count of places, its labels
  `Thing`, its `:why` the key's words between the places (a clause's relation, its words before them); `the` declared
  at each count it is written, `(relation the Thing Clause :why "the {?3}, {?4}")`; and `(instance N K)` for each
  called thing's name and kind once, but where its name is its kind (a kind a number counts), quoting the first
  sentence that names it. A description's kind is its head. It states no mechanism.
- **The pass's part of the program again**: the same declarations; a `(named T N)` fact for each called thing and
  number; for each described thing, `(headed T H)`, its head, and the activator that builds its description at root,
  `(make-bare T)` where no clause describes it, `(make-description-1 T next_to (phrase next to))` where one clause
  of one thing does, or, where two clauses or more do, its description whole, `(named T …)`; and an activator for
  each sentence's fact, `(make-statement-2 S11 live_in (phrase live in))` (or `make-denial-n`). A rule cannot write a
  fact, nor a fact inside one, whose relation a `:match` bound, only one its activator binds, so a relation made from
  a parse's words needs the activator the pass writes; the reading's rules `make-bare` and `make-description-0` to
  `-3` build each description from its clause and the names of its things, and `make-statement-1` to `-5` and
  `make-denial-1` to `-4` write each fact under its relation at root. Each activator binds a name first, the
  sentence or the thing, beside the key, which is a fact. **The program again derives, under the relations the pass
  made, exactly the facts the step-1 program states.**

Sentence 11 of the Zebra puzzle, *The man who smokes Chesterfields lives in the house next to the man with the fox.*,
through each parse:

| | AMR (SPRING) | the dependency parse |
|---|---|---|
| the parse | `live-01 :ARG0 (man :ARG0-of (smoke-02 :location (road :name Chesterfields))) :location (house :location (next-to :op1 (man :ARG0-of (have-03 :ARG1 fox))))` | `lives` the root, `man` its `nsubj` with the `relcl` `smokes` (`who` its `nsubj`, `Chesterfields` its `dobj`), `in` its `prep`, `house` the `pobj` with the `advmod` `next`, `to` and its `pobj` `man`, with `with` and its `pobj` `fox` |
| the reading | `(statement S11 (phrase live-01 ARG0 location) s11-z2 s11-z6)` | `(statement S11 (phrase live in) s11-t2 s11-t9)` |
| the things | `(described s11-z2 man)`, `(clause s11-z2 (phrase smoke-02 location) s11-z4)`, `(called s11-z4 Chesterfields)`; `(described s11-z6 house)`, `(clause s11-z6 (phrase (via location next-to)) s11-z8)`; `(described s11-z8 man)`, `(clause s11-z8 (phrase have-03 ARG1) s11-z10)`; `(described s11-z10 fox)` | `(described s11-t2 man)`, `(clause s11-t2 (phrase smoke) s11-t5)`, `(called s11-t5 Chesterfields)`; `(described s11-t9 house)`, `(clause s11-t9 (phrase next to) s11-t13)`; `(described s11-t13 man)`, `(clause s11-t13 (phrase with) s11-t16)`; `(described s11-t16 fox)` |
| step 1 | `(live-01_ARG0_location (the man (smoke-02_location Chesterfields)) (the house (location_next-to (the man (have-03_ARG1 (the fox))))) :source "…")` | `(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))) :source "…")` |

SPRING read *Chesterfields* as a road, the place of the smoking; the rules carry it. Sentence 4, *Coffee is drunk in
the green house.*, is `(drink-01_ARG1_location (the coffee) green_house)` over SPRING and `(be_drunk_in (the coffee)
green_house)` over the dependency parse, where the parser read *drunk* as an adjective and the rules carry the
sentence's words in its voice, the step 1 by hand's `(is-drunk-in Coffee Green)` spelt otherwise.

## 5. The step-1 program completed by a theory

**A step-1 program that carries its text can be completed to the text's answer by a theory that reads only its
facts.** [`einaf::by_rules::theory`](../../einaf/src/by_rules/theory.rs) writes the whole program, the step-1 program
as the pass wrote it, byte for byte, and after it the files of a theory written once by hand over the names the rules
write, and solves it by the bounded call: a description of R, its outcome over all of R, the answer query's classes,
or a dead root's core with each fact's `:source`. **A theory quotes no sentence and asks nothing** (no `:source`, no
`query`): every statement and the question stay the step-1 program's, and no fact of it is edited, so a theory can add
what a sentence implies and never take back what the rules wrote.

The theories are EinAf's fixtures, under
[`einaf/tests/fixtures/theories/`](../../einaf/tests/fixtures/theories/): one a text and parse, over SPRING's names
and over the dependency parse's, `TEXT.spring.ein` and `TEXT.spacy.ein`, each the theory of the steps by hand
(`einaf/contract/TEXT/step3.ein`) restated over the rules' relations and names; and, for the Zebra puzzle, a part both
share, [`zebra.ein`](../../einaf/tests/fixtures/theories/zebra.ein), which is `examples/zebra4.ein`'s ontology and
theory as they stand but for its statements and one name: its membership `instance` is `is-a`, since the step-1
program's `instance` holds the parse's kinds and gives a house the text names by its place its head's kind,
`(instance first_house house)`, which the partition would count a sixth house.

**What a theory brings is counted by section** (`theory::brings`): a comment line `;; ──── Word: …` opens one, and
every form after it is counted under its word:

| section | what the theory brings that the step-1 program does not carry |
|---|---|
| `Kinds` | what kind of thing each name is, as the hand groups them: `(is-a (the dog) pet)`, `(type smoker man)` |
| `Count` | the things a count stands for: the five places of *five houses*, the third of *three chairs*, which no sentence names |
| `Row` | the order the text speaks of and never states |
| `Names` | what a name built of other words says of its thing: `(stands-at first_house first)`, `(smokes Old_Gold_smoker Old_Gold)` |
| `Coreference` | one thing named twice: *He* is Bob, SPRING's `green-03_house` the green house |
| `Verbs` | each relation of the rules as a relation of the theory: `(includes live_in lives-in)` |
| `Descriptions` | each clause of a description read to the thing it describes, one rule a clause relation, which knows the place the clause leaves out: `(the man (smoke Chesterfields))` smokes Chesterfields |
| `Theory` | the library and the rules of the steps by hand, with their relations |

**On the six texts** (`the_rules_step_1_completed_by_a_theory_written_after_it` pins each row; `einaf rules run …
--theory …` prints it):

| text | over SPRING | over the dependency parse |
|---|---|---|
| the Zebra puzzle | *one*: the Norwegian (`Norway_person`) drinks water, the Japanese (`Japan_person`) owns the zebra | *one*: `Norwegian`, `Japanese` |
| *youngest* | *one*: Cy | *one*: Cy |
| the seating | *several*, three states, Ann or Bob in the first chair: the graph of *Ann sits next to Bob* has no sitter, `(sit-01_ARG2_next-to Bob)` | *one*: Bob |
| *more* | *one*: Alice, and not by how many: the graph of the question asks only who has more | *one*: Alice, by `(n z 7)` |
| *apples* | *one* state and three rows, `(n z 1)`, `(n z 3)`, `(n z 5)` | the same |
| *together* | *one* state and no row, as the steps by hand have none: the text does not say what Alice had | the same |

*apples* is the case a theory cannot complete: the steps by hand read the sentences' order as time and ask the
question after the giving, and no fact of the step-1 program carries a moment, so its question, `(have Bob ?x3
apple)`, asks of every count Bob has, the giving takes from every count it finds, and the stated 5 stays an answer.
The Zebra puzzle over SPRING reaches its answer though SPRING read *Chesterfields* as a road, because the theory
reads where a thing is smoked, `:location`, as the same house, and its kinds are its own: without that reading R has
two states (`what_the_zebra_puzzles_answer_rests_on`).

## 6. The commands

```sh
einaf rules run FILE [--parse spring|xfm|ibm|spacy] [--rules v1|v2] [--theory FILE]… [--out DIR]
einaf rules check
einaf analysis show FILE --dependencies
```

`run` reads the recorded analysis, runs the rules on the parse named (SPRING's graphs by default; the rules of
`reading.v2.ein` by default, the first ones with `--rules v1`), the pass and the program again, and judges the step-1
program: at root (`--no-search`), under `--single`, by the contract's check at step 1 ([the steps §
4](07-steps.md#4-the-contracts-check)), and by its finding 4 at step 2, where it reads a fact inside a fact, which a
description is (a numeral's relation aside, which a later step's calculator declares). It prints the step-1 program,
and a summary on stderr; with `--out DIR` it writes `reading.ein` (the rules' program), `again.ein`, `step1.ein` and
`summary.json`, and prints the summary. `--theory FILE`, once a file in order, completes the step-1 program by the
theory ([§ 5](#5-the-step-1-program-completed-by-a-theory)): it prints the whole program instead, `whole.ein` under
`--out`, and the summary's last lines say what the theory brings, the description's outcome and the answer query's
classes, or a dead root's core; `summary.json` holds them as `completed`. `check` holds every rule file, of both
versions, to its list.

<!-- output -->
```text
$ einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy --out DIR
einaf rules · zebra · spacy · v2
  the program      1184 facts of the parse, the reading's vocabulary and spacy.v2.ein; root alive, 903 facts derived, 61 ms
  the reading      15 statements, 0 denials, 2 questions, of 37 things; 0 uncalled, 0 called two ways
  the things       17 described (11 with no clause), 6 clauses, 0 cut short
  the pass         13 relations (14 declarations), 10 names, 0 numerals, 1 numbers as words, 18 memberships
  again            derives the 15 facts the step-1 program states: yes; 59 ms
  step 1           loads; --no-search: not decided; --single: several; H from blind (12522 candidates)
  the check        0 findings at step 1; 0 of a fact inside a fact at step 2
$ T=einaf/tests/fixtures/theories
$ einaf rules run einaf/tests/fixtures/analysis/zebra.json --parse spacy --theory $T/zebra.ein --theory $T/zebra.spacy.ein --out DIR | tail -5
  the theory       145 forms after the step-1 program, none of its facts edited: einaf/tests/fixtures/theories/zebra.ein, einaf/tests/fixtures/theories/zebra.spacy.ein
  it brings        count 5, descriptions 19, kinds 37, names 4, row 4, theory 66, verbs 10
  the whole        monotone; describe: one, 1 state, 353 saturations
  the answer       class 1 of 1, 1 state: ?x16 = Norwegian · ?x17 = Japanese
                   “Who drinks water? Norwegian. Who owns the zebra? Japanese.”
$ einaf rules check
einaf/rules/amr.v2.ein: 0 names outside einaf/rules/vocabulary/amr.txt
einaf/rules/spacy.v2.ein: 0 names outside einaf/rules/vocabulary/spacy.txt
einaf/rules/reading.v2.ein: 0 names outside EinAf's names
einaf/rules/amr.v1.ein: 0 names outside einaf/rules/vocabulary/amr.txt
einaf/rules/spacy.v1.ein: 0 names outside einaf/rules/vocabulary/spacy.txt
einaf/rules/reading.v1.ein: 0 names outside EinAf's names
```

A step-1 program states no mechanism, so H is the blind enumerator's, as a step 1 by hand's is
([the contract § 7.1](04-contract.md#71-each-steps-program-judged)).

## 7. Held by

In EinAf's gate step, with no parser and no model, [`by_rules.rs`](../../einaf/tests/by_rules.rs):

| test | what it holds |
|---|---|
| `every_recorded_dependency_parse_reads_and_loads_as_facts` | each of the six files' parse a sentence's tokens a sentence, positions from 1, one root, every token a fine tag; its facts judged at root alone with no diagnostic, every `:source` a sentence |
| `the_rule_files_name_only_their_parses_closed_vocabulary` | the six files keep to their lists and parse; a rule naming a preposition's word or a concept is an offence |
| `the_rules_read_every_text_under_every_parse_into_a_step_1_program` | the six texts under SPRING, XFM, IBM and the dependency parse: the program monotone and judged at root alone; every thing called or described one way, none cut short; the program again derives exactly the step-1 program's facts; the step-1 program *not decided* at root, *several* under `--single`, H the blind enumerator's, no finding of the contract's check at step 1 nor of a fact inside a fact at step 2; each count pinned; **one fact a sentence**, but the seven conjunctions it names |
| `no_fact_is_a_prepositions_an_adverbs_or_a_relative_clauses` | every rule of the two files that concludes a statement, a denial or a question reads the sentence's root, its stated event or its top; the six of the first rules that do not |
| `a_thing_is_written_as_the_text_names_it` | on the 24 runs, no thing a clause describes is called; no thing is the bare atom of a common noun (a noun's lemma, a concept with no name and no modifier) but the forty a number counts |
| `the_zebra_puzzles_descriptions_and_the_cases_the_record_reads` | sentences 11 and 12 of the Zebra puzzle over both parses, one fact each and its descriptions nested; no fact of `next_to` or `with`; a row of three chairs; AMR's pronoun a concept, `(the he)`; IBM's description of two clauses and `the` at three |
| `the_first_rules_read_every_text_under_every_parse_into_a_step_1_program`, `the_cases_the_first_rules_record_reads_are_in_their_programs` | the first rules, each count pinned and judged as above; their facts of a preposition and of a relative clause |
| `the_rules_step_1_completed_by_a_theory_written_after_it` | the six texts under SPRING and the dependency parse, each step-1 program completed by its theory: the whole program starts with the step-1 program byte for byte, the theory quotes no sentence and asks nothing, the whole is monotone, and its outcome, its states, the answer query's classes and what the theory brings by section are pinned |
| `what_the_zebra_puzzles_answer_rests_on` | `zebra4.ein`'s partition read through the step-1 program's `instance` kills root over both parses, its core a membership the rules wrote of a house named by its place or twice; over SPRING, without the theory's reading of `smoke-02`'s `location` as the same house, R has two states |
| `einaf_rules_run_and_check_end_to_end` | the command's two subcommands, `--rules v1` and `v2`, `--theory`, and `einaf analysis show --dependencies` |
| `the_reading_program_is_judged_at_root_alone` | the rules' program, of both versions, *not decided* at root and *one* under `--single` |

In `einaf::by_rules`' own tests, `a_description_is_written_as_a_nested_term`: a description nested three deep, a bare
noun, a description that holds itself cut to its head, the declarations of `the` and of a clause's relation, and the
activators of the program again. In `einaf::by_rules::theory`'s: a theory's forms counted by section, a `:source` and
a query an offence, and the whole program the step-1 program then the theory.
