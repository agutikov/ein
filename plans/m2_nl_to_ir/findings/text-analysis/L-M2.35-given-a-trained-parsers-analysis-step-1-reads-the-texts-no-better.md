# L-M2.35 — Given a trained parser's analysis, as text or as facts, the model's step 1 reads the six texts no better than with none: what the parser read right the model does not carry into its facts

**Status:** open
**Found:** by [S2.2f.3](../../p2.2f_text_analysis/s2.2f.3_step1_with_the_analysis.md), 2026-11-29
**Owner:** [S2.2f.4](../../p2.2f_text_analysis/s2.2f.4_verdict.md); then [P2.2d](../../p2.2d_formalizer_corrected/README.md) (what step 1
is given) and [S2.6.4](../../p2.6_ablations/s2.6.4_representation_ablations.md)

## What

Step 1 of the six texts with steps by hand, `qwen3.5:4b` thinking off and greedy under step 1's grammar, the stop on a
loop, one run an arm a text ([`arms/plan.tsv`](../../p2.2f_text_analysis/arms/plan.tsv)), read on S2.2f.1's 68 cells
([`arms/cells.tsv`](../../p2.2f_text_analysis/arms/cells.tsv), `python3 arms/tally.py`); right / wrong / not carried:

| arm | all 68 | the Zebra puzzle's 34 | voice (4) | negation (2) | kind (26) |
|---|---|---|---|---|---|
| none, the baseline | 31 / 24 / 13 | 9 / 15 / 10 | 0 / 4 | 0 / 2 | 8 / 6 / 12 |
| SPRING's AMR as text (PENMAN) | 32 / 25 / 11 | 9 / 17 / 8 | 0 / 4 | 0 / 2 | 10 / 6 / 10 |
| SPRING's AMR as Ein facts | 30 / 28 / 10 | 8 / 19 / 7 | 0 / 4 | 0 / 2 | 9 / 8 / 9 |
| SPRING's AMR and spaCy's entities | 29 / 30 / 9 | 5 / 22 / 7 | 0 / 4 | 2 / 0 | 8 / 12 / 6 |
| IBM's AMR as text | 34 / 23 / 11 | 8 / 18 / 8 | 0 / 4 | 2 / 0 | 11 / 6 / 9 |
| *the parsers themselves (S2.2f.1)*: SPRING, spaCy | 55 / 7 / 6, 56 / 3 / 9 | | 4 / 0, 2 / 2 | 2 / 0 | 20 / 4 / 2, 20 / 1 / 5 |

- **The baseline is S2.2.4's step 1, cell for cell**, on the five texts both ran: the same prompt and greedy decoding
  give the same output (the Zebra puzzle's step 1, 1 032 tokens and 53 forms, is S2.2.5's).
- **The passives stay active in every arm** (0 of 4 voice cells), beside a graph that says `drink-01 :ARG1 coffee
  :location (house :mod green)`: `(drinks Coffee Green-House)`, the coffee the drinker. Four arms declare `smokes` (and
  one `drinks`) twice at count 2, `Person Product` and `Product House`, the second's `:why` *"a {?4} is smoked in a
  {?3}"*: the model reads the passive, and writes it in the relation that holds the active, where no rule can tell the
  two readings apart ([E-133](../../evaluation/language/E-133-two-declarations-of-one-relation-at-one-count-are-one-relation.md)).
- **The Zebra puzzle's defects of L-M2.24 stay**: a coloured house a thing of its own (or a `Color`), the middle and
  the first house a sixth house beside the five, *next to* folded into a name (`Next-To-Chesterfields-Man-Fox-House`)
  or dropped, the two questions one `?who`.
- **What an analysis moved, cell by cell against the baseline** (`tally.py`'s second table): it gains the seating's
  people as persons and its chairs counted (s1, s2), *Parliaments* a product (z28), the elided apples (t5), 12 as a
  numeral (m3); it loses with them: **placements no sentence states** (the seating's s5, under SPRING's text, facts and
  IBM's text, `(sit Ann Chair2)` quoting *Ann sits next to Bob*), **denials written as statements though the graph
  holds `:polarity -`** (s6, s8 under SPRING's text and facts, as with none), *He gave 2 to Alice* written with Alice the
  giver (a4, t4: AMR's `give-01 :ARG2 Alice` read as the first place), a sixth house (z17). Each of the four arms
  gains 3 to 8 cells and loses 4 to 6.
- **The facts form** costs the most and gives the least: a prompt of 10 746 tokens on the Zebra puzzle against 4 787,
  and its program forgot to declare `instance` (33 findings of the contract's check).
- **IBM's misreadings are followed once**: on the 8 cells where IBM's graph is wrong and SPRING's right, step 1 is
  wrong on 5 given IBM's graphs and on 5 given SPRING's, four of them the same; only the horse's house (z24, IBM's
  `keep-01` on the Kools house) is read wrong under IBM and right under SPRING.

## Why it matters

The check found the parsers right where the model was wrong (L-M2.40); this says the model, shown that reading, does
not take it: at 4B, greedy, thinking off, an analysis in the prompt is one more text the model reads past. The
reading reaches a program only where something other than the model carries it into facts: the rules (L-M2.37).
