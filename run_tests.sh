#!/usr/bin/env bash
#
# run_tests.sh — the gate.
#
#     ./run_tests.sh                 # eleven static checks, the tests, EinAf's tests, their scratch check, the generated files' and the region routes' checks, the review-bundle smoke, the corpus sweeps by name, the wrong answers, the bench smoke
#     ./run_tests.sh --slow          # the same, every test at its slow depth (EIN_CORPUS_SLOW=1: every corpus program) and 8 id seeds
#     ./run_tests.sh --nightly       # instead of the gate: every step of .github/workflows/nightly.yml, in order
#     ./run_tests.sh --dev-host      # instead of the gate: the nightly's steps at full budget, and the steps CI no longer runs
#     ./run_tests.sh --tests-only    # every step but the eleven static checks and the bench smoke
#     ./run_tests.sh -p ein-ir       # anything else is forwarded to the workspace's cargo test, and the sweeps by name are not run
#
# **The gate needs Graphviz on `PATH`**: `ein-render/tests/dot_wellformed.rs`
# is the only authority the DOT views have on being well-formed, and since
# S1a.10.3 it *fails* rather than skips without it — a skip went to a stderr
# line `cargo test` captures for a passing test, so CI had been reporting a
# pass over 5 209 renderings nothing checked. And `fdp` with its layout plugin
# (M1f S1f.5.29): the review-bundle smoke lays every KB view out with it.
#
# Budget: what each step and each test binary costs is a measurement, not a
# line here: `python3 utils/gate_times.py run --out g.log -- ./run_tests.sh`,
# then `report g.log` (M1f S1f.6.39, whose record has the gate, the nightly
# and the runner's image before and after it on AC power). It was 619 tests
# in ~1 m 51 s on 2026-08-23 and 99 min in gate #3's image on 2026-11-14.
#
#   EIN_BLESS=1 ./run_tests.sh          # re-bank every golden
#   EIN_CORPUS_SLOW=1 ./run_tests.sh    # the slow entries' cells, and every test's slow half
#   EIN_ID_SEEDS=8    ./run_tests.sh    # more id-space permutations
#   EIN_TEST_JOBS=1   ./run_tests.sh    # the corpus sweeps one unit at a time; the verdicts are the default's
#   EIN_TEST_SHARD=2/4 …                # one shard of a sharded sweep, as a nightly job runs it
#
# **What a commit reads** (M1f S1f.6.39, the user's rulings of 2026-11-15 on
# Q-M1f.287 to .294): the golden of every rendering and `dot_wellformed` read
# every corpus program outside `tests/`, the id order's and the job count's
# sweeps those of them that search, `route_invariance` every program but the
# `slow` entries; `EIN_CORPUS_SLOW=1` reads every program, which the nightly
# does. Each such sweep loads a program once, every op on a copy.
#
# **The tests run the gate profile, on a pool** (M1f S1f.6.39). Every test
# step here, in `--nightly` and in `--dev-host` is `cargo test --profile
# gate`: release codegen with the debug assertions and the overflow checks
# on (`ein.rs/Cargo.toml`), into `ein.rs/target/gate/`, where the dev
# profile's `opt-level = 1` made the corpus 1.5 times slower for the same two
# checks. And every corpus sweep runs its units on `ein_corpus::pool`, on
# `EIN_TEST_JOBS` workers (default 16, never more than the machine's
# threads), each sweep reading the results back in its units' order, so no
# verdict and no failure's text depends on the count.
#
# **This runs what CI runs, and more** — every step of the per-commit tier
# (`.github/workflows/per-commit.yml`), whose jobs run side by side, so that
# a green `./run_tests.sh` means a green CI; and the corpus sweeps the nightly
# runs in that tier's place, at the default depth (Q-M2.46: the per-commit
# tier runs in ten minutes and checks answers, the gate before a close checks
# everything but the slow halves and the clock). That was **not** true until M1c S1c.1.5,
# and it cost three red commits: CI ran `cargo clippy -D warnings` and two
# Python greps that nothing local ran, so this script reported a pass over two
# findings it could not see. A local gate that is a subset of the remote one
# is a local gate that lies.
#
# **A check says so** — `utils/check_gate_steps.py`, a static step of this
# gate, which reads both files and diffs the commands (a crate test did until
# the project stopped reading the process). What it takes to be a step here is
# a `step "…"` banner: the command it announces is the next statement, so
# adding a step to this script is adding it to the list. On the workflow side
# every `run:` is a step but the provisioning the check names, so a `run:` CI
# gains and this script does not have fails it — the drift that matters. A
# sweep CI runs in shards is one unsharded step here, and CI's two test jobs
# of the workspace this script's one `cargo test --profile gate --workspace`;
# a step here that CI does not run is one the check's `GATE_ONLY` names, and
# the nightly runs.
#
#   stdlib_manifest.py            the embedded stdlib against its digest
#   check_hashmap_iteration.py    no hash-map iteration at an observable site
#   doc_audit.py --links --check  **264** dangling links and nonexistent
#                                 anchors the first time it ran over the whole
#                                 tree rather than over the docs tree — 251 of
#                                 them in one milestone record that had moved
#                                 out of `plans/` (M1e S1e.3.8, `DO-M2`); 15
#                                 more when it read the links of Rust comments
#                                 and the bare paths of `.ein` comments and
#                                 `corpus.toml` too
#   check_release_voice.py        its own docstring's examples, the first time
#                                 it ran
#   check_gate_steps.py           this script's three step lists against the
#                                 two workflows
#   check_tool_mirrors.py         the editor grammar, the natural-language
#                                 census and the review driver against the
#                                 lists of the engine they copy
#   check_doc_blocks.py           the pages' own rules: a diagram is a file
#                                 with the picture drawn from it and no
#                                 fenced block, every `.dot` through
#                                 Graphviz; the numbering of `docs/ein/`,
#                                 the languages of `reasoning/`, no formula
#                                 in a text block, no diagram drawn in
#                                 characters
#   cargo fmt --all --check       three files were unformatted the first time
#                                 it ran, all three from M1c's `:expect` work
#   cargo clippy -D warnings      a `for i in 0..n` indexing a slice, and four
#                                 `&file` where `file` was already a `&str` —
#                                 latent, because clippy stopped at the first
#                                 crate that failed and never reached `ein-cli`
#   cargo clippy, the sweeps      the corpus sweeps, which their manifests mark
#                                 `test = false`, and which `--all-targets`
#                                 then leaves out
#   cargo doc -D warnings         twelve **unresolved** intra-doc links and
#                                 seven public items whose docs linked to a
#                                 private one. Local-only until S1c.1.5 put it
#                                 in the workflow too
#
# They cost about a second each warm, they run before the tests because their
# failures are the cheapest ones to read, and `--tests-only` turns all eleven off
# — and the bench smoke below with them, which is what
# `utils/check_gate_steps.py` reads out of this script rather than out of this
# sentence. Nothing turns them off
# silently — a missing `rustfmt`, `clippy` or `python3` is exit 127 here, the
# same as a missing `cargo` or `dot`.
#
# **`--nightly` runs the nightly instead of the gate** (M1e2 S1e2.3.6): every
# step of `.github/workflows/nightly.yml`, its jobs one after another in the
# file's order (`deep-corpus`; `deep-corpus-shards` and `mutants` once per
# shard of their matrices, `EIN_TEST_SHARD=k/n`; the fuzzer once per seed of
# its matrix; the bench smoke), from the repo root, so that the nightly can be
# run before a push. Nothing local ran those steps before, and the nightly failed on every
# run from 2026-10-17 to 2026-11-03 while this gate stayed green. It takes no
# other argument and runs none of the gate's steps. A step is the statement
# after a `nightly_step "…"` banner, and `utils/check_gate_steps.py` diffs
# that list against the workflow's, as it does the gate's.
# Its test steps run under their own `build/gate-tmp-<pid>`, checked as the
# gate's is. **What the nightly holds is a rule** (M1f S1f.5.27, the user's
# ruling of 2026-11-10, Q-M1f.102): a step that guards an answer or a contract
# no per-commit step guards, each at a budget that fits in 5 min on the
# runner; a step that does not fit whole runs in shards, a parallel job each,
# every program in exactly one (M1f S1f.6.39, Q-M1f.293). The fuzz job is in it at 20 000 inputs a seed (Q-M1f.103), where it
# was a million: both seeds and the bench smoke took 15 s together in
# S1e2.3.6's sweep of 2026-11-03, which is why this paragraph called them
# cheap, and since S1f.5.5's parser swap a million took up to 4 410 s a seed
# on the runner (run 42802597417, 2026-11-10). The bench smoke is still cheap.
#
# **`--dev-host` runs the dev host's tier instead of the gate** (M1f
# S1f.5.27): every step of the nightly, at full budget (the fuzzer at P1a.1's
# million inputs a seed), and the steps that left the nightly or never ran
# in it, each over 5 min on the runner or a measurement: the id space
# permuted eight ways over every program, `stdlib_census.py --check`, and the
# whole review bundle with its link check (`route_invariance`'s 2^25 half left
# every tier with Q-M1f.304's (d): no test runs past the default budget).
# **It is the one tier that reads a clock**: it runs the timing checks, every
# `#[ignore]`d test of the workspace and of EinAf (`-- --ignored`), and kills a
# corpus cell past `EIN_CORPUS_TIMEOUT=300`, which no CI tier sets, so that no
# CI verdict depends on how fast the runner is. It
# runs a sharded step's shards one after
# another, as `--nightly` does. Nothing
# schedules it; the user runs it, here or in the runner's image
# (`utils/ci_container.sh --dev-host`). It takes no other argument, runs from
# the repo root, and its test steps run under a checked
# `build/gate-tmp-<pid>`, as `--nightly`'s do. A step is the statement after
# a `dev_host_step "…"` banner, and `utils/check_gate_steps.py` holds the
# list to the nightly's: every nightly step is in it, in order, at the dev
# host's budget, and every other step is one its `DEV_HOST_ONLY` names with
# why, so a step that leaves the nightly and is not named there fails it.
# One thing differs from a fresh checkout: the bundle step writes
# `build/review/` over what an earlier run left there, case by case, and the
# link check after it reads the whole directory, so a gallery that
# `review_bundle.py --regions` left in `build/review/regions/` is checked too.
#
# **Since M1e2 S1e2.3.5 the gate checks its own scratch.** `cargo test` runs
# with `TMPDIR` set to `build/gate-tmp-<pid>`, fresh and empty, and
# `utils/check_test_scratch.py` fails the gate on anything a test left there,
# naming the file that writes each entry. Nothing had looked: 1 098
# `/tmp/ein-*` directories had piled up by 2026-11-03, eleven more per run, in
# a 16 GB tmpfs that test scratch had filled once. `build/` is gitignored and
# on disk. A test makes its scratch with `ein_corpus::Scratch`, which removes
# itself on drop. The directory is removed on every exit, and after a red
# `cargo test` it is not checked: a failing test may leave its scratch, and the
# failure is what to read. `--tests-only` keeps the check, which is not a
# static one.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MANIFEST="${SCRIPT_DIR}/ein.rs/Cargo.toml"

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    # The header, to its own end — a line number here goes stale the first
    # time somebody adds a paragraph, and one had: `3,47p` stopped mid-sentence.
    awk 'NR>2 && !/^#/ {exit} NR>2 {sub(/^# ?/, ""); print}' "${BASH_SOURCE[0]}"
    exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
    # Loud, and not a pass: a skipped gate that reads as green is how a gate
    # stops being one.
    echo "error: no cargo on PATH — the gate did not run." >&2
    exit 127
