#!/usr/bin/env python3
"""S2.2f.3's step-1 programs side by side, for judging the cells: `python3 show.py TEXT [ARM...]`.

For each sentence of TEXT (its number, as S2.2f.1's cells name it), each arm's forms that quote it as their `:source`,
then each arm's queries, its declarations, and its forms that quote no sentence. An arm's program is the step 1 its
run wrote, `runs/step1/ARM/TEXT/step1.out.ein` (the forms kept, under --cut keep-forms), or for `rules-step1` the
rules' program, `runs/rules/TEXT/step1.ein`. Reads the records under runs/, which git ignores. Standard library only.
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
ARMS = ["none", "amr-text", "amr-facts", "amr-entities", "amr-ibm", "model-amr", "rules-start", "rules-step1"]


def program(arm, text):
    if arm == "rules-step1":
        p = os.path.join(HERE, "runs", "rules", text, "step1.ein")
    else:
        p = os.path.join(HERE, "runs", "step1", arm, text, "step1.out.ein")
    return open(p, encoding="utf-8").read() if os.path.exists(p) else None


def forms(src):
    """The top-level forms of an Ein text, comments and strings respected."""
    out, depth, start, i, n = [], 0, None, 0, len(src)
    while i < n:
        c = src[i]
        if c == ";":
            while i < n and src[i] != "\n":
                i += 1
            continue
        if c == '"':
            i += 1
            while i < n and src[i] != '"':
                i += 2 if src[i] == "\\" else 1
        elif c == "(":
            if depth == 0:
                start = i
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0 and start is not None:
                out.append(src[start:i + 1])
                start = None
        i += 1
    return out


def source(form):
    m = re.search(r':source\s+"([^"]*)"', form)
    return m.group(1) if m else None


def sentences(text):
    t = open(os.path.join(ROOT, "einaf", "contract", text, "text.txt"), encoding="utf-8").read()
    return [s.strip() for s in re.findall(r"[^.?!]+[.?!]", t)]


def one(s):
    return " ".join(s.split())


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    text = sys.argv[1]
    arms = sys.argv[2:] or ARMS
    progs = {a: program(a, text) for a in arms}
    sents = sentences(text)
    for k, s in enumerate(sents, 1):
        print(f"\n=== {text}.{k}: {s}")
        for a in arms:
            p = progs[a]
            if p is None:
                print(f"  [{a}] (no program)")
                continue
            fs = [one(f) for f in forms(p) if source(f) == s]
            print(f"  [{a}]" + ("".join(f"\n      {f}" for f in fs) if fs else " (nothing)"))
    print(f"\n=== {text}: queries, declarations, forms quoting no sentence")
    for a in arms:
        p = progs[a]
        if p is None:
            continue
        fs = forms(p)
        qs = [one(f) for f in fs if f.startswith("(query")]
        ds = [one(f) for f in fs if f.startswith("(relation")]
        rest = [one(f) for f in fs if not f.startswith(("(query", "(relation")) and source(f) not in sents]
        print(f"  [{a}]")
        for f in qs + ds + rest:
            print(f"      {f}")


if __name__ == "__main__":
    main()
