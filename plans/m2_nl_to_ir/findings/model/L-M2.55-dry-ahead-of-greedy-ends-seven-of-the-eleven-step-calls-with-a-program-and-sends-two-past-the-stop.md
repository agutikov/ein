# L-M2.55 — DRY ahead of greedy ends 7 of the 11 step calls that looped with a program that loads, and sends 2 to the budget where no cycle is left for the stop

**Status:** open, a measurement
**Found:** by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md), 2026-11-27, making again the calls that looped with
the stop and DRY ahead of greedy (multiplier 0.8, base 1.75, allowed length 2, the whole context, the breakers
`\n : " *`), on `fa3122b5`'s binding ([L-M2.53](../../p2.2c_decoding_and_model_alone/findings/einaf/L-M2.53-llama-cpp-reads-a-samplers-window-of-minus-one-as-zero.md))
**Owner:** [Q-M2.27](../../open_questions/model/Q-M2.27-do-the-phase-s-thinking-runs-stay-greedy-when-greedy-thinking-loops.md)'s
fourth alternative; [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), the arms' chain

## What

[The again tables](../../p2.2c_decoding_and_model_alone/again/tables.md), condition `stop-dry`. Of the 11 calls under a step's grammar:

- **7 end their turn with a program, and every one loads at its step** (`--no-search`, root alive): `youngest`'s and
  `unused`'s step 2 (13 and 21 forms), `boxes12`'s and `pencils`' step 3, the module-dir `boxes12`'s step 2 (16 forms,
  where the budget's 18 were refused at the load), `boxes13`'s step 3 and `bystander`'s step 2, in 167 to 876 tokens.
  The bound's programs, by comparison, were refused at the load four times in five
  ([L-M2.54](L-M2.54-a-bound-of-three-comment-lines-turns-half-the-comment-loops-into-a-program.md));
- **1 ends its turn with no form**, the library `boxes13`'s step 3, after 5 578 tokens of comment lines;
- **1 loops again**, `unused`'s step 3: a near-loop of comment lines whose one word changes each time (*;; We need to
  ensure X is not necessary.*), then an exact one of 11 tokens the stop ends at its 3 957th token;
- **2 run to the budget with no cycle left for the stop**, `boxes13`'s 2b and step 3 (221 s and 245 s): DRY breaks
  each repetition by a token or two, so the text loops without repeating; step 3 writes names no text holds
  (*cmp-select-DDQQQQQQQQQintillionions-1*) and parens by the dozen, inside comment lines.

The Zebra puzzle in one call loops again, under the whole grammar and under none (whole forms from 355, inside a form from 577). The 13 calls
took 704 s and 37 750 tokens, 466 s of them the two that ran to the budget.

**DRY changes every token, not only those of the loop**: `unused`'s step 2 writes 21 forms as the budget's did, with
8 of the check's findings where the budget's had none; `youngest`'s 13 forms have none where the budget's had 4. A
call under DRY is another call, and its program is another program.

## What it says

A sampler against repetition ends more of these calls with a loadable program than the bound does, at the price of a
generation that is no longer the greedy one, and of loops it cannot end and the stop cannot see. Neither is a
default ([the phase's default 2](../../p2.2c_decoding_and_model_alone/README.md#defaults-taken-at-the-plan)).
