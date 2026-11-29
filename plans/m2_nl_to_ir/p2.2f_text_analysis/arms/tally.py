#!/usr/bin/env python3
"""S2.2f.3's table: `python3 tally.py`, S2.2f.1's 68 cells read on each arm's step 1 (cells.tsv beside this file),
right / wrong / not carried, by class and in all, beside the model's two columns of S2.2f.1 (M1, M2), the two parses
(SPRING, spaCy) and the rules' step 1 over spaCy (S2.2f.2b's `rules2-spacy`, the arm `rules-step1`); each arm against
the baseline `none`, cell by cell; and IBM's arm on the cells where IBM's parse is wrong.

`--cells` prints every cell with each arm's verdict and the note, a table a text. A verdict `W|R` (a fault of Ein's
writing, not of the reading) counts wrong, and right in the columns `… reading`. Standard library only.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CHECK = os.path.join(HERE, "..", "check")
sys.path.insert(0, CHECK)
sys.dont_write_bytecode = True
import tally as check  # noqa: E402

ARMS = ["none", "amr-text", "amr-facts", "amr-entities", "amr-ibm", "model-amr", "rules-start"]
BESIDE = ["M1", "M2", "spring", "spacy", "model-graph", "rules-step1"]
OURS = ARMS + ["model-graph"]
CLASSES = check.CLASSES


def rows():
    base = {r["id"]: r for r in check.read(os.path.join(CHECK, "cells.tsv"))}
    for r in check.read(os.path.join(CHECK, "rules_v2_cells.tsv")):
        base[r["id"]]["rules-step1"] = r["rules2-spacy"]
    ours = check.read(os.path.join(HERE, "cells.tsv"))
    seen = set()
    for r in ours:
        if r["id"] not in base:
            raise SystemExit(f"cells.tsv: {r['id']} is no cell of check/cells.tsv")
        for a in OURS:
            v = r.get(a, "")
            if check.verdict(v) not in ("R", "W", "N") or v.count("|") > 1:
                raise SystemExit(f"cells.tsv: {r['id']} {a} is {v!r}")
        base[r["id"]].update({a: r[a] for a in OURS})
        base[r["id"]]["arm-note"] = r.get("note", "")
        seen.add(r["id"])
    missing = [i for i in base if i not in seen]
    if missing:
        raise SystemExit(f"cells.tsv lacks {' '.join(missing)}")
    return list(base.values())


def table(rs):
    reading = [f"{a} reading" for a in ARMS + ["rules-step1"] if any("|" in r[a] for r in rs)]
    cols = BESIDE[:2] + ["M1 reading"] + ARMS + BESIDE[2:] + reading
    print("| class | cells | " + " | ".join(cols) + " |")
    print("|---|---:|" + "---|" * len(cols))
    for cls in CLASSES + ["all"]:
        sub = rs if cls == "all" else [r for r in rs if r["class"] == cls]
        out = []
        for c in cols:
            reading = c.endswith(" reading")
            col = c[: -len(" reading")] if reading else c
            out.append(check.fmt(check.count(sub, col, reading)))
        name = "**all**" if cls == "all" else cls
        print(f"| {name} | {len(sub)} | " + " | ".join(out) + " |")


def against(rs):
    print("\n| arm | right / wrong / not | right, `none` not | `none` right, the arm not | of which the arm wrong |")
    print("|---|---|---|---|---|")
    for a in ARMS[1:] + ["rules-step1"]:
        c = check.count(rs, a)
        gain = [r["id"] for r in rs if check.verdict(r[a]) == "R" and check.verdict(r["none"]) != "R"]
        loss = [r["id"] for r in rs if check.verdict(r["none"]) == "R" and check.verdict(r[a]) != "R"]
        wrong = [i for i in loss if check.verdict(next(r for r in rs if r["id"] == i)[a]) == "W"]
        print(f"| {a} | {check.fmt(c)} | {len(gain)}: {' '.join(gain)} | {len(loss)}: {' '.join(loss)} | {len(wrong)}: {' '.join(wrong)} |")


def ibm(rs):
    sub = [r for r in rs if check.verdict(r["ibm"]) == "W" and check.verdict(r["spring"]) != "W"]
    print("\nThe cells where IBM's parse is wrong and SPRING's is not: whether step 1 given each follows it.\n")
    print("| id | class | IBM's parse | SPRING's | `amr-ibm` | `amr-text` (SPRING) | `none` |")
    print("|---|---|---|---|---|---|---|")
    for r in sub:
        print(f"| {r['id']} | {r['class']} | {r['ibm']} | {r['spring']} | {r['amr-ibm']} | {r['amr-text']} | {r['none']} |")


def zebra(rs):
    sub = [r for r in rs if r["text"] == "zebra"]
    print("\nThe Zebra puzzle's 34 cells:\n")
    print("| " + " | ".join(ARMS + ["rules-step1"]) + " |")
    print("|" + "---|" * (len(ARMS) + 1))
    print("| " + " | ".join(check.fmt(check.count(sub, a)) for a in ARMS + ["rules-step1"]) + " |")


def cells(rs):
    cols = ARMS + ["rules-step1", "M2"]
    for name in ["apples", "more", "seating", "together", "youngest", "zebra"]:
        print(f"\n#### `{name}`\n")
        print("| id | s | class | the hand's step 1 | " + " | ".join(cols) + " | note |")
        print("|---|---:|---|---|" + "---|" * len(cols) + "---|")
        for r in rs:
            if r["text"] != name:
                continue
            md = lambda v: v.replace("|", "\\|")  # noqa: E731
            print(f"| {r['id']} | {r['s']} | {r['class']} | {md(r['ref'])} | "
                  + " | ".join(md(r[c]) for c in cols) + f" | {md(r['arm-note'])} |")


def main():
    rs = rows()
    if "--cells" in sys.argv:
        cells(rs)
        return
    print("68 cells. Each entry: right / wrong / not carried.\n")
    table(rs)
    against(rs)
    zebra(rs)
    ibm(rs)


if __name__ == "__main__":
    main()
