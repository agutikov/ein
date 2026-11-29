#!/usr/bin/env python3
"""S2.2b.3's tables, read off the one shots' records under runs/ (this host's) with no model: `python3 table.py`.

For each run of plan.tsv: each step's call (how it stopped, its thinking's and its generated tokens, whether the
thinking closed, its shape and how its structure holds to the selection the step made, by `einaf thinking read`), the
writer of H at each step, the contract's check's findings by step, the complete program's outcome under `--single`,
the answer's case and its score against the gold. Prints the tables of the stage's report; `--runs` a line a run;
`--steps` a line a step; `--thinking COND ITEM STEP` one step's thinking. Standard library only.
"""

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
RUNS = os.path.join(HERE, "runs")
EINAF = os.environ.get("EINAF", os.path.join(ROOT, "einaf", "target", "release", "einaf"))
CONTRACT = ["zebra", "youngest", "seating", "apples", "together", "more"]
ORDER = ["steps-off", "steps-guided", "steps-budget", "step1-budget", "whole-off", "whole-guided", "whole-budget"]


def plan():
    rows = []
    for line in open(os.path.join(HERE, "plan.tsv")):
        if line.startswith("#") or not line.strip():
            continue
        cond, item, answer_line, gold, flags = line.rstrip("\n").split("\t")
        rows.append((cond, item, gold))
    return rows


def thinking_read(d, item):
    args = [EINAF, "thinking", "read", d]
    if item in CONTRACT:
        args += ["--hand", os.path.join(ROOT, "einaf", "contract", item)]
    out = subprocess.run(args, capture_output=True, text=True).stdout
    return {l["step"]: l for l in (json.loads(x) for x in out.splitlines() if x.strip())}


def read_run(cond, item, gold):
    d = os.path.join(RUNS, cond, item)
    r = {"cond": cond, "item": item, "gold": gold}
    if not os.path.exists(os.path.join(d, "run.json")):
        r["missing"] = True
        return r
    ft = json.load(open(os.path.join(d, "run.json")))
    run = ft["run"]
    ans = json.load(open(os.path.join(d, "answer.json")))
    r["stopped"] = run.get("stopped")
    reading = thinking_read(d, item)
    steps = []
    for s in run["steps"]:
        t = s.get("thinking")
        j = s.get("judged") or {}
        reads = reading.get(s["step"])
        selfp = {p["part"]: p for p in (reads or {}).get("self", [])}
        steps.append({
            "step": s["step"],
            "stop": s.get("stop"),
            "generated": s.get("generated_tokens") or 0,
            "ms": s.get("generation_ms") or 0,
            "thinking_tokens": t["tokens"] if t else 0,
            "closed": t["closed"] if t else None,
            "forms": (s.get("parsed") or {}).get("forms"),
            "writer": (j.get("root") or {}).get("writer"),
            "findings": [f["kind"] for f in (j.get("check") or {}).get("findings", [])],
            "in_order": (reads or {}).get("shape", {}).get("in_order"),
            "self": selfp,
        })
    r["steps"] = steps
    complete = run.get("complete") or {}
    single = [f for f in complete.get("feedback", []) if "--single" in json.dumps(f.get("asked", ""))]
    fb = single[0] if single else (complete.get("feedback") or [{}])[-1]
    r["outcome"] = ((fb.get("outcome") or [{}])[0]).get("outcome") if fb else None
    r["writer"] = (complete.get("root") or {}).get("writer")
    r["findings"] = [f["kind"] for f in (complete.get("check") or {}).get("findings", [])]
    a = ans.get("answer", {})
    r["case"] = a.get("case")
    r["text"] = ans.get("text")
    r["verdict"] = (ans.get("scored") or {}).get("verdict")
    r["generated"] = sum(s["generated"] for s in steps)
    r["thinking_tokens"] = sum(s["thinking_tokens"] for s in steps)
    r["ms"] = sum(s["ms"] for s in steps)
    return r


