#!/usr/bin/env python3
"""Does `tests/stdlib/` actually kill a defect in the rule it tests? — M1e S1e.3.6's instrument.

`tests/README.md` recorded **50 of 51** from M1c S1c.1.4 to M1e S1e.3.6, with
one named survivor. The number was taken **by hand**: one deliberate defect per
rule *family*, injected into a copy of `stdlib/` and run past `ein test
tests/`. Every one of the five test idioms that README describes was added
*because* a mutant survived without it — so the sweep is not decoration, it is
what built the suite. And it was the only census in the repo with no `utils/`
script, which means the score rots silently as rules are added: a rule with no
negative case lowers it and nothing says so.

**This is exhaustive where the hand sweep was one-per-family**, so the two
numbers are not the same measurement: 217 mutants against 51, and 157 killed
on 2026-08-31, 165 on 2026-11-03 (eight obligation-rule mutants killed by
M1e2's region claim) and 167 on 2026-11-08 (two `bijective-setup` mutants
killed by a load refusal, which M1f S1f.21.15 removed on 2026-11-19, so the
two survive: 518 of the 637 mutants of that day killed); `tests/README.md`
says which program kills each. The
survivors are banked as a *set* in `tests/mutation_survivors.txt`, and 42 of
the 50 are in `slots.ein` — the module with the most parameterised,
direction-sensitive rules and the fewest programs per rule.

    utils/stdlib_mutants.py                  # the table, to stdout
    utils/stdlib_mutants.py --json m.json    # + the machine copy
    utils/stdlib_mutants.py --check          # exit 1 if the survivor set moved
    utils/stdlib_mutants.py --bless          # re-bank tests/mutation_survivors.txt
    utils/stdlib_mutants.py -k slot-adjacent # one rule's mutants
    utils/stdlib_mutants.py --keep DIR       # leave the mutant trees behind
    utils/stdlib_mutants.py --jobs 1         # one mutant at a time
    utils/stdlib_mutants.py --check --shard 3/9   # every ninth mutant, from the third

## What a mutation is

Four families, mechanical, applied to the **s-expressions** of a `(rule …)`
rather than to its text — a regex over `.ein` cannot tell a `neq` in a `:match`
from the word in a `:why` string:

| family | what it does | what it is a defect of |
|---|---|---|
| `drop-neq` | delete one `(neq ?x ?y)` conjunct | a rule that no longer excludes the degenerate case — the `transitive` two-cycle shape |
| `swap-premise` | exchange the two arguments of one binary premise | direction: a converse read as its own inverse, which is the family the recorded survivor is in |
| `drop-absent` | delete one `(absent …)` conjunct | a uniqueness guard that stops being asked, so the rule fires where more than one witness exists |
| `swap-assert` | exchange the two arguments of the `:assert` head | the conclusion pointing the wrong way |

A mutant is **killed** when `ein test tests/` exits non-zero on a stdlib with
that one change, and **survives** when the whole suite still passes. A survivor
is not automatically a hole: it can be a mutation the rule is genuinely
insensitive to (an argument-symmetric premise). What it is always is a
*question*, and the point of the script is that the questions are enumerated
rather than remembered.

## How many at once (M1f S1f.6.39)

`--jobs N` runs N mutants at once, each in its own copy of `stdlib/` under
the work directory and its own `ein test` process; the default is
`$EIN_TEST_JOBS`, else 16, never more than the machine's threads — the
corpus sweeps' pool's count (`ein-corpus/src/pool.rs`). The results are put
back in the mutants' order before anything is printed or compared, so the
report, the survivor set and `--check`'s verdict are the same text at any N.
`ein test` runs one program at a time, so N processes are N threads of work.
Until S1f.6.39 it ran one mutant at a time: 572 mutants, about 49 min, in
gate #3's nightly (2026-11-15).

## In shards (M1f S1f.6.39)

`--shard k/n` (default `$EIN_TEST_SHARD`, the corpus sweeps' shard,
`ein-corpus/src/shard.rs`) runs every `n`-th mutant from the `k`-th, in the
mutants' order: one of `n` parallel jobs of the CI nightly, each inside
Q-M1f.102's five minutes on the runner's four threads (the user's ruling of
2026-11-15 on Q-M1f.293). Every mutant is in exactly one shard. `--check`
holds the shard's survivors to the banked lines of the shard's mutants, and
shard 1 also to the banked lines no mutant has any more, so the `n` shards
together check what one run checks. `--bless` re-banks the whole set and
refuses a shard.

## Why it is not the gate

`ein-infer/tests/stdlib_coverage.rs` is the gate and asks a cheaper question —
every rule is *activated* by a program here. This asks whether the activation
would notice a defect, which costs one run of the suite per mutant: 217 runs,
45 s on 2026-11-03, and a nightly's business rather than a per-commit one.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_BIN = ROOT / "ein.rs/target/release/ein"

# ── A very small s-expression reader ────────────────────────────────
#
# Enough for `.ein`: parens, atoms, `"strings"`, `;` comments. It keeps each
# node's byte span, because a mutation is a *splice* into the original text and
# re-printing the tree would reformat the whole file.


@dataclass
class Node:
    """One s-expression, with the byte span it occupied."""

    head: str | None  # the first atom of a list, or None
    items: list["Node"]
    start: int
    end: int
    atom: str | None = None

    def is_list(self) -> bool:
        return self.atom is None


def read_forms(text: str) -> list[Node]:
    """Every top-level form of `text`, with spans."""
    i, n = 0, len(text)
    out: list[Node] = []

    def skip_trivia(i: int) -> int:
        while i < n:
            if text[i] in " \t\r\n":
                i += 1
            elif text[i] == ";":
                while i < n and text[i] != "\n":
                    i += 1
            else:
                break
        return i

    def read(i: int) -> tuple[Node, int]:
        i = skip_trivia(i)
        start = i
        if text[i] == "(":
            i += 1
            items: list[Node] = []
            while True:
                i = skip_trivia(i)
                if i >= n:
                    raise ValueError(f"unclosed form at {start}")
                if text[i] == ")":
                    i += 1
                    break
                child, i = read(i)
                items.append(child)
            head = items[0].atom if items and items[0].atom else None
            return Node(head, items, start, i), i
        if text[i] == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
            i += 1
            return Node(None, [], start, i, atom=text[start:i]), i
        while i < n and text[i] not in " \t\r\n()":
            i += 1
        return Node(None, [], start, i, atom=text[start:i]), i

    while True:
        i = skip_trivia(i)
        if i >= n:
            return out
        form, i = read(i)
        out.append(form)


# ── The mutation vocabulary ─────────────────────────────────────────


@dataclass
class Mutation:
    module: str
    rule: str
    family: str
    detail: str
    #: `(start, end, replacement)` in the module's own text.
    splice: tuple[int, int, str]


def conjuncts(node: Node) -> list[Node]:
    """The premises of a `:match`, flattening `(and …)` and `(or …)`."""
    if node.is_list() and node.head in ("and", "or"):
        out: list[Node] = []
        for c in node.items[1:]:
            out.extend(conjuncts(c))
        return out
    return [node]


def clause(rule: Node, keyword: str) -> Node | None:
    """A rule's `:match` / `:assert` body."""
    items = rule.items
    for i, it in enumerate(items):
        if it.atom == keyword and i + 1 < len(items):
            return items[i + 1]
    return None


