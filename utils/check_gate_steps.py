#!/usr/bin/env python3
"""check_gate_steps.py — `./run_tests.sh` runs what CI runs, a check, not a convention.

    python3 utils/check_gate_steps.py

`run_tests.sh` holds three step lists, and two workflows hold the remote
copies of them: the gate against `.github/workflows/per-commit.yml`,
`--nightly` against `.github/workflows/nightly.yml`, and `--dev-host` against
the nightly plus the steps that left it. Hand-written copies drift, and a
local gate that is a subset of the remote one is a local gate that lies: this
script reads each list out of the file that runs it and fails on any
difference. Nothing here is a third copy of a list. It is a static step of
the gate, in both copies of the gate's list, and reads only files: the
script, the two workflows, the crates' manifests and test sources (for the
sweeps they leave out of `cargo test`, what reads `EIN_CORPUS_SLOW` and what
is `#[ignore]`d) and one documentation page; and it runs
`utils/ci_image.sh tag`, which reads two more, for the image's name.

What is compared is the **commands**, after one normalisation:

| side | what a step is | normalisation |
|---|---|---|
| `run_tests.sh` | the statement after a `step "…"` (gate), `nightly_step "…"` or `dev_host_step "…"` banner | strip `if ! ` … `; then`, join `\\` continuations, drop `"${SCRIPT_DIR}/"`, `--manifest-path "${MANIFEST}"`, `-q`, `${ARGS[@]…}` |
| a workflow | every `- run:` but the provisioning named with why, job by job, a matrix job once per value with `${{ matrix.KEY }}` replaced | fold the step's `env: { K: "V" }` into a `K="V" ` prefix |

The checks, each a function below:

- **the gate runs every step of the per-commit tier**, whose jobs run side by
  side, so the two are compared as sets: a sweep run in shards there is its
  one unsharded run here, and the tier's two test jobs of the workspace
  (`ein-cli`'s and the rest's) are the gate's one `cargo test --profile gate
  --workspace`; every other step of the gate is one `GATE_ONLY` names with
  why, which the nightly runs (Q-M2.46: the gate is the per-commit tier and
  the nightly's sweeps at the default depth); every job that runs a test
  checks its `TMPDIR` after it, and the gate after its last;
- **the corpus sweeps**: every test target a crate's manifest marks `test =
  false`, which `cargo test --workspace` neither builds nor runs, is run by
  name on the per-commit tier or by a `GATE_ONLY` step, and linted by name by
  the tier's second clippy step;
- what `--tests-only` skips is read out of the script's `CHECKS` guard and is
  the static checks and the bench smoke, and the script's header states that
  count in words;
- `--nightly`'s list is nightly.yml's, in order; every exception names a step
  the workflow has; the slow cells and the round trip's slow half run under
  the gate profile with `EIN_CORPUS_SLOW`; every job's tests run under the
  checked `TMPDIR` and are followed by the scratch check; every sharded step
  runs every one of its shards;
- `--dev-host` runs every nightly step, in order, at the dev host's fuzz
  budget, and exactly the steps `DEV_HOST_ONLY` names with why besides; the
  fuzzer runs at each tier's budget; the dev host's tests run under the
  checked `TMPDIR`; and every `#[ignore]`d test, a timing check, is reached
  by one of its `-- --ignored` steps;
- a nightly step that names one test runs that test, and either it is the one
  place its target reads `EIN_CORPUS_SLOW` or the dev host runs the whole
  target with the flag; every test target that reads `EIN_CORPUS_SLOW` runs
  with it on some tier, or `NO_SLOW_TIER` excuses it with a premise checked
  here;
- **every job runs in CI's image**: each job of per-commit.yml and nightly.yml
  and release.yml's three test jobs names `utils/ci_image.sh tag` in its
  `container:`, as uid 1001, installs nothing (no `apt-get`, no toolchain or
  Python action) and spells no path of the runner's (`${{ github.workspace }}`
  is one), so an edit to the Dockerfile or a new toolchain pin fails here
  until `utils/ci_image.sh pin` names the new image everywhere.

What it does not catch: a step that differs only in the environment a job
gives it beyond its `env:` blocks and its image (`GATE_TMP`'s spelling, the
`working-directory`), an image named here that the registry does not have
(the job fails to start), and a flag dropped from both copies at once, which
is why the slow flag's two steps are pinned by name.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = "run_tests.sh"
PER_COMMIT = ".github/workflows/per-commit.yml"
NIGHTLY = ".github/workflows/nightly.yml"
RELEASE = ".github/workflows/release.yml"


def read(rel: str) -> str:
    return (ROOT / rel).read_text(encoding="utf-8")


# ── the shared parse ──────────────────────────────────────────────────

def normalise(cmd: str) -> str:
    """One space between words, nothing at the ends."""
    return " ".join(cmd.split())


def shell_steps(text: str, banner: str) -> list[str]:
    """The steps of `run_tests.sh` that a `banner "…"` line announces, in order.

    A line is a banner when it *starts* with `banner "`, so the one-line
    definition `nightly_step() { step "$@"; }` is not one. The command is the
    statement after the banner, one logical line that trailing backslashes
    may spread over several, with what a shell needs and a workflow does not
    taken off; `"${SCRIPT_DIR}/x"` is rewritten per token, so semantic quotes,
    `RUSTDOCFLAGS="-D warnings"`, survive and are compared."""
    opening = f'{banner} "'
    lines = text.split("\n")
    out = []
    for i, line in enumerate(lines):
        if not line.lstrip().startswith(opening):
            continue
        j = i + 1
        cmd = ""
        while j < len(lines):
            piece = lines[j].strip()
            cmd += piece[:-1] if piece.endswith("\\") else piece
            if not piece.endswith("\\"):
                break
            cmd += " "
            j += 1
        if cmd.startswith("if ! "):
            cmd = cmd[len("if ! "):]
        while cmd.endswith("; then"):
            cmd = cmd[: -len("; then")]
        cmd = (cmd.replace('--manifest-path "${MANIFEST}" ', "")
                  .replace(" -q ", " ")
                  .replace('${ARGS[@]+"${ARGS[@]}"}', ""))
        tokens = []
        for t in cmd.split():
            if t.startswith('"${SCRIPT_DIR}/') and t.endswith('"'):
                t = t[len('"${SCRIPT_DIR}/'):-1]
            tokens.append(t)
        out.append(normalise(" ".join(tokens)))
    return out


def env_prefix(line: str) -> str | None:
    """A workflow step's `env: { K: "V", … }` as the shell's `K="V" … ` prefix."""
    body = line.strip()
    if not (body.startswith("env: { ") and body.endswith(" }")):
        return None
    body = body[len("env: { "):-len(" }")]
    out = ""
    for kv in body.split(", "):
        if ": " in kv:
            k, v = kv.split(": ", 1)
            out += f"{k}={v} "
    return out


# ── the gate and per-commit.yml ───────────────────────────────────────

# The workflows' `- run:` lines that are provisioning, not checks, with why.
PROVISIONING = [
    ('mkdir -p "${GITHUB_WORKSPACE}/build/gate-tmp" '
     '&& echo "GATE_TMP=${GITHUB_WORKSPACE}/build/gate-tmp" >> "${GITHUB_ENV}"',
     "provisioning: the tests' TMPDIR, which the gate makes itself just before its test step; "
     "exported from `$GITHUB_WORKSPACE`, since a container job's `${{ github.workspace }}` is "
     "the runner's path"),
]

# The per-commit tier's `run:` lines that are not gate steps: the
# provisioning, and the binary EinAf's job builds for its tests to compare
# with, which the gate's workspace tests build before EinAf's run.
NOT_GATE_STEPS = PROVISIONING + [
    ("cargo build --manifest-path ein.rs/Cargo.toml -p ein-cli --profile gate --bin ein",
     "provisioning: EinAf's tests hold its answers to `ein.rs/target/gate/ein`, which the "
     "gate's `cargo test --profile gate --workspace` builds before EinAf's step"),
]

# The gate's one test step of the workspace, and the per-commit tier's two
# jobs that run it side by side.
WORKSPACE = 'TMPDIR="${GATE_TMP}" cargo test --profile gate --workspace'
WORKSPACE_SPLIT = [
    'TMPDIR="${GATE_TMP}" cargo test -p ein-cli --profile gate',
    'TMPDIR="${GATE_TMP}" cargo test --profile gate --workspace --exclude ein-cli',
]

# The gate's steps that the per-commit tier does not run, with why: each is a
# step of the nightly, which the check below holds (a sweep there is run
# whole, by name, with or without its slow half).
GATE_ONLY = [
    ('TMPDIR="${GATE_TMP}" cargo test --profile gate -p ein-render -p ein-infer -p ein-cli '
     '--test dot_wellformed --test every_object_once --test id_order_invariance '
     '--test corpus_cores --test structure_invariance --test theory_share --test pair_layer '
     '--test coupling --test node_coupling --test cover --test answer_round_trip '
     '--test answer_dump --test summary_properties --test h_space_view',
     "the corpus sweeps that guard a rendering, an explanation or a contract and no answer: "
     "the nightly's, which per commit would pass the tier's budget (Q-M2.46)"),
    ("python3 utils/wrong_answers.py",
     "the open wrong answers held to the binary: the nightly's, a process check of the register"),
    ("cargo bench --bench engine -- --test",
     "the bench smoke: each bench run once, no measurement; the nightly's `benches` job"),
]

# What `--tests-only` skips: the static checks, then the bench smoke, in the
# script's order. Read out of the guard, held to this list, so a step that
# gains or loses the guard fails here.
TESTS_ONLY_SKIPS = [
    "utils/stdlib_manifest.py",
    "utils/check_hashmap_iteration.py",
    "utils/doc_audit.py --links --check",
    "utils/check_release_voice.py",
    "utils/check_gate_steps.py",
    "utils/check_tool_mirrors.py",
    "utils/check_doc_blocks.py",
    "cargo fmt --all --check",
    "cargo clippy --workspace --all-targets -D warnings",
    "cargo clippy, the corpus sweeps by name, -D warnings",
    "cargo doc --no-deps, -D warnings",
    "cargo bench --bench engine -- --test",
]

WORDS = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
         "ten", "eleven", "twelve"]


def expanded(all_jobs: list["Job"], excused: list[str]) -> list[str]:
    """Every `run:` of the jobs but the excused, in order, a matrix job once
    per value of its matrix."""
    steps = []
    for job in all_jobs:
        runs = [r for r in job.runs if r not in excused]
        if job.matrix is None:
            steps.extend(runs)
        else:
            key, values = job.matrix
            for v in values:
                steps.extend(r.replace("${{ matrix." + key + " }}", v) for r in runs)
    return steps


def sharded(steps: list[str], where: str) -> tuple[list[str], list[str]]:
    """`steps` with a sweep's shards read as its one unsharded run, and the
    complaints: every sharded step runs every one of its shards, once."""
    bad, out, shards = [], [], {}
    for s in steps:
        cmd, shard = unsharded(s)
        if shard is None:
            out.append(s)
            continue
        if cmd not in shards:
            out.append(cmd)
        shards.setdefault(cmd, []).append(shard)
    for cmd, got in shards.items():
        got.sort()
        n = got[0][1]
        if got != [(k, n) for k in range(1, n + 1)]:
            bad.append(f"{where} runs `{cmd}` on the shards {got}, where a sharding into {n} runs "
                       f"each of 1/{n} to {n}/{n} once")
    return out, bad


def scratch_checked(all_jobs: list["Job"], where: str) -> tuple[int, list[str]]:
    """Every job of a workflow that runs a test runs it under the tests'
    TMPDIR and checks that directory after its last test. How many jobs
    check one, and the complaints."""
    bad, checked = [], 0
    for job in all_jobs:
        tests = [i for i, r in enumerate(job.runs) if "cargo test" in r]
        if SCRATCH_CHECK not in job.runs:
            if any('TMPDIR="${GATE_TMP}"' in job.runs[i] for i in tests):
                bad.append(f"{where}'s `{job.name}` runs a cargo test under the tests' TMPDIR and "
                           "never checks it")
            continue
        at = job.runs.index(SCRATCH_CHECK)
        checked += 1
        if not tests:
            bad.append(f"{where}'s `{job.name}` runs no cargo test")
        for i in tests:
            if 'TMPDIR="${GATE_TMP}" cargo test' not in job.runs[i]:
                bad.append(f"{where}'s `{job.name}` runs `{job.runs[i]}` outside the checked "
                           "TMPDIR")
        if not all(i < at for i in tests):
            bad.append(f"{where}'s `{job.name}` checks its TMPDIR before its last cargo test")
    return checked, bad


def named_tests(cmd: str) -> list[str]:
    """The test targets a `cargo` command names with `--test`."""
    return re.findall(r"--test (\S+)", cmd)


def check_gate() -> list[str]:
    bad = []
    gate = shell_steps(read(SCRIPT), "step")
    all_jobs, parse = jobs(read(PER_COMMIT))
    bad.extend(parse)
    excused = [normalise(c) for c, _ in NOT_GATE_STEPS]
    every = [r for job in all_jobs for r in job.runs]
    for cmd, why in NOT_GATE_STEPS:
        if normalise(cmd) not in every:
            bad.append(f"NOT_GATE_STEPS excuses `{cmd}` ({why}), and per-commit.yml runs no such "
                       "step")
    ci, shard_bad = sharded(expanded(all_jobs, excused), "per-commit.yml")
    bad.extend(shard_bad)
    # The tier's two test jobs of the workspace are the gate's one step.
    if all(s in ci for s in WORKSPACE_SPLIT):
        ci = [WORKSPACE if s == WORKSPACE_SPLIT[0] else s for s in ci if s != WORKSPACE_SPLIT[1]]
    else:
        bad.append("per-commit.yml no longer runs the workspace's tests as the two jobs "
                   f"WORKSPACE_SPLIT names: {WORKSPACE_SPLIT}")
    only = [normalise(c) for c, _ in GATE_ONLY]
    for s in ci:
        if s not in gate:
            bad.append(f"per-commit.yml runs `{s}`, and ./run_tests.sh does not: a local gate "
                       "that is a subset of the remote one is a local gate that lies")
    for s in gate:
        if s not in ci and s not in only:
            bad.append(f"./run_tests.sh runs `{s}`, which is neither a per-commit step nor one "
                       "GATE_ONLY names with why")
    for s in only:
        if s not in gate:
            bad.append(f"GATE_ONLY names `{s}`, and ./run_tests.sh runs no such step")
        if s in ci:
            bad.append(f"GATE_ONLY names `{s}`, which per-commit.yml runs too")
    # Not vacuous: a parse that matched nothing against nothing would pass.
    if len(gate) < 15:
        bad.append(f"only {len(gate)} steps parsed out of run_tests.sh: the parse, not the gate, "
                   f"is what changed: {gate}")
    checked, scratch_bad = scratch_checked(all_jobs, "per-commit.yml")
    bad.extend(scratch_bad)
    if checked < 4:
        bad.append(f"only {checked} per-commit jobs check their TMPDIR")
    tests = [i for i, s in enumerate(gate) if 'TMPDIR="${GATE_TMP}" cargo test' in s]
    checks = [i for i, s in enumerate(gate) if s == SCRATCH_CHECK]
    if not checks or (tests and max(tests) > max(checks)):
        bad.append("./run_tests.sh runs a test after its last check of the tests' TMPDIR")
    return bad


def sweep_targets() -> dict[str, list[str]]:
    """Every test target a crate's manifest marks `test = false`, which
    `cargo test` neither builds nor runs: name → its crates."""
    out: dict[str, list[str]] = {}
    for c in sorted((ROOT / "ein.rs/crates").iterdir()):
        manifest = c / "Cargo.toml"
        if not manifest.is_file():
            continue
        for name in re.findall(r'\[\[test\]\]\nname = "([^"]+)"\ntest = false\n',
                               manifest.read_text(encoding="utf-8")):
            out.setdefault(name, []).append(c.name)
    return out


def check_sweeps(nightly: list[str]) -> list[str]:
    """Every corpus sweep is run by name on the per-commit tier or by a step of
    `GATE_ONLY`, which the nightly runs whole; and linted by name."""
    bad = []
    sweeps = sweep_targets()
    if len(sweeps) < 20:
        bad.append(f"only {len(sweeps)} test targets are `test = false`: {sorted(sweeps)}")
    for name, crates in sweeps.items():
        for c in crates:
            if not (ROOT / f"ein.rs/crates/{c}/tests/{name}.rs").is_file():
                bad.append(f"{c}'s manifest names a test target `{name}` with no tests/{name}.rs")
    all_jobs, _ = jobs(read(PER_COMMIT))
    ci = [r for job in all_jobs for r in job.runs]
    per_commit = {t for s in ci if "cargo test" in s for t in named_tests(s)}
    gate_only = {t for c, _ in GATE_ONLY if "cargo test" in c for t in named_tests(c)}
    for t in sorted(set(sweeps) - per_commit - gate_only):
        bad.append(f"the sweep `{t}` is `test = false`, and neither a per-commit step nor a "
                   "GATE_ONLY one runs it by name: no tier runs it")
    for t in sorted((per_commit | gate_only) - set(sweeps)):
        bad.append(f"`{t}` is run by name, and its manifest does not mark it `test = false`: "
                   "`cargo test` runs it a second time")
    for t in sorted(per_commit & gate_only):
        bad.append(f"the sweep `{t}` is run per commit and by a GATE_ONLY step both")
    clippy = [s for s in ci if s.startswith("cargo clippy") and "--test " in s]
    if len(clippy) != 1 or set(named_tests(clippy[0])) != set(sweeps):
        bad.append("per-commit.yml has no one clippy step that names every sweep with `--test`, "
                   "which `--all-targets` leaves out: "
                   f"{[sorted(set(sweeps) ^ set(named_tests(c))) for c in clippy]}")
    # A GATE_ONLY sweep runs whole in the nightly, at either depth.
    for t in sorted(gate_only):
        if not any("cargo test" in s and " -- " not in s and t in named_tests(s) for s in nightly):
            bad.append(f"the sweep `{t}` is GATE_ONLY, and no nightly step runs it whole")
    for c, _ in GATE_ONLY:
        if "cargo test" not in c and normalise(c) not in nightly:
            bad.append(f"GATE_ONLY's `{c}` is no step of the nightly")
    return bad


def check_ignored(dev: list[str]) -> list[str]:
    """Every `#[ignore]`d test, a timing check, is reached by one of the dev
    host's `-- --ignored` steps."""
    bad = []
    sweeps = sweep_targets()
    ignored = [s for s in dev if s.endswith("-- --ignored")]
    workspace = any("cargo test --profile gate --workspace -- --ignored" in s for s in ignored)
    einaf = any("einaf/Cargo.toml" in s for s in ignored)
    by_name = {t for s in ignored for t in named_tests(s)}
    for f in sorted((ROOT / "ein.rs/crates").glob("*/tests/*.rs")):
        if "#[ignore" not in f.read_text(encoding="utf-8", errors="replace"):
            continue
        if f.stem in sweeps:
            if f.stem not in by_name:
                bad.append(f"{f.relative_to(ROOT)} has an #[ignore]d test, and no dev host step "
                           f"runs `--test {f.stem} -- --ignored`")
        elif not workspace:
            bad.append(f"{f.relative_to(ROOT)} has an #[ignore]d test, and the dev host runs no "
                       "`cargo test --profile gate --workspace -- --ignored`")
    if any("#[ignore" in f.read_text(encoding="utf-8", errors="replace")
           for f in (ROOT / "einaf/tests").glob("*.rs")) and not einaf:
        bad.append("EinAf has an #[ignore]d test, and the dev host does not run its tests "
                   "`-- --ignored`")
    return bad


