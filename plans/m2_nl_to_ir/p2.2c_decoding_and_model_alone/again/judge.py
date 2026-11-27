#!/usr/bin/env python3
"""Each row of plan.tsv judged under each condition its call ran under, and under `budget`, the generation P2.2
recorded: its run's record answered in order (`--replay-in-order`) up to the call, the call's generation in its place
and nothing after it, through `einaf steps run` (S2.2.4's rows, `--cut end`, its reading) or `einaf from-text` (S2.2.5's,
`--cut keep-forms`, `--module-dir` where its run had one), on today's code; the run stops at the call's next request,
which the record no longer answers. Writes out/judged/CONDITION/ROW/ (the in-order record, the run's record, its
stdout and stderr). `python3 judge.py [--einaf E] [--only CONDITION]`: no model, the gate's build by default."""
import argparse, gzip, json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "../../../.."))
P22 = os.path.join(ROOT, "plans/m2_nl_to_ir/p2.2_formalizer")
OUT = os.path.join(HERE, "out")


def plan():
    calls, rows = {}, []
    for l in open(os.path.join(HERE, "plan.tsv")):
        f = l.rstrip("\n").split("\t")
        if f[0] == "call":
            calls[f[1]] = dict(call=f[1], step=f[2], digest=f[3], source=f[4], conditions=f[5].split())
        elif f[0] == "row":
            rows.append(dict(row=f[1], call=f[2], stage=f[3], command=f[4], record=f[5], text=f[6], line=f[7],
                             gold=f[8], flags=f[9].split() if len(f) > 9 else []))
    return calls, rows


def lines(path):
    op = gzip.open if path.endswith(".gz") else open
    with op(path, "rt") as fh:
        return [l.rstrip("\n") for l in fh if l.strip()]


def again(condition, call):
    order = open(os.path.join(OUT, f"{condition}.order")).read().split()
    return lines(os.path.join(OUT, f"{condition}.jsonl"))[order.index(call)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--einaf", default=os.path.join(ROOT, "einaf/target/gate/einaf"))
    ap.add_argument("--only")
    a = ap.parse_args()
    calls, rows = plan()
    for r in rows:
        c = calls[r["call"]]
        record = lines(os.path.join(P22, r["record"]))
        at = next(i for i, l in enumerate(record) if json.loads(l).get("digest") == c["digest"])
        for cond in ["budget"] + c["conditions"]:
            if a.only and cond != a.only:
                continue
            if cond != "budget" and not os.path.exists(os.path.join(OUT, f"{cond}.jsonl")):
                continue
            d = os.path.join(OUT, "judged", cond, r["row"])
            os.makedirs(d, exist_ok=True)
            made = record[at] if cond == "budget" else again(cond, r["call"])
            with open(os.path.join(d, "in-order.jsonl"), "w") as f:
                f.write("\n".join(record[:at] + [made]) + "\n")
            text = os.path.join(P22, "steps/texts", r["text"] + ".txt")
            common = ["--id", r["text"], "--answer-line", r["line"], "--replay-in-order", os.path.join(d, "in-order.jsonl")]
            if r["command"] == "steps":
                cmd = [a.einaf, "steps", "run", text, "--out", d] + common + r["flags"]
            else:
                cmd = [a.einaf, "from-text", text, "--record", d, "--gold-answer", r["gold"]] + common + r["flags"]
            p = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
            open(os.path.join(d, "stdout.txt"), "w").write(p.stdout)
            open(os.path.join(d, "stderr.txt"), "w").write(p.stderr)
            print(f"{cond:10} {r['row']} {r['call']} exit {p.returncode}", file=sys.stderr)


if __name__ == "__main__":
    main()