def binary_premises(node: Node) -> list[Node]:
    """Every two-argument relational premise, `(not …)` unwrapped."""
    out: list[Node] = []
    for c in conjuncts(node):
        inner = c.items[1] if c.is_list() and c.head == "not" and len(c.items) == 2 else c
        if inner.is_list() and inner.head not in ("and", "or", "not", "absent", "neq", "eq") \
                and len(inner.items) == 3:
            out.append(inner)
    return out


def mutations_of(module: str, text: str) -> list[Mutation]:
    out: list[Mutation] = []
    for form in read_forms(text):
        if not form.is_list() or form.head != "rule":
            continue
        name = form.items[1].atom if len(form.items) > 1 else "?"
        match_ = clause(form, ":match")
        assert_ = clause(form, ":assert")
        if match_ is not None:
            for c in conjuncts(match_):
                if c.is_list() and c.head == "neq":
                    out.append(Mutation(module, name, "drop-neq",
                                        text[c.start:c.end], (c.start, c.end, "")))
                if c.is_list() and c.head == "absent":
                    out.append(Mutation(module, name, "drop-absent",
                                        text[c.start:c.end][:60], (c.start, c.end, "")))
            for p in binary_premises(match_):
                a, b = p.items[1], p.items[2]
                swapped = (
                    text[p.start:a.start]
                    + text[b.start:b.end]
                    + text[a.end:b.start]
                    + text[a.start:a.end]
                    + text[b.end:p.end]
                )
                out.append(Mutation(module, name, "swap-premise",
                                    text[p.start:p.end], (p.start, p.end, swapped)))
        if assert_ is not None:
            for p in binary_premises(assert_):
                a, b = p.items[1], p.items[2]
                swapped = (
                    text[p.start:a.start]
                    + text[b.start:b.end]
                    + text[a.end:b.start]
                    + text[a.start:a.end]
                    + text[b.end:p.end]
                )
                out.append(Mutation(module, name, "swap-assert",
                                    text[p.start:p.end], (p.start, p.end, swapped)))
    return out


