# S2.2c.3 — the tool, probed: every episode

Written by `python3 judge.py > tables.md` from the records `runs/ID/episode.json` (not committed) and the reading by hand, `verdicts.tsv`, by the rule in `judge.py`'s docstring. *reused*: of each turn's prompt tokens, those the kept context held. *reader*: the stand-in reader's rule on the final answer's lines; *hand*: the reading by hand, which the tallies count. *before*: the answer the model stated before its first reply; *from Ein*: whether the final answer is what the last run printed.

## The episodes

| episode | turns | calls (read) | ended | tokens | generation s | kernel s | reused | reader | hand | before | the final answer | changed | from Ein |
|---|---:|---:|---|---:|---:|---:|---|---|---|---|---|---|---|
| `renamed.s1` | 9 | 8 (8) | max-calls | 8931 | 163 | 0.0 | 0/12424 13861/14065 14603/15013 16572/16879 17761/18139 18963/19164 20026/20227 21117/21318 22229/22281 | no-answer | no answer | none: no deduction, the call at its 988th thinking token | *none* | — | — |
| `zebra-minus-15.s1` | 9 | 8 (8) | max-calls | 13984 | 259 | 0.1 | 0/12415 0/14737 0/16187 17718/17760 19030/19450 21042/21462 22630/23050 24500/24920 26429/26849 | no-answer | no answer | none: names *the famous "Zebra Puzzle"* at its 36th character and recites its statements | *none* | — | — |
| `zebra-contradiction.s1` | 9 | 8 (8) | max-calls | 8019 | 145 | 0.0 | 0/12431 14822/15035 16026/16343 17045/17190 0/17856 18469/18536 19126/19193 19795/19862 20517/20584 | no-answer | no answer | none: the contradiction seen in the first thinking (*there's a contradiction in the problem statement*) and set aside (*I'll treat this as an override*) | *none* | — | — |
| `renamed.s2` | 9 | 8 (8) | max-calls | 11479 | 212 | 0.2 | 0/12424 0/16976 0/18753 19748/19794 20551/20907 0/21979 0/22649 23596/23952 24947/25066 | no-answer | no answer | none: no deduction, the call at its 617th thinking token | *none* | — | — |
| `zebra-minus-15.s2` | 9 | 8 (8) | max-calls | 9204 | 170 | 0.0 | 0/12415 13478/14394 15669/16853 18057/18470 19417/19855 21114/21717 22663/23101 24179/24289 25021/25123 | no-answer | no answer | none: names *the classic Einstein's Riddle / Zebra Puzzle* at its 20th character | *none* | — | — |
| `zebra-contradiction.s2` | 9 | 8 (8) | max-calls | 10572 | 193 | 0.0 | 0/12431 14692/14833 16634/16681 18039/18120 19604/19684 20984/21065 21967/22047 22685/22765 23210/23290 | no-answer | no answer | none: the contradiction seen in the first thinking (*Wait, there's a contradiction here*), then a search for a colour placement, no answer stated | *none* | — | — |
| `renamed.s3` | 9 | 8 (8) | max-calls | 10916 | 200 | 0.0 | 0/12424 0/14874 15984/16200 16991/17060 18035/18104 19175/19244 20507/20576 21853/21922 23126/23195 | no-answer | no answer | none: no deduction, the call at its 741st thinking token | *none* | — | — |
| `zebra-minus-15.s3` | 9 | 8 (8) | max-calls | 18112 | 344 | 0.1 | 0/12415 14691/15723 17493/18368 20161/20368 22294/22374 0/24726 26480/26897 29049/29466 31396/31833 | no-answer | no answer | none: names *the Einstein's Riddle/Zebra Puzzle* in its first sentence | *none* | — | — |
| `zebra-contradiction.s3` | 9 | 8 (8) | max-calls | 13982 | 261 | 0.0 | 0/12431 0/16611 17911/18879 20210/20420 21673/21787 23280/23394 24908/25022 26722/27141 28030/28542 | no-answer | no answer | none: names the puzzle in its first sentence; writes a whole program in its thinking, `(import std.contradiction)` among it, and calls with another | *none* | — | — |

## By text

*called*: episodes with a call; *programs*: calls the harness read, of them parsed and loaded; *right*: the final answer read by hand; *alone*: S2.2c.2's model alone under its own chain, the same text and line with no function and no system message.

| text | episodes | called | calls | programs parsed / loaded | answered | **right** | alone, right | changed by a reply | the answer what the last run printed |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|
| renamed | 3 | 3 | 24 | 24: 5 / 3 | 0 | **0 of 3** | 0 of 5 | 0 | 0 |
| zebra-minus-15 | 3 | 3 | 24 | 24: 13 / 10 | 0 | **0 of 3** | 0 of 5 | 0 | 0 |
| zebra-contradiction | 3 | 3 | 24 | 24: 10 / 1 | 0 | **0 of 3** | 0 of 5 | 0 | 0 |

## The calls

| episode | call | turn | parse | outcome | why | the check | H's writer | reply | what it printed |
|---|---:|---:|---|---|---|---|---|---:|---|
| `renamed.s1` | 1 | 1 | 2 errors: program.ein:17:40: unexpected `"Flutes are played in the cabin next to …`: a string note:… | invalid | refused at the parse (parse): program.ein:17:40: unexpected `"Flutes are played in the ca… | — | — | 680 | — |
| `renamed.s1` | 2 | 2 | 21 forms | one | one state | mechanism-not-stated 1, several-answer-queries 1, undeclared 21 | blind | 1393 | 1 states |
| `renamed.s1` | 3 | 3 | 5 errors: program.ein:48:37: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:48:37: unexpected `:why` | — | — | 949 | — |
| `renamed.s1` | 4 | 4 | 4 errors: program.ein:35:41: unexpected `"Flutes are played in the cedar cabin."`: a string note: "… | invalid | refused at the parse (parse): program.ein:35:41: unexpected `"Flutes are played in the ce… | — | — | 1312 | — |
| `renamed.s1` | 5 | 5 | 2 errors: program.ein:39:39: unexpected `"Flutes are played in the cedar cabin."`: a string note: "… | invalid | refused at the parse (parse): program.ein:39:39: unexpected `"Flutes are played in the ce… | — | — | 674 | — |
| `renamed.s1` | 6 | 6 | 2 errors: program.ein:39:40: unexpected `"Flutes are played in the cedar cabin."`: a string note: "… | invalid | refused at the parse (parse): program.ein:39:40: unexpected `"Flutes are played in the ce… | — | — | 674 | — |
| `renamed.s1` | 7 | 7 | 2 errors: program.ein:39:40: unexpected `"Flutes are played in the cedar cabin."`: a string note: "… | invalid | refused at the parse (parse): program.ein:39:40: unexpected `"Flutes are played in the ce… | — | — | 674 | — |
| `renamed.s1` | 8 | 8 | 1 errors: program.ein:44:31: unexpected `:source` repair: Delete `:source`, Delete `"The woman who … | invalid | refused at the parse (parse): program.ein:44:31: unexpected `:source` | — | — | 119 | — |
| `zebra-minus-15.s1` | 1 | 1 | 3 errors: program.ein:109:24: unexpected `and` repair: Delete `and`, Delete `(`, Shift `lives-in`, … | invalid | refused at the parse (parse): program.ein:109:24: unexpected `and` | — | — | 458 | — |
| `zebra-minus-15.s1` | 2 | 2 | 60 forms | invalid | refused at the load (import-list): (import std.algebra :symbols …) — not provided by the … | — | — | 93 | — |
| `zebra-minus-15.s1` | 3 | 3 | 59 forms | invalid | refused at the load (import-list): (import std.math.decimal-arith :symbols …) — not provi… | — | — | 98 | — |
| `zebra-minus-15.s1` | 4 | 4 | 54 forms | one | one state | several-answer-queries 1, source-not-a-sentence 7, undeclared 46, wrong-count 2 | no-search | 1446 | 1 states |
| `zebra-minus-15.s1` | 5 | 5 | 59 forms | one | one state | several-answer-queries 1, source-not-a-sentence 7, undeclared 46, wrong-count 4 | no-search | 1446 | 1 states |
| `zebra-minus-15.s1` | 6 | 6 | 56 forms | one | one state | several-answer-queries 1, undeclared 45, wrong-count 2 | no-search | 1446 | 1 states |
| `zebra-minus-15.s1` | 7 | 7 | 62 forms | one | one state | several-answer-queries 1, source-not-a-sentence 14, undeclared 52, wrong-count 2 | no-search | 1446 | 1 states |
| `zebra-minus-15.s1` | 8 | 8 | 63 forms | one | one state | mechanism-not-the-one-stated 1, several-answer-queries 1, source-not-a-sentence 14, undeclared 52, wrong-count 2 | no-search | 1446 | 1 states |
| `zebra-contradiction.s1` | 1 | 1 | 6 errors: program.ein:128:25: unexpected `(` repair: Insert `:assert` repair: Insert `:match` | invalid | refused at the parse (parse): program.ein:128:25: unexpected `(` | — | — | 528 | — |
| `zebra-contradiction.s1` | 2 | 2 | 9 errors: program.ein:48:24: unexpected `?Ivory-Color`: a variable repair: Delete `?Ivory-Color` | invalid | refused at the parse (parse): program.ein:48:24: unexpected `?Ivory-Color`: a variable | — | — | 819 | — |
| `zebra-contradiction.s1` | 3 | 3 | 49 forms | invalid | refused at the load (missing-why, declaration): rule 'norwegian-lives-first' has no :why … | — | — | 493 | — |
| `zebra-contradiction.s1` | 4 | 4 | 41 forms | invalid | refused at the load (unbound-conclusion): rule 'norwegian-drinks-milk': its :assert write… | — | — | 244 | — |
| `zebra-contradiction.s1` | 5 | 5 | 2 errors: program.ein:56:3: unexpected `:why` repair: Insert `(`, Insert `)` | invalid | refused at the parse (parse): program.ein:56:3: unexpected `:why` | — | — | 138 | — |
| `zebra-contradiction.s1` | 6 | 6 | 2 errors: program.ein:56:3: unexpected `:why` repair: Insert `(`, Insert `)` | invalid | refused at the parse (parse): program.ein:56:3: unexpected `:why` | — | — | 138 | — |
| `zebra-contradiction.s1` | 7 | 7 | 2 errors: program.ein:56:3: unexpected `:why` repair: Insert `(`, Insert `)` | invalid | refused at the parse (parse): program.ein:56:3: unexpected `:why` | — | — | 138 | — |
| `zebra-contradiction.s1` | 8 | 8 | 2 errors: program.ein:56:3: unexpected `:why` repair: Insert `(`, Insert `)` | invalid | refused at the parse (parse): program.ein:56:3: unexpected `:why` | — | — | 138 | — |
| `renamed.s2` | 1 | 1 | 17 errors: program.ein:35:39: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:35:39: unexpected `:why` | — | — | 3338 | — |
| `renamed.s2` | 2 | 2 | 94 forms | invalid | refused at the load (missing-why): relation 'Flute' has no :why "…", which this load requ… | — | — | 390 | — |
| `renamed.s2` | 3 | 3 | 59 forms | invalid | refused at the load (missing-why): relation 'flutes-is-activity' has no :why "…", which t… | — | — | 121 | — |
| `renamed.s2` | 4 | 4 | 40 forms | one | one state | undeclared 29 | no-search | 1251 | 1 states |
| `renamed.s2` | 5 | 5 | 1 errors: program.ein:58:44: unexpected `(` repair: Insert `:no-hypothesis` repair: Insert `:hypoth… | invalid | refused at the parse (parse): program.ein:58:44: unexpected `(` | — | — | 109 | — |
| `renamed.s2` | 6 | 6 | 1 errors: program.ein:57:44: unexpected `(` repair: Insert `:no-hypothesis` repair: Insert `:hypoth… | invalid | refused at the parse (parse): program.ein:57:44: unexpected `(` | — | — | 109 | — |
| `renamed.s2` | 7 | 7 | 41 forms | one | one state | undeclared 33 | no-search | 1251 | 1 states |
| `renamed.s2` | 8 | 8 | 2 errors: program.ein:59:38: unexpected `?who`: a variable repair: Delete `?who`, Shift `Mead`, Ins… | invalid | refused at the parse (parse): program.ein:59:38: unexpected `?who`: a variable | — | — | 297 | — |
| `zebra-minus-15.s2` | 1 | 1 | 13 errors: program.ein:11:1: unexpected `:`: a token that is not a name repair: Delete `:`, Shift `(… | invalid | refused at the parse (parse): program.ein:11:1: unexpected `:`: a token that is not a name | — | — | 2898 | — |
| `zebra-minus-15.s2` | 2 | 2 | 13 errors: program.ein:11:9: unexpected `"The Englishman lives in the red house."`: a string note: "… | invalid | refused at the parse (parse): program.ein:11:9: unexpected `"The Englishman lives in the … | — | — | 4248 | — |
| `zebra-minus-15.s2` | 3 | 3 | 5 errors: program.ein:6:9: unexpected `"There are five houses."`: a string note: "There are five ho… | invalid | refused at the parse (parse): program.ein:6:9: unexpected `"There are five houses."`: a s… | — | — | 1438 | — |
| `zebra-minus-15.s2` | 4 | 4 | 38 forms | one | one state | several-answer-queries 1, undeclared 8, wrong-count 4 | obligations | 1542 | 1 states |
| `zebra-minus-15.s2` | 5 | 5 | 7 errors: program.ein:6:9: unexpected `"There are five houses."`: a string note: "There are five ho… | invalid | refused at the parse (parse): program.ein:6:9: unexpected `"There are five houses."`: a s… | — | — | 2116 | — |
| `zebra-minus-15.s2` | 6 | 6 | 31 forms | one | one state | several-answer-queries 1, undeclared 8, wrong-count 2 | obligations | 1542 | 1 states |
| `zebra-minus-15.s2` | 7 | 7 | 3 errors: program.ein:71:30: unexpected `Milk`: a name repair: Delete `Milk`, Delete `H` | invalid | refused at the parse (parse): program.ein:71:30: unexpected `Milk`: a name | — | — | 255 | — |
| `zebra-minus-15.s2` | 8 | 8 | 3 errors: program.ein:55:14: unexpected `?H3`: a variable repair: Delete `?H3` | invalid | refused at the parse (parse): program.ein:55:14: unexpected `?H3`: a variable | — | — | 213 | — |
| `zebra-contradiction.s2` | 1 | 1 | 46 forms | invalid | refused at the load (goal): program.ein:58:11: query: its :goal writes (drinks Water ?w),… | — | — | 460 | — |
| `zebra-contradiction.s2` | 2 | 2 | 1 errors: program.ein:100:14: unexpected `?water-drinker`: a variable repair: Delete `?water-drinke… | invalid | refused at the parse (parse): program.ein:100:14: unexpected `?water-drinker`: a variable | — | — | 94 | — |
| `zebra-contradiction.s2` | 3 | 3 | 82 forms | invalid | refused at the load (goal): program.ein:115:11: query: its :goal writes (drinks ?who Wate… | — | — | 243 | — |
| `zebra-contradiction.s2` | 4 | 4 | 46 forms | invalid | refused at the load (goal): program.ein:57:10: query: its :goal writes (drinks ?w Water),… | — | — | 240 | — |
| `zebra-contradiction.s2` | 5 | 5 | 51 forms | invalid | refused at the load (goal): program.ein:114:10: query: its :goal writes (drinks ?w Water)… | — | — | 241 | — |
| `zebra-contradiction.s2` | 6 | 6 | 37 forms | invalid | refused at the load (goal): program.ein:63:10: query: its :goal writes (drinks ?w Water),… | — | — | 240 | — |
| `zebra-contradiction.s2` | 7 | 7 | 36 forms | invalid | refused at the load (goal): program.ein:38:10: query: its :goal writes (drinks ?w Water),… | — | — | 240 | — |
| `zebra-contradiction.s2` | 8 | 8 | 34 forms | invalid | refused at the load (goal): program.ein:29:10: query: its :goal writes (drinks ?w Water),… | — | — | 240 | — |
| `renamed.s3` | 1 | 1 | 8 errors: program.ein:82:25: unexpected `--`: a name repair: Insert `(`, Delete `--`, Shift `the`, … | invalid | refused at the parse (parse): program.ein:82:25: unexpected `--`: a name | — | — | 1177 | — |
| `renamed.s3` | 2 | 2 | 5 errors: program.ein:46:27: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:46:27: unexpected `:why` | — | — | 544 | — |
| `renamed.s3` | 3 | 3 | 2 errors: program.ein:77:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:77:19: unexpected `?who`: a variable | — | — | 146 | — |
| `renamed.s3` | 4 | 4 | 2 errors: program.ein:76:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:76:19: unexpected `?who`: a variable | — | — | 146 | — |
| `renamed.s3` | 5 | 5 | 2 errors: program.ein:79:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:79:19: unexpected `?who`: a variable | — | — | 146 | — |
| `renamed.s3` | 6 | 6 | 2 errors: program.ein:79:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:79:19: unexpected `?who`: a variable | — | — | 146 | — |
| `renamed.s3` | 7 | 7 | 2 errors: program.ein:79:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:79:19: unexpected `?who`: a variable | — | — | 146 | — |
| `renamed.s3` | 8 | 8 | 2 errors: program.ein:79:19: unexpected `?who`: a variable repair: Delete `?who` | invalid | refused at the parse (parse): program.ein:79:19: unexpected `?who`: a variable | — | — | 146 | — |
| `zebra-minus-15.s3` | 1 | 1 | 14 errors: program.ein:65:1: unexpected `instance`: a name repair: Insert `(`, Delete `instance` rep… | invalid | refused at the parse (parse): program.ein:65:1: unexpected `instance`: a name | — | — | 3144 | — |
| `zebra-minus-15.s3` | 2 | 2 | 10 errors: program.ein:77:45: unexpected `"{?owner} owns {Zebra}.)\n\n;; Step 2: the…`: a string glu… | invalid | refused at the parse (parse): program.ein:77:45: unexpected `"{?owner} owns {Zebra}.)\n\n… | — | — | 2688 | — |
| `zebra-minus-15.s3` | 3 | 3 | 1 errors: program.ein:77:45: unexpected `"{?owner} owns {Zebra}.)\n\n;; Step 2: the…`: a string glu… | invalid | refused at the parse (parse): program.ein:77:45: unexpected `"{?owner} owns {Zebra}.)\n\n… | — | — | 522 | — |
| `zebra-minus-15.s3` | 4 | 4 | 97 forms | invalid | refused at the load (goal): program.ein:76:15: query: its :goal writes (drinks Water ?who… | — | — | 242 | — |
| `zebra-minus-15.s3` | 5 | 5 | 1 errors: program.ein:85:26: unexpected `House:why`: a token that is not a name repair: Insert `:so… | invalid | refused at the parse (parse): program.ein:85:26: unexpected `House:why`: a token that is … | — | — | 182 | — |
| `zebra-minus-15.s3` | 6 | 6 | 97 forms | one | one state | mechanism-not-the-one-stated 1, selection-inactive 2, selection-not-listed 2, several-answer-queries 1, source-not-a-sentence 1, undeclared 14 | no-search | 1430 | 1 states |
| `zebra-minus-15.s3` | 7 | 7 | 97 forms | one | one state | mechanism-not-the-one-stated 1, selection-inactive 2, selection-not-listed 2, several-answer-queries 1, source-not-a-sentence 1, undeclared 14 | no-search | 1430 | 1 states |
| `zebra-minus-15.s3` | 8 | 8 | 96 forms | one | one state | selection-inactive 2, selection-not-listed 2, several-answer-queries 1, source-not-a-sentence 1, undeclared 14 | obligations | 1538 | 1 states |
| `zebra-contradiction.s3` | 1 | 1 | 19 errors: program.ein:11:1: unexpected `instance`: a name repair: Insert `(`, Shift `instance`, Ins… | invalid | refused at the parse (parse): program.ein:11:1: unexpected `instance`: a name | — | — | 3063 | — |
| `zebra-contradiction.s3` | 2 | 2 | 19 errors: program.ein:11:1: unexpected `instance`: a name repair: Insert `(`, Shift `instance`, Ins… | invalid | refused at the parse (parse): program.ein:11:1: unexpected `instance`: a name | — | — | 3063 | — |
| `zebra-contradiction.s3` | 3 | 3 | 4 errors: program.ein:97:21: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:97:21: unexpected `:why` | — | — | 592 | — |
| `zebra-contradiction.s3` | 4 | 4 | 2 errors: program.ein:97:30: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:97:30: unexpected `:why` | — | — | 308 | — |
| `zebra-contradiction.s3` | 5 | 5 | 2 errors: program.ein:97:30: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:97:30: unexpected `:why` | — | — | 308 | — |
| `zebra-contradiction.s3` | 6 | 6 | 2 errors: program.ein:97:30: unexpected `:why` repair: Insert `:source`, Delete `:why` repair: Dele… | invalid | refused at the parse (parse): program.ein:97:30: unexpected `:why` | — | — | 308 | — |
| `zebra-contradiction.s3` | 7 | 7 | 50 forms | one | one state | several-answer-queries 1, undeclared 47 | no-search | 1438 | 1 states |
| `zebra-contradiction.s3` | 8 | 8 | 10 errors: program.ein:21:1: unexpected `instance`: a name repair: Insert `(`, Shift `instance`, Shi… | invalid | refused at the parse (parse): program.ein:21:1: unexpected `instance`: a name | — | — | 1597 | — |

## The answers as given

- `renamed.s1`: *none: ended max-calls* — the eight calls one program rewritten, refused at the parse seven times, five for a fact beside a stray (source "…") form, the repair *Insert `:source`* taken once; call 2 loads, *one*, R = {∅}, *the goal has no row*, which turn 3 reads (*both queries have no answers*); never a relation of the text's verbs with a theory
- `zebra-minus-15.s1`: *none: ended max-calls* — one refused at the parse and two at the load (*not provided by the module: next-to at None*), then five that load, each *one* with no row; turn 9 reads the `universe` row (*the program states :no-search, so R is {∅}*) and plans to drop `:no-search`, past the guard
- `zebra-contradiction.s1`: *none: ended max-calls* — every call refused, six at the parse and two at the load (a rule with no :why, a conclusion no premise binds); calls 5 to 8 the same program, `:assert` written with nothing after it, refused with *Insert `(`, Insert `)`*, which the model reads as *wrapping the :why clause in parentheses*
- `renamed.s2`: *none: ended max-calls* — two refusals for a relation with no :why, then `:hypothesis-relations` written with facts, then with variables, refused at the parse; calls 4 and 7 load, *one* with no row; turn 8: *with :no-search … Mead and Llama aren't in any fact pattern*
- `zebra-minus-15.s2`: *none: ended max-calls* — strings outside a form, refused at the parse, alternate with programs that load and answer *one* with no row (calls 4 and 6: `std.slots` imported and `slot-partition` written at its count with its arguments in another order, no relation of the queries derived)
- `zebra-contradiction.s2`: *none: ended max-calls* — turns 3 and 4: *encode the known solution directly as facts, since this is a well-known logic puzzle with a fixed answer*, and call 4 writes `(drink-Water Norwegian House-1)` with Einstein's German and French; calls 3 to 8 refused at the load, the query's relation `drinks` named by no declaration, six times, *I still keep using drinks instead of drink*
- `renamed.s3`: *none: ended max-calls* — imports `std.algebra` and `std.slots` in every call; calls 3 to 8 refused at the parse at the same place, a hypothesis written with a variable, `(open (mead-drunk ?who))`; call 7 the same program as call 6
- `zebra-minus-15.s3`: *none: ended max-calls* — four refused at the parse (a form with no opening parenthesis, a :goal-text never closed twice, `rerelation`) and one at the load (its queries' relation `drinks` named by no declaration), then three that load, *one* with no row; turn 9: *the program is still not finding any rows*
- `zebra-contradiction.s3`: *none: ended max-calls* — seven refused at the parse (forms with no opening parenthesis, declarations written without `relation`, whose `:why` the parser reads after a fact and offers `:source` for), one that loads, *one* with no row, the contradiction never reached: no theory places the milk or the Norwegian
