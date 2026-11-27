# The metrics' fixture, worked by hand

Twelve instances, three families (`who`, `count`, `logic`) and the three gold classes, each answered by one program
written by hand for what it shows, given as the answer of one call in the whole program's mode
([`plan.json`](plan.json), [`programs/`](programs/), [`texts/`](texts/)). The test,
[`einaf/tests/metrics.rs`](../../metrics.rs), makes the calls in a scratch directory (the `n`-th instance's call:
a prompt of 1 000 tokens, `10 n` generated, thinking off, ended by the model; its envelope otherwise the first call of
[`steps/bob1/calls.jsonl`](../steps/bob1/calls.jsonl)), registers the plan, runs it (`einaf run`, which takes the
readings at its end), replays its questions (`einaf kernel-cost`), and holds every value below. The metrics are
[the metrics' page](../../../../docs/einaf/12-metrics.md).

## The instances, and what each is for

| # | instance | family | class | the program | it shows |
|---:|---|---|---|---|---|
| 1 | `who-one` | who | one | facts, `(solve :no-search)`: R is root | the program's line, right; exact match; the gold claim held |
| 2 | `who-several` | who | ambiguous | two written hypotheses, a rule that kills both | two classes: the undetermined text |
| 3 | `who-wrong` | who | one | Bob in the first chair, Ann in the second, one line | **the stand-in reads it right, stated/1 wrong**: the stand-in finds *Ann* and *first* in one line; stated/1 finds no clause in the place *first chair* that states Ann; the gold claim refuted |
| 4 | `who-contradiction` | who | unsatisfiable | two in one chair, a rule concluding `(false)` | dead root: the contradiction's text |
| 5 | `count-gap` | count | ambiguous | no fact of the asked relation | one class with no row: the undetermined text, while every reading says *one* (the word is not the class) |
| 6 | `count-passes` | count | one | a rule that reads what it concludes | one class, three rows, *Bob has 5 / 3 / 1 apples* (each row a line, the answer rule's default): another number in the place; the gold claim names a relation the program lacks: not comparable |
| 7 | `count-incomplete` | count | unsatisfiable | `total-owed` with nothing to pay it, `:no-search` | incomplete: no answer, right under the rule's other value |
| 8 | `count-not-decided` | count | one | a rule that nests its conclusion: no fixpoint | stopped by `--max-steps` (or the plan's clock of 2 s): not decided |
| 9 | `logic-flagged` | logic | one | `examples/lattice/04_obligation_trigger_hole.ein` with a `:goal-text` | flagged: no answer, certified under none |
| 10 | `logic-invalid` | logic | unsatisfiable | a rule with no `:why` | refused at the load: parsed, not loaded |
| 11 | `logic-differ` | logic | ambiguous | `examples/lattice/03_state_hash_collision.ein` with a `:goal-text` | **the three readings differ**: `--single` Ambiguity, `--maximal --single` Solution, a description 5 states in 8 commitments |
| 12 | `logic-lower` | logic | one | a fact and a free written hypothesis | `--single`'s two states one class with a row, a lower bound: the description asked, one class over R, the program's line; *Ann wins, it seems.*: containment and not exact match; the gold claim names `Zed`, which the program does not: not comparable |

Every row of the answer rule is here ([the metrics § 2](../../../../docs/einaf/12-metrics.md#2-the-answer-rule)):
the program's lines over a complete set (1, 3, 6), over the description a lower bound asked for (12); two classes
(2, 11); one class with no row (5); inconsistent (4); incomplete (7); not decided (8), flagged (9), invalid (10).

## Each episode

| # | `--single` | the answer printed | the rule says | stated/1 | incomplete as unsatisfiable | exact | contains | stand-in | single | maximal | described | certified under | gold claim |
|---:|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | one | Ann sits in the first chair. | one | right | right | yes | yes | right | one | one | one | all three | held |
| 2 | several | The statements do not determine the answer. | ambiguous | right | right | yes | yes | right | ambiguous | ambiguous | ambiguous | none | — |
| 3 | one | Bob sits in the first chair; Ann sits in the second chair. | one | wrong | wrong | no | no | **right** | one | one | one | all three | refuted |
| 4 | inconsistent | The statements contradict each other. | unsatisfiable | right | right | yes | yes | right | unsatisfiable | unsatisfiable | unsatisfiable | none | — |
| 5 | one | The statements do not determine the answer. | ambiguous | right | right | yes | yes | right | one | one | one | all three | — |
| 6 | one | Bob has 1 apples. / Bob has 3 apples. / Bob has 5 apples. | one | wrong | wrong | no | no | wrong | one | one | one | all three | not comparable |
| 7 | incomplete | No answer: the program is incomplete. | — | no answer | **right** | no | no | no answer | incomplete | incomplete | incomplete | none | — |
| 8 | not decided | No answer: not decided. | — | no answer | no answer | no | no | no answer | not decided | not decided | not decided | none | — |
| 9 | flagged | No answer is claimed: the program is not monotone. | — | no answer | no answer | no | no | no answer | flagged | flagged | flagged | none | — |
| 10 | invalid | No answer: the program was refused. | — | no answer | no answer | no | no | no answer | invalid | invalid | invalid | none | — |
| 11 | several | The statements do not determine the answer. | ambiguous | right | right | yes | yes | right | ambiguous | **one** | ambiguous | maximal | — |
| 12 | several | Ann wins, it seems. | one | right | right | **no** | yes | right | ambiguous | one | ambiguous | maximal | not comparable |

Every instance has a gold the rule reads and a gold sentence (a fixed text's is the text), so the denominator of the
score, of exact match and of containment is 12, four in each family.

## The metrics, worked

A share of `h1`, `h2` and `certified` is the mean of its families' shares (a family that counts nothing is left
out of the mean); its numerator and denominator are the record's counts.

| metric | who | count | logic | record | value (macro) |
|---|---|---|---|---|---|
| `h1.accuracy` | 1, 2, 4: 3/4 | 5: 1/4 | 11, 12: 2/4 | 6/12 | (0.75 + 0.25 + 0.5) / 3 = **0.5** |
| `h1.wrong` | 3: 1/4 | 6: 1/4 | 0/4 | 2/12 | (0.25 + 0.25 + 0) / 3 = 0.1667 |
| `h1.no-answer` | 0/4 | 7, 8: 2/4 | 9, 10: 2/4 | 4/12 | (0 + 0.5 + 0.5) / 3 = 0.3333 |
| `h1.accuracy.incomplete-unsatisfiable` | 3/4 | 5, 7: 2/4 | 2/4 | 7/12 | (0.75 + 0.5 + 0.5) / 3 = 0.5833 |
| `h1.exact-match` | 1, 2, 4: 3/4 | 5: 1/4 | 11: 1/4 | 5/12 | (0.75 + 0.25 + 0.25) / 3 = 0.4167 |
| `h1.containment` | 3/4 | 1/4 | 11, 12: 2/4 | 6/12 | 0.5 |
| `h1.accuracy.one` | 1 of 1, 3: 1/2 | 0 of 6, 8: 0/2 | 12 of 9, 12: 1/2 | 2/6 | (0.5 + 0 + 0.5) / 3 = 0.3333 |
| `h1.ambiguity.precision` | 2: 1/1 | 5: 1/1 | 11: 1/1 | 3/3 | 1.0 |
| `h1.ambiguity.recall` | 1/1 | 1/1 | 1/1 | 3/3 | 1.0 |
| `h1.contradiction.precision` | 4: 1/1 | 0/0 | 0/0 | 1/1 | 1.0 (one family counts) |
| `h1.contradiction.recall` | 4: 1/1 | 7: 0/1 | 10: 0/1 | 1/3 | 0.3333 |
| `h1.claim.held` | 1 of 1, 3: 1/2 | 0 of 6: 0/1 | 0 of 12: 0/1 | 1/4 | (0.5 + 0 + 0) / 3 = 0.1667 |
| `h1.claim.refuted` | 3: 1/2 | 0/1 | 0/1 | 1/4 | 0.1667 |
| `h1.claim.not-comparable` | 0/2 | 6: 1/1 | 12: 1/1 | 2/4 | (0 + 1 + 1) / 3 = 0.6667 |
| `h1.claim.not-decided` | 0/2 | 0/1 | 0/1 | 0/4 | 0 |
| `h1.single.ambiguity.precision` | 2: 1/1 | 0/0 | 11 of 11, 12: 1/2 | 2/3 | (1 + 0.5) / 2 = 0.75 |
| `h1.single.ambiguity.recall` | 1/1 | 5: 0/1 | 1/1 | 2/3 | 0.6667 |
| `h1.single.differs` | 0/4 | 5: 1/4 | 12: 1/4 | 2/12 | 0.1667 |
| `h1.maximal.ambiguity.precision` | 2: 1/1 | 0/0 | 0/0 | 1/1 | 1.0 |
| `h1.maximal.ambiguity.recall` | 1/1 | 0/1 | 0/1 | 1/3 | 0.3333 |
| `h1.maximal.differs` | 0/4 | 5: 1/4 | 11: 1/4 | 2/12 | 0.1667 |
| `h1.described.*` | as `h1.single.*` | | | | |
| `h2.parse` | 4/4 | 4/4 | 4/4 | 12/12 | 1.0 |
| `h2.load` | 4/4 | 4/4 | 10 refused: 3/4 | 11/12 | (1 + 1 + 0.75) / 3 = 0.9167 |
| `h2.acceptance` | 4/4 | 8 not decided: 3/4 | 9, 10: 2/4 | 9/12 | 0.75 |
| `certified.single` | 1, 3: 2/4 | 5, 6: 2/4 | 0/4 | 4/12 | 0.3333 |
| `certified.maximal` | 2/4 | 2/4 | 11, 12: 2/4 | 6/12 | 0.5 |
| `certified.described` | 2/4 | 2/4 | 0/4 | 4/12 | 0.3333 |
| `certified.single.p-correct` | right 1 of 1, 3: 1/2 | right 5 of 5, 6: 1/2 | 0/0 | 2/4 | (0.5 + 0.5) / 2 = 0.5 |
| `certified.maximal.p-correct` | 1/2 | 1/2 | 11, 12 right: 2/2 | 4/6 | (0.5 + 0.5 + 1) / 3 = 0.6667 |
| `certified.described.p-correct` | 1/2 | 1/2 | 0/0 | 2/4 | 0.5 |
| `certified.<each>.not-decided` | 0/4 | 8: 1/4 | 0/4 | 1/12 | 0.0833 |
| `certified.flagged` | 0/4 | 0/4 | 9: 1/4 | 1/12 | 0.0833 |

By the shape, under `--single`: the class one 1, 3, 6 certified, 1 right: 1/3; the class ambiguous 5: 1/1. Under
`--maximal --single`: the universe 0 (nothing hypothesised: 1, 3, 5, 6) 2/4, 1 to 16 (11, 12) 2/2; root owes in none
of them: 4/6. The writer of each is the kernel's word, `ein show hyps`'s.

**The outcomes by the gold class**: of the class one (1, 3, 6, 8, 9, 12), *one* 3, *several* 1 (12), *not decided*
1, *flagged* 1; of the class ambiguous (2, 5, 11), *several* 2, *one* 1 (5); of the class unsatisfiable (4, 7, 10),
*inconsistent*, *incomplete* and *invalid* one each. **`--single`'s seven outcomes over the record**: invalid,
flagged, not decided, inconsistent and incomplete 1 each, several 3 (2, 11, 12), one 4 (1, 3, 5, 6).

**The two instruments**: the claim held and the answer right, 1 (1); the claim refuted and the answer wrong, 1 (3);
no disagreement.

**H4**: 12 calls, none failed; 12 000 prompt tokens; 10 + 20 + … + 120 = **780** generated, no thinking; every
generation ended by the model; the model's wall `n/a`, the calls replayed. The kernel was asked **25** questions:
`--no-search` and `--single` of each complete program, and the description `logic-lower`'s answer needed. Its
saturations are the kernel's own count over those 25, held to the record's lines. **Cost an answer right**: 780 / 6 =
**130** generated tokens, 12 / 6 = 2 calls, the saturations over 6.

**The stand-in beside it**: right 7 (1, 2, 3, 4, 5, 11, 12), wrong 1 (6), no answer 4; it agrees with stated/1 on
11 of 12, all but `who-wrong`.

**The readings file**: `logic-differ`'s `--single` is the record's object, its other two asked by `einaf readings`
(`asked` holds two); `logic-lower`'s description is the record's (its answer asked it), so one is asked; no line holds
a disagreement; `logic-flagged` is flagged; `count-gap`'s shape is the family `count`, the class ambiguous, no
candidate, nothing owed; `count-incomplete`'s root owes.
