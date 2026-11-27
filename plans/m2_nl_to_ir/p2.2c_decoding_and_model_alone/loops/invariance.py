#!/usr/bin/env python3
"""S2.2c.1's T2.2c.1.3, the invariance that decides what a stop on a loop returns: for each loop of EinAf's fixture
(einaf/tests/fixtures/loops/loops.jsonl), the forms the one shot keeps (its first fenced block, the forms written
before the cut, repeats dropped: formalize::keep_forms, written again here) of the text up to the stop and of the text
up to the end of the cycle's first occurrence, each set against the forms it keeps of the budget's text. Standard
library only: `python3 invariance.py [FIXTURE]`; a row a loop and a count on the last line."""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "../../../../einaf/tests/fixtures/loops/loops.jsonl")


def spans(t):
    out, depth, start, i = [], 0, 0, 0
    while i < len(t):
        c = t[i]
        if c == ";":
            while i < len(t) and t[i] != "\n":
                i += 1
            continue
        if c == '"':
            i += 1
            while i < len(t) and t[i] != '"':
                i += 2 if t[i] == "\\" else 1
        elif c == "(":
            if depth == 0:
                start = i
            depth += 1
        elif c == ")" and depth > 0:
            depth -= 1
            if depth == 0:
                out.append((start, i + 1))
        i += 1
    return out


def keep_forms(t):
    seen, kept, prev = set(), "", 0
    for s, e in spans(t):
        form, between, prev = t[s:e], t[prev:s], e
        if form.strip() in seen:
            continue
        seen.add(form.strip())
        kept += between + form
    return kept + ("\n" if kept else "")


def fenced(a):
    lines = a.split("\n")
    for k, l in enumerate(lines):
        if l.lstrip().startswith("```"):
            block = []
            for m in lines[k + 1:]:
                if m.lstrip().startswith("```"):
                    break
                block.append(m)
            return "\n".join(block) + "\n"
    return a


def text_to(r, n):
    b = r["before"].encode()
    c = r["cycle"]
    for i in range(c["began_at"], n):
        b += bytes.fromhex(r["pieces"][(i - c["began_at"]) % c["period"]])
    return b.decode("utf-8", "replace")


same_stop = same_first = n = 0
for line in open(FIX):
    r = json.loads(line)
    c = r["cycle"]
    budget = keep_forms(fenced(text_to(r, r["count"])))
    at_stop = keep_forms(fenced(text_to(r, r["at"])))
    first = keep_forms(fenced(text_to(r, c["began_at"] + c["period"])))
    n += 1
    same_stop += at_stop == budget
    same_first += first == budget
    print(f"{r['from']:40} forms kept: budget {len(spans(budget)):3}  stop {len(spans(at_stop)):3}"
          f"  first occurrence {len(spans(first)):3}  {'=' if at_stop == budget else '≠'} {'=' if first == budget else '≠'}")
print(f"{n} loops: the stop keeps the budget's forms on {same_stop}; the end of the first occurrence on {same_first}")