fi
if ! command -v dot >/dev/null 2>&1; then
    echo "error: no Graphviz 'dot' on PATH — dot_wellformed.rs would fail." >&2
    echo "       Install graphviz; it is a hard dependency of the gate." >&2
    exit 127
fi
# `fdp` too, and laying a graph out, not only on `PATH` (M1f S1f.5.29): every
# KB view suggests it, and the review bundle's smoke lays those out with it.
# Ubuntu 26.04's `graphviz` links `fdp` to `dot` and installs no plugin behind
# it, so `fdp` is found and refuses every graph; the smoke was red on the
# runner from `00c4ed34` with a green gate here.
if ! echo 'graph { a }' | fdp -Tsvg >/dev/null 2>&1; then
    echo "error: Graphviz's 'fdp' lays out no graph — install its layout plugin (libgvplugin-neato-layout8 on Ubuntu 26.04)." >&2
    exit 127
fi

# `--slow` is the gate with the two depths the nightly's and the dev host's
# test steps set, for every test at once: `EIN_CORPUS_SLOW=1` (the slow
# entries' cells, and the slow half of every test that has one) and eight
# id-space permutations instead of one. It is neither of those tiers, which
# run some test targets at those depths and scripts besides: `--nightly` and
# `--dev-host` are. `corpus/corpus.toml` is the
# authority on what is slow, with `cost_ms` the measurement, and since M1f
# S1f.5.13 on which entries' `--dump-answer` the round trip leaves to this
# tier, `heavy_dump`.
ARGS=()
CHECKS=1
NIGHTLY=0
DEV_HOST=0
for arg in "$@"; do
    case "${arg}" in
        --slow)       export EIN_CORPUS_SLOW=1 EIN_ID_SEEDS="${EIN_ID_SEEDS:-8}" ;;
        --tests-only) CHECKS=0 ;;
        --nightly)    NIGHTLY=1 ;;
        --dev-host)   DEV_HOST=1 ;;
        *)            ARGS+=( "${arg}" ) ;;
    esac
