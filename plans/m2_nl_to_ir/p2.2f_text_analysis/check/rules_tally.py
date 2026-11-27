#!/usr/bin/env python3
"""S2.2f.2a's table: `python3 rules_tally.py`, S2.2f.1's cells (cells.tsv) with the rules' two columns beside them
(rules_cells.tsv): a Markdown table of what each column reads right, wrong and not at all, by class and in all; the
models and the rules over spaCy's parse twice (as the classes define a fault, and on the reading alone); then the
cells where a rule set and its parse part. `--cells` prints the rules' cells with their notes. Standard library only.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import tally  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
RULES = ["rules-amr", "rules-spacy"]
PARSE_OF = {"rules-amr": "spring", "rules-spacy": "spacy"}


def rows():
    base = {r["id"]: r for r in tally.read(os.path.join(HERE, "cells.tsv"))}
    for r in tally.read(os.path.join(HERE, "rules_cells.tsv")):
        if r["id"] not in base:
            raise SystemExit(f"rules_cells.tsv: {r['id']} is no cell of cells.tsv")
        base[r["id"]].update({k: r[k] for k in RULES})
        base[r["id"]]["rules-note"] = r["note"]
    out = list(base.values())
    missing = [r["id"] for r in out if any(k not in r for k in RULES)]
    if missing:
        raise SystemExit(f"rules_cells.tsv lacks {' '.join(missing)}")
    return out


def main():
    rs = rows()
    if "--cells" in sys.argv:
        print("| id | class | the hand's step 1 | spring | rules-amr | spacy | rules-spacy | the rules' programs |")
        print("|---|---|---|---|---|---|---|---|")
        for r in rs:
            md = lambda v: v.replace("|", "\\|")  # noqa: E731
            print(f"| {r['id']} | {r['class']} | {md(r['ref'])} | {r['spring']} | {md(r['rules-amr'])} | "
                  f"{r['spacy']} | {md(r['rules-spacy'])} | {md(r['rules-note'])} |")
        return
    cols = [("M1", False), ("M1", True), ("M2", False), ("M2", True), ("spring", False), ("spacy", False),
            ("rules-amr", False), ("rules-spacy", False), ("rules-spacy", True)]
    names = ["M1", "M1 reading", "M2", "M2 reading", "SPRING", "spaCy", "rules over SPRING", "rules over spaCy",
             "rules over spaCy, reading"]
    print(f"{len(rs)} cells. Each entry: right / wrong / not carried.\n")
    print("| class | cells | " + " | ".join(names) + " |")
    print("|---|---:|" + "---|" * len(names))
    for cl in tally.CLASSES + [None]:
        sub = [r for r in rs if cl is None or r["class"] == cl]
        label = "**all**" if cl is None else cl
        print(f"| {label} | {len(sub)} | " + " | ".join(tally.fmt(tally.count(sub, c, rd)) for c, rd in cols) + " |")
    print("\nWhere a rule set's program and its parse part (the parse's verdict, then the program's):\n")
    print("| rules | the parse | cells | ids |")
    print("|---|---|---:|---|")
    for k in RULES:
        p = PARSE_OF[k]
        diff = [r for r in rs if tally.verdict(r[k]) != tally.verdict(r[p])]
        ids = " ".join(f"{r['id']} {tally.verdict(r[p])}→{tally.verdict(r[k])}" for r in diff)
        print(f"| {k} | {p} | {len(diff)} | {ids} |")
    print("\nThe two rule sets against each other (the cells one has right and the other not):\n")
    a = [r["id"] for r in rs if tally.verdict(r["rules-amr"]) == "R" and tally.verdict(r["rules-spacy"]) != "R"]
    b = [r["id"] for r in rs if tally.verdict(r["rules-spacy"]) == "R" and tally.verdict(r["rules-amr"]) != "R"]
    either = [r["id"] for r in rs if "R" in (tally.verdict(r["rules-amr"]), tally.verdict(r["rules-spacy"]))]
    print("| | cells | ids |")
    print("|---|---:|---|")
    print(f"| right over SPRING, not over spaCy | {len(a)} | {' '.join(a)} |")
    print(f"| right over spaCy, not over SPRING | {len(b)} | {' '.join(b)} |")
    print(f"| right in one or the other | {len(either)} | |")


if __name__ == "__main__":
    main()
