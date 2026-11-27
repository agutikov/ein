# L-M2.63 — S2.2.5's plans carry no gold sentence, values, domain or claim

**Status:** open
**Found:** by [S2.5.3](../../s2.5.3_metrics.md), 2026-11-27, evaluating exp-0005 and exp-0006 under the new rule
**Owner:** [S2.3.1](../../../p2.3_benchmark/s2.3.1_families_and_seed_set.md), whose instance carries the gold

## What

**The answer is scored by what it states** (`stated/1`, [the metrics § 3](../../../../../docs/einaf/12-metrics.md#3-the-answer-read-for-what-it-states)):
each value the gold sentence binds, by the words of its place, and no other value of the instance's there. The plan's
gold has four fields for it (`sentence`, `values`, `domain`, `claim`), and **the plans of S2.2.5's one shot, written
before them, carry none**: their gold is the stand-in's short answer and a class. So on exp-0005 and exp-0006:

- `stated/1` reads the stand-in's claims as values (a claim's numerals its values, its other words their place; a
  claim with no numeral its first word the value): `Norwegian water|Japanese zebra` is *Norwegian* in the place
  *water*, `Bob 3|Alice 6|9` is 3 for Bob, 6 for Alice and 9 for the question, `47|21` two values for the question.
  `metrics.json`'s episodes say `read`, and the instances' gold is read `from: claims`;
- exact match and containment are taken only on the instances whose gold is a fixed text (the sentence is the text):
  8 of 16 and 5 of 13;
- the name domain is the gold's own names, since no instance has a `domain`;
- no gold claim is put (`h1.claim.*` *n/a: no instance carries a gold claim*).

The registered plans are not edited: a plan is its pre-registration, and its digest is in the record.

## What it costs

Nothing of the one shot's verdicts on these 29 programs (the new rule and the stand-in agree on every episode,
[S2.5.3 § Record](../../s2.5.3_metrics.md#record-the-first-part)). For the benchmark, each instance has to carry the
sentence its canonical program prints, the values that sentence binds with their places, the domain of a question of
*who* or *which*, and its `:expect` claim as a `(query …)` form: that is what the score, exact match, containment and
the gold claim read.
