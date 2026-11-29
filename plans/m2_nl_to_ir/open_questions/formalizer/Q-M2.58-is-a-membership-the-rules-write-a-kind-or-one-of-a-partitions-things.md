# Q-M2.58 — Is a membership the rules write a thing's kind, or one of a partition's things?

**Status:** open

**Raised 2026-11-29 by [S2.2f.2c](../../p2.2f_text_analysis/s2.2f.2c_the_rules_step_1_to_the_answer.md)**, completing the rules' step 1
of the Zebra puzzle with `examples/zebra4.ein`'s theory
([Q-M2.54](../../p2.2f_text_analysis/open_questions/formalizer/Q-M2.54-is-a-modified-noun-one-thing-or-a-property-of-its-head.md), ruled: a modified noun one thing,
of its head's kind).

**The question.** The rules write a called thing's kind as `(instance N K)`: a modified noun its head's
(`(instance red_house house)`, `(instance first_house house)`, `(instance Old_Gold_smoker smoker)`), a name its entity
type or concept (`NORP`, `PRODUCT`, `person`, `road`). That says what a thing is. zebra4's theory reads its
membership, `instance`, as std.slots' partition does: **one of the five things of a kind, each distinct from the
others**, a house named by its place being of a kind under `house` (`house-by-place`) so that it is no sixth. Read
through the step-1 program's `instance`, the partition counts `first_house` and `middle_house` two more houses and
root dies (over SPRING, `green-03_house` a second green house), the core the rules' membership
(`what_the_zebra_puzzles_answer_rests_on`). On the seating and *youngest* the two readings agree, and the theory
reads the rules' `instance` as it stands.

**The default that stands**: the rules write `instance` as now, a thing's kind; a theory that partitions keeps its own
membership relation (`is-a` in the stage's Zebra theory, zebra4's `instance` renamed) and states the kinds it groups.

**The alternatives.**

1. **The default.**
2. **The rules write no membership for a modified noun**: its kind is its head's, which the name already spells, as
   a description's kind is its head (S2.2f.2b's Defaults 8 for descriptions); a name keeps its entity type. A theory
   that reads `instance` then sees only names.
3. **The rules' memberships under a relation of the reading's own** (`head-kind`, `entity-type`), never `instance`,
   which is left to the theory, as `is-a` is here.
4. **zebra4 writes its partition's membership under another name** (as the stage's theory does), so that an encoding
   by hand and the rules' step 1 agree on what `instance` means.
