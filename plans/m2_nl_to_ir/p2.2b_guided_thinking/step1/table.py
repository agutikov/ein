#!/usr/bin/env python3
"""S2.2b.2's tables, read off the records under runs/ (this host's) with no model: `python3 table.py`.

For each run of plan.tsv: how it stopped, where a loop began and its period, the thinking's tokens and whether it
closed (by the model or the budget), the generated tokens and the wall time; whether the thinking solved (solved.tsv's
pattern over the thinking, the text's own sentences taken out); the analysis's shape and how it holds to its own step
1 (`einaf thinking read`); for the contract's six texts, the analysis against the hand's and step 1 against the hand's
step 1 (statements by `:source`, facts with names folded); and step 1 itself: parsed, loaded, root's judgement, the
contract's check. Prints the tables of the stage's report; `--runs` a line a run; `--json FILE` every run's reading;
`--sample` the twelve runs read by hand (plan.tsv's rule); `--thinking COND ITEM` one run's thinking.
Standard library only.
"""

import json
import os
import random
import re
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
RUNS = os.path.join(HERE, "runs")
EINAF = os.environ.get("EINAF", os.path.join(ROOT, "einaf", "target", "release", "einaf"))
CONTRACT = ["zebra", "youngest", "seating", "apples", "together", "more"]
ORDER = ["off", "alone", "instructed", "scaffolded", "held", "budget-alone", "budget-scaffolded", "held-guide2"]


def plan():
    rows = []
    for line in open(os.path.join(HERE, "plan.tsv")):
        if line.startswith("#") or not line.strip():
            continue
        cond, item, answer_line, flags = line.rstrip("\n").split("\t")
        rows.append((cond, item, answer_line, flags))
    return rows


def solved_patterns():
    out = {}
    for line in open(os.path.join(HERE, "solved.tsv")):
        if line.startswith("#") or line.startswith("item\t"):
            continue
        item, gold, pattern = line.rstrip("\n").split("\t")
        out[item] = (gold, None if pattern == "-" else re.compile(pattern, re.I))
    return out


def text_of(item):
    p = os.path.join(ROOT, "einaf", "contract", item, "text.txt")
    if not os.path.exists(p):
        p = os.path.join(ROOT, "plans", "m2_nl_to_ir", "p2.2_formalizer", "steps", "texts", item + ".txt")
    return open(p).read()


def sentences(text):
    return [s.strip() for s in re.split(r"(?<=[.?!])\s+", text.strip()) if s.strip()]


def by_hand():
    """solved_by_hand.tsv: (condition, item) to the verdict read by hand, `yes` or `no`."""
    out = {}
    for line in open(os.path.join(HERE, "solved_by_hand.tsv")):
        if line.startswith("#") or not line.strip():
            continue
        reading, cond, item, pattern, hand, why = line.rstrip("\n").split("\t")
        out[(cond, item)] = hand == "yes"
    return out


def solved(item, thinking, patterns):
    gold, pat = patterns[item]
    if pat is None or not thinking.strip():
        return None
    t = thinking
    for s in sentences(text_of(item)):
        t = t.replace(s, " ")
    t = re.sub(r"\bsteps? [123](( and| or|,) [123])*\b", " ", t, flags=re.I)
    t = re.sub(r"\{\?\w+\}", " ", t)
    m = pat.search(t)
    return m.group(0) if m else False


def cycle_of(run_dir):
    p = os.path.join(run_dir, "calls.jsonl")
    if not os.path.exists(p):
        return None
    for line in open(p):
        rec = json.loads(line)
        g = rec.get("generation") or (rec.get("recorded") or {}).get("generation")
        if g:
            return g["envelope"]["generation"].get("cycle")
    return None


def thinking_read(run_dir, item):
    args = [EINAF, "thinking", "read", run_dir]
    if item in CONTRACT:
        args += ["--hand", os.path.join(ROOT, "einaf", "contract", item)]
    out = subprocess.run(args, capture_output=True, text=True).stdout
    lines = [json.loads(l) for l in out.splitlines() if l.strip()]
    return lines[0] if lines else None


def parts_of(reading, key):
    return {p["part"]: p for p in (reading or {}).get(key, [])}


HAND = by_hand()


