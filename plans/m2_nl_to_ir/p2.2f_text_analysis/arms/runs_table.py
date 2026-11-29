#!/usr/bin/env python3
"""S2.2f.3's runs, read off their records: `python3 runs_table.py`.

1. Each step-1 run (runs/step1/ARM/TEXT/run.json): the prompt's and the generation's tokens, how it stopped, the
   forms kept and dropped, whether step 1's program loads and its outcome at root (`--no-search`), the writer of H and
   its candidates, the contract's check's findings at step 1 by kind; and each arm's totals.
2. The model's own analysis (runs/model-amr/TEXT.json and its calls): each sentence's tokens, how it stopped, whether
   its graph reads.
3. The one shots (runs/oneshot/ARM/TEXT/run.json and answer.json): each step's tokens and stop, the complete
   program's outcome, the answer printed and its score against the gold.

Reads the records under runs/, which git ignores; standard library only.
"""

import collections
import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RUNS = os.path.join(HERE, "runs")
ARMS = ["none", "amr-text", "amr-facts", "amr-entities", "amr-ibm", "model-amr", "rules-start"]
TEXTS = ["apples", "more", "seating", "together", "youngest", "zebra"]


def outcome(judged, ask="no-search"):
    if not judged:
        return "-"
    for f in judged["feedback"]:
        if f["asked"]["ask"] == ask or f["asked"]["question"] == ask:
            o = f.get("outcome") or []
            return o[0]["outcome"] if o else "-"
    return "-"


def step1_rows():
    out = []
    for arm in ARMS:
        for t in TEXTS:
            p = os.path.join(RUNS, "step1", arm, t, "run.json")
            if not os.path.exists(p):
                continue
            r = json.load(open(p))
            s = r["steps"][0]
            j = s.get("judged")
            kinds = collections.Counter(f["kind"] for f in (j["check"]["findings"] if j else []))
            cut = s.get("cut") or {}
            out.append({
                "arm": arm, "text": t, "prompt": s.get("prompt_tokens"), "gen": s.get("generated_tokens"),
                "stop": s.get("stop") or s.get("failure") or "-",
                "forms": (s.get("parsed") or {}).get("forms"), "repeats": cut.get("repeats", 0),
                "root": outcome(j), "writer": (j or {}).get("root", {}).get("writer") or "-",
                "candidates": (j or {}).get("root", {}).get("candidates", 0),
                "findings": sum(kinds.values()), "kinds": dict(kinds),
            })
    return out


