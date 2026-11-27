#!/usr/bin/env python3
"""S2.2c.1's tables of the stop on a loop over P2.2's records: `python3 analyse.py out/scan.jsonl > tables.md`.

Reads `einaf loops scan`'s lines (scan.sh) beside the records they name, and, for every generation recorded with its
ids, counts again with numpy, independently of EinAf's detector: where the same rule would fire, and the tail the
budget cut (its shortest period whose stretch to the last token is longest, where it began, how many times it stands).
A generation the budget cut **in a loop** is one whose tail is a cycle eight times over or more across 512 tokens or
more: a criterion of the tables, stricter than the rule. Needs numpy."""
import collections, gzip, hashlib, json, os, sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
P22 = os.path.abspath(os.path.join(HERE, "../../p2.2_formalizer"))
RULE = dict(repeats=4, min_tokens=64, max_period=2048)


def runs_of(t, pmax):
    out = {}
    for p in range(1, min(pmax, len(t) - 1) + 1):
        eq = t[p:] == t[:-p]
        idx = np.arange(len(eq))
        last = np.maximum.accumulate(np.where(~eq, idx, -1))
        run = idx - last
        run[~eq] = 0
        out[p] = run
    return out


def fire(runs):
    best = None
    for p, run in runs.items():
        need = max((RULE["repeats"] - 1) * p, RULE["min_tokens"] - p, 1)
        hit = np.nonzero(run >= need)[0]
        if len(hit):
            n = int(hit[0]) + p + 1
            if best is None or n < best[0]:
                best = (n, n - (int(run[hit[0]]) + p), p)
    return best


def tail(runs, n):
    best = None
    for p, run in runs.items():
        if len(run) and run[-1] >= p and (best is None or run[-1] + p > best[1]):
            best = (p, int(run[-1]) + p)
    return None if best is None else dict(period=best[0], began_at=n - best[1], repeats=best[1] / best[0])


def closest(runs):
    """The most a stretch of 64 tokens or more repeats its first period."""
    best = 0.0
    for p, run in runs.items():
        m = int(run.max()) if len(run) else 0
        if m + p >= 64 and m >= 1:
            best = max(best, (m + p) / p)
    return best


def read(path):
    op = gzip.open if path.endswith(".gz") else open
    with op(os.path.join(P22, path), "rt") as fh:
        return [l for l in fh if l.strip()]


def label(record, line):
    r = record.lstrip("./")
    parts = r.split("/")
    if r.startswith("steps/runs/"):
        return f"S2.2.4 {parts[2]} {parts[3]}, call {line}"
    if r.startswith("from_text/runs/"):
        return f"S2.2.5 {parts[2]} {parts[3]}, call {line}"
    if r.startswith("model_runtime/probe"):
        return f"S2.2.2 probe, line {line}"
    if r.startswith("model_runtime/"):
        return f"S2.2.2 {'/'.join(parts[1:-1]) or parts[1]}, line {line}"
    return f"S2.2.3 {'/'.join(parts[1:-1])}, line {line}"


