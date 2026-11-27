# Q-M2.71 — Is `stated/1` the rule an answer is scored by?

**Status:** open, the user's

**Raised 2026-11-27 by [S2.5.3](../../s2.5.3_metrics.md)**, whose first design task was how a sentence is read for
what it states ([README § The plan as re-planned](../../../README.md#the-defaults-the-re-plan-took), default 7, the
user's ruling on [Q-M2.12](../../../open_questions/answer/Q-M2.12-what-prints-the-answer.md): *an answer is right
when it states each of those values and no other in its place*).

**The question.** The score of every arm, the milestone's headline number, is one reading of a sentence. The stage
built one ([the metrics § 3](../../../../../docs/einaf/12-metrics.md#3-the-answer-read-for-what-it-states)); its choices
are the user's to confirm or change, since another rule scores the same records again with no new run.

| choice | `stated/1` (the default) | the alternatives |
|---|---|---|
| a value's place | the words of the place, written in the gold (`{"of": "first chair", "value": "Ann"}`) | the canonical query's variable, matched to the model's by the template's words; a place by position in the sentence |
| the unit an answer is read in | the clause: split at `;`, a new line, a sentence's end; **not at a comma** | the line (the stand-in's); the clause split at commas and *and* too |
| *no other value in its place* | another numeral, for a number; another name of the domain (the gold's names and the instance's `domain`), for a name; a value that is the gold of another place the same clause is in is no other | any other value of the row; numerals only (the stand-in's) |
| an arm with a program | read off its rows: a word of the `:goal-text` is never a value | read as a free text, as every other arm |
| a gold with no `values` | the stand-in's claims read as values (a claim's numerals its values, else its first word) | no score until the benchmark gives values |

**What the stage found of it.** On the fixture the two readers differ once, on purpose: *Bob sits in the first chair;
Ann sits in the second chair.* against Ann in the first chair, which the stand-in reads right (*Ann* and *first* in
one line) and `stated/1` wrong. On S2.2.5's 29 programs they agree on every episode: the answers are fixed texts or
lines of one number. Where the rule and a reader of the free text differ (*Bob has 3 apples at t1 in room 2.*: a
number of the `:goal-text` is no value of a program's), the arms are scored alike only if the free-text arms' reader
is measured against a hand-read sample, which is [S2.5.2](../../s2.5.2_baselines.md)'s.

**The default that stands**: `stated/1` as built, named in every `metrics.json` (`rules.answer`).