def check_tests_only() -> list[str]:
    """What `--tests-only` skips is what the script guards, and its header says so."""
    bad = []
    text = read(SCRIPT)
    guarded, depth, checks_at = [], 0, None
    for line in text.split("\n"):
        t = line.strip()
        if t.startswith("if "):
            depth += 1
            if checks_at is None and "${CHECKS}" in t and "== 1" in t:
                checks_at = depth
        elif t == "fi":
            if checks_at == depth:
                checks_at = None
            depth = max(depth - 1, 0)
        elif checks_at is not None:
            m = re.fullmatch(r'step "(.*)"', t)
            if m:
                guarded.append(m.group(1))
    if depth != 0:
        bad.append(f"the shell parse is unbalanced: {depth} unclosed `if`")
    if guarded != TESTS_ONLY_SKIPS:
        bad.append("the set `--tests-only` skips moved: the guard holds\n  "
                   + "\n  ".join(guarded) + "\nand this check holds\n  "
                   + "\n  ".join(TESTS_ONLY_SKIPS))
    # The header is the other copy of the set, and the one that drifts.
    statics = len(guarded) - 1  # every guarded step but the bench smoke
    header = []
    for l in text.split("\n"):
        if l and not l.startswith("#"):
            break
        header.append(l)
    usage = next((l for l in header if "--tests-only" in l), None)
    if usage is None:
        bad.append("run_tests.sh's header lists no `--tests-only`")
    elif "bench" not in usage:
        bad.append(f"the header's `--tests-only` line reads `{usage}`: the flag skips the bench "
                   "smoke too")
    word = WORDS[statics] if 0 <= statics < len(WORDS) else str(statics)
    if f"{word} static check" not in "\n".join(header):
        bad.append(f"the header does not say `{word} static check…` anywhere, and the guard "
                   f"holds {statics} of them plus the bench smoke")
    return bad


