# The calls that looped, run again

Written by `again/analyse.py` from `again/out/` (run.sh's records, judge.py's runs). A row a call and a
condition; `budget` is the generation P2.2 recorded. **tokens**, **stop**, **cycle** (where the tail the stop
ended began, and its period), **s** (the generation's wall time), **refused** (the tokens whose first choice the
grammar refused, `chosen_again`); **wrote**: *a program* (its turn ended, forms written), *the same loop* (the
stop found the budget's cycle), *another loop*, *nothing* (no form), *the budget* (no stop); **repeats**: what
the cycle is made of. **The step as its stage read it**: S2.2.4's rows by `einaf steps run --cut end`, its
output as it stands; S2.2.5's by `einaf from-text --cut keep-forms`, the forms before a cut; then the forms
parsed or kept, and the step's program at root (`--no-search`), the writer of H and the check's findings, on
today's code, the run's earlier calls replayed in order.

| row | call | step | condition | tokens | stop | cycle | s | refused | wrote | repeats | the step as read | at root | H | findings |
|---|---|---|---|---:|---|---|---:|---:|---|---|---|---|---|---:|
| r01 | a1 | 2 | budget | 12288 | max-tokens |  | 215.8 | 1 | the budget | comment lines | 13 forms | not-decided | blind (1103) | 4 |
| r01 | a1 | 2 | stop | 793 | loop | 117 from 325 | 13.2 | 1 | the same loop | comment lines | 13 forms | not-decided | blind (1103) | 4 |
| r01 | a1 | 2 | stop-bound | 770 | loop | 82 from 442 | 13.0 | 2 | another loop | whole forms | does not parse: step 2:71:1: unexpected end of input |  |  |  |
| r01 | a1 | 2 | stop-dry | 876 | end-of-turn |  | 14.9 | 2 | a program |  | 13 forms | not-decided | blind (831) | 0 |
| r02 | a2 | 2 | budget | 12288 | max-tokens |  | 216.5 | 5 | the budget | comment lines | 21 forms | not-decided | blind (816) | 0 |
| r02 | a2 | 2 | stop | 4675 | loop | 628 from 2163 | 79.9 | 5 | the same loop | comment lines | 21 forms | not-decided | blind (816) | 0 |
| r02 | a2 | 2 | stop-bound | 412 | loop | 65 from 152 | 8.0 | 18 | another loop | inside a form | does not parse: step 2:26:1: unexpected end of input |  |  |  |
| r02 | a2 | 2 | stop-dry | 460 | end-of-turn |  | 7.9 | 1 | a program |  | 21 forms | not-decided | blind (612) | 8 |
| r03 | a3 | 3 | budget | 12288 | max-tokens |  | 241.2 | 0 | the budget | comment lines | 0 forms | not-decided | blind (816) | 1 |
| r03 | a3 | 3 | stop | 465 | loop | 93 from 93 | 8.7 | 0 | the same loop | comment lines | 0 forms | not-decided | blind (816) | 1 |
| r03 | a3 | 3 | stop-bound | 293 | end-of-turn |  | 5.6 | 5 | a program |  | 3 forms | invalid | None (0) | 0 |
| r03 | a3 | 3 | stop-dry | 3957 | loop | 11 from 3893 | 75.7 | 0 | another loop | comment lines | 0 forms | not-decided | blind (816) | 1 |
| r04 | a4 | 3 | budget | 12288 | max-tokens |  | 217.7 | 9 | the budget | inside a form | does not parse: step 3:10:1: unexpected end of input |  |  |  |
| r04 | a4 | 3 | stop | 281 | loop | 27 from 173 | 5.1 | 9 | the same loop | inside a form | does not parse: step 3:10:1: unexpected end of input |  |  |  |
| r04 | a4 | 3 | stop-bound | 281 | loop | 27 from 173 | 5.2 | 9 | the same loop | inside a form | does not parse: step 3:10:1: unexpected end of input |  |  |  |
| r04 | a4 | 3 | stop-dry | 210 | end-of-turn |  | 3.8 | 6 | a program |  | 3 forms | not-decided | no-search (0) | 1 |
| r05 | a5 | 2b | budget | 12288 | max-tokens |  | 218.2 | 2 | the budget | comment lines | 0 forms | not-decided | blind (306) | 8 |
| r05 | a5 | 2b | stop | 1122 | loop | 123 from 630 | 19.3 | 2 | the same loop | comment lines | 0 forms | not-decided | blind (306) | 8 |
| r05 | a5 | 2b | stop-bound | 141 | end-of-turn |  | 2.5 | 6 | a program |  | 1 forms | not-decided | blind (306) | 8 |
| r05 | a5 | 2b | stop-dry | 12288 | max-tokens |  | 221.5 | 18 | the budget |  | 0 forms | not-decided | blind (306) | 8 |
| r06 | a6 | 3 | budget | 12288 | max-tokens |  | 242.7 | 0 | the budget | comment lines | 0 forms | not-decided | blind (306) | 9 |
| r06 | a6 | 3 | stop | 741 | loop | 123 from 249 | 14.2 | 0 | the same loop | comment lines | 0 forms | not-decided | blind (306) | 9 |
| r06 | a6 | 3 | stop-bound | 458 | loop | 9 from 394 | 9.1 | 15 | another loop | inside a form | does not parse: step 3:22:1: unexpected end of input |  |  |  |
| r06 | a6 | 3 | stop-dry | 12288 | max-tokens |  | 244.7 | 1 | the budget |  | 0 forms | not-decided | blind (306) | 9 |
| r07 | a7 | 3 | budget | 12288 | max-tokens |  | 218.4 | 1 | the budget | comment lines | 0 forms | not-decided | blind (3232) | 6 |
| r07 | a7 | 3 | stop | 152 | loop | 18 from 80 | 2.9 | 1 | the same loop | comment lines | 0 forms | not-decided | blind (3232) | 6 |
| r07 | a7 | 3 | stop-bound | 622 | end-of-turn |  | 10.9 | 11 | a program |  | 6 forms | invalid | None (0) | 0 |
| r07 | a7 | 3 | stop-dry | 167 | end-of-turn |  | 3.1 | 3 | a program |  | 1 forms | not-decided | no-search (0) | 5 |
| r08 | a2 | 2 | budget | 12288 | max-tokens |  | 216.5 | 5 | the budget | comment lines | 21 forms, 21 kept, 0 repeats dropped | not-decided | blind (816) | 0 |
| r08 | a2 | 2 | stop | 4675 | loop | 628 from 2163 | 79.9 | 5 | the same loop | comment lines | 21 forms, 21 kept, 0 repeats dropped | not-decided | blind (816) | 0 |
| r08 | a2 | 2 | stop-bound | 412 | loop | 65 from 152 | 8.0 | 18 | another loop | inside a form | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r08 | a2 | 2 | stop-dry | 460 | end-of-turn |  | 7.9 | 1 | a program |  | 21 forms | not-decided | blind (612) | 8 |
| r09 | a4 | 3 | budget | 12288 | max-tokens |  | 217.7 | 9 | the budget | inside a form | 1 forms, 1 kept, 0 repeats dropped | not-decided | blind (272) | 2 |
| r09 | a4 | 3 | stop | 281 | loop | 27 from 173 | 5.1 | 9 | the same loop | inside a form | 1 forms, 1 kept, 0 repeats dropped | not-decided | blind (272) | 2 |
| r09 | a4 | 3 | stop-bound | 281 | loop | 27 from 173 | 5.2 | 9 | the same loop | inside a form | 1 forms, 1 kept, 0 repeats dropped | not-decided | blind (272) | 2 |
| r09 | a4 | 3 | stop-dry | 210 | end-of-turn |  | 3.8 | 6 | a program |  | 3 forms | not-decided | no-search (0) | 1 |
| r10 | a5 | 2b | budget | 12288 | max-tokens |  | 218.2 | 2 | the budget | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r10 | a5 | 2b | stop | 1122 | loop | 123 from 630 | 19.3 | 2 | the same loop | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r10 | a5 | 2b | stop-bound | 141 | end-of-turn |  | 2.5 | 6 | a program |  | 1 forms | not-decided | blind (306) | 8 |
| r10 | a5 | 2b | stop-dry | 12288 | max-tokens |  | 221.5 | 18 | the budget |  | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r11 | b1 | 3 | budget | 12288 | max-tokens |  | 218.9 | 12 | the budget | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r11 | b1 | 3 | stop | 1881 | loop | 50 from 1681 | 33.1 | 12 | the same loop | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r11 | b1 | 3 | stop-bound | 973 | loop | 206 from 149 | 17.0 | 12 | another loop | whole forms | 3 forms, 3 kept, 6 repeats dropped | not-decided | blind (306) | 9 |
| r11 | b1 | 3 | stop-dry | 5578 | end-of-turn |  | 98.4 | 12 | nothing |  | 0 forms | not-decided | blind (306) | 9 |
| r12 | a7 | 3 | budget | 12288 | max-tokens |  | 218.4 | 1 | the budget | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r12 | a7 | 3 | stop | 152 | loop | 18 from 80 | 2.9 | 1 | the same loop | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r12 | a7 | 3 | stop-bound | 622 | end-of-turn |  | 10.9 | 11 | a program |  | 6 forms | invalid | None (0) | 0 |
| r12 | a7 | 3 | stop-dry | 167 | end-of-turn |  | 3.1 | 3 | a program |  | 1 forms | not-decided | no-search (0) | 5 |
| r13 | b2 | 2 | budget | 12288 | max-tokens |  | 221.9 | 15 | the budget | comment lines | 18 forms, 18 kept, 0 repeats dropped | invalid | None (0) | 0 |
| r13 | b2 | 2 | stop | 2370 | loop | 306 from 1146 | 41.7 | 15 | the same loop | comment lines | 18 forms, 18 kept, 0 repeats dropped | invalid | None (0) | 0 |
| r13 | b2 | 2 | stop-bound | 436 | end-of-turn |  | 7.9 | 8 | a program |  | 18 forms | invalid | None (0) | 0 |
| r13 | b2 | 2 | stop-dry | 396 | end-of-turn |  | 7.1 | 5 | a program |  | 16 forms | not-decided | blind (918) | 12 |
| r14 | b3 | 3 | budget | 12288 | max-tokens |  | 223.2 | 11 | the budget | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r14 | b3 | 3 | stop | 251 | loop | 25 from 151 | 4.6 | 11 | the same loop | comment lines | 0 forms, 0 kept, 0 repeats dropped |  |  |  |
| r14 | b3 | 3 | stop-bound | 267 | end-of-turn |  | 4.9 | 9 | a program |  | 3 forms | invalid | None (0) | 0 |
| r14 | b3 | 3 | stop-dry | 169 | end-of-turn |  | 3.1 | 7 | a program |  | 1 forms | not-decided | no-search (0) | 3 |
| r15 | b4 | 2 | budget | 12288 | max-tokens |  | 222.0 | 10 | the budget | comment lines | 15 forms, 15 kept, 0 repeats dropped | not-decided | blind (0) | 7 |
| r15 | b4 | 2 | stop | 960 | loop | 40 from 800 | 17.0 | 10 | the same loop | comment lines | 15 forms, 15 kept, 0 repeats dropped | not-decided | blind (0) | 7 |
| r15 | b4 | 2 | stop-bound | 733 | loop | 92 from 365 | 13.0 | 9 | another loop | whole forms | 15 forms, 15 kept, 12 repeats dropped | not-decided | blind (0) | 7 |
| r15 | b4 | 2 | stop-dry | 273 | end-of-turn |  | 4.8 | 0 | a program |  | 15 forms | not-decided | blind (544) | 0 |
| x1 | x1 | whole | budget | 12288 | max-tokens |  | 216.8 | 2 | the budget | whole forms | does not parse: step whole:1088:1: unexpected end of inp |  |  |  |
| x1 | x1 | whole | stop | 221 | loop | 34 from 85 | 4.2 | 2 | the same loop | whole forms | does not parse: step whole:23:1: unexpected end of input |  |  |  |
| x1 | x1 | whole | stop-dry | 419 | loop | 13 from 355 | 7.5 | 2 | another loop | whole forms | does not parse: step whole:33:34: unexpected `"The`: a t |  |  |  |
| x2 | x2 | whole | budget | 12288 | max-tokens |  | 217.7 |  | the budget | whole forms | does not parse: step whole:9:9: unexpected `"There are f |  |  |  |
| x2 | x2 | whole | stop | 933 | loop | 24 from 837 | 15.7 |  | the same loop | whole forms | does not parse: step whole:9:9: unexpected `"There are f |  |  |  |
| x2 | x2 | whole | stop-dry | 669 | loop | 23 from 577 | 11.2 |  | another loop | inside a form | does not parse: step whole:9:9: unexpected `"There are f |  |  |  |

## By condition

A row a judgement (a call judged under S2.2.4's reading and S2.2.5's counts twice); the tokens and the time
are the calls', each call once.

| condition | rows | a program | the same loop | another loop | nothing | the budget | calls | tokens | generation |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| budget | 17 | 0 | 0 | 0 | 0 | 17 | 13 | 159744 | 2891 s |
| stop | 17 | 0 | 17 | 0 | 0 | 0 | 13 | 14845 | 259 s |
| stop-bound | 15 | 7 | 2 | 6 | 0 | 0 | 11 | 5386 | 97 s |
| stop-dry | 17 | 10 | 0 | 3 | 1 | 3 | 13 | 37750 | 704 s |

## The bound with no model

`again/bound.sh`: each call read token by token through its step's grammar bounded to 3 comment lines in a
row, by llama.cpp's grammar sampler with the model's vocabulary; *refused at* is the first token it would have
refused, and the byte of the text its piece begins at. The grammar as recorded refuses none of them.

| call | stop | tokens | refused at |
|---|---|---:|---|
| S2.2.4 boxes12, call 2 | end-of-turn | 229 | token 196, byte 684 |
| S2.2.4 boxes12, call 3 | max-tokens | 12288 | none |
| S2.2.4 boxes13, call 2 | end-of-turn | 736 | token 318, byte 1134 |
| S2.2.4 boxes13, call 3 | max-tokens | 12288 | token 46, byte 196 |
| S2.2.4 boxes13, call 4 | max-tokens | 12288 | token 50, byte 196 |
| S2.2.4 pencils, call 3 | max-tokens | 12288 | token 41, byte 161 |
| S2.2.4 unused, call 2 | max-tokens | 12288 | token 67, byte 230 |
| S2.2.4 unused, call 3 | max-tokens | 12288 | token 55, byte 203 |
| S2.2.4 youngest, call 2 | max-tokens | 12288 | token 315, byte 1147 |
| S2.2.4 youngest, call 3 | end-of-turn | 254 | token 42, byte 154 |
| S2.2.4 zebra, call 3 | end-of-turn | 308 | token 61, byte 226 |
| a1, made again under the stop | loop | 793 | token 315, byte 1147 |
| a2, made again under the stop | loop | 4675 | token 67, byte 230 |
| a3, made again under the stop | loop | 465 | token 55, byte 203 |
| a4, made again under the stop | loop | 281 | none |
| a5, made again under the stop | loop | 1122 | token 46, byte 196 |
| a6, made again under the stop | loop | 741 | token 50, byte 196 |
| a7, made again under the stop | loop | 152 | token 41, byte 161 |
| b1, made again under the stop | loop | 1881 | token 52, byte 227 |
| b2, made again under the stop | loop | 2370 | token 434, byte 1544 |
| b3, made again under the stop | loop | 251 | token 54, byte 224 |
| b4, made again under the stop | loop | 960 | token 366, byte 1282 |

Of the 42 calls of S2.2.4's steps that ended by themselves, the bound refuses 4 (the rows above that ended their turn); 0 are refused by the grammar as recorded.
