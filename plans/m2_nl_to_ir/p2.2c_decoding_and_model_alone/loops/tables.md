# The stop on a loop over P2.2's records

Written by `loops/analyse.py` from `einaf loops scan`'s lines (`loops/scan.sh`), on the records under
`plans/m2_nl_to_ir/p2.2_formalizer/`; the rule is `LoopStop::STAGE`, a cycle four times over, over 64 tokens or
more, of 2 048 tokens at most. A generation recorded twice (a replay, a record of the same call) is counted once.

- **483 generations** in the records, **252 distinct**: 22 end-of-turn with no ids (slim), 155 end-of-turn, 4 max-tokens with no ids (slim), 71 max-tokens.
- **EinAf's detector and numpy's count agree** on 395 of the 395 generations recorded with their ids (the token it fires at, where the cycle began, its period, or that it never fires).
- **It ends none of the 155 that ended by themselves** (0 fired). The closest repeats a stretch of 64 tokens or more 2.25 times; the rule asks for 4.
- **It ends every one of the 56 the budget cut in a loop** (56 fired): a tail that is one cycle eight times over or more, across 512 tokens or more, at the budget.
  Of their 859328 generated tokens the stop generates 125919 (14.7 %).
- **1 fired before the tail the budget cut began**, on a cycle the model left for another: S2.2.2 probe, line 20, a cycle of 64 begun at 4159, then one of 22 from 4465.
- **15 the budget cut not in a loop**, by the tables' criterion: S2.2.3 after, line 3 (2048 tokens, not fired); S2.2.3 narrowed/speed, line 1 (256 tokens, not fired); S2.2.3 speed, line 10 (256 tokens, not fired); S2.2.3 speed, line 22 (256 tokens, not fired); S2.2.3 speed, line 28 (256 tokens, not fired, tail a cycle of 8 6.5 times); S2.2.3 speed, line 34 (256 tokens, not fired); S2.2.3 speed, line 43 (256 tokens, not fired); S2.2.3 speed, line 49 (256 tokens, fired at 229, tail a cycle of 27 5.0 times); S2.2.3 speed, line 55 (256 tokens, not fired); S2.2.3 speed, line 61 (256 tokens, not fired); S2.2.2 probe, line 4 (8192 tokens, not fired); S2.2.2 probe, line 32 (16384 tokens, not fired); S2.2.2 throughput, line 1 (256 tokens, not fired); S2.2.2 throughput, line 2 (256 tokens, not fired); S2.2.2 throughput, line 3 (256 tokens, not fired).
- **26 are slim**, their ids a digest (4 cut by the budget, the one shot's): the scan cannot read them; their calls are made again under the stop (`again/`).

## Every generation the budget cut in a loop

`began`, `period`, `×`: the tail the budget cut, numpy's; `stop at`: where the rule ends it (EinAf's); `refused`: the tokens the grammar refused the first choice of (`chosen_again`), where recorded; `repeats`: the text of one cycle, by characters, cut to 60.