# ── --nightly, --dev-host and nightly.yml ─────────────────────────────

NOT_NIGHTLY_STEPS = PROVISIONING

# The dev host's steps that the nightly does not run, with why: each is over
# 5 min on the runner, measures rather than checks, or needs a tool CI's
# image does not have.
DEV_HOST_ONLY = [
    ('EIN_ID_SEEDS="8" EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test -p ein-render '
     '--profile gate --test id_order_invariance',
     "over 5 min on the runner; the nightly runs one permutation of every corpus program, in "
     "shards, and the per-commit tier one of every program outside tests/ that searches"),
    ('EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --profile gate --workspace -- --ignored',
     "the timing checks, every `#[ignore]`d test: a verdict that reads the clock is the dev "
     "host's alone, so that no CI tier fails for a slow runner (the slow flag's wall-clock "
     "band, a clock run's patience, a cold open's milliseconds)"),
    ('EIN_CORPUS_SLOW="1" TMPDIR="${GATE_TMP}" cargo test --profile gate --workspace '
     '--test corpus_cli --test explore --test lever_invariance --test test_cli -- --ignored',
     "the timing checks of the corpus sweeps, which `cargo test --workspace` runs only by name"),
    ('TMPDIR="${GATE_TMP}" cargo test --manifest-path einaf/Cargo.toml --profile gate -- --ignored',
     "EinAf's timing checks, every `#[ignore]`d test, for the same reason"),
    ("python3 utils/stdlib_census.py --check",
     "a measurement, over 5 min on the runner; `stdlib_coverage` is its per-commit gate"),
    ("python3 utils/review_bundle.py",
     "over 5 min on the runner; the per-commit `--smoke` reads every register row and builds "
     "four cases"),
    ("python3 utils/doc_audit.py --links --check build/review",
     "left the nightly with the bundle it reads"),
    ("python3 utils/check_doc_blocks.py --plantuml",
     "needs a PlantUML that knows `@startebnf`, which Ubuntu 26.04's package predates; the "
     "per-commit step holds every diagram to its source's hash and the `.dot` sources to Graphviz"),
]

