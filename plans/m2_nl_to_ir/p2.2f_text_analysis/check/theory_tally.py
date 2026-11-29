#!/usr/bin/env python3
"""S2.2f.2c's tables: `python3 theory_tally.py [--bin EINAF]`.

1. The Zebra puzzle's sentences, the rules' fact over spaCy and over SPRING against examples/zebra4.ein's statement
   (zebra4_statements.tsv): equal, equal under a renaming, or different, counted, and every one not equal with its note.
2. The rules' step 1 of the six texts over SPRING and spaCy completed by the theory written after it
   (einaf/tests/fixtures/theories/), each run by `einaf rules run FILE --parse P --theory …` into a scratch
   directory: the description's outcome, its states, the answer query's classes, and what the theory brings, its
   forms by section.
3. The Zebra puzzle's kinds: each membership the theory states, `(is-a X K)`, against the kind the step-1 program
   gives X, `(instance X K')`: the same, another, or none.

The runs need the einaf binary (`--bin`, else einaf/target/gate/einaf under the checkout) and the engine's stdlib;
no model and no parser. Standard library only.
"""

import json
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import tally  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
THEORIES = os.path.join(ROOT, "einaf", "tests", "fixtures", "theories")
ANALYSES = os.path.join(ROOT, "einaf", "tests", "fixtures", "analysis")
TEXTS = ["zebra", "youngest", "seating", "more", "apples", "together"]
PARSES = ["spring", "spacy"]
SECTIONS = ["kinds", "count", "row", "names", "coreference", "verbs", "descriptions", "theory"]
WORDS = {"E": "equal", "R": "equal under a renaming", "D": "different"}


def statements():
    rows = tally.read(os.path.join(HERE, "zebra4_statements.tsv"))
    print(f"{len(rows)} lines: the Zebra puzzle's 15 sentences and its questions.\n")
    print("| over | equal | equal under a renaming | different |")
    print("|---|---:|---:|---:|")
    for p in ["spacy", "spring"]:
        n = {v: sum(1 for r in rows if r[f"{p}-verdict"] == v) for v in "ERD"}
        bad = [r["id"] for r in rows if r[f"{p}-verdict"] not in "ERD"]
        if bad:
            raise SystemExit(f"zebra4_statements.tsv: {bad} {p}-verdict is none of E, R, D")
        print(f"| {'spaCy' if p == 'spacy' else 'SPRING'} | {n['E']} | {n['R']} | {n['D']} |")
    print("\n| id | over | verdict | the rules' fact | zebra4's | why |")
    print("|---|---|---|---|---|---|")
    for r in rows:
        for p in ["spacy", "spring"]:
            if r[f"{p}-verdict"] != "E" and (r[f"{p}-verdict"] == "D" or r[f"{p}-note"]):
                print(f"| {r['id']} | {p} | {WORDS[r[p + '-verdict']]} | `{r[p]}` | `{r['zebra4']}` | "
                      f"{r[p + '-note']} |")


def files(text, parse):
    names = (["zebra.ein"] if text == "zebra" else []) + [f"{text}.{parse}.ein"]
    return [os.path.join(THEORIES, n) for n in names]


def runs(binary):
    out = {}
    with tempfile.TemporaryDirectory(prefix="theory-tally-") as tmp:
        for text in TEXTS:
            for parse in PARSES:
                d = os.path.join(tmp, f"{text}-{parse}")
                argv = [binary, "rules", "run", os.path.join(ANALYSES, f"{text}.json"), "--parse", parse,
                        "--out", d]
                for f in files(text, parse):
                    argv += ["--theory", f]
                done = subprocess.run(argv, capture_output=True, text=True)
                if done.returncode != 0:
                    raise SystemExit(f"{' '.join(argv)}: exit {done.returncode}\n{done.stderr}")
                with open(os.path.join(d, "summary.json"), encoding="utf-8") as fh:
                    summary = json.load(fh)
                with open(os.path.join(d, "step1.ein"), encoding="utf-8") as fh:
                    step1 = fh.read()
                out[(text, parse)] = (summary["completed"], step1)
    return out


def answers(done):
    print("| text | parse | outcome | states | the answer query's classes (states: rows) | " +
          " | ".join(SECTIONS) + " | forms |")
    print("|---|---|---|---:|---|" + "---:|" * (len(SECTIONS) + 1))
    for text in TEXTS:
        for parse in PARSES:
            c, _ = done[(text, parse)]
            classes = "; ".join(
                f"{k['states']}: " + (", ".join(" ".join(f"?{v} = {x}" for v, x in sorted(r.items()))
                                               for r in k["rows"]) or "no row")
                for k in c["classes"])
            if c["core"]:
                classes += " — core: " + ", ".join(f for f, _ in c["core"])
            flag = " FLAGGED" if c["flagged"] else ""
            brings = " | ".join(str(c["brings"].get(s, 0)) for s in SECTIONS)
            print(f"| {text} | {parse} | {c['outcome']}{flag} | {c['states']} | {classes} | {brings} | "
                  f"{c['forms']} |")


def forms(text):
    """Top-level s-expressions of a text, as nested lists of atoms; strings and comments dropped."""
    out, stack, i = [], [[]], 0
    while i < len(text):
        ch = text[i]
        if ch == ";":
            while i < len(text) and text[i] != "\n":
                i += 1
        elif ch == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
            stack[-1].append("<string>")
        elif ch == "(":
            stack.append([])
        elif ch == ")":
            f = stack.pop()
            stack[-1].append(f)
        elif not ch.isspace():
            j = i
            while j < len(text) and not text[j].isspace() and text[j] not in '();"':
                j += 1
            stack[-1].append(text[i:j])
            i = j - 1
        i += 1
    out = stack[0]
    return out


def show(x):
    return x if isinstance(x, str) else "(" + " ".join(show(y) for y in x) + ")"


def kinds(done):
    print("| parse | the theory's memberships | the rules give the same kind | another kind | none |")
    print("|---|---:|---:|---:|---:|")
    detail = []
    for parse in PARSES:
        _, step1 = done[("zebra", parse)]
        given = {}
        for f in forms(step1):
            if isinstance(f, list) and f and f[0] == "instance" and len(f) >= 3:
                given.setdefault(show(f[1]), set()).add(show(f[2]))
        with open(files("zebra", parse)[-1], encoding="utf-8") as fh:
            ours = [(show(f[1]), show(f[2])) for f in forms(fh.read())
                    if isinstance(f, list) and f and f[0] == "is-a"]
        same = [(x, k) for x, k in ours if k in given.get(x, set())]
        other = [(x, k) for x, k in ours if x in given and k not in given[x]]
        none = [(x, k) for x, k in ours if x not in given]
        print(f"| {parse} | {len(ours)} | {len(same)} | {len(other)} | {len(none)} |")
        detail.append((parse, other, none, given))
    for parse, other, none, given in detail:
        print(f"\n{parse}, another kind: " + ", ".join(
            f"{x} {k} (the rules: {' '.join(sorted(given[x]))})" for x, k in other))
        print(f"{parse}, none: " + ", ".join(f"{x} {k}" for x, k in none))


def main():
    binary = os.path.join(ROOT, "einaf", "target", "gate", "einaf")
    args = sys.argv[1:]
    if args[:1] == ["--bin"] and len(args) == 2:
        binary = args[1]
    elif args:
        raise SystemExit(__doc__)
    statements()
    print()
    done = runs(binary)
    answers(done)
    print()
    kinds(done)


if __name__ == "__main__":
    main()
