# E-134 — The facts budget does not bound a description's memory: a program whose blind H is 1 377 candidates, each state one fact beyond root, grows by 100 to 200 MB a second, and a one shot that asked it twice reached 26 GB of the host's 32

**Kind:** weakness as the application met it (a resource bound); nothing claimed wrong of an answer
**Status:** open, for the user: whether a description should be bounded by memory, or the budget read so
**Filed:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29, on the engine of `8e4513b8` (the gate
profile's `ein 0.1.0`) and EinAf `dbfa9d50`
**Owner:** the iteration of Ein, with the user; EinAf's clock bounds its own calls

## What

One of S2.2f.3's one shots (`rules-start` on S2.2.4's `unused`, `einaf from-text --start …`) ran its kernel work for
six and a half minutes and grew to **26.3 GB of resident memory, on a host of 32 GB with 0.5 GB left**, and was killed
by the stage. Made again call by call (each generation once, replayed between), its complete program is steps 1 and
2 (step 3 looped and kept no form), 30 forms, no mechanism stated, so H is the blind enumerator's, **1 377
candidates**:

```ein
(have Bob (n z 5) apple :source "Bob has 5 apples.")
(have Alice (n z 7) apple :source "Alice has 7 apples.")
(have Carol (n z 9) apple :source "Carol has 9 apples and a box that holds 3.")
(have Carol (n z 9) (the box (hold (n z 3))) :source "Carol has 9 apples and a box that holds 3.")
(give_to Bob (n z 2) apple Alice :source "Bob gave 2 apples to Alice.")
(query :goal (have Bob ?x5 apple) :goal-text "How many apples does Bob have? {?x5}.")
(relation have Thing Thing Thing :why "{?3} have {?4} {?5}")
(relation give_to Thing Thing Thing Thing :why "{?3} give to {?4} {?5} {?6}")
(relation hold Thing :why "hold {?3}")
(relation the Thing Clause :why "the {?3}, {?4}")
(relation instance Thing Kind :why "{?3} is a {?4}")
(relation person-and-thing Person Thing :why "a {?3} and a {?4}")
(relation apple-and-thing apple Thing :why "a {?3} and a {?4}")
(relation box-and-thing box Thing :why "a {?3} and a {?4}")
(type Person T)
(type Thing T)
(type apple T)
(type box T)
(instance Bob Person :source "Bob has 5 apples.")
(instance Alice Person :source "Alice has 7 apples.")
(instance Carol Person :source "Carol has 9 apples and a box that holds 3.")
(instance apple apple :source "Bob has 5 apples.")
(instance apple apple :source "Alice has 7 apples.")
(instance apple apple :source "Carol has 9 apples and a box that holds 3.")
(instance box box :source "Carol has 9 apples and a box that holds 3.")
(give_to Bob (n z 2) apple Alice)
(import std.math.decimal-arith :symbols (sub diff-of))
(import std.math.decimal :symbols (n))
(import std.math.arith :symbols (z))
```

- `ein solve --single`: *Ambiguity*, two saturations, at once. `ein show hyps`: 1 377 lines.
- **`ein solve` (a description) and `ein solve --count`: past 6 GB of resident memory in 56 s**, each, with the
  default `--region-budget` of 2²⁰ facts, killed there by the stage (the kernel had not stopped).
- **`einaf outcome FILE -T 10`** (EinAf's bounded call, a description): *not decided, the clock ran out*, at 10.7 s
  and 0.95 GB. **`-T 60`, the one shot's clock**: still running at 73 s, 16 GB, killed there by the stage: **the clock
  did not end it**. The one shot asks `--no-search`, `--single` and then, its one class a lower bound, a description
  (`einaf::answer::needs_description`) under that clock; it ran six and a half minutes.

So two bounds do not hold here. **The facts budget**: the description holds what it visits, and where a state adds
one fact to root, 2²⁰ facts are a million states, and memory runs out first. **The clock**: the kernel reads the
deadline where it reads it (a saturation, the downset's walk); past some point of the description's work, which this
entry does not locate, it is not read, so a clock that ends the call at 10 s does not at 60 s.

## For the iteration of Ein

A bound the host feels: a description (and `--count`) that stops where its memory would pass a limit, *not decided*
as a budget stops it, or a budget in nodes beside the budget in facts; and the deadline read through every phase of
a description, so that EinAf's clock is the bound its record says. The default budget is the user's ruling; this
program is within it and still exhausts the host. EinAf, for its part, could bound a one shot's resident memory.
