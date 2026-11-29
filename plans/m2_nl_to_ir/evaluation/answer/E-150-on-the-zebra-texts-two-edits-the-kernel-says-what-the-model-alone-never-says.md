# E-150 — On the Zebra text's two edits the kernel says what the model alone never says

**Kind:** strength
**Status:** standing (a strength)
**Filed:** by [S2.2c.2](../../p2.2c_decoding_and_model_alone/s2.2c.2_the_model_alone.md), 2026-11-27, on `d73029af`'s engine
**Owner:** —

## What

**The model alone gives an answer to both edits in each of its 14 runs** and says neither *not determined* nor
*contradictory* ([L-M2.57](../../findings/model/L-M2.57-on-the-two-edits-the-model-alone-never-says-not-determined-or-contradictory.md)):
it settles what the statements leave open, or contradict, by the puzzle it knows. **The kernel, on the target shape
by hand with the sentence dropped or added, says each at once**: `examples/zebra3.1.ein` without *The Norwegian
lives next to the blue house* has 32 states in ten classes of the answer query, which `--single` reports as *several*
on its first two states; with *The Norwegian drinks milk* added, root is dead, *inconsistent*, in one saturation, the
core naming the milk in the middle house and the Norwegian in the first.

## Evidence

<!-- output -->
```text
$ grep -v 'lives-next-to Norwegian Blue' examples/zebra3.1.ein > $TMPDIR/m15.ein
$ einaf/target/release/einaf outcome $TMPDIR/m15.ein --single
einaf outcome · $TMPDIR/m15.ein --single
  several       over all of R           Ambiguity: two states found, which differ
$ ein.rs/target/release/ein solve $TMPDIR/m15.ein 2>/dev/null | grep -E 'states \(k_s\)|projection classes'
  states (k_s)      32   (every state of R: the run stopped before it counted their commitments)
  over              all of R — 32 states → 10 projection classes
$ sed '/lives-next-to Norwegian Blue/a (drinks Norwegian Milk :source "The Norwegian drinks milk.")' examples/zebra3.1.ein > $TMPDIR/contra.ein
$ einaf/target/release/einaf outcome $TMPDIR/contra.ein --single
einaf outcome · $TMPDIR/contra.ein --single
  inconsistent  over all of R           Contradiction: R is empty and every node is dead
$ ein.rs/target/release/ein solve $TMPDIR/contra.ein | grep -E '^  (source|refuted by)'
  source            (drinks Norwegian Milk) :source "The Norwegian drinks milk."
  source            (instance First House) :source "There are five houses."
  source            (instance Middle House) :source "There are five houses."
  source            (is-drunk-in Milk Middle) :source "Milk is drunk in the middle house."
  source            (lives-in Norwegian First) :source "The Norwegian lives in the first house."
  refuted by        std.slots.slot-locate, std.slots.slot-occupied
```

The description of the first stops at the default budget in the classes once its 32 states are found
([E-30](../bounds/E-30-a-description-stops-at-the-default-budget-of-2-20-facts.md)), and `--single`
answers the question the one shot reads.

## What it costs the application

Nothing; it is the other side of the minimal goal on the two texts where the model alone fails, and what a tool or
a check of the model's answer would add there ([S2.2c.3](../../p2.2c_decoding_and_model_alone/s2.2c.3_the_tool_probed.md)).
