# E-148 — The static check reads a rule's relations, not the shapes of the terms it matches: a theory that reads the descriptions of a relation it also derives is flagged, and answered by the cube

**Kind:** cost as the application met it; the static check is conservative by design (Q-M1f.564), and nothing it
flags is claimed wrong
**Status:** open, for the user: whether it is expected
**Filed:** by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md), 2026-11-29, on `b34faafb`'s engine (the
gate profile's `ein 0.1.0`)
**Owner:** the iteration of Ein, with the user

## What

A theory written after the rules' step 1 finds the descriptions the step-1 program writes by collecting every thing
a statement names, `(rule mention-2 (?R) :match (?R ?a ?b) :assert (and (mentioned ?a) (mentioned ?b)))`, one
activator a statement's relation, and reads a clause to its thing from a mentioned description: `(rule the-one-next-to
() :match (mentioned (the ?h (next_to ?x))) :assert (next-to (the ?h (next_to ?x)) ?x))`. `next-to` is what
std.slots' spatial rules read under an `absent`. The Zebra puzzle's questions are asked in the step-1 program's own
relations, `(drink ?x16 (the water))`, which the theory derives from its own (`(includes drinks drink)`), and
`drinks` is derived from what the obligations guess. **Activating `mention-2` for `drink` flags the whole program**:
the static check reads that `next-to` depends on `mentioned`, `mentioned` on `drink`, `drink` on a guessed
`same-house`, so a fact the `absent` reads may first hold above root. No derived `drink` fact holds a description
(`drink` is derived between a man and a drink, both names or bare nouns, and the reader matches only `(the ?h
(next_to ?x))`), so no state ever derives a new `next-to` that way; the check reads relations and cannot see the
shape. Twelve lines:

```ein
(relation p Thing Thing :why "{?3} p {?4}")
(relation q Thing Thing :why "{?3} q {?4}")
(relation near Thing Thing :why "{?3} near {?4}")
(relation lone Thing :why "{?3} lone")
(relation the Thing Thing :why "the {?3} {?4}")
(relation seen Thing :why "{?3} seen")
(p a (the b c))
(open (q a d))
(rule copy () :match (q ?x ?y) :assert (p ?x ?y) :why "{?x} {?y}")
(rule see () :match (p ?x ?y) :assert (seen ?y) :why "{?y}")
(rule described () :match (seen (the ?h ?k)) :assert (near ?h ?k) :why "{?h} {?k}")
(rule alone () :match (and (p ?x ?y) (absent (near ?y ?z))) :assert (lone ?y) :why "{?y}")
```

`ein solve`: *not monotone: 1 site … alone: absent reads near*, and *no hole in this cube*. The one hypothesis gives
`(p a d)` and `(seen d)`; `described` matches only a `seen` of a `the` fact, which no state derives above root.

## How the application met it

The first theory over spaCy's Zebra step 1 activated `mention-2` for every statement relation; the program was flagged
(16 sites, every spatial rule of std.slots), and the description, answered by the cube, ran for minutes and was
stopped, where
the same program with `mention-2` kept off `drink` and `own` is monotone and described in about a second (353
saturations, as `examples/zebra4.ein`'s). Over spaCy no description stands in a `drink` or `own` fact, so the theory
keeps them out; over SPRING the Old Gold and Lucky Strike smokers are descriptions standing first in an `own-01` and a
`drink-01` fact, and the theory reads them where they stand, a rule of a relation and a place that concludes
`smokes`, which no `absent` reads (`einaf/tests/fixtures/theories/zebra.spring.ein`, `the-one-who-smokes`).

## What it costs the application

A theory must keep every rule whose conclusion an `absent` reads off a relation the search derives, by relation, even
where the terms it matches never stand in a derived fact; the way round is to read such a relation's terms by a rule
that concludes what no `absent` reads. A flagged program is answered by the cube, past what a run can afford on the
Zebra puzzle, and nothing is claimed of its answer.

## Evidence

The witness above (the stage's scratch probe, kept in this entry); the whole program over SPRING (`einaf rules run
einaf/tests/fixtures/analysis/zebra.json --parse spring --theory einaf/tests/fixtures/theories/zebra.ein --theory
einaf/tests/fixtures/theories/zebra.spring.ein --out DIR`, `DIR/whole.ein`) with `(mention-2 own-01_ARG0_ARG1)
(mention-2 drink-01_ARG0_ARG1)` added: `ein solve --no-search` says *not monotone: 8 sites*, every one `next-to`'s;
without them, *monotone*.
