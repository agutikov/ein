#!/usr/bin/env python3
"""Run every program S2.2g.2's proposal shows, and summarise what each answers.

    EIN_BIN=/path/to/ein python3 run.py      # everything, into out/
    python3 run.py --bin /path/to/ein --only zebra

**What runs.** Three kinds of program, each with `ein solve` (with
`--no-search` where the page reads root alone), `ein show hyps` where the
page reads H, and a timeout where a run is known to be long:

- `cases/`: Q-M2.43's cases in today's Ein, over `cases/m.ein`, and
  `clash.ein`, a contradiction a module reads off the program's declaration.
- `standins/`: programs written by hand in today's Ein for an Ein that does
  not exist, one folder a design (`user/`, `literal/`, `recommended/`); each
  says so in its header.
- **Library programs under copies of the library**: `examples/zebra3.1.ein`
  (over `std.slots`) and `examples/arith/add.ein` (the calculator), each as it
  is and as a variant the script writes, run under the checkout's library and
  under a **copy of it the script writes and edits** (`LIBRARIES`), passed by
  `$EIN_STDLIB`, with a `MANIFEST.sha256` written for the copy. A copy stands
  for one design's reading of the library: std.slots' selecting words its own
  (declared), each declaration-reading module's declarator its own, the
  calculator's digits its own. Each edit is exact and asserted.

Nothing of Ein changes: the checkout's library is read and copied, never
written. Everything the script writes is under `out/`, which git ignores: the
library copies (`out/lib/`), the program variants (`out/programs/`), each raw
output (`out/raw/`) and `out/summary.md`, one line a run with its command, its
exit, the read-out's rows the page quotes and each query's answers.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OUT = HERE / "out"
STDLIB = REPO / "stdlib"

DIGITS = set("0123456789")


# ───────────────────────────── the library copies ─────────────────────────────

def token_rename(text: str, rename) -> str:
    """Rename whole name tokens of Ein text, strings and comments left alone."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        elif c == ";":
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(text[i:j])
            i = j
        elif c in "()" or c.isspace():
            out.append(c)
            i += 1
        else:
            j = i
            while j < n and not (text[j] in '()";' or text[j].isspace()):
                j += 1
            out.append(rename(text[i:j]))
            i = j
    return "".join(out)


def library_digit(tok: str) -> str:
    """The calculator's digit `4` as the library's own atom, spelled `d4`."""
    return "d" + tok if len(tok) == 1 and tok in DIGITS else tok


def edit(path: Path, old: str, new: str) -> None:
    text = path.read_text()
    assert text.count(old) == 1, f"{path}: {old!r} occurs {text.count(old)} times"
    path.write_text(text.replace(old, new))


def slots_declares(lib: Path) -> None:
    """std.slots declares its two selecting words, so they are its names."""
    edit(lib / "slots.ein", "(import std.contradiction)\n",
         "(import std.contradiction)\n"
         "(relation slot-partition R Isa Sub Super Index\n"
         "  :why \"{?3} is an equivalence whose classes are slots, each holding one {?4}-member of "
         "every {?5}-child of {?6}, named by its {?7} member\")\n"
         "(relation slot-spatial R S Isa Index\n"
         "  :why \"{?4} holds between two members of {?3}'s slots where it holds between their "
         "{?6} members\")\n")


def own_declarator(lib: Path) -> None:
    """Each module whose rules read `(relation ?R …)` reads its own
    declarator: `std-<module>-relation`, which no file writes, since none of
    the four declares a relation of its own."""
    for name in ("algebra", "bijection", "contradiction", "debts"):
        p = lib / f"{name}.ein"
        lines, count = [], 0
        for line in p.read_text().splitlines(keepends=True):
            code, sep, comment = line.partition(";")
            count += code.count("(relation ?")
            lines.append(code.replace("(relation ?", f"(std-{name}-relation ?") + sep + comment)
        assert count, p
        p.write_text("".join(lines))


def own_digits(lib: Path) -> None:
    """The calculator's digits are the library's own atoms: every digit a
    module under `math/` writes is spelled `d0` … `d9`, consistently across
    the modules, so the library still computes with them."""
    for p in sorted((lib / "math").glob("*.ein")):
        p.write_text(token_rename(p.read_text(), library_digit))