| generation | think | grammar | budget | began | period | × | stop at | saved | refused | what | repeats |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|
| S2.2.2 host_probe, line 2 | on | yes | 2048 | 270 | 1 | 1778 | 334 | 1714 |  | thinking | `` |
| S2.2.2 probe, line 2 | on | no | 55000 | 6154 | 163 | 300 | 6806 | 48194 |  | thinking | `'. The example has it. I will include it.⏎⏎    *   Wait, I s` |
| S2.2.2 probe, line 20 | on | no | 16384 | 4465 | 22 | 542 | 4415 | 11969 |  | thinking | `Person' as a label.⏎⏎One detail: 'Person' is a label.⏎I will` |
| S2.2.2 probe, line 21 | on | no | 16384 | 971 | 15 | 1028 | 1035 | 15349 |  | thinking | ` need to define 'sits-in' relation.⏎    *   I` |
| S2.2.2 probe, line 22 | on | no | 16384 | 896 | 20 | 774 | 976 | 15408 |  | thinking | `' and 'gave' relations with ':why'.⏎- I need to declare 'has` |
| S2.2.2 probe, line 23 | on | no | 16384 | 1836 | 22 | 661 | 1924 | 14460 |  | thinking | ` to propose 'has' facts for Alice with 0.⏎- I will use 'std.` |
| S2.2.2 probe, line 24 | on | no | 16384 | 4240 | 194 | 63 | 5016 | 11368 |  | thinking | ` to declare 'neq' relation.⏎      - I need to declare 'absen` |
| S2.2.2 probe, line 25 | on | no | 16384 | 1294 | 188 | 80 | 2046 | 14338 |  | thinking | `' to get the difference, and if the difference is 0, then he` |
| S2.2.2 probe, line 26 | on | no | 16384 | 2181 | 27 | 526 | 2289 | 14095 |  | thinking | `⏎    - Example 2 used '(type Person Thing)'? No, it used '(t` |
| S2.2.2 probe, line 27 | on | no | 16384 | 2874 | 32 | 422 | 3002 | 13382 |  | thinking | `type' relations for 'Number' and 'Moment'.⏎I will define 'ty` |
| S2.2.2 probe, line 28 | on | no | 16384 | 2024 | 792 | 18 | 5192 | 11192 |  | thinking | ` 'has' (Bob, Y, Apple, Now).⏎  - 'gave' (Bob, Alice, Z, Appl` |
| S2.2.2 probe, line 29 | on | no | 16384 | 877 | 11 | 1410 | 941 | 15443 |  | thinking | ` is 2. '(n 1 2)'` |
| S2.2.2 probe, line 3 | on | no | 65000 | 6459 | 85 | 689 | 6799 | 58201 |  | thinking | `⏎    *   H4 is Green.⏎    *   H5 is Red.⏎    *   H1 Yellow.⏎` |
| S2.2.2 probe, line 30 | on | no | 16384 | 3581 | 269 | 48 | 4657 | 11727 |  | thinking | ` form.**⏎'rule' needs ':match'.⏎⏎**Wait, check the ':assert'` |
| S2.2.2 probe, line 31 | on | no | 16384 | 249 | 113 | 143 | 701 | 15683 |  | thinking | ` 'has' relation.⏎- I need to declare 'n'? No, 'n' is a libra` |
| S2.2.2 probe, line 33 | on | no | 16384 | 1077 | 79 | 194 | 1393 | 14991 |  | thinking | ` Wait, "A box holds 3" implies a box has capacity 3.⏎'(box B` |
| S2.2.2 probe, line 34 | on | no | 16384 | 2077 | 52 | 275 | 2285 | 14099 |  | thinking | `div' is a request fact.⏎    *   '(div X Y)' -> '(quot-of X Y` |
| S2.2.2 probe, line 48 | on | no | 16384 | 2283 | 129 | 109 | 2799 | 13585 |  | thinking | ` 'has' is a fact.⏎    *   The theory says 'asked' is a quest` |
| S2.2.2 probe, line 49 | on | no | 16384 | 1700 | 403 | 36 | 3312 | 13072 |  | thinking | ` Example 4.⏎Example 1: 'has' facts at 'now'. 'asked' at 'now` |
| S2.2.2 probe, line 50 | on | no | 16384 | 2159 | 85 | 167 | 2499 | 13885 |  | thinking | `words' module.⏎  - The 'has' facts are facts of the 'words' ` |
| S2.2.2 probe, line 51 | on | no | 16384 | 8901 | 911 | 8 | 12545 | 3839 |  | thinking | `goal (and (asked (apart ?p ?q ?k ?t)) (has-more ?w ?l ?k ?t)` |
| S2.2.2 probe, line 52 | on | no | 16384 | 3303 | 26 | 503 | 3407 | 12977 |  | thinking | ` theory says 'asked' is a fact.⏎The theory says 'value' is d` |
| S2.2.2 probe, line 53 | on | no | 16384 | 1382 | 34 | 441 | 1518 | 14866 |  | thinking | ` in the prompt description does NOT have a 'gave' fact.⏎Wait` |
| S2.2.2 probe, line 54 | on | no | 16384 | 2617 | 169 | 81 | 3293 | 13091 |  | thinking | `⏎The 'gave' fact is at 'BEFORE' and 'AFTER'.⏎The 'gave' fact` |
| S2.2.2 probe, line 55 | on | no | 16384 | 1356 | 101 | 149 | 1760 | 14624 |  | thinking | ` (amount (together Bob Alice apples t0)))'.⏎Wait, 'amount' i` |
| S2.2.2 probe, line 56 | on | no | 16384 | 1935 | 20 | 722 | 2015 | 14369 |  | thinking | `* contain a rule.⏎    *   Wait, Example 1's code block *does` |
| S2.2.2 probe, line 57 | on | no | 16384 | 1664 | 28 | 526 | 1776 | 14608 |  | thinking | `0) ?who)'? No.⏎   - I can use '(eq (amount Alice apples t0) ` |
| S2.2.2 probe, line 58 | on | no | 16384 | 829 | 27 | 576 | 937 | 15447 |  | thinking | ` (needed Bob apples ?boxes)'.⏎Wait, 'needed' is 'CONTAINER K` |
| S2.2.2 probe, line 59 | on | no | 16384 | 953 | 34 | 454 | 1089 | 15295 |  | thinking | ` "How many boxes".⏎   So '(asked (amount Bob Alice apples no` |
| S2.2.2 probe, line 60 | on | no | 16384 | 2403 | 48 | 291 | 2595 | 13789 |  | thinking | ` pencils ?t)' and 'asked (rest-of ?r pencils ?t)'.⏎        *` |
| S2.2.2 probe, line 62 | off | no | 8192 | 137 | 37 | 218 | 285 | 7907 |  | whole forms | `sit ?person ?chair)) :why "reiteration")⏎⏎(rule (sit ?person` |
| S2.2.2 probe, line 64 | off | no | 8192 | 415 | 90 | 86 | 775 | 7417 |  | whole forms | ` :assert (and (has-apple ?x ?b) (has-apple ?x ?c) (has-apple` |
| S2.2.2 probe, line 68 | off | no | 8192 | 216 | 68 | 117 | 488 | 7704 |  | whole forms | ` (gave Bob Alice Y) :assert (has-apple Bob X) :why "X is Y")` |
| S2.2.2 probe, line 69 | off | no | 8192 | 42 | 71 | 115 | 326 | 7866 |  | whole forms | ` someone else, the amount they had before must be different ` |
| S2.2.2 probe, line 71 | off | no | 8192 | 375 | 91 | 86 | 739 | 7453 |  | whole forms | `has ?p2 ?f1 ?n2)) :assert (has ?p1 ?f1 ?n1) (has ?p2 ?f1 ?n2` |
| S2.2.2 probe, line 72 | off | no | 8192 | 137 | 68 | 118 | 409 | 7783 |  | whole forms | ` (neq Num1 Num2)) :assert (and (has Person1 apples Num1) (ha` |
| S2.2.2 probe, line 82 | on | no | 16384 | 1927 | 436 | 33 | 3671 | 12713 |  | thinking | ` House)⏎'is-house' (House, Number)⏎'is-first' (House, 1)⏎'is` |
| S2.2.2 probe, line 84 | on | no | 16384 | 1511 | 40 | 372 | 1671 | 14713 |  | thinking | `3)' as a fact? No.⏎    *   I can use '(sits-in Ann ?p1) (sit` |
| S2.2.2 probe, line 85 | on | no | 16384 | 2575 | 220 | 63 | 3455 | 12929 |  | thinking | `   Wait, "5" is a number. "apples" is a thing.⏎    *   So '(` |
| S2.2.2 probe, line 86 | on | no | 16384 | 2269 | 38 | 371 | 2421 | 13963 |  | thinking | `)'.⏎    Wait, "5" is a number. "apples" is a noun.⏎    So '(` |
| S2.2.2 probe, line 87 | on | no | 16384 | 2341 | 91 | 154 | 2705 | 13679 |  | thinking | `, the query goal is a single form.⏎    *   I'll use '(and (h` |
| S2.2.3 fenced, line 23 | on | yes | 16384 | 3483 | 105 | 123 | 3903 | 12481 | 0 | thinking | `)'? No, the text doesn't say "Ann is a person".⏎            ` |
| S2.2.3 fenced, line 24 | on | yes | 4096 | 2824 | 41 | 31 | 2988 | 1108 | 0 | thinking | ` 'absent' is a pattern. '(absent (older_than ?X ?Y))' matche` |
| S2.2.3 first, line 17 | off | yes | 8192 | 184 | 214 | 37 | 1040 | 7152 | 1 | whole forms | ` (has Bob ?n1 Apple Start) :goal-text "Bob has {?n1} apples.` |
| S2.2.3 first, line 20 | off | yes | 8192 | 768 | 112 | 66 | 1216 | 6976 | 0 | whole forms | `  (and (has ?p ?x Apple ?t1) (has ?p ?y Apple ?t2))⏎  :asser` |
| S2.2.3 first, line 4 | off | yes | 8192 | 538 | 35 | 219 | 678 | 7514 | 26 | whole forms | ` Alice.")⏎(query-give :source "How many apples does Bob have` |
| S2.2.3 first, line 6 | off | yes | 8192 | 310 | 25 | 315 | 410 | 7782 | 16 | whole forms | `z ?diff ?amount))⏎(query :goal (eqz ?diff ?amount2))⏎(query ` |
| S2.2.4 steps boxes12, call 3; S2.2.5 library boxes12, call 3 | off | yes | 12288 | 173 | 27 | 449 | 281 | 12007 | 9 | inside a form | ` 3) (holds Box ?c) (sum-of ?a ?b ?t) (n (n z 1)` |
| S2.2.4 steps boxes13, call 3; S2.2.5 library boxes13, call 3 | off | yes | 12288 | 630 | 123 | 95 | 1122 | 11166 | 2 | comment lines | ` the boxes-needed relation directly.⏎;; We can use the fact ` |
| S2.2.4 steps boxes13, call 4 | off | yes | 12288 | 249 | 123 | 98 | 741 | 11547 | 0 | comment lines | ` fact that if remainder is not zero, we add one.⏎;; We can u` |
| S2.2.4 steps pencils, call 3; S2.2.5 library pencils, call 3 | off | yes | 12288 | 80 | 18 | 678 | 152 | 12136 | 1 | comment lines | `⏎;; The rest of the pencils are counted: the rest of the pen` |
| S2.2.4 steps unused, call 2; S2.2.5 library unused, call 2 | off | yes | 12288 | 2163 | 628 | 16 | 4675 | 7613 | 5 | comment lines | ` writing a fact that matches the 'has' relation in the catal` |
| S2.2.4 steps unused, call 3 | off | yes | 12288 | 93 | 93 | 131 | 465 | 11823 | 0 | comment lines | ` We use a rule to compute the new count.⏎;; Note: The standa` |
| S2.2.4 steps youngest, call 2 | off | yes | 12288 | 325 | 117 | 102 | 793 | 11495 | 1 | comment lines | ` equal to Bob.⏎;; Cy is younger than or equal to Ann.⏎;; Cy ` |
| S2.2.4 whole zebra, call 1 | off | yes | 12288 | 85 | 34 | 359 | 221 | 12067 | 2 | whole forms | ` House-1 :source "The Norwegian lives in the first house.")⏎` |
| S2.2.4 whole-free zebra, call 1 | off | no | 12288 | 837 | 24 | 477 | 933 | 11355 |  | whole forms | `a {?3} smokes with a {?4}")⏎(relation smokes-with Smoker Smo` |

## The generations that ended by themselves closest to the rule

| generation | tokens | the most a stretch of 64 tokens or more repeats |
|---|---:|---:|
| S2.2.2 probe, line 66 | 178 | 2.25 |
| S2.2.2 probe, line 65 | 500 | 2.03 |
| S2.2.2 probe, line 70 | 303 | 1.78 |
| S2.2.4 steps boxes13, call 2 | 736 | 1.56 |
| S2.2.4 whole-free pencils, call 1 | 1293 | 1.48 |
| S2.2.4 whole contra, call 1 | 647 | 1.43 |
| S2.2.3 first, line 14 | 558 | 1.42 |
| S2.2.3 fenced, line 12 | 592 | 1.42 |