# The fuzzer's budget on the dev host; the nightly runs it at a budget that fits.
DEV_HOST_FUZZ_ITERS = 1_000_000
# The per-commit tier's budget, `EIN_FUZZ_ITERS`' default in
# `ein-ir/tests/fuzz_properties.rs`.
PER_COMMIT_FUZZ_ITERS = 2_000

# Test targets that read `EIN_CORPUS_SLOW` and whose slow half runs on no
# tier, with why; each premise is checked in `check_slow_tiers`.
NO_SLOW_TIER = [
    ("read_out_examples",
     "its slow branch adds only the read-out reference's blocks at `--region-budget 33554432`, "
     "and the page has none; a block that adds one needs a step"),
]

SCRATCH_CHECK = 'python3 utils/check_test_scratch.py "${GATE_TMP}"'


class Job:
    def __init__(self, name: str):
        self.name = name
        self.matrix: tuple[str, list[str]] | None = None
        self.runs: list[str] = []


def jobs(text: str) -> tuple[list[Job], list[str]]:
    """The jobs of a workflow, in order, and the parse's complaints. Enough
    YAML for this file's shapes and no more: a job is a two-space key under
    `jobs:`, and a step's `env:` and a job's `matrix:` are one-line flow maps."""
    lines = text.split("\n")
    bad = []
    start = lines.index("jobs:")
    out: list[Job] = []
    for i in range(start + 1, len(lines)):
        line = lines[i]
        indent = len(line) - len(line.lstrip())
        t = line.strip()
        if indent == 2 and t.endswith(":") and not t.startswith("#"):
            out.append(Job(t[:-1]))
            continue
        if not out:
            continue
        job = out[-1]
        if t.startswith("matrix: { "):
            m = t[len("matrix: { "):]
            assert m.endswith(" }") and ": " in m, f"a matrix is a one-line flow map: {t}"
            key, values = m[:-2].split(": ", 1)
            job.matrix = (key, [v.strip().strip('"') for v in values.strip("[]").split(",")])
            continue
        if not t.startswith("- run: "):
            continue
        cmd = t[len("- run: "):]
        if cmd.startswith("|") or cmd.startswith(">"):
            bad.append(f"nightly.yml's job `{job.name}` has a multi-line `run:` at line {i + 1}: "
                       "a step here is one command, so that `run_tests.sh --nightly` can run it "
                       "as one statement")
            continue
        env = ""
        for l in lines[i + 1:]:
            lt = l.strip()
            if not lt or lt.startswith("#") or lt.startswith("- ") \
                    or len(l) - len(l.lstrip()) <= indent:
                break
            e = env_prefix(l)
            if e is not None:
                env = e
                break
        job.runs.append(normalise(env + cmd))
    return out, bad


