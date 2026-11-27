# Q-M2.27 — Do the phase's runs with thinking on stay greedy, when greedy thinking loops?

**Status:** open

**Raised 2026-11-26 by [S2.2.2](../../p2.2_formalizer/s2.2.2_model_runtime.md)**, from its first experiment and its probe
([the probe's report](../../p2.2_formalizer/model_runtime/README.md)).

**The question.** The phase's own runs are greedy (the phase's default 7), so that one run is the whole
distribution. With thinking on, greedy decoding of `qwen3.5:4b` falls into a repetition loop: the first experiment's
thinking settled its answer (copy the example) by its 2 500th token, then repeated one cycle of 163 tokens from its
6 154th to the budget of 55 000, and wrote no program; the model alone on the Zebra text solved the puzzle in its
thinking by about its 5 900th token, then looped from its 6 459th to the budget of 65 000 and wrote no answer; and
**every one of the probe's 34 other runs with thinking on** (the library and theory-given conditions, step 1) ended
the same way, a cycle of 11 to 911 tokens begun between its 249th and its 8 901st, repeated to the budget of 16 384
(one, a block whose heading it numbers): no program in 36 runs. The model's card asks for sampling with thinking on,
and warns against greedy decoding for this reason. Does the phase keep greedy
decoding for its thinking-on runs?

**The default taken**: yes. Greedy stays the phase's, as its default 7 says, and **the record names every loop** (the
token it began at, its period) and counts the runs the budget stopped; no generation is cut short by EinAf. The
arms' chain stays [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md)'s, whose default is the model's own, and the one
shot runs under it unchanged; a thinking arm is not compared with a non-thinking one under greedy decoding.

**What the default costs.** A thinking-on run is a run the budget stops: what it measures is where the model loops,
not what it writes, and a thinking arm under greedy decoding writes nothing. Each loop costs its budget, five minutes
for 16 384 tokens.

**The alternatives.**

1. **Greedy, the loop recorded** (the default).
2. **The model's own chain for every thinking-on run** (presence penalty 1.5, top-k 20, top-p 0.95, temperature 1),
   seeded, several seeds a run: the distribution, at the price of several runs where one stood.
3. **Greedy with a stop on a loop**: a cycle of the same tokens repeated a fixed number of times ends the generation
   with a stop of its own, `loop`, which changes no token before it, so a run is greedy up to its loop and costs no
   more than its loop's start.
4. **Greedy with a repetition or presence penalty** in the chain, which changes the tokens before the loop too.

**What bears on it.** [S2.5.2](../../p2.5_harness/s2.5.2_baselines.md), which owns the arms' chain; P2.6's
thinking ablation; [Q-M2.14](Q-M2.14-what-runs-the-model.md)'s control of the sampler
chain, which the binding gives (any of the four is a request's `sampler` field).

**Measured by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md)** (2026-11-27), for
the user; the question is not ruled. **The third alternative now exists**: a request's `loop_stop`, `--loop-stop` on
`einaf steps run` and `einaf from-text`, which ends a generation where its tail is one cycle of tokens four times over,
over 64 tokens or more, and changes no token before it
([L-M2.50](../../p2.2c_decoding_and_model_alone/findings/einaf/L-M2.50-a-stop-on-a-loop-ends-every-recorded-loop-and-no-generation-that-ended-by-itself.md)).
On the probe's 36 runs with thinking on it ends 35, at their 701st to 12 545th token, 106 848 of the 660 672 tokens
they generated (16.2 %); the 36th, line 32, loops on a block whose heading counts up, which no exact cycle names, and
runs to its budget as before ([L-M2.51](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.51-a-block-whose-heading-counts-up-is-a-loop-no-exact-cycle-names.md)).
A thinking that loops then costs its loop's start and four cycles; what it measures is still where the model loops,
and a stopped thinking writes no answer. The phase's own greedy runs ask for the stop (P2.2c's default 1), which is
this question's third alternative taken for those runs alone; whether every run does is
[Q-M2.60](../../p2.2c_decoding_and_model_alone/open_questions/model/Q-M2.60-does-every-run-of-einaf-ask-for-the-stop-on-a-loop.md).

**Measured again by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md)** (2026-11-27), the
model alone on five puzzle texts, thinking on, a budget of 65 000 tokens; the question is not ruled
([L-M2.59](../../p2.2c_decoding_and_model_alone/findings/model/L-M2.59-greedy-thinking-loops-before-an-answer-on-every-text-and-the-model-s-own-chain-ends-every-thinking.md)).
**Greedy with the stop**: 5 runs, 5 loops (cycles of 12 to 196 tokens begun at 5 122 to 11 561), no answer printed;
two had both answers in their thinking and looped weighing their wording, 84 to 187 s a run. **The model's own
chain** (the second alternative), seeds 1 to 5 on each text: 25 runs, **no loop, every thinking ended by itself**
(8 238 to 22 529 tokens, a median of 14 300 tokens and 238 s), an answer in each, 9 of them right (the Zebra text 5,
the unseen puzzle 4, and none on the edits or the renamed puzzle). On these texts greedy thinking measures where the
model loops; the chain measures what it answers.
