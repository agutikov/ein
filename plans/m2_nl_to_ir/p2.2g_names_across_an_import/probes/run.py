#!/usr/bin/env python3
"""Run S2.2g.1's probes and summarise what each answers.

    EIN_BIN=/path/to/ein python3 run.py            # every probe, into out/
    python3 run.py --bin /path/to/ein table core   # some folders

Every `.ein` of a probe folder that is not one of its modules (`MODULES`) is
a program. Each program is run with `ein solve`; the six columns of the table
(`COLUMNS`) also with `ein saturate --dump`, and twice more, as variants
written under `out/`: with `(solve :no-search)` taken out, under `ein show
hyps` (what the blind enumerator guesses, row N4 and N5), and with a fact of
`likes` over `Gin` added in the column's spelling, under `ein solve` (the
module's `(false)`, row N11). A variant is written into a copy of its folder,
so that its imports resolve as the program's do.

Everything the script writes is under `out/`, which git ignores: the raw
outputs, `out/<folder>/<program>.<command>.txt`, and `out/summary.md`, one
section a program: its exit, its first refusal line, the declared relations
and rules `saturate --dump` lists, and each query's answers as `ein solve`
prints them for a claim.
"""
from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OUT = HERE / "out"

MODULES = {
    "table": {"m", "n", "n2", "k", "mk", "hm", "nd", "nd2"},
    "core": {"cm"},
    "order": {"base", "left", "right", "c1", "c2", "selfm"},
    "public": set(),
}

# The columns of the table, and each one's spelling of m's `likes`.
COLUMNS = {
    "bare": "m.likes",
    "listed": "likes",
    "aliased": "a.likes",
    "inplace": "m.likes",
    "nested": "m.likes",
    "twice": "likes",
}

# Atoms whose presence in H a hyps run reports: the program's constants, m's
# constants, the labels both write.
WATCHED = ["Ann", "Eve", "Zed", "Cy", "Milk", "Bo", "Dee", "Tea", "Person", "Drink"]


def run(bin_: str, args: list[str], cwd: Path) -> tuple[int, str, str]:
    p = subprocess.run([bin_, *args], cwd=cwd, capture_output=True, text=True, timeout=600)
    return p.returncode, p.stdout, p.stderr


def queries(stdout: str) -> list[tuple[str, str]]:
    """Each query's goal and its answer, the `as :expect` model or what the
    block says instead."""
    out = []
    blocks = re.split(r"\n  query(?: \d+ of \d+)?\s+", stdout)
    for b in blocks[1:]:
        goal = b.split("\n", 1)[0].strip()
        m = re.search(r"as :expect\s+(.*?)(?:\n\n|\Z)", b, re.S)
        if m:
            ans = " ".join(m.group(1).split())
        else:
            rest = [ln.strip() for ln in b.split("\n")[1:] if ln.strip()]
            ans = " / ".join(rest[:3])
        out.append((goal, ans))
    return out


def saturate_lists(stdout: str) -> tuple[list[str], list[str]]:
    dump = stdout.split("SATURATED KB DUMP", 1)[-1]
    decl = re.search(r";; Relations — declared \(\d+\)\n(.*?)\n\n", dump, re.S)
    rules = re.search(r";; Rules — the saturation agenda's \(\d+\)\n(.*?)\n\n", dump, re.S)
    d = decl.group(1).splitlines() if decl else []
    r = [ln.split()[1] for ln in rules.group(1).splitlines()] if rules else []
    return d, r


def first_line(text: str) -> str:
    for ln in text.splitlines():
        if ln.strip():
            return ln.strip()
    return ""