def nightly_steps(text: str) -> tuple[list[str], list[str], list[Job], list[str]]:
    """Every `run:` the nightly executes, in order, a matrix job expanded once
    per value; every `run:` as written; the jobs; the parse's complaints."""
    all_jobs, bad = jobs(text)
    excused = [normalise(c) for c, _ in NOT_NIGHTLY_STEPS]
    every = [r for job in all_jobs for r in job.runs]
    return expanded(all_jobs, excused), every, all_jobs, bad


def at_budget(step: str, iters: int) -> str:
    """`step` with its `EIN_FUZZ_ITERS="…"`, if it sets one, read as `iters`."""
    return re.sub(r'EIN_FUZZ_ITERS="[^"]*"', f'EIN_FUZZ_ITERS="{iters}"', step, count=1)


def budget_of(step: str) -> int | None:
    m = re.search(r'EIN_FUZZ_ITERS="(\d+)"', step)
    return int(m.group(1)) if m else None


def unsharded(step: str) -> tuple[str, tuple[int, int] | None]:
    """`step` with its `EIN_TEST_SHARD="k/n" ` taken out, and the shard."""
    m = re.search(r'EIN_TEST_SHARD="([^"]*)"', step)
    if not m:
        return step, None
    k, _, n = m.group(1).partition("/")
    return normalise(step[:m.start()] + step[m.end():]), (int(k), int(n))


