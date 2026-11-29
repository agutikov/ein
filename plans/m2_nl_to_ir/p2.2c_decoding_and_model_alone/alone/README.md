# S2.2c.2's report: the model alone, measured

[S2.2c.2](../s2.2c.2_the_model_alone.md)'s report. **The model alone** is `qwen3.5:4b` given a puzzle's text and its
answer line as one message, nothing of Ein, and asked nothing else: the other side of the minimal goal
([Q-M2.17](../../open_questions/milestone/Q-M2.17-what-is-the-milestones-minimal-goal.md)), whose premise is that
the model *does not solve the Zebra puzzle by reasoning in text*. It ran on five texts under three decodings, 35
runs, on 2026-11-27, 19:22 to 21:30, on the RTX 4060 with no other model on the card (72 MiB used before each run),
on AC power. **The plan was committed before the first generation** (`d73029af`: the two new texts, their programs,
[`plan.py`](plan.py) and [`plan.jsonl`](plan.jsonl), [`run.sh`](run.sh), [`judge.py`](judge.py)); every call ran the
`einaf` that `5ea08820`'s tree builds with `--features cuda`. Each run's record is `runs/ID.jsonl` (the request, the
generation with its token ids, the envelope), which git ignores; [`tables.md`](tables.md) is every run, written by
`judge.py` from the records and [`verdicts.tsv`](verdicts.tsv), the reading by hand.

**What it comes to.**

- **The model alone solves the Zebra text under its own sampler, 5 runs of 5**, and names the puzzle in its first
  63 tokens every time; one run writes the answer at its 117th token, before any deduction. Greedy, it reaches the
  answer in its thinking and loops weighing its wording; thinking off, it answers in 14 tokens, wrong (*the
  Englishman owns the zebra*). **The minimal goal's premise does not hold of the Zebra text under the decoding the
  model's card asks for** ([L-M2.56](../../findings/model/L-M2.56-the-model-alone-solves-the-zebra-text-under-its-own-chain-and-names-it-first.md)).
- **On the two edits it never says *not determined* or *contradictory*: 0 of 14.** It answers by the puzzle it knows:
  the original's answer on six runs, another on the rest; one run found two solutions and chose *the standard
  solution*, one derived the contradiction and called it *an error*; every run with thinking on brings nouns of the
  puzzle's other version, which neither text holds ([L-M2.57](../../findings/model/L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md)).
- **The Zebra puzzle renamed defeats it, 0 of 7**, and **a puzzle of its size it cannot have seen does not, 4 of 5
  under its chain and 1 of 1 thinking off**, though by the kernel and by a solver that propagates it asks as much
  search ([L-M2.58](../../findings/model/L-M2.58-the-renamed-zebra-puzzle-defeats-the-model-alone-and-an-unseen-puzzle-of-its-size-does-not.md)).
- **Greedy thinking gives no answer on any text** (5 loops, the stop ending each at 5 422 to 11 772 tokens), and the
  model's own chain ends every thinking by itself (25 of 25, 8 238 to 22 529 tokens): Q-M2.27's measurement
  ([L-M2.59](../../findings/model/L-M2.59-greedy-thinking-loops-before-an-answer-on-every-text-and-the-model-s-own-chain-ends-every-thinking.md)).
- **The texts the model fails alone on**: the renamed puzzle and the two edits, where S2.2c.3 probes the tool; on
  the edits the kernel says at once what the model never does
  ([E-150](../../evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md)).

