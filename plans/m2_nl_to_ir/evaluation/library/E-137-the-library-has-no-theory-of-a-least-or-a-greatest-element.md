# E-137 — The library has no theory of a least or a greatest element

**Kind:** gap
**Status:** open
**Filed:** by [S2.2b.3](../../p2.2b_guided_thinking/s2.2b.3_steps_and_verdict.md), 2026-11-30, on `34233f4c`
**Owner:** none; the next iteration's, beside [Q-M2.23](../../open_questions/kernel/Q-M2.23-does-the-library-grow-a-reading-of-a-literal-vocabulary.md)'s
change over time, the other structure the thinking names and the library has no theory of

## What is missing

**A structure the guided thinking names, for which the catalogue has no entry and the library no theory**: the
least or the greatest element of an order. *Who is the youngest?* asks the person older than nobody. The thinking of
the one call, asked every question (S2.2b.3's `whole-guided`), names the order under `## Orders` (`is-older-than: the
persons, Ann to Cy: ranking`) and the dependency under `## Dependencies`, and finds no selection for it: it marks
`missing: the youngest is the one who is not older than the other` and reaches for the calculator's comparison. The
hand's step 3 writes the rule itself, with an `absent` premise (`youngest-is-older-than-nobody`). `std.algebra` has
`transitive` and no extreme of an order; no module of `std` names a least or a greatest element.

## Evidence

`steps/runs/whole-guided/youngest/run.json`, the thinking (`python3 steps/table.py --thinking whole-guided youngest
whole`); `einaf/contract/youngest/step3.ein`; `grep -i "least\|greatest" stdlib/*.ein` finds no such rule.

## What it costs the application

Every text that asks for an extreme (the youngest, the first, the most) needs a rule of the program's own with an
`absent` premise, which a model writes rarely and the static check reads: a library entry would be a selection the
thinking could name, as it names `transitive`.