# ── The sweep ───────────────────────────────────────────────────────


@dataclass
class Result:
    mutation: Mutation
    killed: bool
    code: int
    line: str = ""


def key(m: Mutation) -> str:
    """A mutation's identity — module, rule, family and the text it changed."""
    return f"{m.module}::{m.rule}::{m.family}::{' '.join(m.detail.split())}"


def run_suite(binary: Path, stdlib: Path, targets: list[str]) -> tuple[int, str]:
    env = dict(os.environ, EIN_STDLIB=str(stdlib))
    p = subprocess.run(
        [str(binary), "test", *targets, "-q"],
        cwd=ROOT, env=env, capture_output=True, text=True,
    )
    last = (p.stdout.strip().splitlines() or [""])[-1]
    return p.returncode, last


#: The banked survivor set — one `module::rule::family::detail` per line.
#:
#: A **set**, not a score, for the reason a floor over a growing corpus is
#: M1e's TE-M2: a
#: number decays while the thing it guards grows, and a set says *which*. A new
#: survivor fails `--check`; a banked one that has since been killed also
#: fails, because that is an improvement worth banking rather than losing.
#:
#: `slot-adjacent-bwd-neg`'s exchanged structure premise — `tests/README.md`'s
#: recorded survivor since M1c — is **not** on it: M1e S1e.3.6 T6 added
#: `tests/stdlib/slots/13_adjacent_bwd_neg_direction.ein`, which needs the
#: exclusion the exchanged rule stops deriving, and it killed two siblings on
#: the way.
BASELINE = ROOT / "tests/mutation_survivors.txt"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--bin", type=Path, default=Path(os.environ.get("EIN_BIN", DEFAULT_BIN)))
    ap.add_argument("--json", type=Path)
    ap.add_argument("--check", action="store_true",
                    help="exit 1 if the survivor set is not the banked one")
    ap.add_argument("--bless", action="store_true",
                    help="rewrite tests/mutation_survivors.txt from this run")
    ap.add_argument("-k", "--filter", help="only rules whose name contains this")
    ap.add_argument("--keep", type=Path, help="leave the mutant trees in this directory")
    ap.add_argument("--targets", nargs="*", default=["tests/"],
                    help="what to run (default: tests/)")
    ap.add_argument("--jobs", type=int, default=None,
                    help="mutants at once (default: $EIN_TEST_JOBS, else 16; "
                         "never more than the machine's threads)")
    ap.add_argument("--shard", default=os.environ.get("EIN_TEST_SHARD"),
                    help="k/n: every n-th mutant from the k-th (default: $EIN_TEST_SHARD)")
    args = ap.parse_args()
    shard = None
    if args.shard:
        try:
            k, n = (int(x) for x in args.shard.split("/"))
            assert 1 <= k <= n
        except (ValueError, AssertionError):
            print(f"--shard {args.shard!r}: a shard k/n with 1 <= k <= n", file=sys.stderr)
            return 2
        shard = (k, n)
        if args.bless:
            print("--bless re-banks the whole set: run it without a shard", file=sys.stderr)
            return 2
    jobs = args.jobs if args.jobs is not None else int(os.environ.get("EIN_TEST_JOBS", "16"))
    if jobs < 1:
        print(f"--jobs {jobs}: a count of one or more", file=sys.stderr)
        return 2
    jobs = min(jobs, os.cpu_count() or 1)

    if not args.bin.is_file():
        print(f"no binary at {args.bin} — build with ./build.sh", file=sys.stderr)
        return 2

    src = ROOT / "stdlib"
    # Every module at any depth, keyed by its path from `stdlib/`: the
    # calculator's are under `math/` since M1f S1f.6.31, `math/decimal-arith.ein`.
    # A described program under `described/` is no module (Q-M2.37).
    modules = {p.relative_to(src).as_posix(): p.read_text()
               for p in sorted(src.rglob("*.ein"), key=lambda p: p.relative_to(src).as_posix())
               if p.relative_to(src).parts[0] != "described"}
    muts: list[Mutation] = []
    for name, text in modules.items():
        muts.extend(mutations_of(name, text))
    # A splice that reproduces its own source is not a mutant: `(?R ?a ?a)`
    # swapped is `(?R ?a ?a)`, and counting it as *killed* or as *survived*
    # would both be wrong — there is nothing there to detect.
    muts = [m for m in muts if m.splice[2] != modules[m.module][m.splice[0]:m.splice[1]]]
    if args.filter:
        muts = [m for m in muts if args.filter in m.rule]
    every = {key(m) for m in muts}
    if shard:
        k, n = shard
        muts = [m for i, m in enumerate(muts) if i % n == k - 1]

    # The control: the unmutated tree must pass, or every "killed" below is a
    # statement about the suite being broken rather than about the mutation.
    code, line = run_suite(args.bin, src, args.targets)
    if code != 0:
        print(f"the suite fails on an unmutated stdlib ({code}): {line}", file=sys.stderr)
        return 2

    workdir = Path(args.keep) if args.keep else Path(tempfile.mkdtemp(prefix="ein-mutants-"))
    workdir.mkdir(parents=True, exist_ok=True)

    def one(i: int) -> Result:
        """Mutant `i` in its own tree, run past the suite; nothing shared."""
        m = muts[i]
        tree = workdir / f"m{i:03d}"
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(src, tree)
        start, end, repl = m.splice
        text = modules[m.module]
        (tree / m.module).write_text(text[:start] + repl + text[end:])
        code, line = run_suite(args.bin, tree, args.targets)
        if not args.keep:
            shutil.rmtree(tree)
        return Result(m, code != 0, code, line)

    # In the mutants' order whatever order they finish in: `map` yields by
    # input, so everything below reads the list a serial loop built. The work
    # directory goes however the sweep ends: an exception in one mutant's run
    # left it in the temp directory, a tmpfs here, until S1f.6.39.
    try:
        with ThreadPoolExecutor(max_workers=jobs) as pool:
            results: list[Result] = list(pool.map(one, range(len(muts))))
    finally:
        if not args.keep:
            shutil.rmtree(workdir, ignore_errors=True)

    killed = sum(1 for r in results if r.killed)
    of = f" (shard {shard[0]}/{shard[1]})" if shard else ""
    print(f"stdlib mutants{of}: {killed} of {len(results)} killed by `ein test {' '.join(args.targets)}`\n")
    by_family: dict[str, list[int]] = {}
    for r in results:
        f = by_family.setdefault(r.mutation.family, [0, 0])
        f[0] += int(r.killed)
        f[1] += 1
    print(f"  {'family':<14} {'killed':>7} {'of':>5}")
    for family, (k, n) in sorted(by_family.items()):
        print(f"  {family:<14} {k:>7} {n:>5}")

    survivors = [r for r in results if not r.killed]
    banked = (
        {
            l.strip()
            for l in BASELINE.read_text().splitlines()
            if l.strip() and not l.startswith("#")
        }
        if BASELINE.is_file()
        else set()
    )
    now = {key(r.mutation) for r in survivors}
    if shard:
        # This shard's banked lines, and, in shard 1, the lines no mutant has.
        mine = {key(r.mutation) for r in results}
        banked = {b for b in banked if b in mine or (shard[0] == 1 and b not in every)}
    if survivors:
        print(f"\n  survivors ({len(survivors)}):")
        for k in sorted(now):
            print(f"    {k}{'' if k in banked else '   <- NEW'}")
    for k in sorted(banked - now):
        print(f"    {k}   <- killed since the baseline")

    if args.json:
        args.json.write_text(json.dumps({
            "killed": killed,
            "total": len(results),
            "by_family": {f: {"killed": k, "total": n} for f, (k, n) in by_family.items()},
            "survivors": [
                {"module": r.mutation.module, "rule": r.mutation.rule,
                 "family": r.mutation.family, "detail": r.mutation.detail,
                 "banked": key(r.mutation) in banked}
                for r in survivors
            ],
        }, indent=2) + "\n")

    if args.bless:
        BASELINE.write_text(
            "# Mutants of `stdlib/` that `ein test tests/` does not kill.\n"
            "# Banked by the mutation sweep, which fails on a new survivor and on a\n"
            "# banked one that is killed: the set is what the suite does not notice.\n"
            "#\n"
            "# A set rather than a score: a new line is a rule whose tests stopped\n"
            "# noticing a defect in it, and a removed line is a fixture that started.\n"
            + "".join(f"{k}\n" for k in sorted(now))
        )
        print(f"\nbanked {len(now)} survivor(s) to {BASELINE.relative_to(ROOT)}")

    if args.check:
        new = sorted(now - banked)
        gone = sorted(banked - now)
        for k in new:
            print(f"survivor not in the baseline: {k}", file=sys.stderr)
        for k in gone:
            print(f"banked survivor now killed: {k}", file=sys.stderr)
        if new or gone:
            print(
                "re-bank with `utils/stdlib_mutants.py --bless` once each line "
                "above is understood",
                file=sys.stderr,
            )
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