LIBRARIES = {
    "slots-declares": slots_declares,
    "own-declarator": own_declarator,
    "own-digits": own_digits,
}


def build_library(name: str) -> Path:
    lib = OUT / "lib" / name
    if lib.exists():
        shutil.rmtree(lib)
    shutil.copytree(STDLIB, lib)
    LIBRARIES[name](lib)
    lines = []
    for p in sorted(lib.rglob("*.ein")):
        rel = p.relative_to(lib).as_posix()
        lines.append(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {rel}")
    (lib / "MANIFEST.sha256").write_text("\n".join(sorted(lines, key=lambda l: l.split('  ')[1])) + "\n")
    return lib


# ───────────────────────────── the program variants ─────────────────────────────

def variants() -> Path:
    d = OUT / "programs"
    d.mkdir(parents=True, exist_ok=True)
    zebra = (REPO / "examples/zebra3.1.ein").read_text()
    (d / "zebra3.1.ein").write_text(zebra)
    old = "(import std.slots)\n"
    assert zebra.count(old) == 1
    (d / "zebra3.1-listed.ein").write_text(
        zebra.replace(old, "(import std.slots :symbols (slot-partition slot-spatial))\n"))
    (d / "zebra3.1-activators.ein").write_text(
        zebra + "\n;; The program's remedy where std.contradiction reads no declaration of the program's:\n"
                ";; the activator of each relation whose stored negation the library concludes.\n"
                "(import std.contradiction :symbols (clash-2))\n(clash-2 same-house)\n(clash-2 next-to)\n")
    add = (REPO / "examples/arith/add.ein").read_text()
    (d / "add.ein").write_text(add)
    (d / "add-library-digits.ein").write_text(token_rename(add, library_digit))
    return d


# ───────────────────────────── running ─────────────────────────────

def run(bin_: str, args: list[str], cwd: Path, lib: Path | None, timeout: int):
    env = dict(os.environ)
    env.pop("EIN_STDLIB", None)
    if lib is not None:
        env["EIN_STDLIB"] = str(lib)
    try:
        p = subprocess.run([bin_, *args], cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return None, "", f"did not finish in {timeout} s"


ROWS = ("states (k_s)", "commitments (k_c)", "∅", "empty", "refuted by", "universe", "work")


def readout(stdout: str) -> list[str]:
    """The read-out's rows the page quotes, and each query's goal and
    answers."""
    out = []
    lines = stdout.splitlines()
    for ln in lines:
        s = ln.strip()
        if s.startswith(ROWS) and not ln.startswith("    "):
            out.append(" ".join(s.split()))
    for i, ln in enumerate(lines):
        s = ln.strip()
        m = re.match(r"query(?: \d+ of \d+)?\s+(.*)", s)
        if m and ln.startswith("  query"):
            goal = m.group(1)
            classes = []
            for nxt in lines[i + 1:]:
                t = nxt.strip()
                if t.startswith(("as :expect", ":expect", "query")) or not t:
                    break
                if t.startswith("class"):
                    classes.append(["no row"] if "no row" in t else [])
                elif t.startswith("?") and classes:
                    classes[-1].append(t)
                elif "R is empty" in t:
                    classes.append(["no state: R is empty"])
            shown = " | ".join(" ; ".join(c) for c in classes)
            out.append(f"{goal} → " + (shown or "nothing"))
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=os.environ.get("EIN_BIN", str(REPO / "ein.rs/target/release/ein")))
    ap.add_argument("--only", choices=["cases", "standins", "zebra", "calc"], action="append")
    a = ap.parse_args()
    only = set(a.only or ["cases", "standins", "zebra", "calc"])
    OUT.mkdir(exist_ok=True)
    raw = OUT / "raw"
    raw.mkdir(exist_ok=True)
    _, version, _ = run(a.bin, ["--version"], HERE, None, 60)
    summary = ["# S2.2g.2's runs", "", "```text", version.strip(), "```", ""]

    def show(label, cmd, cwd, lib=None, libname=None, timeout=600):
        code, so, se = run(a.bin, cmd, cwd, lib, timeout)
        shown = " ".join(cmd)
        prefix = f"EIN_STDLIB=out/lib/{libname} " if libname else ""
        (raw / f"{label.replace('/', '--')}.txt").write_text(f"$ {prefix}ein {shown}\n(in {cwd.relative_to(REPO)})\nexit {code}\n"
                                          f"--- stdout\n{so}--- stderr\n{se}")
        head = f"- **{label}** `{prefix}ein {shown}` (in `{cwd.relative_to(REPO)}`): exit {code}"
        errs = [l.strip() for l in se.splitlines() if l.strip()]
        if errs:
            head += f"; stderr `{errs[0][:300]}`"
        summary.append(head)
        if cmd[:2] == ["show", "hyps"]:
            n = len([l for l in so.splitlines() if l.strip()])
            summary.append(f"  - {n} candidates: `{' '.join(so.split())[:240]}`")
        else:
            for row in readout(so):
                summary.append(f"  - `{row}`")
        return code

    cases = HERE / "cases"
    if "cases" in only:
        summary += ["## cases/ (today's Ein, the checkout's library)", ""]
        for p in sorted(cases.glob("c[0-9]-*.ein")):
            code = show(p.stem, ["solve", "--no-search", p.name], cases)
            if code == 0 and p.stem != "c6-unlisted":
                show(p.stem + ".hyps", ["show", "hyps", p.name], cases)
        show("clash", ["solve", "clash.ein"], cases)
        lib = build_library("own-declarator")
        show("clash.own-declarator", ["solve", "clash.ein"], cases, lib, "own-declarator")
        summary.append("")

    if "standins" in only:
        summary += ["## standins/ (written by hand in today's Ein, for an Ein that does not exist)", ""]
        for d in ("user", "literal", "recommended"):
            for p in sorted((HERE / "standins" / d).glob("*.ein")):
                if p.stem != "u-label":
                    show(f"{d}/{p.stem}", ["solve", "--no-search", p.name], p.parent)
                show(f"{d}/{p.stem}.hyps", ["show", "hyps", p.name], p.parent)
        public = HERE.parent / "probes" / "public"
        for name in ("label-own", "label-hides"):
            show(f"probes/public/{name}.hyps", ["show", "hyps", f"{name}.ein"], public)
        summary.append("")

    progs = variants() if ({"zebra", "calc"} & only) else None
    if "zebra" in only:
        summary += ["## zebra3.1 over std.slots", ""]
        show("zebra3.1", ["solve", "zebra3.1.ein"], progs)
        show("zebra3.1.hyps", ["show", "hyps", "zebra3.1.ein"], progs)
        lib = build_library("slots-declares")
        show("zebra3.1.slots-declares.hyps", ["show", "hyps", "zebra3.1.ein"], progs, lib, "slots-declares")
        show("zebra3.1.slots-declares.no-search", ["solve", "--no-search", "zebra3.1.ein"], progs, lib,
             "slots-declares")
        show("zebra3.1.slots-declares", ["solve", "zebra3.1.ein"], progs, lib, "slots-declares", timeout=120)
        show("zebra3.1-listed.slots-declares", ["solve", "zebra3.1-listed.ein"], progs, lib, "slots-declares")
        lib = build_library("own-declarator")
        show("zebra3.1.own-declarator", ["solve", "zebra3.1.ein"], progs, lib, "own-declarator")
        show("zebra3.1-activators.own-declarator", ["solve", "zebra3.1-activators.ein"], progs, lib,
             "own-declarator")
        summary.append("")

    if "calc" in only:
        summary += ["## the calculator", ""]
        show("add", ["solve", "add.ein"], progs)
        lib = build_library("own-digits")
        show("add.own-digits", ["solve", "add.ein"], progs, lib, "own-digits")
        show("add-library-digits.own-digits", ["solve", "add-library-digits.ein"], progs, lib, "own-digits")
        public = HERE.parent / "probes" / "public"
        show("probes/public/state-a-result", ["solve", "state-a-result.ein"], public)
        summary.append("")

    (OUT / "summary.md").write_text("\n".join(summary) + "\n")
    print(f"wrote {OUT / 'summary.md'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
