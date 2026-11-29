#!/usr/bin/env python3
"""S2.2b.2's step 1 on S2.2f.1's 68 cells: `python3 tally.py`, right / wrong / not carried by class and in all, for
`off` (S2.2f.3's `none`, byte-identical programs, its verdicts read from P2.2f's arms/cells.tsv) and the four
conditions that wrote a step 1 (cells.tsv beside this file); a `W|R` verdict counts wrong, and right in the brackets
(the reading alone). Then each condition against `off` on the texts it wrote a step 1 of, and the cells it gains and
loses. Standard library only."""

import os

HERE = os.path.dirname(os.path.abspath(__file__))
P2F = os.path.join(HERE, "..", "..", "p2.2f_text_analysis")
CLASSES = ["name", "voice", "negation", "kind", "number", "unstated", "coreference", "order", "question"]
CONDS = ["held", "budget-alone", "budget-scaffolded", "held-guide2"]
NO_STEP1 = {"budget-alone": {"apples"}, "budget-scaffolded": {"youngest", "seating", "apples", "more"},
            "held-guide2": {"youngest"}, "held": set()}


def read(path):
    rows, head = [], None
    for line in open(path):
        if line.startswith("#") or not line.strip():
            continue
        cells = line.rstrip("\n").split("\t")
        if head is None:
            head = cells
            continue
        rows.append(dict(zip(head, cells)))
    return rows


def verdict(v, reading=False):
    if "|" in v:
        return v.split("|")[1] if reading else v.split("|")[0]
    return v


def count(rows, col, reading=False):
    vs = [verdict(r[col], reading) for r in rows]
    return vs.count("R"), vs.count("W"), vs.count("N")


def fmt(c):
    return f"{c[0]} / {c[1]} / {c[2]}"


def main():
    base = {r["id"]: r for r in read(os.path.join(P2F, "check", "cells.tsv"))}
    for r in read(os.path.join(P2F, "arms", "cells.tsv")):
        base[r["id"]]["off"] = r["none"]
    for r in read(os.path.join(HERE, "cells.tsv")):
        for c in CONDS:
            base[r["id"]][c] = r[c]
    rows = list(base.values())
    cols = ["off"] + CONDS
    print("| class | cells | " + " | ".join(cols) + " |")
    print("|---|---:|" + "---|" * len(cols))
    for cls in CLASSES + ["all"]:
        sub = rows if cls == "all" else [r for r in rows if r["class"] == cls]
        out = []
        for c in cols:
            a, b = count(sub, c), count(sub, c, True)
            out.append(fmt(a) + (f" ({fmt(b)})" if a != b else ""))
        name = "**all**" if cls == "all" else cls
        print(f"| {name} | {len(sub)} | " + " | ".join(out) + " |")
    print()
    print("| condition | cells of the texts it wrote | the condition | off | gained | lost |")
    print("|---|---:|---|---|---|---|")
    for c in CONDS:
        sub = [r for r in rows if r["text"] not in NO_STEP1[c]]
        gained = [r["id"] for r in sub if verdict(r[c]) == "R" and verdict(r["off"]) != "R"]
        lost = [r["id"] for r in sub if verdict(r["off"]) == "R" and verdict(r[c]) != "R"]
        print(f"| {c} | {len(sub)} | {fmt(count(sub, c))} | {fmt(count(sub, 'off'))} | {len(gained)}: "
              f"{' '.join(gained)} | {len(lost)}: {' '.join(lost)} |")


if __name__ == "__main__":
    main()
