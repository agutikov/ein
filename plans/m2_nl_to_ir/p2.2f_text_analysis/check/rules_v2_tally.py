#!/usr/bin/env python3
"""S2.2f.2b's tables: `python3 rules_v2_tally.py`.

1. Each sentence of the six texts read against the facts the rules write of it (sentences.tsv): carried, lost or
   wrong, by text and in all, for S2.2f.2a's rules (v1) and the rules of one fact a sentence (v2), over SPRING and
   over spaCy; then every sentence one column calls lost or wrong, with its note.
2. S2.2f.1's 68 cells (cells.tsv) with S2.2f.2a's two columns (rules_cells.tsv) and the v2 rules' two
   (rules_v2_cells.tsv) beside them, as rules_tally.py counts them; then each cell a v2 column reads otherwise than
   its v1 column.

`--sentences` prints the sentence table whole; `--cells` the cells with the v2 columns and their notes. Standard
library only.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import tally  # noqa: E402
import rules_tally  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
SENT_COLS = ["v1-amr", "v1-spacy", "v2-amr", "v2-spacy"]
SENT_NAMES = ["v1 over SPRING", "v1 over spaCy", "v2 over SPRING", "v2 over spaCy"]
V2 = ["rules2-amr", "rules2-spacy"]


def sentences():
    rows = tally.read(os.path.join(HERE, "sentences.tsv"))
    for r in rows:
        for c in SENT_COLS:
            if r[c] not in ("C", "L", "W"):
                raise SystemExit(f"sentences.tsv: {r['id']} {c} is {r[c]!r}, not C, L or W")
    return rows


def cells():
    rs = rules_tally.rows()
    by = {r["id"]: r for r in rs}
    for r in tally.read(os.path.join(HERE, "rules_v2_cells.tsv")):
        if r["id"] not in by:
            raise SystemExit(f"rules_v2_cells.tsv: {r['id']} is no cell of cells.tsv")
        by[r["id"]].update({k: r[k] for k in V2})
        by[r["id"]]["v2-note"] = r["note"]
    missing = [r["id"] for r in rs if any(k not in r for k in V2)]
    if missing:
        raise SystemExit(f"rules_v2_cells.tsv lacks {' '.join(missing)}")
    return rs


def fmt3(rows, col):
    n = {k: sum(1 for r in rows if r[col] == k) for k in ("C", "L", "W")}
    return f"{n['C']} / {n['L']} / {n['W']}"


def md(v):
    return v.replace("|", "\\|")


def main():
    ss = sentences()
    if "--sentences" in sys.argv:
        print("| id | " + " | ".join(SENT_NAMES) + " | the facts |")
        print("|---|" + "---|" * len(SENT_NAMES) + "---|")
        for r in ss:
            print(f"| {r['id']} | " + " | ".join(r[c] for c in SENT_COLS) + f" | {md(r['note'])} |")
        return
    cs = cells()
    if "--cells" in sys.argv:
        print("| id | class | the hand's step 1 | rules-amr | rules2-amr | rules-spacy | rules2-spacy | the v2 programs |")
        print("|---|---|---|---|---|---|---|---|")
        for r in cs:
            print(f"| {r['id']} | {r['class']} | {md(r['ref'])} | {md(r['rules-amr'])} | {md(r['rules2-amr'])} | "
                  f"{md(r['rules-spacy'])} | {md(r['rules2-spacy'])} | {md(r['v2-note'])} |")
        return
    texts = []
    for r in ss:
        if r["text"] not in texts:
            texts.append(r["text"])
    print(f"{len(ss)} sentences. Each entry: carried / lost / wrong.\n")
    print("| text | sentences | " + " | ".join(SENT_NAMES) + " |")
    print("|---|---:|" + "---|" * len(SENT_NAMES))
    for t in texts + [None]:
        sub = [r for r in ss if t is None or r["text"] == t]
        label = "**all**" if t is None else t
        print(f"| {label} | {len(sub)} | " + " | ".join(fmt3(sub, c) for c in SENT_COLS) + " |")
    print("\nThe sentences a column does not carry:\n")
    print("| id | " + " | ".join(SENT_NAMES) + " |")
    print("|---|" + "---|" * len(SENT_NAMES))
    for r in ss:
        if any(r[c] != "C" for c in SENT_COLS):
            print(f"| {r['id']} | " + " | ".join(r[c] for c in SENT_COLS) + " |")
    print(f"\n{len(cs)} cells. Each entry: right / wrong / not carried.\n")
    cols = [("rules-amr", False), ("rules2-amr", False), ("rules-spacy", False), ("rules2-spacy", False),
            ("rules-spacy", True), ("rules2-spacy", True)]
    names = ["v1 over SPRING", "v2 over SPRING", "v1 over spaCy", "v2 over spaCy", "v1 over spaCy, reading",
             "v2 over spaCy, reading"]
    print("| class | cells | " + " | ".join(names) + " |")
    print("|---|---:|" + "---|" * len(names))
    for cl in tally.CLASSES + [None]:
        sub = [r for r in cs if cl is None or r["class"] == cl]
        label = "**all**" if cl is None else cl
        print(f"| {label} | {len(sub)} | " + " | ".join(tally.fmt(tally.count(sub, c, rd)) for c, rd in cols) + " |")
    print("\nThe cells a v2 column reads otherwise than its v1 column:\n")
    print("| rules | cells | ids |")
    print("|---|---:|---|")
    for v1, v2 in (("rules-amr", "rules2-amr"), ("rules-spacy", "rules2-spacy")):
        diff = [r for r in cs if r[v1] != r[v2]]
        ids = " ".join(f"{r['id']} {r[v1]}→{r[v2]}" for r in diff)
        print(f"| {v2} | {len(diff)} | {ids} |")


if __name__ == "__main__":
    main()