def cycle_text(text):
    """The repeated text at the end of a generated text, by characters: its shortest period over the last stretch."""
    t = text.rstrip("\n")[-20000:] if text.strip() else text[-20000:]
    for q in range(1, min(8000, len(t) // 3)):
        if t[-2 * q:-q] == t[-q:] and t[-3 * q:-2 * q] == t[-2 * q:-q]:
            return t[-q:]
    return ""


def what(text, cycle, thinking):
    """What a cycle repeats: thinking; whole lines that are all comments; or, by the paren depth of the text (strings
    and comments skipped) over its last two cycles, whole forms where the depth comes back to the top, or the inside
    of a form where it never does."""
    if thinking:
        return "thinking"
    whole = (cycle + cycle).split("\n")[1:-1]
    lines = [l.strip() for l in whole if l.strip()]
    if lines and all(l.startswith(";") for l in lines):
        return "comment lines"
    depth, depths, i = 0, [], 0
    while i < len(text):
        ch = text[i]
        if ch == ";":
            while i < len(text) and text[i] != "\n":
                depths.append(depth); i += 1
            continue
        if ch == '"':
            depths.append(depth); i += 1
            while i < len(text) and text[i] != '"':
                depths.append(depth); i += 2 if text[i] == "\\" else 1
        elif ch == "(":
            depth += 1
        elif ch == ")" and depth > 0:
            depth -= 1
        depths.append(depth); i += 1
    last = depths[-2 * max(len(cycle), 1):]
    return "whole forms" if last and min(last) == 0 else "inside a form"


def main():
    scan = [json.loads(l) for l in open(sys.argv[1])]
    cache, agree, compared = {}, 0, 0
    rows, seen = [], set()
    for s in scan:
        rec = s["record"]
        if rec not in cache:
            cache[rec] = read(rec)
        v = json.loads(cache[rec][s["line"] - 1])
        c = v.get("recorded", v)
        g = c["generation"]
        gen = g["envelope"]["generation"]
        ids = gen.get("tokens") or []
        req = c.get("request") or {}
        key = gen.get("tokens_sha256") or "sha256:" + hashlib.sha256("".join(f"{t}\n" for t in ids).encode()).hexdigest()
        rust = s["fired"] and (s["fired"]["at"], s["fired"]["began_at"], s["fired"]["period"])
        row = dict(scan=s, label=label(rec, s["line"]), stop=gen["stop"], count=s["tokens"], ids=bool(ids),
                   thinking=bool(req.get("thinking", gen.get("thinking", 0) > 0)),
                   grammar=req.get("grammar") is not None if req else None,
                   chosen_again=(g["envelope"].get("grammar") or {}).get("chosen_again"), rust=rust, key=key)
        if ids:
            runs = runs_of(np.array(ids, dtype=np.int64), RULE["max_period"])
            mine = fire(runs)
            compared += 1
            agree += (mine or None) == (rust or None)
            row.update(numpy=mine, tail=tail(runs, len(ids)), closest=closest(runs))
            if gen["stop"] == "max-tokens":
                text = (g.get("thinking", "") + g.get("answer", "")) if row["thinking"] else g.get("answer", "")
                row["cycle"] = cycle_text(text)
                row["text"] = text
        rows.append(row)

    def in_loop(r):
        t = r.get("tail")
        return t is not None and t["repeats"] >= 8 and r["count"] - t["began_at"] >= 512

    # One row a generation: the one whose record keeps its ids, the others named beside it.
    groups = collections.OrderedDict()
    for r in rows:
        groups.setdefault(r["key"], []).append(r)
    uniq = []
    for rs in groups.values():
        rs.sort(key=lambda r: not r["ids"])
        rs[0]["also"] = [r["label"] for r in rs[1:] if r["label"] != rs[0]["label"]]
        uniq.append(rs[0])
    by = collections.Counter((r["stop"], r["ids"]) for r in uniq)
    print("# The stop on a loop over P2.2's records\n")
    print("Written by `loops/analyse.py` from `einaf loops scan`'s lines (`loops/scan.sh`), on the records under")
    print("`plans/m2_nl_to_ir/p2.2_formalizer/`; the rule is `LoopStop::STAGE`, a cycle four times over, over 64 tokens or")
    print("more, of 2 048 tokens at most. A generation recorded twice (a replay, a record of the same call) is counted once.\n")
    print(f"- **{len(scan)} generations** in the records, **{len(uniq)} distinct**: " + ", ".join(
        f"{n} {stop}{'' if ids else ' with no ids (slim)'}" for (stop, ids), n in sorted(by.items())) + ".")
    print(f"- **EinAf's detector and numpy's count agree** on {agree} of the {compared} generations recorded with their ids"
          " (the token it fires at, where the cycle began, its period, or that it never fires).")
    ended = [r for r in uniq if r["stop"] == "end-of-turn" and r["ids"]]
    print(f"- **It ends none of the {len(ended)} that ended by themselves** "
          f"({sum(1 for r in ended if r['rust'])} fired). The closest repeats a stretch of 64 tokens or more "
          f"{max(r['closest'] for r in ended):.2f} times; the rule asks for 4.")
    loops = [r for r in uniq if r["stop"] == "max-tokens" and r["ids"] and in_loop(r)]
    stopped = [r for r in loops if r["rust"]]
    print(f"- **It ends every one of the {len(loops)} the budget cut in a loop** ({len(stopped)} fired): a tail that is "
          "one cycle eight times over or more, across 512 tokens or more, at the budget.")
    spent = sum(r["count"] for r in stopped)
    kept = sum(r["rust"][0] for r in stopped)
    print(f"  Of their {spent} generated tokens the stop generates {kept} ({100 * kept / spent:.1f} %).")
    early = [r for r in stopped if r["rust"][1] < r["tail"]["began_at"]]
    if early:
        print(f"- **{len(early)} fired before the tail the budget cut began**, on a cycle the model left for another: " +
              "; ".join(f"{r['label']}, a cycle of {r['rust'][2]} begun at {r['rust'][1]}, then one of "
                        f"{r['tail']['period']} from {r['tail']['began_at']}" for r in early) + ".")
    other = [r for r in uniq if r["stop"] == "max-tokens" and r["ids"] and not in_loop(r)]
    print(f"- **{len(other)} the budget cut not in a loop**, by the tables' criterion: " + "; ".join(
        f"{r['label']} ({r['count']} tokens, {'fired at ' + str(r['rust'][0]) if r['rust'] else 'not fired'}"
        f"{', tail a cycle of %d %.1f times' % (r['tail']['period'], r['tail']['repeats']) if r.get('tail') else ''})"
        for r in other) + ".")
    slim = [r for r in uniq if not r["ids"]]
    print(f"- **{len(slim)} are slim**, their ids a digest ({sum(1 for r in slim if r['stop'] == 'max-tokens')} cut by the"
          " budget, the one shot's): the scan cannot read them; their calls are made again under the stop (`again/`).\n")

    print("## Every generation the budget cut in a loop\n")
    print("`began`, `period`, `×`: the tail the budget cut, numpy's; `stop at`: where the rule ends it (EinAf's); "
          "`refused`: the tokens the grammar refused the first choice of (`chosen_again`), where recorded; "
          "`repeats`: the text of one cycle, by characters, cut to 60.\n")
    print("| generation | think | grammar | budget | began | period | × | stop at | saved | refused | what | repeats |")
    print("|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|")
    for r in sorted(loops, key=lambda r: r["label"]):
        t = r["tail"]
        cyc = r.get("cycle", "").replace("\\", "\\\\").replace("|", "\\|").replace("\n", "⏎")[:60].replace("`", "'")
        also = "".join(f"; {a}" for a in r.get("also", []) if a.startswith("S2.2.5"))
        print(f"| {r['label']}{also} | {'on' if r['thinking'] else 'off'} | "
              f"{'-' if r['grammar'] is None else ('yes' if r['grammar'] else 'no')} | {r['count']} | {t['began_at']} | "
              f"{t['period']} | {t['repeats']:.0f} | {r['rust'][0] if r['rust'] else '—'} | "
              f"{r['count'] - r['rust'][0] if r['rust'] else 0} | "
              f"{'' if r['chosen_again'] is None else r['chosen_again']} | {what(r.get('text', ''), r.get('cycle', ''), r['thinking'])} | "
              f"`{cyc}` |")
    print("\n## The generations that ended by themselves closest to the rule\n")
    print("| generation | tokens | the most a stretch of 64 tokens or more repeats |")
    print("|---|---:|---:|")
    for r in sorted(ended, key=lambda r: -r["closest"])[:8]:
        print(f"| {r['label']} | {r['count']} | {r['closest']:.2f} |")


if __name__ == "__main__":
    main()