def check_nightly() -> list[str]:
    shell = read(SCRIPT)
    nightly, every, all_jobs, bad = nightly_steps(read(NIGHTLY))
    local = shell_steps(shell, "nightly_step")
    dev = shell_steps(shell, "dev_host_step")

    # The two lists are the same list.
    if local != nightly:
        bad.append("`run_tests.sh --nightly` and nightly.yml no longer run the same steps in the "
                   "same order:\n  --nightly:   " + "\n               ".join(local)
                   + "\n  nightly.yml: " + "\n               ".join(nightly))
    if len(local) < 12:
        bad.append(f"only {len(local)} steps parsed out of run_tests.sh's --nightly: the parse, "
                   "not the nightly, is what changed")
    if any("${{" in s for s in nightly):
        bad.append("a `${{ … }}` expression is left in a step after the matrix was expanded, so "
                   "the shell cannot spell it")

    # Every exception names a step the workflow has.
    for cmd, why in NOT_NIGHTLY_STEPS:
        if normalise(cmd) not in every:
            bad.append(f"NOT_NIGHTLY_STEPS excuses `{cmd}` ({why}), and nightly.yml runs no such step")

    # The slow cells and the round trip's slow half, under the gate profile
    # with the flag: a flag dropped from both copies would pass the diff.
    for target, why in [("corpus_cli", "the slow cells' exits and claims"),
                        ("answer_round_trip", "the heavy_dump and slow entries' dumps")]:
        tail = f"cargo test -p ein-cli --profile gate --test {target}"
        if not any('EIN_CORPUS_SLOW="1"' in s and s.endswith(tail) for s in nightly):
            bad.append(f'no nightly step runs {target} under --profile gate with '
                       f'EIN_CORPUS_SLOW="1": {why} would run on no CI tier')

    # Every job's tests run under the checked TMPDIR, the check after them.
    checked, scratch_bad = scratch_checked(all_jobs, "nightly.yml")
    bad.extend(scratch_bad)
    if checked == 0:
        bad.append("no nightly job runs utils/check_test_scratch.py")

    # Every sharded step runs every one of its shards, once each.
    _, shard_bad = sharded(nightly, "nightly.yml")
    bad.extend(shard_bad)
    if not any(unsharded(s)[1] for s in nightly):
        bad.append("no nightly step is sharded: the steps split into shards are back in one "
                   "job each")

    # The dev host runs the nightly, at its budget, and what left it.
    want = [at_budget(s, DEV_HOST_FUZZ_ITERS) for s in nightly]
    k, extras = 0, []
    for s in dev:
        if k < len(want) and want[k] == s:
            k += 1
        else:
            extras.append(s)
    if k != len(want):
        bad.append(f"`run_tests.sh --dev-host` does not run the nightly's step `{want[k]}`, in the "
                   "nightly's order and at the dev host's budget: the dev host runs every nightly "
                   "step")
    named = [normalise(c) for c, _ in DEV_HOST_ONLY]
    if extras != named:
        bad.append("the dev host's steps that the nightly does not run are not the ones "
                   "DEV_HOST_ONLY names with why, in its order:\n  extra: "
                   + "\n         ".join(extras) + "\n  named: " + "\n         ".join(named))
    if len(dev) < 17:
        bad.append(f"only {len(dev)} steps parsed out of run_tests.sh's --dev-host")

    # Each tier sets the fuzzer's budget, which the diff above reads past.
    for tier, steps in [("nightly.yml", nightly), ("--dev-host", dev)]:
        fuzz = [s for s in steps if "--test fuzz_properties" in s]
        if len(fuzz) != 2:
            bad.append(f"{tier} runs the fuzzer {len(fuzz)} times, where it runs once per seed")
        for s in fuzz:
            n = budget_of(s)
            if n is None:
                bad.append(f"{tier}'s `{s}` sets no EIN_FUZZ_ITERS, so it runs at the per-commit "
                           f"{PER_COMMIT_FUZZ_ITERS}")
            elif tier == "--dev-host" and n != DEV_HOST_FUZZ_ITERS:
                bad.append(f"{tier}'s `{s}` runs at {n}, not the dev host's {DEV_HOST_FUZZ_ITERS}")
            elif tier != "--dev-host" and not PER_COMMIT_FUZZ_ITERS < n < DEV_HOST_FUZZ_ITERS:
                bad.append(f"{tier}'s `{s}`: the nightly's budget is above the per-commit tier's "
                           "and below the dev host's")

    # The dev host's tests' scratch is checked, as the nightly's is.
    last = max((i for i, r in enumerate(dev) if r == SCRATCH_CHECK), default=None)
    if last is None:
        bad.append("--dev-host runs no utils/check_test_scratch.py on the tests' TMPDIR")
    else:
        for i, s in enumerate(dev[:last]):
            if "cargo test" in s:
                if 'TMPDIR="${GATE_TMP}" cargo test' not in s:
                    bad.append(f"--dev-host runs `{s}` outside the checked TMPDIR")
                if SCRATCH_CHECK not in dev[i:]:
                    bad.append(f"--dev-host runs `{s}` with no scratch check after it")
        for s in dev[last:]:
            if 'TMPDIR="${GATE_TMP}"' in s:
                bad.append(f"--dev-host runs `{s}` under the tests' TMPDIR after it was last checked")
        for cmd, _ in DEV_HOST_ONLY:
            if "cargo test" in cmd and normalise(cmd) not in dev[:last]:
                bad.append(f"`{cmd}` runs on the dev host after its last scratch check, or not at all")

    bad.extend(check_slow_tiers(nightly, dev))
    bad.extend(check_sweeps(nightly))
    bad.extend(check_ignored(dev))
    return bad


