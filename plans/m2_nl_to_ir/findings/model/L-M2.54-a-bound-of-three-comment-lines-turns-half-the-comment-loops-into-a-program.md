# L-M2.54 — A bound of three comment lines turns half the comment loops into a program, most of them refused at the load, and the rest into a loop of forms

**Status:** open, a measurement
**Found:** by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md), 2026-11-27, making again the 11 calls that looped
under a step's grammar, each with the stop on a loop and its grammar bounded to 3 comment lines in a row
**Owner:** [Q-M2.31](../../open_questions/model/Q-M2.31-does-a-step-s-grammar-bound-the-comment-lines-the-model-writes.md),
for the user

## What

**With no model** (`again/bound.sh`): read through its grammar bounded to three, token by token by llama.cpp's
grammar sampler, every loop in comment lines is refused early, at its 41st to 434th token (10 of the 11 calls; the
11th, `boxes12`'s step 3, loops inside a rule's `:match` and is never refused); and of S2.2.4's 42 calls under the
steps' grammars that ended by themselves, **4 would have been refused too** (`boxes12` and `boxes13`'s step 2,
`youngest` and the Zebra puzzle's step 3, which write four comment lines or more in a row).

**With the model, the bound and the stop** ([the again tables](../../p2.2c_decoding_and_model_alone/again/tables.md), condition `stop-bound`): of the
11 calls,

- **5 end their turn with a program** (`unused`'s step 3, `boxes13`'s 2b, `pencils`' 3; the module-dir `boxes12`'s 2
  and `boxes13`'s 3), each in 141 to 622 tokens; **4 of the 5 are refused at the load**, each for a fault of the
  model's own (a rule's conclusion with a variable no premise binds, three times; a short name bound to two full names,
  as the budget's output was too); the fifth, `boxes13`'s 2b, one rule, loads;
- **5 loop again**, the stop ending them at 412 to 973 tokens: `unused`'s step 2 and S2.2.4's `boxes13` step 3 inside a
  form, so that a reading of the forms before a cut keeps fewer forms than the budget's did (`unused`'s step 2: 0
  where the budget's kept 21); `youngest`'s step 2, the one shot's library `boxes13` step 3 and `bystander`'s step 2 in whole
  forms, repeats the one shot drops, `youngest`'s cut inside its last so that it does not parse as it stands;
- **1 is the same loop**, `boxes12`'s step 3, inside a form, which the bound does not reach.

The 11 calls took 97 s and 5 386 tokens, where under the stop alone they took 240 s and 13 691; the grammar refused
the model's first choice 2 to 18 times a call, against 0 to 15 under the stop alone.

## What it says

**The bound moves the model off its comments, and where it lands is the model's**: a rule written at once, with the
faults a rule written with no thinking has, or a loop of forms. It is no stand-in for a thinking with a place of its
own (P2.2b), and it changes outputs that ended by themselves.
