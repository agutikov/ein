# L-M2.71 — A ruling that makes std.slots' words its own moves EinAf's two recorded fixtures

**Status:** closed 2026-11-29 by [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md): the ruling moved three recorded runs, not two, the tool probe's episode quoting the shops example, whose step 2 now lists `std.slots`' words; the three were recorded again with the model on the GPU, as S2.2e.5 recorded its two, and replay as recorded ([the record](../../s2.2g.3_the_ruling_made_true.md#5-einafs-recorded-runs))
**Found:** by [S2.2g.2](../../s2.2g.2_the_users_reading_worked_out.md), 2026-11-27
**Owner:** [S2.2g.3](../../s2.2g.3_the_ruling_made_true.md), its EinAf task, if the ruling takes the proposal's F2
([Q-M2.82](../../open_questions/kernel/Q-M2.82-is-each-library-theory-selected-by-its-modules-names.md))

## What

EinAf replays a recorded run by its requests' digests, and a request carries the prompt the model was shown. Two
fixtures the EinAf tests replay meet std.slots' selecting words:

- **`einaf/tests/fixtures/steps/bob1/`**: its `calls.jsonl` holds the catalogue's std.slots group text twice,
  *its two selecting facts are no module's names, so the import lists nothing*. A ruling that has a program list
  `slot-partition` changes that text, so the replayed requests' digests change and the record no longer answers
  them.
- **`einaf/tests/fixtures/from_text/zebra-contradiction/`**: the model's program writes `(slot-partition …)` and
  three `(slot-spatial …)` beside `(import std.slots)` (`step2.ein`, `program.ein`, lines 105 and 128 to 131).
  Under the proposal's E1b it is refused at load, so the replayed run's outcome moves from what the fixture holds.

## What bears on it

Re-recording a fixture needs the model and the GPU; keeping a fixture's prompt as it was recorded needs the
catalogue's old text kept for it. Either is S2.2g.3's, in the same batch as the library (AGENTS.md: *EinAf follows
in the same batch*). Under the proposal's smallest change nothing of either moves.