def test_source(package: str, target: str) -> str:
    return read(f"ein.rs/crates/{package}/tests/{target}.rs")


def slow_readers() -> list[tuple[str, str]]:
    """Every `tests/*.rs` target of the workspace whose code, comments aside,
    reads `EIN_CORPUS_SLOW`, as `(package, target)`."""
    out = []
    for c in sorted((ROOT / "ein.rs/crates").iterdir()):
        tests = c / "tests"
        if not tests.is_dir():
            continue
        for f in sorted(tests.glob("*.rs")):
            text = f.read_text(encoding="utf-8", errors="replace")
            if any('"EIN_CORPUS_SLOW"' in l for l in text.split("\n")
                   if not l.lstrip().startswith("//")):
                out.append((c.name, f.stem))
    return out


def check_slow_tiers(nightly: list[str], dev: list[str]) -> list[str]:
    bad = []
    excused = {normalise(c) for c, _ in DEV_HOST_ONLY}
    # A slow half run by name leaves nothing out.
    named = 0
    for s in (s for s in nightly if "cargo test" in s):
        if " -- " not in s:
            continue
        head, name = s.split(" -- ", 1)
        m = re.search(r" -p (\S+) --profile gate --test (\S+)$", head)
        if not m:
            bad.append(f"`{s}` names a test but no target")
            continue
        package, target = m.groups()
        text = test_source(package, target)
        if f"fn {name}(" not in text:
            bad.append(f"`{s}`: {target} has no test `{name}`")
            continue
        whole = (f'EIN_CORPUS_SLOW="1" TMPDIR="${{GATE_TMP}}" cargo test -p {package} '
                 f"--profile gate --test {target}")
        if whole in dev and whole in excused:
            named += 1
            continue
        code = [(n, l) for n, l in enumerate(text.split("\n")) if not l.lstrip().startswith("//")]
        at = next(i for i, (_, l) in enumerate(code) if l.lstrip().startswith(f"fn {name}("))
        nxt = next((at + 1 + k for k, (_, l) in enumerate(code[at + 1:])
                    if l.startswith("fn ") or l.startswith("#[test]")), len(code))
        reads = [i for i, (_, l) in enumerate(code) if '"EIN_CORPUS_SLOW"' in l]
        if not reads or not all(at < i < nxt for i in reads):
            bad.append(f"`{s}` runs `{name}` alone, and {target} reads EIN_CORPUS_SLOW outside it "
                       f"(lines {[code[i][0] + 1 for i in reads]}): its slow half is more than the "
                       "one test, and the dev host does not run the target whole with the flag")
        named += 1
    if named == 0:
        bad.append("no nightly step names its test: region's slow half is by name")

    # Every slow half runs on a tier.
    readers = slow_readers()
    if len(readers) < 8:
        bad.append(f"only {len(readers)} test targets read EIN_CORPUS_SLOW: {readers}")
    for package, target in readers:
        excuse = next((why for t, why in NO_SLOW_TIER if t == target), None)
        if excuse is not None:
            if target == "read_out_examples" and \
                    "33554432" in read("docs/ein/user/04-reference/09-read-out-examples.md"):
                bad.append(f"NO_SLOW_TIER excuses `{target}` ({excuse}), and the page has a block "
                           "at --region-budget 33554432 now: give the target a step")
            continue
        tail = f"cargo test -p {package} --profile gate --test {target}"

        def runs(steps: list[str]) -> bool:
            return any('EIN_CORPUS_SLOW="1"' in s and (s.endswith(tail) or f"{tail} -- " in s)
                       for s in steps)

        if not (runs(nightly) or runs(dev)):
            bad.append(f"{package}'s `{target}` reads EIN_CORPUS_SLOW, and neither the nightly nor "
                       "--dev-host runs it under --profile gate with the flag, so its slow half "
                       "runs on no tier")
    for target, why in NO_SLOW_TIER:
        if not any(t == target for _, t in readers):
            bad.append(f"NO_SLOW_TIER excuses `{target}` ({why}), which reads no EIN_CORPUS_SLOW")
    return bad