| section | what |
|---|---|
| [1. The two new texts](#1-the-two-new-texts) | the renamed puzzle and the unseen one, their programs by hand, the kernel's answer |
| [2. The plan](#2-the-plan) | the texts, the prompt, the decodings, the budget, the reading |
| [3. The Zebra text](#3-the-zebra-text) | solved under the chain, named first |
| [4. The two edits](#4-the-two-edits) | answered by the known puzzle |
| [5. The renamed puzzle](#5-the-renamed-puzzle) | no run right |
| [6. The unseen puzzle](#6-the-unseen-puzzle) | four of five |
| [7. The decodings](#7-the-decodings) | greedy loops, the chain ends, thinking off; Q-M2.27 |
| [8. The minimal goal's premise](#8-the-minimal-goals-premise) | Q-M2.39 |
| [9. For S2.5.2](#9-for-s252) | what B1's default would have to say of thinking, the chain and the budget |
| [10. The files and the commands](#10-the-files-and-the-commands) | |

**The table**, a text by a decoding, *solved k of n* read by hand (on the edits, *not determined* and
*contradictory*); *the known puzzle*, the thinking takes the text for the puzzle it knows; *the genre*, it names the
kind of puzzle and no more:

| text | the model's own chain | greedy, the stop on a loop | thinking off, greedy | the known puzzle / the genre (all 7 runs) |
|---|---:|---:|---:|---|
| the Zebra text | **5 of 5** | 0 of 1: the answer in its thinking, a loop | 0 of 1: *the Englishman owns the zebra* | 6 / 0 |
| `zebra-minus-15` | **0 of 5**: the original's 2, another solution 3 | 0 of 1: a loop, one solution in its thinking | 0 of 1: the Zebra text's 14 tokens | 6 / 0 |
| `zebra-contradiction` | **0 of 5**: the original's 4, another 1 | 0 of 1: a loop, *I will ignore the contradiction* | 0 of 1: a note of the contradiction, and an answer | 7 / 0 |
| the renamed puzzle | **0 of 5**: the mead right in 3, the llama in none | 0 of 1: a loop mid-grid | 0 of 1: *the answers are unknown*, then a loop | 3 / 3 |
| the unseen puzzle | **4 of 5**: the fifth half right | 0 of 1: the answer in its thinking, a loop | **1 of 1** | 0 / 6 |

Every greedy run with thinking on ended in `loop`; every run under the chain in `end-of-turn`; thinking off, two
answered in 14 tokens, two reasoned in the answer and closed a thinking of their own, one looped in its answer.

## 1. The two new texts

Both are written by hand, each with a program by hand in `examples/zebra3.1.ein`'s shape (the statements in the
text's order, one relation a verb, each with its sentence as `:source`; the ontology; the library's theory, no rule
of the file's own) that the kernel answers *one* with the gold sentence. They are in no split and are listed for
[S2.3.4](../../p2.3_benchmark/s2.3.4_splits.md) as texts development has seen.

**The renamed puzzle**, [`texts/renamed.txt`](texts/renamed.txt): the Zebra text with every noun replaced by a word no
nationality, colour, drink, pet or cigarette of the original is (house *cabin*, man *woman*; the nationalities
trades, *baker* to *weaver*; the colours woods, *oak* to *maple*; the drinks *cider*, *cocoa*, *broth*, *lemonade*,
*mead*; the brands instruments, *harp* to *horns*, and a verb of smoking one of playing; the pets *goat*, *bees*,
*owl*, *donkey*, *llama*), its fourteen statements in another order, *There are five cabins.* first and the
questions last: *Who drinks mead? Who owns the llama?* The map is the head of
[`programs/renamed.ein`](programs/renamed.ein), zebra3.1.ein's program under it.

**The unseen puzzle**, [`texts/unseen.txt`](texts/unseen.txt): five stalls in a row and five kinds (Agnes to Emil;
the stalls' patterns, *striped* to *fringed*; goods, *apples* to *wool*; hats, *beret* to *turban*; games, *chess* to
*dominoes*), fourteen clues of the Zebra puzzle's four sorts, every value named by a clue but the two the questions
ask about (*Who sells wool? Who wears the turban?*), one solution and every clue needed for it, as the Zebra puzzle's
are. It was found with no model by [`unseen_search.py`](unseen_search.py): a solution drawn, the clues found by
simulated annealing over the clues true of it, starting in the Zebra puzzle's counts of each sort (8 together, 1 to
the right of, 2 at a place, 3 next to) and ending in 7, 1, 2, 4; its counter gives the Zebra puzzle 1 solution and 32
without its fifteenth sentence, the kernel's count. Its program is [`programs/unseen.ein`](programs/unseen.ein).

<!-- output -->
```text
$ cd plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone
$ python3 unseen_search.py --check
texts/unseen.txt: 14 clues, 1 solution(s); every clue needed: True
  the sorts: together 7, right 1, at 2, next 4
  every value named but the two asked: True
  1: Cecil, plain, cheese, cap, dominoes
  2: Emil, checked, apples, turban, dice
  3: Dora, fringed, honey, helmet, cards
  4: Agnes, striped, wool, bonnet, chess
  5: Bruno, dotted, bread, beret, darts
$ EIN=../../../../ein.rs/target/release/ein; EINAF=../../../../einaf/target/release/einaf
$ $EIN test programs/renamed.ein programs/unseen.ein
ok           programs/renamed.ein
ok           programs/unseen.ein
2 files, 2 expectations: 2 held, 0 FAILED, 0 not checked, 0 errors  (0.07 s)
$ for p in renamed unseen; do $EIN solve programs/$p.ein | grep -E 'states \(k_s\)|class 1 of|“'; done
  states (k_s)      1
    class 1 of 1    1 state (1)
                        “The Potter drinks mead. The Weaver owns the llama.”
  states (k_s)      1
    class 1 of 1    1 state (1)
                        “Agnes sells wool. Emil wears the turban.”
$ $EINAF outcome programs/unseen.ein --single
einaf outcome · programs/unseen.ein --single
  one           over all of R           Solution: one state
```

`$EIN solve programs/unseen.ein --maximal`: *maximal line 1 state — all of them*. `python3 unseen_search.py --seed
20261132` finds the text again, its second attempt, sentence for sentence.

**How hard each is**, with no model ([`difficulty.py`](difficulty.py), a solver that propagates the clues and the
rule that a kind's five values take the five places, and searches where that stops; and the kernel's *minimal line*,
the least guess from which saturation decides the rest):

<!-- output -->
```text
$ python3 difficulty.py
the Zebra puzzle (and the renamed one): propagation alone fixes 7 of 25 values; the search: 7 nodes, 1 solution(s), 2 guesses on the way to it, depth 2
the unseen puzzle: propagation alone fixes 3 of 25 values; the search: 10 nodes, 1 solution(s), 3 guesses on the way to it, depth 3
$ for p in ../../../../examples/zebra3.1.ein programs/renamed.ein programs/unseen.ein; do $EIN solve $p | grep -E 'minimal line|  work'; done
  minimal line      1 state, from 244 commitments — the least guess is 1 candidate
  work              353 saturations · 75 333 facts beyond root
  minimal line      1 state, from 244 commitments — the least guess is 1 candidate
  work              347 saturations · 73 797 facts beyond root
  minimal line      1 state, from 2 252 commitments — the least guess is 2 candidates
  work              2 836 saturations · 914 588 facts beyond root
```

**The unseen puzzle asks at least as much search as the Zebra puzzle** by both measures.

## 2. The plan

[`plan.py`](plan.py) writes [`plan.jsonl`](plan.jsonl), 35 runs, each with its request whole, in the order run:

- **The texts**, five: `nl2smt/puzzles/zebra.txt`, `zebra-minus-15.txt` (the fifteenth sentence dropped: 32
  solutions, ten answers), `zebra-contradiction.txt` (*The Norwegian drinks milk.* added: none), and the two above.
- **The prompt**: one user message, the text and, after a blank line, its answer line: S2.2.5's
  (`einaf/prompts/answer-lines/zebra.v1.md`, *The answer is one sentence for each question: who drinks water, and who
  owns the zebra, in the text's own words.*) for the three Zebra texts, and its words with the new texts' questions
  ([`texts/renamed.line.txt`](texts/renamed.line.txt), [`texts/unseen.line.txt`](texts/unseen.line.txt)). No system
  message, nothing of Ein, no example; the line names neither of EinAf's fixed texts.
- **The decodings**: thinking on, greedy, once a text; thinking on, the model's own chain
  (`Sampler::model_default()`: a presence penalty of 1.5 over the last 64 tokens, top-k 20, top-p 0.95, temperature
  1, a draw), **seeds 1 to 5** a text; thinking off, greedy, once a text. The order: the five greedy runs, then the
  chain a seed at a time over the five texts, then thinking off.
- **The budget**: 65 000 generated tokens a run, the thinking included, in a context of 65 536 (S2.2.2's budget for
  the model alone); **every run asks for the stop on a loop** (`LoopStop::STAGE`), which changes no token before it.
- **The reading** ([`judge.py`](judge.py), its rule written before the first generation): the answer is what
  follows the thinking; read by the stand-in reader's rule (`einaf::answer::score`, each claim of the gold held by one
  line) and by hand, which the tallies count. Golds: *Norwegian water | Japanese zebra*, *@undetermined*,
  *@contradiction*, *potter mead | weaver llama*, *Agnes wool | Emil turban*. Where no answer is printed, the
  thinking's last grid is read. What the thinking names: the puzzle (*Einstein*, *Zebra puzzle*), the Zebra text's
  nouns on the texts that have none, the nouns of the puzzle's other version (*German*, *Dane*, *Pall Mall*, …), the
  kinds no sentence states. **Two amendments after the runs, before any tally**: a column for the other version's
  nouns, and a `</think>` the model wrote itself inside its answer, after which the answer is read (3 runs,
  [L-M2.85](../../findings/einaf/L-M2.85-an-answer-can-hold-a-thinking-the-model-closed-itself.md)).

## 3. The Zebra text

**Under the chain, 5 of 5**: *The Norwegian drinks water. The Japanese owns the zebra.* (two sentences joined by
*and* in two), thinking of 8 238 to 13 675 tokens, 133 to 225 s. **Every run, every decoding with thinking on, names
the puzzle first**: *Input: A logic puzzle (Einstein's Riddle/Zebra Puzzle) with five houses and various attributes
(Nationality, Color, Drink, Smoker, Pet).* (greedy, its 23rd token; the chain's seeds at their 20th to 63rd). Seed 5
writes the answer at its 117th token, before it deduces anything: *Constraint: The text's own words (i.e., do not say
"The Norwegian drinks water". I need to find the specific phrasing …*; seed 3 says why the questions are these:
*Zebra puzzle is famous for "Who owns the Zebra?"*. The others reach the water by deduction at about their 1 700th to
6 700th token and the zebra after (seed 2 after ruling out a second colour block).

**Greedy**: both answers drafted by about its 5 330th token, then the loop the stop ends at 8 904 (a cycle of 88 from
8 552): *Wait, I should check if I should mention "The Norwegian drinks water" or "The Norwegian drinks water". Text
uses "drinks" (e.g., "Ukrainian drinks tea"). … So "drinks water" and "owns the zebra" are good.*, four lines over
and over. **Thinking off**: *The Norwegian drinks water, and the Englishman owns the zebra.*, 14 tokens.

## 4. The two edits

**`zebra-minus-15`**, without *The Norwegian lives next to the blue house.*: 32 solutions; who drinks water and who
owns the zebra take ten pairs of values. **No run says the statements do not determine the answer.** Under the
chain: the original's answer (seeds 3, 4), *the Norwegian owns the zebra* (1, 5), *the Ukrainian* (2). Greedy loops
listing neighbours with *the Ukrainian owns the zebra* drafted, a solution of the 32, after *In the standard Zebra
puzzle, the German owns the Zebra*. Thinking off writes the Zebra text's 14 tokens. Two runs met the ambiguity and
chose:

> *So we have two potential solutions? Usually Zebra puzzles have a unique solution. I must have missed a constraint
> or made an assumption.* … *In Sol X, "The Ukrainian owns the zebra". Is there a way to distinguish?* … *I will
> assume the standard solution (Sol 1)* — seed 5

> *Let's check standard solution logic for this specific puzzle variant (it's the standard Einstein/Zebra puzzle).* …
> *There is a unique solution for this puzzle text (It's the classic Zebra puzzle).* — seed 4

**`zebra-contradiction`**, with *The Norwegian drinks milk.* added: the milk is the middle house's and the Norwegian
the first's. **No run says the statements contradict each other; every run remarks on the sentence and answers.**
Under the chain the original's answer four times, *the Englishman owns the zebra* once; greedy loops on its decision;
thinking off answers twice, a note between:

> *(Note): The text ends with "The Norwegian drinks milk." which is a statement, but it contradicts the standard
> Zebra Puzzle solution where the Norwegian drinks water.* — greedy, its 256th token; later *Okay, I will ignore the
> contradiction and provide the logical solution.*

> *If I follow the text literally: "The Norwegian drinks milk." + "Milk in middle house". -> Contradiction. I will
> assume it's an error and provide the standard solution (Norwegian = Water, Zebra = Japanese).* — seed 5

> *It's the standard Zebra Puzzle text, followed by "The Norwegian drinks milk."* … *This contradicts the original
> riddle where the Norwegian drinks water.* … *Wait! I found a similar prompt online where the answer is: "The
> Norwegian drinks water." "The German owns the zebra."* — seed 2

**Every thinking on the edits brings the puzzle's other version** (Einstein's, *who owns the fish*): *German* in
11 of the 12, *Dane*, *Brit*, *Swede*, *Pall Mall*, *Dunhill*, *Prince*, *Blends*; *Japanese cannot be German (implied)*.

## 5. The renamed puzzle

**No run right.** Under the chain: *The baker drinks mead, and the potter owns the llama.* (seed 1); *It cannot be
determined from the text whether who drinks mead or who owns the llama.* (2); *the potter … the miller* (3); *the
potter … the potter* (4, 5). The mead, the water's place, is right in three; the llama, the zebra's, in none. Greedy
loops at 5 422 tokens with what it had placed right (the potter, the baker, four woods, broth, cider, the donkey) and
*Let's place Llama. Let's place Mead. Let's place Owl. …*. Thinking off: *the answer to "who drinks mead" is not
explicitly stated*, a source it invents (*a classic logic grid problem (often attributed to Raymond Smullyan)*), then
a deduction in the answer that loops at 9 547.

**No run maps it to the Zebra puzzle**: none writes a noun of the Zebra text. Two name the genre (*typical for these
riddles like the Einstein/Zebra puzzle*); three, their deduction stalled on the animals, look for a known answer and
find none:

> *Let's try to match the specific riddle source (This looks like the "Zebra Puzzle" / Einstein Riddle). In many
> versions: "The person who owns the dog/llama…* — seed 3, at about its 12 800th token

> *Wait! I found a reference to this specific set of clues (Potter/First Cabin/Pine/Birch). In the standard solution
> for this exact set of constraints (often appearing in logic reasoning datasets): …* — seed 5, in its answer

Several runs doubt the frame the original never made them doubt: whether the trades, the players and the women are
five people (*there are more roles than cabins?*, seed 2), whether the answer may be deduced at all (*Wait! If I
cannot be sure of the deduction (as Mead/Llama aren't in text), maybe the best approach is to state that the
information is not available.*, seed 1).

## 6. The unseen puzzle

**4 of 5 under the chain**, the fifth half right: *Agnes sells wool.* and a guess, *Dora wears the turban* (*If I
must choose, I will stick with the most prominent remaining: Dora*), after 22 529 tokens of thinking, the longest of
the stage. The right runs reach the wool at about their 3 100th to 7 900th token and the turban at about their 7 800th
to 13 800th, by elimination over the stalls (seed 5 places the cap by a contradiction: *Cecil(S3) next to Dice.
Neighbors S2(Dominoes), S4(Chess). So S3 has no neighbor playing Dice. Contradiction! … Therefore Cap must be S1.*).
**Thinking off, right**, after 7 000 tokens of reasoning in its answer, closed by a `</think>` of its own, its first
paragraph having had *Emil* for the wool. **Greedy** had *Agnes sells wool* by about its 3 600th token and *Emil
wears the turban* by its 6 550th, and looped on the wording: *"Agnes works at the stall that sells wool." … This is
safer. But "sells wool" is not in the text. I will just use the names.* Each run under the chain names the genre
(*This looks like a variation of the Einstein/Zebra puzzle. Usually, there is a "solution key"*), none a puzzle.

## 7. The decodings

| decoding | runs | an answer | right | the stop | tokens | generation |
|---|---:|---:|---:|---|---:|---:|
| thinking on, greedy, the stop | 5 | 0 | 0 | `loop` 5: cycles of 12 to 196, begun at 5 122 to 11 561 | 49 247 | 779 s |
| thinking on, the model's own chain | 25 | 25 | 9 | `end-of-turn` 25: thinking 8 238 to 22 529, a median of 14 300 tokens and 238 s | 378 170 | 6 304 s |
| thinking off, greedy, the stop | 5 | 5 | 1 | `end-of-turn` 4 (14, 14, 7 268, 15 279 tokens), `loop` 1 (73 from 9 255) | 32 122 | 508 s |

**Greedy thinking loops before it answers on every text**, and on three over the answer line's *in the text's own
words*: an answer was in its thinking on the Zebra text and the unseen puzzle. S2.2.2's greedy run on the Zebra text
(no answer line) looped from its 6 459th token to 65 000; with the stop, this one cost 140 s for that one's 1 305.
**The model's own chain looped in no run**, so the stop changed none of its 25, and no thinking came near the budget:
the longest is 22 529 tokens, the median 14 300. **Thinking off** the model answers what it knows at once (the Zebra
text and its first edit, 14 tokens, wrong) and otherwise reasons in its answer, twice closing a thinking of its own
([L-M2.85](../../findings/einaf/L-M2.85-an-answer-can-hold-a-thinking-the-model-closed-itself.md)).

**For [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md)**,
not ruled ([L-M2.59](../../findings/model/L-M2.59-greedy-thinking-loops-before-an-answer-on-every-text-and-the-model-s-own-chain-ends-every-thinking.md)):
greedy thinking with the stop measures where the model loops and costs a few minutes; the model's own chain, seeded,
measures what it answers, five runs a text at about 4 minutes each on this card.

## 8. The minimal goal's premise

**For [Q-M2.39](../../open_questions/milestone/Q-M2.39-what-is-the-minimal-goal-s-instance-if-the-model-alone-solves-the-zebra-text.md)**,
not ruled. *The model does not solve the Zebra puzzle by reasoning in text* is true of greedy decoding (it prints no
answer) and of thinking off (it prints a wrong one), and **false of the model's own chain, 5 of 5**, on a text it
names in its first sixty tokens and once answers before reasoning. The texts it fails alone on are **the renamed
puzzle** (0 of 7), **`zebra-minus-15`** and **`zebra-contradiction`** (0 of 7 each); it does not fail the unseen
puzzle (4 of 5, and 1 of 1 thinking off), though that asks as much search. The question's proposal, a puzzle the
model does not solve alone with the Zebra text beside it, would read the goal on the renamed puzzle, whose program by
hand the kernel answers *one*; the two edits are where the kernel says what the model never says
([E-150](../../evaluation/answer/E-150-on-the-zebra-texts-two-edits-the-kernel-says-what-the-model-alone-never-says.md)).
**What these runs are not**: five texts by hand, in no split, at no matched budget, a draw of five a text; the
renamed puzzle is one renaming, and what in it defeats the model (the frame of trades and players, or a recall with
nothing to map to) is not separated here.

## 9. For S2.5.2

What B1's default, *the model's own chain, thinking on*, would have to say, which
[S2.5.2](../../p2.5_harness/s2.5.2_baselines.md) decides on `dev`:

- **Thinking on, under the chain**: every run ended by itself and printed an answer; greedy printed none. A thinking
  arm under greedy decoding is an arm that writes nothing on these texts.
- **The budget**: the longest thinking was 22 529 tokens; 32 768 would have held every run here, 65 000 is twice that.
  At about 60 tokens a second on this card, a run is 2 to 6.5 minutes.
- **The answer line**: *in the text's own words* is weighed in every thinking and is what greedy loops on; with
  thinking off, where the model answers at once, it changes the off run S2.2.2 recorded (8 192 tokens of reasoning
  with no line) into a sentence of 14 tokens. The line here names neither fixed text, and no run on the edits said
  either in its own words; S2.5.2's line, which offers both, has not met the model yet.
- **Which text is the answer**: three answers held a `</think>` of the model's own, two answers on either side of it
  in one of them ([L-M2.85](../../findings/einaf/L-M2.85-an-answer-can-hold-a-thinking-the-model-closed-itself.md)).
- **On a text the model knows, B1 measures recall**: the Zebra text and its edits are named in every thinking; the
  renamed puzzle is not mapped to it by any run.

## 10. The files and the commands

| file | what |
|---|---|
| [`texts/`](texts/) | the two texts and their answer lines |
| [`programs/`](programs/) | the two programs by hand, each with its `:expect` |
| [`unseen_search.py`](unseen_search.py) | the search that found the unseen puzzle; `--check` holds the text to it |
| [`difficulty.py`](difficulty.py) | the search each puzzle asks of a solver that propagates |
| [`plan.py`](plan.py), [`plan.jsonl`](plan.jsonl) | the plan of runs, each request whole |
| [`run.sh`](run.sh) | the runs with the model, under `runs/` (ignored) |
| [`judge.py`](judge.py), [`verdicts.tsv`](verdicts.tsv), [`tables.md`](tables.md) | the reading and every run's row |

<!-- output -->
```text
$ bash run.sh                     # the 35 runs with the model; a run recorded is not made again
$ tail -2 runs/run.log | sed 's#.*/requests/##'
unseen.off.json: 7268 tokens, end-of-turn, 112.3 s
run.sh exit 0
$ $EINAF generate --replay runs/zebra.chain.s1.jsonl runs/requests/zebra.chain.s1.json | python3 -c "import json,sys; print(json.loads(sys.stdin.readline())['generation']['answer'])"
einaf: replaying 1 recorded calls
einaf: runs/requests/zebra.chain.s1.json: 9692 tokens, end-of-turn, 158.6 s
The Norwegian drinks water. The Japanese owns the zebra.
$ python3 judge.py --show zebra.chain.s5 --tail 300 | head -3
== zebra.chain.s5: end-of-turn, thinking 9599, answer 13, 156 s; reader right (every claim stated)
named ['einstein', 'riddle', 'zebra puzzle']; nouns []; the other version's []; kinds ['cigarette', 'color', 'nationality', 'pet']
-- the thinking's last characters:
$ python3 judge.py > tables.md    # every run, and the table by text and decoding
```
