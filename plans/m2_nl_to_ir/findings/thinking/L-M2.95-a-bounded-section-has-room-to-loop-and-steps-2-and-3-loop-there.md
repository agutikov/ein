# L-M2.95 — A bounded section has room to loop, and steps 2 and 3 loop there

**Status:** open
**Found:** by [S2.2b.3](../../p2.2b_guided_thinking/s2.2b.3_steps_and_verdict.md), 2026-11-30, in its condition `steps-guided`
([`steps/README.md`](../../p2.2b_guided_thinking/steps/README.md))
**Owner:** [Q-M2.48](../../open_questions/model/Q-M2.48-where-does-guided-thinking-enter-the-formalizer-and-the-arms.md)

## What

The phase's plan held that *a bounded section has nowhere to loop*. The thinking's grammar bounds a section to 40
lines of 200 characters (`einaf::grammar::thinking::Bounds::STAGE`), which every analysis by hand fits (30 lines at
most); **four repeats of a line fit in it, and greedy decoding repeats one**. Held to the grammar under the second
guide, step 1's thinking closed on 15 of 16 items (S2.2b.2); **steps 2 and 3's closed on 5 of 20 calls**: step 2's
thinking looped inside a section on 10 of 15 items, step 3's on all 5 that reached it, and the stop on a loop ended
each call with no program, so the one shot stopped there. The seating's step 2:

```text
## Groups
The text groups Ann, Bob, and Cy into a row of three chairs. The relation is sit-in-a-row. The members are whole (the text names every member).
The chairs are First and Middle. There is a Third chair implied by "row of three chairs" but not named.
…
The text does not name the Third chair's relation to First or Middle.
The text does not name the Third chair's relation to First or Middle.
The text does not name the Third chair's relation to First or Middle.
```

## Evidence

`steps/runs/steps-guided/ITEM/` (this host's): `python3 steps/table.py --steps`, each step's stop and whether its
thinking closed; `python3 steps/table.py --thinking steps-guided seating 2`.

## What it costs

On steps 2 and 3, whose prompts hold the catalogue (12 000 tokens and more), the held thinking ends no better than an
unguided one ends on step 1; a grammar bounds the length of a loop, not its being. A section's bound small enough to
leave no room for four repeats would cut the Zebra puzzle's analysis by hand (30 lines).