done

# One banner per step, ruled to a fixed width so the column of them reads as
# a list rather than as ragged output.
step() {
    local label="$*" rule=""
    local width=$(( 62 - ${#label} ))
    while (( ${#rule} < width )); do rule="${rule}─"; done
    echo "── ${label} ${rule}" >&2
}

# `--nightly` (the header's paragraph): nightly.yml's steps and nothing else,
# then exit. `nightly_step` is defined on one line on purpose:
# `utils/check_gate_steps.py` reads every line that *starts* `step "` as one
# of the gate's banners, and a body line `step "$@"` would be one.
nightly_step() { step "$@"; }

if [[ "${NIGHTLY}" == 1 ]]; then
    if [[ $# -ne 1 ]]; then
        echo "error: --nightly takes no other argument: it runs nightly.yml's steps as written." >&2
        exit 2
    fi
    if ! command -v python3 >/dev/null 2>&1; then
        echo "error: no python3 on PATH — the nightly's scripts did not run." >&2
        exit 127
    fi
    # The workflow runs its scripts from the checkout's root, and
    # `doc_audit.py` reads `build/review` relative to where it runs.
    cd "${SCRIPT_DIR}"
    GATE_TMP="${SCRIPT_DIR}/build/gate-tmp-$$"
    rm -rf "${GATE_TMP}"
    mkdir -p "${GATE_TMP}"
    trap 'rm -rf "${GATE_TMP}"' EXIT

    # ── deep-corpus ──
    nightly_step "deep-corpus: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    nightly_step "deep-corpus: corpus_cli, the slow entries"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test corpus_cli

    nightly_step "deep-corpus: answer_dump, the heavy_dump runs too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_dump

    nightly_step "deep-corpus: lever_invariance, the slow cells"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test lever_invariance -- every_declared_lever_cell_moves_no_line_of_any_mode

    nightly_step "deep-corpus: region, the slow half"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test region -- the_state_route_is_route_1_on_zebra2_minus_15_through_layer_6

    nightly_step "deep-corpus: obligation_rung, the slow half"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test obligation_rung

    nightly_step "deep-corpus: pair_layer, held to N on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test pair_layer -- the_excluded_pairs_are_the_pairs_of_n

    nightly_step "deep-corpus: coupling, held to N and to R on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test coupling -- the_coupling_is_held_to_n_and_to_r

    nightly_step "deep-corpus: known_dead, with the denials and from deaths alone on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test known_dead -- every_question_answers_alike_with_the_denials_and_from_deaths_alone

    nightly_step "deep-corpus: tree_classes, describe's two routes on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test tree_classes -- every_field_both_routes_compute_is_one_on_the_corpus

    nightly_step "deep-corpus: structure_invariance, the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test structure_invariance

    nightly_step "deep-corpus: route_invariance, the slow entries at the default budget"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test route_invariance -- the_state_route_and_route_1_print_one_read_out

    nightly_step "deep-corpus: import_invariance, the slow entries"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test import_invariance

    nightly_step "deep-corpus: jobs_invariance, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test jobs_invariance

    nightly_step "deep-corpus: dot_wellformed, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test dot_wellformed

    nightly_step "deep-corpus: renaming_invariance, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test renaming_invariance

    nightly_step "deep-corpus: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    # ── deep-corpus-shards, once per shard of its matrix, one after another ──
    nightly_step "deep-corpus-shards 1/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    nightly_step "deep-corpus-shards 1/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    nightly_step "deep-corpus-shards 1/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    nightly_step "deep-corpus-shards 1/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    nightly_step "deep-corpus-shards 1/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    nightly_step "deep-corpus-shards 1/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    nightly_step "deep-corpus-shards 1/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    nightly_step "deep-corpus-shards 1/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    nightly_step "deep-corpus-shards 2/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    nightly_step "deep-corpus-shards 2/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    nightly_step "deep-corpus-shards 2/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    nightly_step "deep-corpus-shards 2/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    nightly_step "deep-corpus-shards 2/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    nightly_step "deep-corpus-shards 2/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    nightly_step "deep-corpus-shards 2/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    nightly_step "deep-corpus-shards 2/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    nightly_step "deep-corpus-shards 3/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    nightly_step "deep-corpus-shards 3/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    nightly_step "deep-corpus-shards 3/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    nightly_step "deep-corpus-shards 3/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    nightly_step "deep-corpus-shards 3/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    nightly_step "deep-corpus-shards 3/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    nightly_step "deep-corpus-shards 3/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    nightly_step "deep-corpus-shards 3/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    nightly_step "deep-corpus-shards 4/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    nightly_step "deep-corpus-shards 4/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    nightly_step "deep-corpus-shards 4/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    nightly_step "deep-corpus-shards 4/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    nightly_step "deep-corpus-shards 4/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    nightly_step "deep-corpus-shards 4/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    nightly_step "deep-corpus-shards 4/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    nightly_step "deep-corpus-shards 4/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    # ── sweeps: the sweeps that guard no answer, at the default depth, and the wrong answers ──
    nightly_step "sweeps: the sweeps no other nightly step runs whole, at the default depth"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer -p ein-render -p ein-cli --test theory_share --test pair_layer --test coupling --test node_coupling --test cover --test every_object_once --test h_space_view --test summary_properties

    nightly_step "sweeps: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    nightly_step "sweeps: utils/wrong_answers.py"
    python3 "${SCRIPT_DIR}/utils/wrong_answers.py"

    # ── mutants, once per shard of its matrix ──
    nightly_step "mutants 1/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 1/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="1/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 2/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 2/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="2/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 3/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 3/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="3/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 4/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 4/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="4/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 5/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 5/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="5/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 6/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 6/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="6/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 7/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 7/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="7/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 8/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 8/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="8/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 9/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 9/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="9/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 10/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 10/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="10/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 11/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 11/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="11/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    nightly_step "mutants 12/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    nightly_step "mutants 12/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="12/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    # ── frontend-fuzz, once per seed of its matrix, at the nightly's budget ──
    nightly_step "frontend-fuzz: seed 1"
    EIN_FUZZ_ITERS="20000" EIN_FUZZ_SEED="1" cargo test --manifest-path "${MANIFEST}" -p ein-ir --profile gate --test fuzz_properties

    nightly_step "frontend-fuzz: seed 987654321"
    EIN_FUZZ_ITERS="20000" EIN_FUZZ_SEED="987654321" cargo test --manifest-path "${MANIFEST}" -p ein-ir --profile gate --test fuzz_properties

    # ── benches ──
    nightly_step "benches: cargo bench --bench engine -- --test"
    cargo bench --manifest-path "${MANIFEST}" --bench engine -- --test

    exit 0
fi

# `--dev-host` (the header's paragraph): the nightly's steps at full budget,
# in the nightly's order, with the steps that left it where they ran, and the
# ones that never ran in it beside its other slow halves; then exit.
# `dev_host_step` is one line for `nightly_step`'s reason.
dev_host_step() { step "$@"; }

if [[ "${DEV_HOST}" == 1 ]]; then
    if [[ $# -ne 1 ]]; then
        echo "error: --dev-host takes no other argument: it runs the dev host's steps as written." >&2
        exit 2
    fi
    if ! command -v python3 >/dev/null 2>&1; then
        echo "error: no python3 on PATH — the dev host's scripts did not run." >&2
        exit 127
    fi
    cd "${SCRIPT_DIR}"
    GATE_TMP="${SCRIPT_DIR}/build/gate-tmp-$$"
    rm -rf "${GATE_TMP}"
    mkdir -p "${GATE_TMP}"
    trap 'rm -rf "${GATE_TMP}"' EXIT
    # A corpus cell past five minutes is killed here and fails; on the CI
    # tiers it is named on stderr and waited for.
    export EIN_CORPUS_TIMEOUT=300

    # ── deep-corpus, and the slow steps that left it ──
    dev_host_step "deep-corpus: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    dev_host_step "deep-corpus: corpus_cli, the slow entries"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test corpus_cli

    dev_host_step "dev host: id_order_invariance, eight seeds, every program"
    EIN_ID_SEEDS="8" EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    dev_host_step "dev host: the timing checks, every ignored test of the workspace"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate --workspace -- --ignored

    dev_host_step "dev host: the timing checks of the corpus sweeps, which cargo test runs only by name"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate --workspace --test corpus_cli --test explore --test lever_invariance --test test_cli -- --ignored

    dev_host_step "dev host: EinAf's timing checks, every ignored test"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${SCRIPT_DIR}/einaf/Cargo.toml" --profile gate -- --ignored

    dev_host_step "deep-corpus: answer_dump, the heavy_dump runs too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_dump

    dev_host_step "deep-corpus: lever_invariance, the slow cells"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test lever_invariance -- every_declared_lever_cell_moves_no_line_of_any_mode

    dev_host_step "deep-corpus: region, the slow half"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test region -- the_state_route_is_route_1_on_zebra2_minus_15_through_layer_6

    dev_host_step "deep-corpus: obligation_rung, the slow half"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test obligation_rung

    dev_host_step "deep-corpus: pair_layer, held to N on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test pair_layer -- the_excluded_pairs_are_the_pairs_of_n

    dev_host_step "deep-corpus: coupling, held to N and to R on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test coupling -- the_coupling_is_held_to_n_and_to_r

    dev_host_step "deep-corpus: known_dead, with the denials and from deaths alone on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test known_dead -- every_question_answers_alike_with_the_denials_and_from_deaths_alone

    dev_host_step "deep-corpus: tree_classes, describe's two routes on the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test tree_classes -- every_field_both_routes_compute_is_one_on_the_corpus

    dev_host_step "deep-corpus: structure_invariance, the slow entries too"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test structure_invariance

    dev_host_step "deep-corpus: route_invariance, the slow entries at the default budget"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test route_invariance -- the_state_route_and_route_1_print_one_read_out

    dev_host_step "deep-corpus: import_invariance, the slow entries"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test import_invariance

    dev_host_step "deep-corpus: jobs_invariance, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test jobs_invariance

    dev_host_step "deep-corpus: dot_wellformed, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test dot_wellformed

    dev_host_step "deep-corpus: renaming_invariance, every program"
    EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test renaming_invariance

    dev_host_step "deep-corpus: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    dev_host_step "dev host: utils/stdlib_census.py --check"
    python3 "${SCRIPT_DIR}/utils/stdlib_census.py" --check

    dev_host_step "dev host: utils/review_bundle.py"
    python3 "${SCRIPT_DIR}/utils/review_bundle.py"

    dev_host_step "dev host: utils/doc_audit.py --links --check build/review"
    python3 "${SCRIPT_DIR}/utils/doc_audit.py" --links --check build/review

    dev_host_step "dev host: utils/check_doc_blocks.py --plantuml"
    python3 "${SCRIPT_DIR}/utils/check_doc_blocks.py" --plantuml

    # ── deep-corpus-shards, once per shard of its matrix, one after another ──
    dev_host_step "deep-corpus-shards 1/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    dev_host_step "deep-corpus-shards 1/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    dev_host_step "deep-corpus-shards 1/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    dev_host_step "deep-corpus-shards 1/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    dev_host_step "deep-corpus-shards 1/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    dev_host_step "deep-corpus-shards 1/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    dev_host_step "deep-corpus-shards 1/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="1/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    dev_host_step "deep-corpus-shards 1/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    dev_host_step "deep-corpus-shards 2/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    dev_host_step "deep-corpus-shards 2/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    dev_host_step "deep-corpus-shards 2/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    dev_host_step "deep-corpus-shards 2/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    dev_host_step "deep-corpus-shards 2/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    dev_host_step "deep-corpus-shards 2/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    dev_host_step "deep-corpus-shards 2/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="2/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    dev_host_step "deep-corpus-shards 2/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    dev_host_step "deep-corpus-shards 3/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    dev_host_step "deep-corpus-shards 3/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    dev_host_step "deep-corpus-shards 3/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    dev_host_step "deep-corpus-shards 3/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    dev_host_step "deep-corpus-shards 3/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    dev_host_step "deep-corpus-shards 3/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    dev_host_step "deep-corpus-shards 3/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="3/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    dev_host_step "deep-corpus-shards 3/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    dev_host_step "deep-corpus-shards 4/4: the test binaries, built"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli -p ein-infer -p ein-render --profile gate --no-run

    dev_host_step "deep-corpus-shards 4/4: answer_round_trip, the slow and heavy_dump entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-cli --profile gate --test answer_round_trip

    dev_host_step "deep-corpus-shards 4/4: corpus_cores, the slow entries"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test corpus_cores

    dev_host_step "deep-corpus-shards 4/4: id_order_invariance, every program"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-render --profile gate --test id_order_invariance

    dev_host_step "deep-corpus-shards 4/4: order, every order of the tree one answer, every order and the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test order

    dev_host_step "deep-corpus-shards 4/4: first_contradiction, a dead node stopped and run to quiescence one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test first_contradiction

    dev_host_step "deep-corpus-shards 4/4: agenda, the agenda and the written order one answer, the slow entries too"
    EIN_CORPUS_SLOW="1" EIN_TEST_SHARD="4/4" TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" -p ein-infer --profile gate --test agenda

    dev_host_step "deep-corpus-shards 4/4: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    # ── sweeps: the sweeps that guard no answer, at the default depth, and the wrong answers ──
    dev_host_step "sweeps: the sweeps no other nightly step runs whole, at the default depth"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer -p ein-render -p ein-cli --test theory_share --test pair_layer --test coupling --test node_coupling --test cover --test every_object_once --test h_space_view --test summary_properties

    dev_host_step "sweeps: utils/check_test_scratch.py"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    dev_host_step "sweeps: utils/wrong_answers.py"
    python3 "${SCRIPT_DIR}/utils/wrong_answers.py"

    # ── mutants, once per shard of its matrix ──
    dev_host_step "mutants 1/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 1/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="1/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 2/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 2/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="2/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 3/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 3/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="3/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 4/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 4/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="4/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 5/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 5/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="5/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 6/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 6/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="6/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 7/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 7/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="7/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 8/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 8/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="8/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 9/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 9/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="9/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 10/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 10/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="10/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 11/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 11/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="11/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    dev_host_step "mutants 12/12: cargo build -p ein-cli --profile gate --bin ein"
    cargo build --manifest-path "${MANIFEST}" -p ein-cli --profile gate --bin ein

    dev_host_step "mutants 12/12: utils/stdlib_mutants.py --check"
    EIN_TEST_SHARD="12/12" python3 "${SCRIPT_DIR}/utils/stdlib_mutants.py" --check --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

    # ── frontend-fuzz, once per seed of the nightly's matrix, at P1a.1's budget ──
    dev_host_step "frontend-fuzz: seed 1, a million inputs"
    EIN_FUZZ_ITERS="1000000" EIN_FUZZ_SEED="1" cargo test --manifest-path "${MANIFEST}" -p ein-ir --profile gate --test fuzz_properties

    dev_host_step "frontend-fuzz: seed 987654321, a million inputs"
    EIN_FUZZ_ITERS="1000000" EIN_FUZZ_SEED="987654321" cargo test --manifest-path "${MANIFEST}" -p ein-ir --profile gate --test fuzz_properties

    # ── benches ──
    dev_host_step "benches: cargo bench --bench engine -- --test"
    cargo bench --manifest-path "${MANIFEST}" --bench engine -- --test

    exit 0
fi

if [[ "${CHECKS}" == 1 ]]; then
    for tool in python3 rustfmt; do
        if ! command -v "${tool}" >/dev/null 2>&1; then
            echo "error: no ${tool} on PATH — the static checks did not run." >&2
            echo "       Install it, or pass --tests-only." >&2
            exit 127
        fi
    done
    if ! cargo clippy --version >/dev/null 2>&1; then
        echo "error: no clippy — 'rustup component add clippy', or --tests-only." >&2
        exit 127
    fi

    step "utils/stdlib_manifest.py"
    python3 "${SCRIPT_DIR}/utils/stdlib_manifest.py"

    step "utils/check_hashmap_iteration.py"
    python3 "${SCRIPT_DIR}/utils/check_hashmap_iteration.py"

    # Every tracked file that refers to another: each `.md`'s links, the links
    # in a Rust comment, and the bare paths in a `.ein` comment and in
    # `corpus/corpus.toml`. Not scoped to `docs/ein/`, which `doc_audit.py`
    # defaults to: a relative link resolves or it does not wherever it is
    # written, and a page that moves takes every reference to it along. With
    # them, every decision id the project cites names exactly one file under
    # `docs/decisions/`.
    step "utils/doc_audit.py --links --check"
    python3 "${SCRIPT_DIR}/utils/doc_audit.py" --links --check --tracked

    # The release voice, with no baseline: no milestone, phase, stage or task
    # id, no plan's finding, followup or review id, no case of the
    # wrong-answer register, no path into the process and no date where the
    # project keeps its prose.
    step "utils/check_release_voice.py"
    python3 "${SCRIPT_DIR}/utils/check_release_voice.py"

    # The gate's, the nightly's and the dev host's step lists against the two
    # workflows, and what `--tests-only` skips against this guard.
    step "utils/check_gate_steps.py"
    python3 "${SCRIPT_DIR}/utils/check_gate_steps.py"

    # The process tools that copy a list of the engine's (the editor grammar,
    # the review driver) against the engine.
    step "utils/check_tool_mirrors.py"
    python3 "${SCRIPT_DIR}/utils/check_tool_mirrors.py"

    # The pages' own rules. A diagram of `docs/` is a file under a `diagrams/`
    # folder with the picture drawn from it beside it, and no fenced block of
    # a page: every `.dot` is one this Graphviz lays out, and every picture
    # carries its source's hash (`render_diagrams.py --check`, which draws
    # nothing). Every page and folder under the four perspectives is numbered
    # in its folder's reading order, 01 to n with no gap; then the rules on a
    # page's languages. `--plantuml`, the dev host's, draws the `.puml` sources.
    step "utils/check_doc_blocks.py"
    python3 "${SCRIPT_DIR}/utils/check_doc_blocks.py"

    step "cargo fmt --all --check"
    if ! cargo fmt --manifest-path "${MANIFEST}" --all --check; then
        echo >&2
        echo "error: formatting drift above — the diff is what rustfmt would do." >&2
        echo "       Fix with: cargo fmt --manifest-path ein.rs/Cargo.toml --all" >&2
        exit 1
    fi

    # `--all-targets`, so the lints see tests and benches too. Four of the six
    # findings S1c.1.5 fixed were in `ein-cli`, which clippy had never reached
    # because it stops at the first crate that fails to compile.
    step "cargo clippy --workspace --all-targets -D warnings"
    cargo clippy --manifest-path "${MANIFEST}" --workspace --all-targets -- -D warnings

    # The corpus sweeps, by name: their manifests mark them `test = false`, so
    # that `cargo test --workspace` neither builds nor runs them, and
    # `--all-targets` leaves them out with it.
    step "cargo clippy, the corpus sweeps by name, -D warnings"
    cargo clippy --manifest-path "${MANIFEST}" --workspace \
        --test agenda --test alive_invariant --test answer_dump \
        --test answer_round_trip --test arith_search_free --test arith_theory \
        --test claim_round_trip --test claim_routes --test corpus_cli \
        --test corpus_cores --test coupling --test cover \
        --test dot_wellformed --test every_object_once --test exactly_one \
        --test explore --test first_contradiction --test h_space_view \
        --test id_order_invariance --test import_invariance --test int_theory \
        --test jobs_invariance --test known_dead --test lever_invariance \
        --test line_modes_past_the_limit --test node_coupling --test order \
        --test pair_layer --test read_out --test region --test region_modes \
        --test renaming_invariance --test route_invariance \
        --test structure_invariance --test summary_properties --test test_cli \
        --test theory_share --test tree_classes --test unheld \
        -- -D warnings

    # `--no-deps` on purpose: what is being checked is *this* workspace's docs,
    # and a dependency's rustdoc warnings are not ours to fix. `-D warnings`
    # rather than `-D rustdoc::broken_intra_doc_links` alone, because the other
    # lints in that family are the same kind of rot — a private item linked
    # from a public one, an `<path>` read as an HTML tag, a link whose explicit
    # target repeats its label.
    step "cargo doc --no-deps, -D warnings"
    if ! RUSTDOCFLAGS="-D warnings" cargo doc -q --manifest-path "${MANIFEST}" \
            --workspace --no-deps; then
        echo >&2
        echo "error: rustdoc above — every link in a public doc comment must resolve." >&2
        echo "       A reference that cannot be a link is still fine as \`code\`." >&2
        exit 1
    fi
fi

# The tests' `TMPDIR` (M1e2 S1e2.3.5, the header's last paragraph): this
# process's, so two gates never share one, and gone however the script ends.
GATE_TMP="${SCRIPT_DIR}/build/gate-tmp-$$"
rm -rf "${GATE_TMP}"
mkdir -p "${GATE_TMP}"
trap 'rm -rf "${GATE_TMP}"' EXIT

step "cargo test --profile gate --workspace"
TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate --workspace ${ARGS[@]+"${ARGS[@]}"}

# EinAf's tests, after the engine's: a package of its own outside the
# engine's workspace, which links the engine's crates by path and builds them
# again into `einaf/target/`. Under the same `TMPDIR`, so the scratch check
# below reads what both left. The arguments forwarded to the engine's
# `cargo test` are not forwarded here: they name the engine's packages.
step "einaf: cargo test --profile gate"
TMPDIR="${GATE_TMP}" cargo test --manifest-path "${SCRIPT_DIR}/einaf/Cargo.toml" --profile gate

# The calculator's batch under the work counters, `cargo test -p ein-infer
# --features counters --test arith_batch`, was a step here from M1f S1f.6.3 to
# S1f.6.21, when the user ruled it out of the gate. No tier runs it: a stage
# that changes a rule of the calculator runs it by hand.

# Everything a test left in its `TMPDIR`, named with the file that wrote it;
# exit 1 if there is anything. Reached only after a green `cargo test`.
step "utils/check_test_scratch.py"
python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

# Every generated project file is what its generator writes, the read-out
# examples page among them, written from the binary the tests just ran. Not a
# static check: it runs the binary, and `--tests-only` keeps it, as the tests
# that ran these checks did.
step "utils/check_generated.py"
python3 "${SCRIPT_DIR}/utils/check_generated.py" --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

# The oracle's region against the per-subset route on ten programs, and 300
# random regions written as programs and read back, with the binary the tests
# ran.
step "utils/check_region_routes.py"
python3 "${SCRIPT_DIR}/utils/check_region_routes.py" --bin "${SCRIPT_DIR}/ein.rs/target/gate/ein"

# M1e2 S1e2.1.6 — the review bundle for one small register case, built into a
# temporary directory with the gate profile's `ein` the step above just tested
# (`target/gate/ein`, M1f S1f.6.39), every
# SVG non-empty and every link and image reference resolving. The bundle is
# generated and gitignored, so nothing else would notice it break until the
# review that needed it. Not behind the `--tests-only` guard: it is a test of
# what the engine writes, not a static check. The whole bundle is nightly's.
step "utils/review_bundle.py --smoke"
python3 "${SCRIPT_DIR}/utils/review_bundle.py" --smoke

# **The corpus sweeps, by name** (Q-M2.46). Their crates' manifests mark them
# `test = false`, so `cargo test --workspace` above built and ran none of
# them. First the ones whose failure is a wrong answer, as the per-commit
# tier runs them, there in jobs side by side and the two longest in shards,
# here one after another and whole; then the ones that guard a rendering, an
# explanation or a contract, which the per-commit tier leaves to the nightly
# and the gate runs at the default depth. A run narrowed by arguments is the
# workspace's tests narrowed, as it was, and runs none of them.
if [[ ${#ARGS[@]} -eq 0 ]]; then
    step "the answer's sweeps: explore, every mode against the oracle"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer \
        --test explore

    step "the answer's sweeps: lever_invariance, no lever moves an answer"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-cli \
        --test lever_invariance

    step "the answer's sweeps: the region, import forms, the calculator"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer -p ein-cli \
        --test region --test import_invariance --test arith_theory \
        --test alive_invariant

    step "the answer's sweeps: the agenda, a claim's routes, what a route knows dead"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer -p ein-render \
        --test agenda --test claim_routes --test known_dead \
        --test line_modes_past_the_limit --test claim_round_trip

    step "the answer's sweeps: describe's routes, the tree's order, the first contradiction, renaming"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-infer -p ein-render \
        --test tree_classes --test order --test first_contradiction \
        --test read_out --test renaming_invariance --test exactly_one

    step "the answer's sweeps: the corpus through the binary, the routes, the modes, --jobs"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-render -p ein-infer -p ein-cli \
        --test jobs_invariance --test int_theory --test unheld \
        --test corpus_cli --test route_invariance --test region_modes \
        --test test_cli --test arith_search_free

    step "the sweeps that guard no answer, at the default depth"
    TMPDIR="${GATE_TMP}" cargo test --manifest-path "${MANIFEST}" --profile gate -p ein-render -p ein-infer -p ein-cli \
        --test dot_wellformed --test every_object_once \
        --test id_order_invariance --test corpus_cores \
        --test structure_invariance --test theory_share --test pair_layer \
        --test coupling --test node_coupling --test cover \
        --test answer_round_trip --test answer_dump --test summary_properties \
        --test h_space_view

    step "utils/check_test_scratch.py, after the sweeps"
    python3 "${SCRIPT_DIR}/utils/check_test_scratch.py" "${GATE_TMP}"

    # The open wrong answers, `plans/wrong_answers/register.toml`: the register's
    # own keys, then the project's runner on the file (`ein-cli`'s example
    # `held_answers --open`), each row's run through the binary and its region
    # through the library, so a row whose answer changes fails here. Not behind
    # the `--tests-only` guard: it runs the engine. The nightly's, on CI.
    step "utils/wrong_answers.py"
    python3 "${SCRIPT_DIR}/utils/wrong_answers.py"
fi

# CI's last step, and it is not a measurement: `--test` runs each bench once
# to see that it runs. A bench that stopped compiling is invisible to
# `cargo test` — `cargo test -p ein-corpus --no-run -v` builds no `engine`
# target — and `ein-corpus`'s bench set is the only consumer of several `pub`
# items in the engine.
#
# **It is inside the `CHECKS` guard on purpose**, which is M1e S1e.4.5 asking
# `TE-L3` the opposite of what it recommended. Not because it is slow — 0.21 s
# warm — but because it is the other half of a pair the flag drops whole: the
# bench is *type-checked* by `cargo clippy --workspace --all-targets` above,
# which emits its `.rmeta`, and codegen'd and run here. Running only this half
# would restore the expensive one while leaving the cheap, stricter one
# skipped. Nor can it buy the property the finding argues for: `--tests-only`
# would still skip seven CI steps, so it is a subset either way, and the
# header's job is to say so rather than to stop being true. What it would cost
# is the number that decided it — the bench builds the **release** profile,
# which `cargo test`'s profile shares no artifacts with (the dev profile then,
# the gate profile since M1f S1f.6.39, whose `target/gate/` is its own), so the first
# `--tests-only` after an engine edit pays a release codegen: **5.3 s**
# against **1.6 s** for all six static checks warm (measured 2026-09-01,
# `touch ein-infer/src/lib.rs` then `cargo bench --bench engine --no-run`),
# three times the flag's whole saving, on the iteration loop the flag exists
# for.
if [[ "${CHECKS}" == 1 ]]; then
    step "cargo bench --bench engine -- --test"
    cargo bench -q --manifest-path "${MANIFEST}" --bench engine -- --test
fi