def read_run(cond, item, patterns):
    d = os.path.join(RUNS, cond, item)
    r = {"cond": cond, "item": item, "dir": d}
    p = os.path.join(d, "run.json")
    if not os.path.exists(p):
        r["missing"] = True
        return r
    run = json.load(open(p))
    s = run["steps"][0]
    r["stop"] = s.get("stop")
    r["failure"] = s.get("failure")
    r["generated"] = s.get("generated_tokens") or 0
    r["prompt"] = s.get("prompt_tokens") or 0
    r["ms"] = s.get("generation_ms") or 0
    t = s.get("thinking")
    r["thinking_tokens"] = t["tokens"] if t else 0
    r["closed"] = t["closed"] if t else None
    r["closed_at"] = t.get("closed_at") if t else None
    r["thinking"] = t["text"] if t else ""
    r["cycle"] = cycle_of(d)
    parsed = s.get("parsed") or {}
    r["forms"] = parsed.get("forms")
    r["parses"] = bool(parsed.get("forms")) and bool((s.get("output") or "").strip())
    j = s.get("judged")
    if j:
        fb = j["feedback"][0]
        r["outcome"] = (fb.get("outcome") or [{}])[0].get("outcome")
        r["findings"] = [f["kind"] for f in j["check"]["findings"]]
        r["writer"] = j["root"]["writer"]
    else:
        r["outcome"] = None
        r["findings"] = []
    r["solved"] = solved(item, r["thinking"], patterns) if t else None
    # By hand: every run the pattern says solved was read (solved_by_hand.tsv), and the sample of the
    # others found none the pattern missed.
    r["solved_hand"] = None if r["solved"] is None else (HAND.get((cond, item), False) if r["solved"] else False)
    reading = thinking_read(d, item) if t else None
    r["reading"] = reading
    if reading:
        r["shape"] = reading["shape"]
        selfp = parts_of(reading, "self")
        r["self_parts"] = selfp
        r["hand_analysis"] = parts_of(reading, "hand_analysis")
        r["hand_step"] = parts_of(reading, "hand_step")
    # Step 1 against the hand's for every run of a contract text, thinking or not.
    if item in CONTRACT and r["parses"]:
        hand = os.path.join(ROOT, "einaf", "contract", item, "step1.ein")
        r["vs_hand"] = vs_hand(os.path.join(d, "step1.out.ein"), hand)
    return r


def vs_hand(mine, hand):
    """Step 1 against the hand's step 1, names folded: the statements' sources and the facts both hold."""
    out = subprocess.run([EINAF, "thinking", "programs", mine, hand], capture_output=True, text=True).stdout
    try:
        return {p["part"]: p for p in json.loads(out)}
    except ValueError:
        return None


def fmt_tokens(n):
    return f"{n / 1000:.1f}k" if n >= 1000 else str(n)


def summary(rows):
    by = {}
    for r in rows:
        by.setdefault(r["cond"], []).append(r)
    head = ["condition", "runs", "ended / loop / budget", "thinking closed", "thinking tokens (median; max)",
            "generated tokens", "wall s", "solved: the pattern; by hand (of readable)", "step 1 parses", "loads", "findings",
            "in order", "six texts: facts as the hand's", "six texts: sentences as the hand's"]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    for cond in [c for c in ORDER if c in by] + sorted(set(by) - set(ORDER)):
        rs = [r for r in by[cond] if not r.get("missing")]
        if not rs:
            continue
        ended = sum(r["stop"] == "end-of-turn" for r in rs)
        loop = sum(r["stop"] == "loop" for r in rs)
        budget = sum(r["stop"] == "max-tokens" for r in rs)
        thinking = [r["thinking_tokens"] for r in rs]
        closed = sum(bool(r["closed"]) for r in rs if r["closed"] is not None)
        think_cell = "-" if cond == "off" else f"{statistics.median(thinking):.0f}; {max(thinking)}"
        closed_cell = "-" if cond == "off" else f"{closed} of {len(rs)}"
        readable = [r for r in rs if r["solved"] is not None]
        solved_n = sum(bool(r["solved"]) for r in readable)
        hand = sum(bool(r["solved_hand"]) for r in readable)
        solved_cell = "-" if cond == "off" else f"{solved_n}; {hand} (of {len(readable)})"
        parses = sum(r["parses"] for r in rs)
        loads = sum(r["outcome"] not in (None, "invalid") for r in rs)
        findings = sum(len(r["findings"]) for r in rs)
        shaped = [r for r in rs if r.get("shape")]
        in_order = "-" if cond in ("off", "alone", "budget-alone") else \
            f"{sum(r['shape']['in_order'] for r in shaped)} of {len(rs)}"
        six = [r for r in rs if r["item"] in CONTRACT]
        facts_both = sum((r.get("vs_hand") or {}).get("facts", {}).get("both", 0) for r in six)
        facts_hand = sum(len_hand(r["item"], "facts") for r in six)
        src_both = sum((r.get("vs_hand") or {}).get("states", {}).get("both", 0)
                       + (r.get("vs_hand") or {}).get("denies", {}).get("both", 0) for r in six)
        src_hand = sum(len_hand(r["item"], "states") + len_hand(r["item"], "denies") for r in six)
        wall = sum(r["ms"] for r in rs) / 1000
        print(f"| {cond} | {len(rs)} | {ended} / {loop} / {budget} | {closed_cell} | {think_cell} | "
              f"{sum(r['generated'] for r in rs)} | {wall:.0f} | {solved_cell} | {parses} | {loads} | {findings} | "
              f"{in_order} | {facts_both} of {facts_hand} | {src_both} of {src_hand} |")


