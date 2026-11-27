#!/usr/bin/env python3
"""S2.2c.1's test inputs for EinAf's gate step, written from P2.2's records on a host that holds them and the
model's file (its vocabulary alone is read): `python3 fixtures.py [--einaf E] [--vocab GGUF] [--extra FILE...]`.

- einaf/tests/fixtures/loops/loops.jsonl: every generation P2.2 recorded with its token ids, thinking off, that the
  budget cut in a loop the stop ends (`einaf loops fixture`, the stage's rule), deduplicated by its ids, each with a
  label `from` in place of its record's path; and, with `--again`, each call of the one shot recorded slim that the
  stage made again under the stop alone (again/plan.tsv, again/out/stop.jsonl): its ids and pieces from the call made
  again, its count and its digests from the slim record of the call the budget cut, which the test holds the ids to
  the stop, the cycle repeated, to.
- einaf/tests/fixtures/loops/ended.jsonl: the recorded generations that ended by themselves and come closest to the
  rule (the most repeats of a stretch over 64 tokens or more), their ids and the digest of them.

Standard library only; it runs einaf (a build with `--features llama` or `cuda`)."""
import argparse, gzip, hashlib, json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "../../../.."))
P22 = os.path.join(ROOT, "plans/m2_nl_to_ir/p2.2_formalizer")
OUT = os.path.join(ROOT, "einaf/tests/fixtures/loops")
MODEL = "/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50"


def label(record, line):
    r = record.lstrip("./")
    parts = r.split("/")
    if r.startswith("steps/runs/"):
        return f"S2.2.4 {parts[2]} {parts[3]}, call {line}"
    if r.startswith("model_runtime/probe"):
        return f"S2.2.2 probe, line {line}"
    if r.startswith("grammars/"):
        return f"S2.2.3 {'/'.join(parts[1:-1])}, line {line}"
    return f"{r}, line {line}"


def records():
    for dp, _, fn in os.walk(P22):
        if "/report/out" in dp or "/from_text" in dp:
            continue
        for f in sorted(fn):
            if ".jsonl" in f:
                yield os.path.join(dp, f)


def read(path):
    op = gzip.open if path.endswith(".gz") else open
    with op(path, "rt") as fh:
        return fh.read()


def tokens_digest(ids):
    return "sha256:" + hashlib.sha256("".join(f"{t}\n" for t in ids).encode()).hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--einaf", default=os.path.join(ROOT, "einaf/target/release/einaf"))
    ap.add_argument("--vocab", default=MODEL)
    ap.add_argument("--again", action="store_true")
    a = ap.parse_args()
    os.makedirs(OUT, exist_ok=True)
    loops, seen = [], set()
    for path in sorted(records()):
        rel = "./" + os.path.relpath(path, P22)
        out = subprocess.run([a.einaf, "loops", "fixture", "--vocab", a.vocab, "--name", rel, "-"],
                             input=read(path), capture_output=True, text=True, check=True).stdout
        for line in out.splitlines():
            r = json.loads(line)
            if r["tokens_sha256"] in seen:
                continue
            seen.add(r["tokens_sha256"])
            r = {"from": label(r.pop("record"), r.pop("line")), **r}
            loops.append(r)
    if a.again:
        again = os.path.join(HERE, "../again")
        order = open(os.path.join(again, "out/stop.order")).read().split()
        made = open(os.path.join(again, "out/stop.jsonl")).read().splitlines()
        for l in open(os.path.join(again, "plan.tsv")):
            f = l.rstrip("\n").split("\t")
            if f[0] != "call" or not f[4].startswith("from_text/"):
                continue
            path, n = f[4].rsplit(":", 1)
            slim = json.loads(read(os.path.join(P22, path)).splitlines()[int(n) - 1])
            gen = slim["generation"]
            assert slim["digest"] == f[3] and gen["envelope"]["generation"]["stop"] == "max-tokens"
            out = subprocess.run([a.einaf, "loops", "fixture", "--vocab", a.vocab, "--name", f[1], "-"],
                                 input=made[order.index(f[1])] + "\n", capture_output=True, text=True,
                                 check=True).stdout
            r = json.loads(out)
            parts = path.split("/")
            r = {"from": f"S2.2.5 {parts[2]} {parts[3]}, call {n}, made again under the stop", **r}
            r.pop("record"); r.pop("line")
            e = gen["envelope"]["generation"]
            r.update(digest=f[3], stop="max-tokens", count=e["thinking"] + e["answer"],
                     tokens_sha256=e["tokens_sha256"],
                     answer_sha256="sha256:" + hashlib.sha256(gen["answer"].encode()).hexdigest())
            if r["tokens_sha256"] in seen:
                continue
            seen.add(r["tokens_sha256"])
            loops.append(r)
    with open(os.path.join(OUT, "loops.jsonl"), "w") as f:
        for r in loops:
            f.write(json.dumps(r, separators=(",", ":")) + "\n")
    # The ended generations closest to the rule.
    ended = []
    for path in sorted(records()):
        rel = "./" + os.path.relpath(path, P22)
        for i, line in enumerate(read(path).splitlines(), 1):
            if not line.strip():
                continue
            v = json.loads(line)
            c = v.get("recorded", v)
            g = (c or {}).get("generation") or {}
            gen = (g.get("envelope") or {}).get("generation") or {}
            ids = gen.get("tokens") or []
            if gen.get("stop") != "end-of-turn" or not ids:
                continue
            best = 0.0
            for p in range(1, min(2048, len(ids) - 1) + 1):
                run = 0
                for j in range(p, len(ids)):
                    run = run + 1 if ids[j] == ids[j - p] else 0
                    if run + p >= 64:
                        best = max(best, (run + p) / p)
            ended.append((best, label(rel, i), c["digest"], ids))
    ended.sort(key=lambda e: -e[0])
    seen_ids = set()
    with open(os.path.join(OUT, "ended.jsonl"), "w") as f:
        n = 0
        for best, frm, digest, ids in ended:
            d = tokens_digest(ids)
            if d in seen_ids:
                continue
            seen_ids.add(d)
            f.write(json.dumps({"from": frm, "repeats": round(best, 3), "digest": digest, "stop": "end-of-turn",
                                "count": len(ids), "tokens_sha256": d, "ids": ids}, separators=(",", ":")) + "\n")
            n += 1
            if n == 5:
                break
    print(f"{len(loops)} loops, {n} ended", file=sys.stderr)


if __name__ == "__main__":
    main()