# ── the image every job runs in ───────────────────────────────────────

IMAGE_TOOL = "utils/ci_image.sh"
# The jobs of each workflow that run in CI's image, `None` for every one: the
# two tiers whole, and release.yml's three that test. Its artefact legs build
# on the runners they ship for (the glibc a binary links is the floor of the
# systems it runs on), and `publish` signs and uploads.
IMAGE_JOBS = {
    PER_COMMIT: None,
    NIGHTLY: None,
    RELEASE: ["gate", "jobs-cross-diff", "no-default-features"],
}
# The runner's uid: a job runs as it and not as root, for whom a read-only
# directory is writable (`artefact_contract.rs`) and the workspace another's.
IMAGE_USER = "1001"
# What a job in the image does not do: install, which is what the image is
# for, and spell the runner's paths, which the container does not mount there.
INSTALLS = ["apt-get", "dtolnay/rust-toolchain", "actions/setup-python"]
HOST_PATHS = ["${{ github.workspace }}", "${{ runner.workspace }}", "${{ runner.temp }}"]


def job_blocks(text: str) -> list[tuple[str, list[str]]]:
    """Each job of a workflow, in order, with the lines under its key."""
    lines = text.split("\n")
    out: list[tuple[str, list[str]]] = []
    for line in lines[lines.index("jobs:") + 1:]:
        t = line.strip()
        if len(line) - len(line.lstrip()) == 2 and t.endswith(":") and not t.startswith("#"):
            out.append((t[:-1], []))
        elif out:
            out[-1][1].append(line)
    return out


def check_image() -> tuple[list[str], str]:
    """Every job that runs in CI's image names it, runs as the runner's uid,
    installs nothing and spells no path of the runner's. The complaints, and
    the summary's clause."""
    proc = subprocess.run(["bash", str(ROOT / IMAGE_TOOL), "tag"],
                          capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        return [f"`{IMAGE_TOOL} tag` exits {proc.returncode}: {proc.stderr.strip()}"], ""
    tag = proc.stdout.strip()
    want = f'container: {{ image: "{tag}", options: "--user {IMAGE_USER}" }}'
    bad, n = [], 0
    for wf, names in IMAGE_JOBS.items():
        blocks = job_blocks(read(wf))
        for name in names or []:
            if name not in (b for b, _ in blocks):
                bad.append(f"IMAGE_JOBS names {wf}'s job `{name}`, which it does not have")
        for name, body in blocks:
            if names is not None and name not in names:
                continue
            n += 1
            code = [l.strip() for l in body if not l.strip().startswith("#")]
            got = [l.strip() for l in body if l.startswith("    container:")]
            if got != [want]:
                bad.append(f"{wf}'s `{name}` runs in {got or 'no container'}, where every job "
                           f"of the image runs in `{want}`: `{IMAGE_TOOL} pin` writes it")
            for word in INSTALLS:
                for l in code:
                    if word in l:
                        bad.append(f"{wf}'s `{name}` installs in the image (`{l}`): what a job "
                                   "needs goes into .github/ci-image/Dockerfile")
            for path in HOST_PATHS:
                for l in code:
                    if path in l:
                        bad.append(f"{wf}'s `{name}` spells `{path}`, the runner's path, which "
                                   f"the container does not mount there (`{l}`)")
    if n < 20:
        bad.append(f"only {n} jobs of the workflows run in the image: the parse, not the "
                   "workflows, is what changed")
    return bad, f"their {n} jobs run in {tag}"


def main() -> int:
    image_bad, image_said = check_image()
    bad = check_gate() + check_tests_only() + check_nightly() + image_bad
    for b in bad:
        print(f"check_gate_steps: {b}", file=sys.stderr)
    if bad:
        print(f"check_gate_steps: {len(bad)} finding(s)", file=sys.stderr)
        return 1
    shell = read(SCRIPT)
    print(f"check_gate_steps: the gate's {len(shell_steps(shell, 'step'))} steps are "
          f"per-commit.yml's and GATE_ONLY's, the {len(sweep_targets())} sweeps run by name, "
          f"--nightly's {len(shell_steps(shell, 'nightly_step'))} are "
          f"nightly.yml's, --dev-host's {len(shell_steps(shell, 'dev_host_step'))} are the "
          f"nightly's and what left it, and {image_said}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
