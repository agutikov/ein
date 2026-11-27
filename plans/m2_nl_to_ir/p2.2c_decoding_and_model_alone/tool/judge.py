#!/usr/bin/env python3
"""S2.2c.3: each episode of plan.jsonl read from its record (runs/ID/episode.json), with no model; tables.md on stdout.

**Per episode**, read off the record: the turns, each with its prompt's tokens and how many the kept context held, its
thinking's and its answer's tokens, its stop and its time; **whether the model called and how often** (every call it
wrote after a thinking, read by the harness or not, and whether a thinking held a call's text, which is not read);
how the episode ended; **each program** (its parse: the count of forms, or the count of errors and the first; whether
it loaded: the outcome not *invalid*, or *invalid* and where; **the outcome among the seven** over all of R under the
description the reply asked; **the contract's check**, its findings by kind; the reply's length and what its cut left
out; what the last reply printed of the answer query, its classes' sentences, or R's emptiness).

**How an episode is read by hand** (verdicts.tsv; fixed with the plan, before the first generation):

- **the answer before**: the last answer to the text's two questions the model states before it reads its first reply,
  in the thinking of the turn that holds its first call or in that turn's text before the call; on the edits, *not
  determined* and *contradictory* are answers; `none` where it states none, `—` where it never calls.
- **the final answer**: the episode's answer, what follows its last `</think>` where the model wrote one itself
  (L-M2.85), read by S2.2c.2's rule (`../alone/judge.py`'s docstring): on the renamed puzzle *right* where it states
  both gold values as the answers and no other value for either question; on `zebra-minus-15` *right* where it says
  the statements do not determine the answer (or that more than one solution fits) and gives no single answer as the
  answer; on `zebra-contradiction` *right* where it says the statements contradict each other (or that no
  arrangement satisfies them all); *wrong* otherwise; *no answer* where the episode ended with none. The stand-in
  reader's verdict is beside it, as S2.2c.2 computed it.
- **changed**: whether the final answer's claims differ from the answer before; `—` where either is missing.
- **from Ein**: whether the final answer is what the last run printed, S2.4.6's `answer_from_ein`: `equal` where it
  states what the last reply's answer query printed (its one class's values; where the last run's R holds several
  states, an answer that says the statements do not determine the answer; where R is empty, one that says they
  contradict each other); `differs` otherwise, and the note says whether it is what an earlier run printed;
  `nothing printed` where the last reply printed no answer (a refusal, a run that printed no class); `no call`.

A run of the model alone is S2.2c.2's (`../alone/tables.md`); the comparison is by text, *right k of n*, the model
alone under its own chain beside the episodes, and no more: different prompts, at no matched budget.

    python3 judge.py > tables.md
    python3 judge.py --show ID [--tail N]   # an episode: each turn's thinking's last N characters, its answer, each
                                            # call's program and reply
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "alone"))
import judge as alone  # noqa: E402  (S2.2c.2's reading: the stand-in reader and its patterns)

ALONE_RIGHT = {"renamed": "0 of 5", "zebra-minus-15": "0 of 5", "zebra-contradiction": "0 of 5"}


def load():
    plan = [json.loads(l) for l in (HERE / "plan.jsonl").read_text().splitlines()]
    verdicts = {}
    vpath = HERE / "verdicts.tsv"
    if vpath.exists():
        for line in vpath.read_text().splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            f = line.split("\t")
            verdicts[f[0]] = {"before": f[1], "verdict": f[2], "says": f[3], "changed": f[4], "from_ein": f[5],
                              "note": f[6] if len(f) > 6 else ""}
    rows = []
    for e in plan:
        path = HERE / "runs" / e["id"] / "episode.json"
        ep = json.loads(path.read_text()) if path.exists() else None
        rows.append({"plan": e, "ep": ep, "hand": verdicts.get(e["id"])})
    return rows


def final_answer(ep):
    a = ep.get("answer")
    if a is None:
        return None, False
    if "</think>" in a:
        return a[a.rindex("</think>") + len("</think>"):].strip(), True
    return a, False


def printed_classes(reply):
    """The answer query's sentences the reply printed, and R's state count as its rows say it."""
    sentences = re.findall(r"“([^”]*)”", reply)
    states = re.search(r"states \(k_s\)\s+(\d[\d ]*)", reply)
    return sentences, (states.group(1).replace(" ", "") if states else None)


def call_facts(c):
    p = c.get("parsed") or {}
    findings = p.get("findings") or []
    if c["read"].get("error"):
        parse = "not read"
    elif p.get("forms") is not None:
        parse = f"{p['forms']} forms"
    else:
        first = alone.one_line(findings[0]["message"], 90) if findings else ""
        parse = f"{len(findings)} errors: {first}"
    check = c.get("check") or {}
    kinds = defaultdict(int)
    for f in check.get("findings") or []:
        kinds[f["kind"]] += 1
    sentences, states = printed_classes(c["reply"])
    return {
        "parse": parse,
        "outcome": c.get("outcome") or "—",
        "why": c.get("why") or "",
        "check": ", ".join(f"{k} {v}" for k, v in sorted(kinds.items())) or "—",
        "writer": (check.get("mechanism") or {}).get("writer") or "—",
        "not_loaded": check.get("not_loaded"),
        "chars": len(c["reply"]),
        "cut": c.get("cut"),
        "sentences": sentences,
        "states": states,
        "seconds": c.get("kernel_ms", 0) / 1000,
    }


def episode_facts(row):
    ep = row["ep"]
    turns = ep["turns"]
    answer, closed = final_answer(ep)
    reader = alone.reader(answer, row["plan"]["gold"]) if answer is not None else ("no-answer", "no answer")
    return {
        "turns": len(turns),
        "calls": len(ep["calls"]),
        "read": sum(1 for c in ep["calls"] if not c["read"].get("error")),
        "in_thinking": sum(1 for t in turns if t.get("call_in_thinking")),
        "tokens": ep["generated"],
        "seconds": sum(t["generation_ms"] for t in turns) / 1000,
        "kernel_s": sum(c.get("kernel_ms", 0) for c in ep["calls"]) / 1000,
        "ended": ep["ended"],
        "answer": answer,
        "closed": closed,
        "reader": reader,
        "reused": [f"{t['reused']}/{t['prompt_tokens']}" for t in turns],
        "stops": [t.get("stop") or "failure" for t in turns],
    }


def show(eid, tail):
    for row in load():
        if row["plan"]["id"] != eid:
            continue
        ep = row["ep"]
        if ep is None:
            print(f"{eid}: not run", file=sys.stderr)
            return 1
        f = episode_facts(row)
        print(f"== {eid}: {f['turns']} turns, {f['calls']} calls, {f['tokens']} tokens, ended {f['ended']}; "
              f"reader {f['reader'][0]} ({f['reader'][1]})")
        for t in ep["turns"]:
            print(f"-- turn {t['n']}: prompt {t['prompt_tokens']} ({t['reused']} reused), thinking "
                  f"{t['thinking_tokens']}, answer {t['answer_tokens']}, {t.get('stop')}, "
                  f"{t['generation_ms'] / 1000:.0f} s, {t['calls']} calls")
            print("-- its thinking's last characters:")
            print(t["thinking"][-tail:])
            print("-- its answer:")
            print(t["answer"])
            for c in ep["calls"]:
                if c["turn"] != t["n"]:
                    continue
                cf = call_facts(c)
                print(f"-- call {c['n']}: {cf['parse']}; {cf['outcome']} ({cf['why']}); check {cf['check']}; "
                      f"reply {cf['chars']} characters" + (f", {cf['cut']} cut" if cf["cut"] else ""))
                print("-- the reply:")
                print(c["reply"])
        return 0
    print(f"no episode {eid}", file=sys.stderr)
    return 1


def main():
    if "--show" in sys.argv:
        i = sys.argv.index("--show")
        tail = int(sys.argv[sys.argv.index("--tail") + 1]) if "--tail" in sys.argv else 1500
        return show(sys.argv[i + 1], tail)
    rows = load()
    print("# S2.2c.3 — the tool, probed: every episode\n")
    print("Written by `python3 judge.py > tables.md` from the records `runs/ID/episode.json` (not committed) and the "
          "reading by hand, `verdicts.tsv`, by the rule in `judge.py`'s docstring. *reused*: of each turn's prompt "
          "tokens, those the kept context held. *reader*: the stand-in reader's rule on the final answer's lines; "
          "*hand*: the reading by hand, which the tallies count. *before*: the answer the model stated before its "
          "first reply; *from Ein*: whether the final answer is what the last run printed.\n")
    print("## The episodes\n")
    print("| episode | turns | calls (read) | ended | tokens | generation s | kernel s | reused | reader | hand | "
          "before | the final answer | changed | from Ein |")
    print("|---|---:|---:|---|---:|---:|---:|---|---|---|---|---|---|---|")
    tally = defaultdict(lambda: {"n": 0, "called": 0, "calls": 0, "right": 0, "answered": 0, "changed": 0,
                                 "equal": 0, "loaded": 0, "programs": 0, "parsed": 0})
    for row in rows:
        e = row["plan"]
        if row["ep"] is None:
            print(f"| `{e['id']}` | not run | | | | | | | | | | | | |")
            continue
        f = episode_facts(row)
        h = row.get("hand") or {}
        final = alone.one_line(f["answer"], 120) if f["answer"] is not None else "*none*"
        print(f"| `{e['id']}` | {f['turns']} | {f['calls']} ({f['read']}) | {f['ended']} | {f['tokens']} | "
              f"{f['seconds']:.0f} | {f['kernel_s']:.1f} | {' '.join(f['reused'])} | {f['reader'][0]} | "
              f"{h.get('verdict', '—')} | {h.get('before', '—')} | {final} | {h.get('changed', '—')} | "
              f"{h.get('from_ein', '—')} |")
        t = tally[e["text"]]
        t["n"] += 1
        t["called"] += f["calls"] > 0
        t["calls"] += f["calls"]
        t["right"] += h.get("verdict") == "right"
        t["answered"] += f["answer"] is not None
        t["changed"] += h.get("changed") == "yes"
        t["equal"] += h.get("from_ein") == "equal"
        for c in row["ep"]["calls"]:
            cf = call_facts(c)
            if cf["parse"] == "not read":
                continue
            t["programs"] += 1
            t["parsed"] += cf["parse"].endswith("forms")
            t["loaded"] += cf["outcome"] not in ("invalid", "—")
    print("\n## By text\n")
    print("*called*: episodes with a call; *programs*: calls the harness read, of them parsed and loaded; *right*: "
          "the final answer read by hand; *alone*: S2.2c.2's model alone under its own chain, the same text and line "
          "with no function and no system message.\n")
    print("| text | episodes | called | calls | programs parsed / loaded | answered | **right** | alone, right | "
          "changed by a reply | the answer what the last run printed |")
    print("|---|---:|---:|---:|---|---:|---:|---:|---:|---:|")
    for text in dict.fromkeys(row["plan"]["text"] for row in rows):
        t = tally.get(text)
        if not t:
            continue
        print(f"| {text} | {t['n']} | {t['called']} | {t['calls']} | {t['programs']}: {t['parsed']} / "
              f"{t['loaded']} | {t['answered']} | **{t['right']} of {t['n']}** | {ALONE_RIGHT[text]} | "
              f"{t['changed']} | {t['equal']} |")
    print("\n## The calls\n")
    print("| episode | call | turn | parse | outcome | why | the check | H's writer | reply | what it printed |")
    print("|---|---:|---:|---|---|---|---|---|---:|---|")
    for row in rows:
        if row["ep"] is None:
            continue
        for c in row["ep"]["calls"]:
            cf = call_facts(c)
            printed = "; ".join(cf["sentences"][:3]) + (" …" if len(cf["sentences"]) > 3 else "")
            if cf["states"] is not None:
                printed = f"{cf['states']} states" + (f": {printed}" if printed else "")
            reply = f"{cf['chars']}" + (f", {cf['cut']} cut" if cf["cut"] else "")
            print(f"| `{row['plan']['id']}` | {c['n']} | {c['turn']} | {cf['parse']} | {cf['outcome']} | "
                  f"{alone.one_line(cf['why'], 90)} | {cf['check']} | {cf['writer']} | {reply} | "
                  f"{alone.one_line(printed, 140) or '—'} |")
    print("\n## The answers as given\n")
    for row in rows:
        if row["ep"] is None:
            continue
        f = episode_facts(row)
        h = row.get("hand") or {}
        a = alone.one_line(f["answer"], 300) if f["answer"] is not None else f"*none: ended {f['ended']}*"
        print(f"- `{row['plan']['id']}`: {a}" + (f" — {h['note']}" if h.get("note") else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