def variant_dir(folder: str, tag: str) -> Path:
    d = OUT / f"{folder}-{tag}"
    if d.exists():
        shutil.rmtree(d)
    d.mkdir(parents=True)
    for f in (HERE / folder).glob("*.ein"):
        shutil.copy(f, d / f.name)
    return d


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=os.environ.get("EIN_BIN", str(REPO / "ein.rs/target/release/ein")))
    ap.add_argument("folders", nargs="*", default=list(MODULES))
    a = ap.parse_args()
    OUT.mkdir(exist_ok=True)
    summary = ["# S2.2g.1 probes: what each answers", ""]
    code, version, _ = run(a.bin, ["--version"], HERE)
    summary += ["```text", version.strip(), "```", ""]
    for folder in a.folders:
        src = HERE / folder
        dst = OUT / folder
        dst.mkdir(parents=True, exist_ok=True)
        programs = sorted(p for p in src.glob("*.ein") if p.stem not in MODULES[folder])
        summary += [f"## {folder}/", ""]
        for p in programs:
            name = p.stem
            sections = [f"### {folder}/{p.name}", ""]
            code, so, se = run(a.bin, ["solve", p.name], src)
            (dst / f"{name}.solve.txt").write_text(f"$ ein solve {p.name}\nexit {code}\n--- stdout\n{so}--- stderr\n{se}")
            sections.append(f"- `ein solve {p.name}`: exit {code}" + (f"; `{first_line(se)}`" if code else ""))
            if code == 0:
                warn = [ln.strip() for ln in so.splitlines() if ln.strip().startswith(("refuted by", "∅", "WARNING"))]
                for w in warn:
                    sections.append(f"  - `{w}`")
                for goal, ans in queries(so):
                    sections.append(f"  - `{goal}` → `{ans}`")
            if code == 0 or folder != "table":
                c2, so2, se2 = run(a.bin, ["saturate", "--dump", p.name], src)
                (dst / f"{name}.saturate.txt").write_text(f"$ ein saturate --dump {p.name}\nexit {c2}\n--- stdout\n{so2}--- stderr\n{se2}")
                if c2 == 0:
                    d, r = saturate_lists(so2)
                    def cut(xs):
                        return " · ".join(xs[:14]) + (f" · … ({len(xs)} in all)" if len(xs) > 14 else "")
                    sections.append(f"- `ein saturate --dump {p.name}`: declared `{cut(d)}`; rules, in order, `{cut(r)}`")
            if code == 0 and "(solve :no-search)" not in p.read_text():
                c3, so3, se3 = run(a.bin, ["show", "hyps", p.name], src)
                (dst / f"{name}.hyps.txt").write_text(f"$ ein show hyps {p.name}\nexit {c3}\n--- stdout\n{so3}--- stderr\n{se3}")
                lines = [ln.strip() for ln in so3.splitlines() if ln.strip()]
                sections.append(f"- `ein show hyps {p.name}`: exit {c3}, {len(lines)} candidates: "
                                f"`{' '.join(lines[:12])}`{' …' if len(lines) > 12 else ''}; `{first_line(se3)}`")
            summary += sections + [""]
        if folder == "table":
            # The variants of the six columns, and of the probes that state no
            # :no-search.
            hyps = variant_dir(folder, "hyps")
            dead = variant_dir(folder, "false")
            summary += ["### the columns' variants", ""]
            for col, likes in COLUMNS.items():
                text = (src / f"{col}.ein").read_text()
                (hyps / f"{col}.ein").write_text(text.replace("(solve :no-search)\n", ""))
                c3, so3, se3 = run(a.bin, ["show", "hyps", f"{col}.ein"], hyps)
                (dst / f"{col}.hyps.txt").write_text(f"$ ein show hyps {col}.ein  # (solve :no-search) taken out\nexit {c3}\n--- stdout\n{so3}--- stderr\n{se3}")
                lines = [ln for ln in so3.splitlines() if ln.strip()]
                words = set(re.findall(r"[^\s()]+", so3))
                seen = [w for w in WATCHED if w in words]
                unseen = [w for w in WATCHED if w not in words]
                summary.append(f"- `ein show hyps {col}.ein` (no :no-search): exit {c3}, {len(lines)} candidates; "
                               f"`{first_line(se3)}`; atoms in H: {' '.join(seen)}; not in H: {' '.join(unseen)}")
                (dead / f"{col}.ein").write_text(text + f"({likes} Gin-lover Gin)\n")
                c4, so4, se4 = run(a.bin, ["solve", f"{col}.ein"], dead)
                (dst / f"{col}.false.txt").write_text(f"$ ein solve {col}.ein  # ({likes} Gin-lover Gin) added\nexit {c4}\n--- stdout\n{so4}--- stderr\n{se4}")
                rows = [ln.strip() for ln in so4.splitlines() if ln.strip().startswith(("∅", "refuted by", "unsat core"))]
                summary.append(f"- `ein solve {col}.ein` with `({likes} Gin-lover Gin)` added: exit {c4}; " + "; ".join(f"`{r}`" for r in rows))
            for name in ("n1-closed", "n9-concluded", "n10-open"):
                (hyps / f"{name}.ein").write_text((src / f"{name}.ein").read_text().replace("(solve :no-search)\n", ""))
                c5, so5, se5 = run(a.bin, ["show", "hyps", f"{name}.ein"], hyps)
                (dst / f"{name}.hyps.txt").write_text(f"$ ein show hyps {name}.ein\nexit {c5}\n--- stdout\n{so5}--- stderr\n{se5}")
                lines = [ln for ln in so5.splitlines() if ln.strip()]
                words = set(re.findall(r"[^\s()]+", so5))
                rels = sorted({ln.strip().lstrip("(").split()[0] for ln in lines})
                summary.append(f"- `ein show hyps {name}.ein`: exit {c5}, {len(lines)} candidates of {' '.join(rels) or 'no relation'}; "
                               f"`{first_line(se5)}`; atoms in H among {'/'.join(WATCHED + ['likes2', 'm.likes'])}: "
                               f"{' '.join(w for w in WATCHED + ['likes2', 'm.likes'] if w in words)}")
            summary.append("")
    (OUT / "summary.md").write_text("\n".join(summary) + "\n")
    print(f"wrote {OUT / 'summary.md'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