def main():
    rows = step1_rows()
    print("| arm | text | prompt tokens | generated | stop | forms (repeats dropped) | at root | H | findings |")
    print("|---|---|---:|---:|---|---|---|---|---|")
    for r in rows:
        k = ", ".join(f"`{a}` {n}" for a, n in sorted(r["kinds"].items())) or "none"
        print(f"| {r['arm']} | {r['text']} | {r['prompt']} | {r['gen']} | {r['stop']} | {r['forms']}"
              f"{' (' + str(r['repeats']) + ')' if r['repeats'] else ''} | {r['root']} | "
              f"{r['writer']} ({r['candidates']}) | {k} |")
    print("\n| arm | runs | load (not invalid) | stopped on a loop | generated tokens | findings | findings' kinds |")
    print("|---|---:|---:|---:|---:|---:|---|")
    for arm in ARMS:
        sub = [r for r in rows if r["arm"] == arm]
        if not sub:
            continue
        kinds = collections.Counter()
        for r in sub:
            kinds.update(r["kinds"])
        print(f"| {arm} | {len(sub)} | {sum(r['root'] not in ('invalid', '-') for r in sub)} | "
              f"{sum(r['stop'] == 'loop' for r in sub)} | {sum(r['gen'] or 0 for r in sub)} | "
              f"{sum(r['findings'] for r in sub)} | "
              + (", ".join(f"`{a}` {n}" for a, n in sorted(kinds.items())) or "none") + " |")

    print("\nThe model's own analysis, a call a sentence:\n")
    print("| text | sentences | graphs that read | end-of-turn | other stops | generated tokens |")
    print("|---|---:|---:|---:|---|---:|")
    for t in TEXTS:
        p = os.path.join(RUNS, "model-amr", f"{t}.calls.jsonl")
        if not os.path.exists(p):
            continue
        calls = [json.loads(line) for line in open(p)]
        a = json.load(open(os.path.join(RUNS, "model-amr", f"{t}.json")))
        parse = next(x for x in a["amr"] if x["parser"] == "model")
        err = open(os.path.join(RUNS, "model-amr", f"{t}.stderr.txt")).read()
        reads = err.count(" nodes")
        stops = collections.Counter(c["generation"]["envelope"]["generation"]["stop"] for c in calls if c.get("generation"))
        toks = sum(len(c["generation"]["envelope"]["generation"].get("tokens") or []) for c in calls if c.get("generation"))
        other = ", ".join(f"{k} {n}" for k, n in stops.items() if k != "end-of-turn") or "none"
        print(f"| {t} | {len(parse['graphs'])} | {reads} | {stops.get('end-of-turn', 0)} | {other} | {toks} |")

    shots = sorted(glob.glob(os.path.join(RUNS, "oneshot", "*", "*", "run.json")))
    if shots:
        print("\nThe one shots:\n")
        print("| arm | text | steps (generated tokens, stop) | the answer's case | printed | against the gold |")
        print("|---|---|---|---|---|---|")
        verdicts = collections.defaultdict(collections.Counter)
        cases = collections.defaultdict(collections.Counter)
        for p in shots:
            d = os.path.dirname(p)
            r = json.load(open(p))["run"]
            steps = "; ".join(
                f"{s['step']}: given" if s["template"] == "given" else
                f"{s['step']}: {s.get('generated_tokens')} {s.get('stop') or s.get('failure') or '-'}"
                for s in r["steps"])
            ans = json.load(open(os.path.join(d, "answer.json")))
            case = ans["answer"].get("case", "-")
            score = (ans.get("scored") or {}).get("verdict", "-")
            out = open(os.path.join(d, "stdout.txt")).read().strip().replace("\n", " / ").replace("|", "\\|")
            arm, t = d.split(os.sep)[-2:]
            verdicts[arm][score] += 1
            if score == "right" and not (ans.get("scored") or {}).get("gold", "").startswith("@"):
                verdicts[arm]["right, a value"] += 1
            cases[arm][case] += 1
            print(f"| {arm} | {t} | {steps} | {case} | {out[:140]} | {score} |")
        print("\n| arm | one shots | right (of which a value; the others a fixed text) | wrong | no answer | the answers' cases |")
        print("|---|---:|---|---:|---:|---|")
        for arm in ["none", "amr-ibm", "model-amr", "rules-start", "rules-step1"]:
            v = verdicts.get(arm)
            if not v:
                continue
            c = ", ".join(f"{k} {n}" for k, n in sorted(cases[arm].items()))
            n = v["right"] + v["wrong"] + v["no-answer"]
            print(f"| {arm} | {n} | {v['right']} ({v['right, a value']}) | {v['wrong']} | {v['no-answer']} | {c} |")
        arms = ["none", "amr-ibm", "model-amr", "rules-start", "rules-step1"]
        by = {}
        for p in shots:
            d = os.path.dirname(p)
            arm, t = d.split(os.sep)[-2:]
            ans = json.load(open(os.path.join(d, "answer.json")))
            by[(arm, t)] = ((ans.get("scored") or {}).get("verdict", "-"), ans["answer"].get("case", "-"),
                            (ans.get("scored") or {}).get("gold", ""))
        texts = sorted({t for _, t in by}, key=lambda t: (t not in TEXTS, t))
        print("\nEach text, each arm: the verdict against the gold, and the answer's case.\n")
        print("| text | gold | " + " | ".join(arms) + " |")
        print("|---|---|" + "---|" * len(arms))
        for t in texts:
            gold = next((g for (a, tt), (_, _, g) in by.items() if tt == t), "")
            cells = [f"{by[(a, t)][0]} ({by[(a, t)][1]})" if (a, t) in by else "-" for a in arms]
            print(f"| {t} | {gold.replace('|', ' / ')} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    sys.exit(main())
