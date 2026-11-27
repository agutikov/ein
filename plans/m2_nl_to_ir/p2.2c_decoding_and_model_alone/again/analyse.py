#!/usr/bin/env python3
"""The tables of the calls that looped, run again (S2.2c.1's T2.2c.1.5): `python3 analyse.py > tables.md`, after
run.sh and judge.py. A row a judgement of plan.tsv and a condition (`budget` is the generation P2.2 recorded): the
generation (its tokens, its stop, the cycle the stop found, its time, the tokens whose first choice the grammar
refused), what it wrote (a program, the same loop, another loop, nothing), and the step as its stage read it and judged
it at root on today's code (judge.py's run). Standard library only."""
import gzip, hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
P22 = os.path.abspath(os.path.join(HERE, "../../p2.2_formalizer"))
OUT = os.path.join(HERE, "out")
sys.path.insert(0, os.path.join(HERE, "../loops"))
from analyse import cycle_text, what  # noqa: E402  the stage's reading of what a cycle repeats

CONDITIONS = ["budget", "stop", "stop-bound", "stop-dry"]


def lines(path):
    op = gzip.open if path.endswith(".gz") else open
    with op(path, "rt") as fh:
        return [l for l in fh if l.strip()]


def plan():
    calls, rows = {}, []
    for l in open(os.path.join(HERE, "plan.tsv")):
        f = l.rstrip("\n").split("\t")
        if f[0] == "call":
            calls[f[1]] = dict(call=f[1], step=f[2], digest=f[3], source=f[4], conditions=f[5].split())
        elif f[0] == "row":
            rows.append(dict(row=f[1], call=f[2], stage=f[3], command=f[4], record=f[5], text=f[6]))
    return calls, rows


def generation(cond, call, calls):
    c = calls[call]
    if cond == "budget":
        path, n = c["source"].rsplit(":", 1)
        v = json.loads(lines(os.path.join(P22, path))[int(n) - 1])
        return v.get("recorded", v)["generation"]
    order = open(os.path.join(OUT, f"{cond}.order")).read().split()
    return json.loads(lines(os.path.join(OUT, f"{cond}.jsonl"))[order.index(call)])["generation"]


def judged(cond, row, step):
    p = os.path.join(OUT, "judged", cond, row, "run.json")
    if not os.path.exists(p):
        return None, None
    r = json.load(open(p))
    run = r.get("run", r)
    s = next((s for s in run["steps"] if s["step"] == step), None)
    return run, s


def main():
    calls, rows = plan()
    print("# The calls that looped, run again\n")
    print("Written by `again/analyse.py` from `again/out/` (run.sh's records, judge.py's runs). A row a call and a")
    print("condition; `budget` is the generation P2.2 recorded. **tokens**, **stop**, **cycle** (where the tail the stop")
    print("ended began, and its period), **s** (the generation's wall time), **refused** (the tokens whose first choice the")
    print("grammar refused, `chosen_again`); **wrote**: *a program* (its turn ended, forms written), *the same loop* (the")
    print("stop found the budget's cycle), *another loop*, *nothing* (no form), *the budget* (no stop); **repeats**: what")
    print("the cycle is made of. **The step as its stage read it**: S2.2.4's rows by `einaf steps run --cut end`, its")
    print("output as it stands; S2.2.5's by `einaf from-text --cut keep-forms`, the forms before a cut; then the forms")
    print("parsed or kept, and the step's program at root (`--no-search`), the writer of H and the check's findings, on")
    print("today's code, the run's earlier calls replayed in order.\n")
    print("| row | call | step | condition | tokens | stop | cycle | s | refused | wrote | repeats | the step as read | at root | H | findings |")
    print("|---|---|---|---|---:|---|---|---:|---:|---|---|---|---|---|---:|")
    summary = {}
    for r in rows:
        c = calls[r["call"]]
        budget = generation("budget", r["call"], calls)
        for cond in CONDITIONS:
            if cond != "budget" and cond not in c["conditions"]:
                continue
            if cond != "budget" and not os.path.exists(os.path.join(OUT, f"{cond}.jsonl")):
                continue
            g = generation(cond, r["call"], calls)
            e = g["envelope"]
            gen = e["generation"]
            count = len(gen["tokens"]) if gen.get("tokens") else gen["thinking"] + gen["answer"]
            cyc = gen.get("cycle")
            run, s = judged(cond, r["row"], c["step"])
            parsed = (s or {}).get("parsed") or {}
            forms = parsed.get("forms")
            if gen["stop"] == "loop":
                text = g.get("answer", "")
                wrote = "the same loop" if rebuilt(gen, budget) == budget_digest(budget) else "another loop"
                rep = what(text, cycle_text(text), False)
            elif gen["stop"] == "max-tokens":
                wrote, rep = "the budget", ""
                if cond == "budget":
                    rep = what(g.get("answer", ""), cycle_text(g.get("answer", "")), False)
            else:
                wrote = "a program" if forms else "nothing"
                rep = ""
            if s is None:
                read = "not reached"
            elif forms is None:
                msg = (parsed.get("findings") or [{}])[0].get("message", "")
                read = "does not parse" + (f": {msg.splitlines()[0][:40]}" if msg else "")
            else:
                cut = s.get("cut")
                read = f"{forms} forms" + (f", {cut['kept']} kept, {cut['repeats']} repeats dropped" if cut else "")
            j = (s or {}).get("judged")
            root = h = fnd = ""
            if j:
                o = (j["feedback"][0].get("outcome") or [{}])[0].get("outcome", "")
                root, h, fnd = o, f"{j['root']['writer']} ({j['root']['candidates']})", len(j["check"]["findings"])
            cycle = f"{cyc['period']} from {cyc['began_at']}" if cyc else ""
            refused = (e.get("grammar") or {}).get("chosen_again")
            print(f"| {r['row']} | {r['call']} | {c['step']} | {cond} | {count} | {gen['stop']} | {cycle} | "
                  f"{gen['generation_ms'] / 1e3:.1f} | {'' if refused is None else refused} | {wrote} | {rep} | {read} | "
                  f"{root} | {h} | {fnd} |")
            summary.setdefault(cond, []).append((r["call"], wrote, gen["generation_ms"], count))
    print("\n## By condition\n")
    print("A row a judgement (a call judged under S2.2.4's reading and S2.2.5's counts twice); the tokens and the time")
    print("are the calls', each call once.\n")
    print("| condition | rows | a program | the same loop | another loop | nothing | the budget | calls | tokens | generation |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|")
    for cond in CONDITIONS:
        if cond not in summary:
            continue
        rs = summary[cond]
        k = lambda w: sum(1 for _, x, _, _ in rs if x == w)
        once = {c: (ms, t) for c, _, ms, t in rs}
        print(f"| {cond} | {len(rs)} | {k('a program')} | {k('the same loop')} | {k('another loop')} | {k('nothing')} | "
              f"{k('the budget')} | {len(once)} | {sum(t for _, t in once.values())} | "
              f"{sum(ms for ms, _ in once.values()) / 1e3:.0f} s |")


