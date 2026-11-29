#!/usr/bin/env python3
"""Every condition's step 1 of one text, sentence by sentence: `python3 show.py TEXT [COND...]`, the facts each
condition's step 1 quotes each sentence with, then its answer query and its declarations, beside the hand's; what
S2.2f.1's 68 cells are judged on. Reads runs/COND/TEXT/step1.out.ein (this host's records). Standard library only.
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
RUNS = os.path.join(HERE, "runs")
ORDER = ["off", "alone", "instructed", "scaffolded", "held", "budget-alone", "budget-scaffolded", "held-guide2"]


def forms(text):
    """The top-level forms of a program, each as written, comments dropped."""
    text = re.sub(r";[^\n]*", "", text)
    out, depth, start, in_str = [], 0, None, False
    for i, c in enumerate(text):
        if in_str:
            if c == '"' and text[i - 1] != "\\":
                in_str = False
            continue
        if c == '"':
            in_str = True
        elif c == "(":
            if depth == 0:
                start = i
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0 and start is not None:
                out.append(" ".join(text[start:i + 1].split()))
    return out


def source(form):
    m = re.search(r':source "([^"]*)"', form)
    return m.group(1) if m else None


def main():
    text_id = sys.argv[1]
    conds = sys.argv[2:] or [c for c in ORDER + sorted(os.listdir(RUNS)) if os.path.isdir(os.path.join(RUNS, c, text_id))]
    seen = []
    for c in conds:
        if c not in seen:
            seen.append(c)
    progs = {"hand": open(os.path.join(ROOT, "einaf", "contract", text_id, "step1.ein")).read()}
    for c in seen:
        p = os.path.join(RUNS, c, text_id, "step1.out.ein")
        progs[c] = open(p).read() if os.path.exists(p) else None
    text = open(os.path.join(ROOT, "einaf", "contract", text_id, "text.txt")).read()
    sentences = [s.strip() for s in re.split(r"(?<=[.?!])\s+", text.strip()) if s.strip()]
    for n, s in enumerate(sentences, 1):
        print(f"=== {text_id}.{n}: {s}")
        for name, prog in progs.items():
            if prog is None:
                print(f"  [{name}] (no step 1)")
                continue
            fs = [f for f in forms(prog) if source(f) == s]
            print(f"  [{name}]")
            for f in fs:
                print(f"      {re.sub(r' :source \"[^\"]*\"', '', f)}")
    for name, prog in progs.items():
        if prog is None:
            continue
        fs = forms(prog)
        print(f"=== [{name}] the query, the declarations, the facts with no sentence")
        for f in fs:
            if f.startswith("(query") or f.startswith("(relation") or (source(f) is None and not f.startswith("(relation")):
                print(f"      {f}")


if __name__ == "__main__":
    main()
