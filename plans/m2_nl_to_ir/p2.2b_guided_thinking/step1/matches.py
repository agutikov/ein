#!/usr/bin/env python3
"""Every run whose thinking the pattern of solved.tsv says solved its item, with the words around each match: what
the stage's agent read to judge each by hand (solved_by_hand.tsv). `python3 matches.py`. Standard library only."""

import os
import re
import sys

sys.dont_write_bytecode = True
import table  # noqa: E402


def main():
    patterns = table.solved_patterns()
    for cond, item, _, _ in table.plan():
        d = os.path.join(table.RUNS, cond, item, "run.json")
        if not os.path.exists(d):
            continue
        import json
        s = json.load(open(d))["steps"][0]
        t = (s.get("thinking") or {}).get("text", "")
        if not t or not table.solved(item, t, patterns):
            continue
        gold, pat = patterns[item]
        text = t
        for sentence in table.sentences(table.text_of(item)):
            text = text.replace(sentence, " ")
        text = re.sub(r"\bsteps? [123](( and| or|,) [123])*\b", " ", text, flags=re.I)
        text = re.sub(r"\{\?\w+\}", " ", text)
        print(f"=== {cond} {item} (gold {gold})")
        for m in list(pat.finditer(text))[:3]:
            a, b = max(0, m.start() - 90), min(len(text), m.end() + 60)
            print("   …" + " ".join(text[a:b].split()) + "…")


if __name__ == "__main__":
    main()