def tokens_digest(ids):
    return "sha256:" + hashlib.sha256("".join(f"{t}\n" for t in ids).encode()).hexdigest()


def budget_digest(g):
    gen = g["envelope"]["generation"]
    return gen.get("tokens_sha256") or tokens_digest(gen["tokens"])


def rebuilt(gen, budget):
    """The ids of a generation the stop ended, its cycle repeated to the budget's count: the budget's generation,
    token for token, where the call made again is the call recorded up to its stop and the loop is the same."""
    b = budget["envelope"]["generation"]
    count = len(b["tokens"]) if b.get("tokens") else b["thinking"] + b["answer"]
    ids, c = gen["tokens"], gen["cycle"]
    out = ids[:c["began_at"]] + [ids[c["began_at"] + (i - c["began_at"]) % c["period"]] for i in range(c["began_at"], count)]
    return tokens_digest(out)


def bound_section():
    """bound.sh's reading of the recorded calls through their grammars bounded, with no model."""
    path = os.path.join(OUT, "bound.jsonl")
    if not os.path.exists(path):
        return
    rows = [json.loads(l) for l in open(path)]
    n = rows[0]["comment_lines"] if rows else 3
    order = open(os.path.join(OUT, "stop.order")).read().split()
    print(f"\n## The bound with no model\n")
    print(f"`again/bound.sh`: each call read token by token through its step's grammar bounded to {n} comment lines in a")
    print("row, by llama.cpp's grammar sampler with the model's vocabulary; *refused at* is the first token it would have")
    print("refused, and the byte of the text its piece begins at. The grammar as recorded refuses none of them.\n")
    print("| call | stop | tokens | refused at |")
    print("|---|---|---:|---|")
    for r in rows:
        if r["stop"] == "end-of-turn" and not r["refused"]:
            continue
        name = r["record"].replace("steps/runs/steps/", "S2.2.4 ").replace("/calls.jsonl.gz", "")
        name = (f"{name}, call {r['line']}" if r["record"] != "stop.jsonl"
                else f"{order[r['line'] - 1]}, made again under the stop")
        ref = f"token {r['refused'][0]}, byte {r['refused'][1]}" if r["refused"] else "none"
        print(f"| {name} | {r['stop']} | {r['tokens']} | {ref} |")
    eot = [r for r in rows if r["stop"] == "end-of-turn"]
    print(f"\nOf the {len(eot)} calls of S2.2.4's steps that ended by themselves, the bound refuses "
          f"{sum(1 for r in eot if r['refused'])} (the rows above that ended their turn); "
          f"{sum(1 for r in rows if r['refused_unbounded'])} are refused by the grammar as recorded.")


if __name__ == "__main__":
    main()
    bound_section()
