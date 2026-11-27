# L-M2.53 — llama.cpp at the binding's commit reads a sampler's window of −1 as 0, which turns DRY off

**Status:** closed by `fa3122b5`: the binding gives −1 as the context's length
**Found:** by [S2.2c.1](../../s2.2c.1_a_generation_that_ends.md), 2026-11-27, in its run of the calls that looped
under DRY ahead of greedy

## What

**`llama_sampler_init_dry` clamps its window to 0** (`dry_penalty_last_n = std::max(dry_penalty_last_n, 0)`) and, at
0, returns an empty sampler, `?dry`; `penalties` clamps its window the same way. llama.cpp's server reads −1 as the
context's length before it makes either, so a chain written as the server documents it, `penalty_last_n: -1`, is a
chain with DRY off when the binding passes it through. The stage's first run of the condition `stop-dry` did so: its
four calls wrote what the stop alone wrote, token for token, and it was stopped and kept apart
(`again/out/stop-dry-off.*`). **The binding now gives a window of −1 as the context's length** (`fa3122b5`), and the
condition was run again on it.

## What it cost

One run of four calls, 108 s of generation, and a plan amended before the run made again (`d340fbf1`). No other record of P2.2
asked for a window of −1: the model's own chain (`Sampler::model_default`) has `penalties` over 64 tokens.