_HAND = {}


def len_hand(item, part):
    """How many of `part` the hand's step 1 holds: its comparison with itself."""
    if item not in _HAND:
        hand = os.path.join(ROOT, "einaf", "contract", item, "step1.ein")
        _HAND[item] = vs_hand(hand, hand) or {}
    p = _HAND[item].get(part)
    return p["both"] if p else 0


def by_item(rows):
    conds = [c for c in ORDER if any(r["cond"] == c for r in rows)]
    conds += sorted({r["cond"] for r in rows} - set(conds))
    print("| item | " + " | ".join(conds) + " |")
    print("|---|" + "---|" * len(conds))
    items = []
    for r in rows:
        if r["item"] not in items:
            items.append(r["item"])
    cell = {(r["cond"], r["item"]): r for r in rows}
    for item in items:
        out = []
        for c in conds:
            r = cell.get((c, item))
            if not r or r.get("missing"):
                out.append("")
                continue
            stop = {"end-of-turn": "E", "loop": "L", "max-tokens": "B"}.get(r["stop"], r["stop"] or "F")
            bits = [stop]
            if c != "off":
                bits.append(fmt_tokens(r["thinking_tokens"]) + ("c" if r["closed"] else ""))
                bits.append("S" if r["solved_hand"] else "")
            bits.append({None: "-", "invalid": "inv"}.get(r["outcome"], "ok"))
            out.append(" ".join(b for b in bits if b))
        print(f"| {item} | " + " | ".join(out) + " |")


PARTS = ["states", "denies", "things", "memberships", "relations", "numbers", "goal"]


def agreement(rows):
    """The analysis held to its own step 1, and to the hand's analysis (the six texts): each part, both / the
    analysis alone / the other alone, summed over the runs whose thinking was read (and, against its own step 1,
    whose step 1 parsed)."""
    print("| condition | against | runs | " + " | ".join(PARTS) + " |")
    print("|---|---|---:|" + "---|" * len(PARTS))
    for cond in [c for c in ORDER if c not in ("off",)]:
        for key, label, parts in [("self_parts", "its own step 1", PARTS),
                                  ("hand_analysis", "the hand's analysis", PARTS)]:
            rs = [r for r in rows if r["cond"] == cond and r.get(key) and (key != "self_parts" or r["parses"])]
            if not rs:
                continue
            cells = []
            for part in parts:
                ps = [r[key].get("things" if part == "things" and key == "hand_analysis" else part) for r in rs]
                ps = [x for x in ps if x]
                cells.append(f"{sum(x['both'] for x in ps)} / {sum(len(x['analysis_only']) for x in ps)} / "
                             f"{sum(len(x['program_only']) for x in ps)}")
            print(f"| {cond} | {label} | {len(rs)} | " + " | ".join(cells) + " |")


def sample(rows):
    pool = [r for r in rows if r["cond"] != "off" and not r.get("missing") and r["thinking"].strip()]
    return random.Random(1).sample(pool, min(12, len(pool)))


def main():
    patterns = solved_patterns()
    rows = [read_run(c, i, patterns) for c, i, _, _ in plan()]
    for extra in sorted(os.listdir(RUNS)) if os.path.isdir(RUNS) else []:
        if extra in ORDER or not os.path.isdir(os.path.join(RUNS, extra)) or extra == "llama":
            continue
        for item in sorted(os.listdir(os.path.join(RUNS, extra))):
            rows.append(read_run(extra, item, patterns))
    args = sys.argv[1:]
    if "--json" in args:
        path = args[args.index("--json") + 1]
        json.dump([{k: v for k, v in r.items() if k != "reading"} for r in rows], open(path, "w"), indent=1)
    if "--thinking" in args:
        i = args.index("--thinking")
        cond, item = args[i + 1], args[i + 2]
        r = next(r for r in rows if r["cond"] == cond and r["item"] == item)
        print(r["thinking"])
        return
    if "--sample" in args:
        for r in sample(rows):
            print(f"{r['cond']}\t{r['item']}\tsolved by the pattern: {r['solved']!r}")
        return
    if "--runs" in args:
        for r in rows:
            if r.get("missing"):
                print(f"{r['cond']}\t{r['item']}\tnot run")
                continue
            cyc = r["cycle"]
            print(f"{r['cond']}\t{r['item']}\t{r['stop']}\tthinking {r['thinking_tokens']} closed {r['closed']} "
                  f"at {r['closed_at']}\tgenerated {r['generated']}\t{r['ms'] / 1000:.1f} s\t"
                  f"cycle {cyc and (cyc['began_at'], cyc['period'])}\tsolved {r['solved']!r} by hand {r['solved_hand']}\t"
                  f"forms {r['forms']}\t{r['outcome']}\t{','.join(r['findings'])}")
        return
    summary(rows)
    print()
    by_item(rows)
    print()
    agreement(rows)


if __name__ == "__main__":
    main()
