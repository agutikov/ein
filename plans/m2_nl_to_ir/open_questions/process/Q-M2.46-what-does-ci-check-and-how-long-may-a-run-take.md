# Q-M2.46 — What does CI check, and how long may a run of it take?

**Status:** ruled by the user, 2026-11-28

**Ruled by the user, 2026-11-28**, after the nightly failed two nights running on `corpus_cli`'s
`the_slow_flag_still_describes_the_sweep` (`send_more_money_written.ein` swept at 4.1× and 4.7× its recorded
`cost_ms`, against a band of 4×, with no engine change between the green night and the first red one), and after a
survey of every suite of every tier with the runner's times (the per-commit job 99.6 min, 92 % of it `cargo test
--workspace`; the nightly 36.7 min of wall clock):

> *"I want to 1st - fix the CI and remove all time constatints from CI jobs so they will never ever fail because of
> slow runner. CI verifies only correctness. Failed CI means a solver bug. All performance checks we will run here
> locally on dev host. Also I want to speedup the per-commit CI job - cut what it runs to make it under 10min. Now it
> is almost 2h, while nightly is ~40min - this is insane."*

Then, to the proposal: *"Can increase per-commit time budget over 10min, strictly below 20min, only if any test that
is critical for correctness does not fit. 10min is a target, not hard limit, hard limit is 20min."* And to its two
questions: *"./run_tests.sh - (a); Confirm the split"*.

**Read as:**

- **No verdict of a CI tier reads a clock.** An assertion on how long something took is a timing check: an
  `#[ignore]`d test, which `./run_tests.sh --dev-host` runs with `--ignored`, never an assertion of a test CI runs. A
  clock a run must *finish* within, where the clock is not what the test is about, is a day
  (`ein_corpus::FAR`); a clock a run is meant to *reach* stays as tight as the test wants, since a slower machine
  only reaches it sooner. Where a tight clock was the detector of work a run should skip, the test CI runs gives the
  far clock and checks the behaviour, and its `#[ignore]`d twin keeps the tight clock: a regression there hangs a CI
  job instead of failing it fast, and the dev host's twin fails fast. A corpus cell is killed only where
  `EIN_CORPUS_TIMEOUT` is set, which the dev host sets; on the CI tiers one still running after five minutes is
  named on stderr and waited for.
- **The per-commit tier's budget is ten minutes of wall clock, twenty at the most**, and it may pass ten only for a
  test whose failure is a wrong answer that does not fit otherwise. Per commit runs the static checks, every test
  target that sweeps no corpus, EinAf's tests, and the sweeps whose failure is a wrong answer; the sweeps that guard
  a rendering, an explanation or a contract run in the nightly. The split, confirmed:
  - **per commit, by name**: `explore`, `lever_invariance`, `region`, `claim_routes`, `corpus_cli`, `known_dead`,
    `agenda`, `order`, `first_contradiction`, `tree_classes`, `route_invariance`, `import_invariance`,
    `renaming_invariance`, `jobs_invariance`, `region_modes`, `ein-infer`'s `read_out`, `int_theory`,
    `arith_theory`, `arith_search_free`, `test_cli`, `unheld`, `alive_invariant`, `claim_round_trip`,
    `exactly_one`, `line_modes_past_the_limit`;
  - **nightly**: `dot_wellformed`, `corpus_cores`, `answer_round_trip`, `answer_dump`, `id_order_invariance`,
    `structure_invariance`, `theory_share`, `pair_layer`, `coupling`, `node_coupling`, `cover`,
    `every_object_once`, `h_space_view`, `summary_properties`; and `utils/wrong_answers.py`.
- **`./run_tests.sh`, the gate run before a close, runs everything CI runs per commit and those nightly sweeps at
  the default depth**: today's gate less its clocks. It runs more than the per-commit tier, and
  `utils/check_gate_steps.py` holds the per-commit tier to a subset of it and everything it runs to a step of the
  per-commit tier or the nightly.
- **Performance is the dev host's**: `--dev-host` runs the timing checks and kills a corpus cell past five minutes.

**What it changed:** the clocks out of every test CI runs, with their timing twins and the dev host's steps that run
them; then the per-commit tier cut to its budget (the corpus sweeps left out of `cargo test --workspace` by their
crates' manifests, the answer's sweeps run by name in jobs side by side, the two longest in shards, the others moved
to the nightly). The commits that carry it say how, and the gate's and the nightly's times after it are the next
runs' to show.