def summary(rows):
    head = ["condition", "runs", "every step parsed", "calls stopped by a loop / the budget", "thinking tokens",
            "generated tokens", "wall s (generation)", "outcomes under --single", "right (with a value)", "wrong",
            "no answer", "findings of the check"]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for cond in ORDER:
        rs = [r for r in rows if r["cond"] == cond and not r.get("missing")]
        if not rs:
            continue
        calls = [s for r in rs for s in r["steps"]]
        loops = sum(s["stop"] == "loop" for s in calls)
        budget = sum(s["stop"] == "max-tokens" for s in calls)
        whole = sum(r["stopped"] is None for r in rs)
        outcomes = {}
        for r in rs:
            outcomes[r["outcome"] or "none"] = outcomes.get(r["outcome"] or "none", 0) + 1
        right = [r for r in rs if r["verdict"] == "right"]
        valued = sum(r["case"] == "lines" for r in right)
        print(f"| {cond} | {len(rs)} | {whole} | {loops} / {budget} | {sum(r['thinking_tokens'] for r in rs)} | "
              f"{sum(r['generated'] for r in rs)} | {sum(r['ms'] for r in rs) / 1000:.0f} | "
              f"{', '.join(f'{k} {v}' for k, v in sorted(outcomes.items()))} | {len(right)} ({valued}) | "
              f"{sum(r['verdict'] == 'wrong' for r in rs)} | {sum(r['verdict'] == 'no-answer' for r in rs)} | "
              f"{sum(len(r['findings']) for r in rs)} |")


def by_item(rows):
    conds = [c for c in ORDER if any(r["cond"] == c for r in rows)]
    print("| item | gold | " + " | ".join(conds) + " |")
    print("|---|---|" + "---|" * len(conds))
    cell = {(r["cond"], r["item"]): r for r in rows}
    items = []
    for r in rows:
        if r["item"] not in items:
            items.append(r["item"])
    for item in items:
        gold = next(r["gold"] for r in rows if r["item"] == item)
        out = []
        for c in conds:
            r = cell.get((c, item))
            if not r or r.get("missing"):
                out.append("")
                continue
            v = {"right": "**right**", "wrong": "wrong", "no-answer": "no answer"}.get(r["verdict"], r["verdict"])
            out.append(f"{v} ({r['case']}, {r['outcome']})")
        print(f"| {item} | {gold} | " + " | ".join(out) + " |")


def structure(rows):
    """Steps 2, 2b and 3 with thinking: the structure the thinking named against the selection the step made."""
    head = ["condition", "step", "calls", "thought in order", "forms named and made", "named, not made",
            "made, not named", "markers both / named alone / made alone", "mechanism as said"]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for cond in ORDER:
        for step in ["2", "2b", "3", "whole"]:
            ss = [s for r in rows if r["cond"] == cond and not r.get("missing") for s in r["steps"]
                  if s["step"] == step and s["self"]]
            if not ss:
                continue
            f = [s["self"].get("forms", {}) for s in ss]
            m = [s["self"].get("markers", {}) for s in ss]
            mech = [s["self"]["mechanism"] for s in ss if "mechanism" in s["self"]]
            print(f"| {cond} | {step} | {len(ss)} | {sum(bool(s['in_order']) for s in ss)} | "
                  f"{sum(x.get('both', 0) for x in f)} | {sum(len(x.get('analysis_only', [])) for x in f)} | "
                  f"{sum(len(x.get('program_only', [])) for x in f)} | "
                  f"{sum(x.get('both', 0) for x in m)} / {sum(len(x.get('analysis_only', [])) for x in m)} / "
                  f"{sum(len(x.get('program_only', [])) for x in m)} | "
                  f"{sum(not x['analysis_only'] and not x['program_only'] for x in mech)} of {len(mech)} |")


def main():
    args = sys.argv[1:]
    if "--thinking" in args:
        i = args.index("--thinking")
        cond, item, step = args[i + 1:i + 4]
        run = json.load(open(os.path.join(RUNS, cond, item, "run.json")))["run"]
        s = next(s for s in run["steps"] if s["step"] == step)
        print((s.get("thinking") or {}).get("text", ""))
        return
    rows = [read_run(c, i, g) for c, i, g in plan()]
    if "--runs" in args:
        for r in rows:
            if r.get("missing"):
                print(f"{r['cond']}\t{r['item']}\tnot run")
                continue
            print(f"{r['cond']}\t{r['item']}\t{r['verdict']}\t{r['case']}\t{r['outcome']}\tstopped {r['stopped']}\t"
                  f"generated {r['generated']} (thinking {r['thinking_tokens']})\t{r['ms'] / 1000:.0f} s\t"
                  f"{r['text']!r}")
        return
    if "--steps" in args:
        for r in rows:
            for s in r.get("steps", []):
                print(f"{r['cond']}\t{r['item']}\t{s['step']}\t{s['stop']}\tthinking {s['thinking_tokens']} "
                      f"closed {s['closed']}\tgenerated {s['generated']}\tforms {s['forms']}\twriter {s['writer']}\t"
                      f"in order {s['in_order']}\t{','.join(s['findings'])}")
        return
    summary(rows)
    print()
    by_item(rows)
    print()
    structure(rows)


if __name__ == "__main__":
    main()
