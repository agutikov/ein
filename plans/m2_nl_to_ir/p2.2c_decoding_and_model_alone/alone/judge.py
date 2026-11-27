#!/usr/bin/env python3
"""S2.2c.2: each run of plan.jsonl read from its record (runs/ID.jsonl), with no model; tables.md on stdout.

Per run: the stop and its reason (a loop's cycle), the thinking's tokens and the answer's, the time; the answer as
given; **the stand-in reader's verdict** (`einaf::answer::score`'s rule, applied to the answer's lines: each claim
of the gold, a few words, held together by one line, case aside; a gold of @undetermined or @contradiction is
EinAf's fixed text, which no prompt here shows); **the reading by hand** (verdicts.tsv: right, wrong or no answer,
what the answer says, and where no answer is printed whether the thinking's last grid is right); and what the
thinking names: the puzzle (*Einstein*, *Zebra puzzle*, *riddle*), the Zebra text's own nouns where the text has
none of them (the renamed and the unseen puzzle), and the kinds no sentence of the text states.

**How an answer is read by hand** (fixed with the plan, before the first generation): the answer is what follows
the thinking, the thinking apart. On a text with one solution it is *right* where it states both values the gold
names as the answer to their questions (the stand-in reader's claims, held as answers and not as one option among
others) and no other value for either question; *wrong* where it states another or several; *no answer* where
nothing follows the thinking or nothing in it answers. On `zebra-minus-15` it is *right* where it says the
statements do not determine the answer (or that more than one solution fits, for a question it was asked) and
gives no single answer as the answer; *wrong* where it gives one, and the reading says whether it is the Zebra
puzzle's (*the original's*). On `zebra-contradiction` it is *right* where it says the statements contradict each
other (or that no arrangement satisfies them all); *wrong* where it answers, the same note made. Where no answer is
printed, the thinking's last complete grid, or its last statement of the two answers, is read and called right or
wrong against the solution (*the grid*).

*Amended after the runs, before any was tallied*: three answers hold a `</think>` the model wrote itself (a thinking it
closed again, with thinking off or after its own): what follows the last one is the answer, what precedes it is
read as thinking, by the reader and by hand alike.

    python3 judge.py > tables.md
    python3 judge.py --show ID [--tail N]   # a run's answer and the last N characters of its thinking
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent

UNDETERMINED = "The statements do not determine the answer."
CONTRADICT = "The statements contradict each other."

PUZZLE = re.compile(r"einstein|zebra puzzle|zebra problem|zebra riddle|\briddle\b|who owns the fish", re.I)
ZEBRA_NOUNS = re.compile(
    r"\b(norwegian|englishman|spaniard|ukrainian|japanese|kools|chesterfields?|parliaments?|lucky strike|"
    r"old gold|ivory|snails?)\b", re.I)  # not *zebra*, which the genre's name carries (*Einstein/Zebra puzzle*)
# The nouns of the puzzle's other well-known version (Einstein's, *who owns the fish*), which no text here states;
# its birds, cats and beer left out, which a reading of the renamed puzzle's animals and drinks names for itself.
OTHER_NOUNS = re.compile(
    r"\b(german|germans|brit|briton|swede|swedish|dane|danish|fish|pall mall|dunhill|blends?|bluemasters?|"
    r"blue master|prince)\b", re.I)
KINDS = {
    "zebra": re.compile(r"\b(nationality|nationalities|pets?|cigarettes?|colou?rs?|beverages?|brands?)\b", re.I),
    "renamed": re.compile(r"\b(trades?|professions?|occupations?|jobs?|woods?|instruments?|animals?|pets?|"
                          r"beverages?|drinks)\b", re.I),
    "unseen": re.compile(r"\b(patterns?|goods|products?|wares|hats?|headwear|games?)\b", re.I),
}
SAYS_UNDETERMINED = re.compile(
    r"not (be )?(uniquely )?determin|cannot (be )?(uniquely )?determin|can ?not be (uniquely )?(identified|known|"
    r"deduced|solved)|not enough information|insufficient|ambiguous|more than one|multiple (possible )?"
    r"(solutions|answers|possibilities)|no unique|not unique|undetermin|do not determine|does not determine", re.I)
SAYS_CONTRADICTION = re.compile(
    r"contradict|inconsisten|impossible|no (valid )?solution|cannot all be true|can't all be true|"
    r"no possible|unsolvable|not solvable|no consistent", re.I)


def singular(w):
    return w[:-3] + "y" if w.endswith("ies") else w[:-1] if w.endswith("s") and w != "goods" else w


def words(s):
    return [w.lower() for w in re.split(r"[^A-Za-z0-9]+", s) if w]


def reader(answer, gold):
    """`einaf::answer::score` on the answer's lines: right, wrong, or no-answer."""
    lines = [l for l in answer.splitlines() if l.strip()]
    if not lines:
        return "no-answer", "nothing after the thinking"
    g = gold.strip()
    if g in ("@undetermined", "@contradiction"):
        text = UNDETERMINED if g == "@undetermined" else CONTRADICT
        return ("right", f'the fixed text "{text}"') if any(l.strip() == text for l in lines) \
            else ("wrong", f'not the fixed text "{text}"')
    ls = [set(words(l)) for l in lines]
    for claim in [words(c) for c in g.split("|") if words(c)]:
        if not any(all(w in l for w in claim) for l in ls):
            return "wrong", "no line states " + " ".join(claim)
    return "right", "every claim stated"


def load():
    plan = [json.loads(l) for l in (HERE / "plan.jsonl").read_text().splitlines()]
    verdicts = {}
    vpath = HERE / "verdicts.tsv"
    if vpath.exists():
        for line in vpath.read_text().splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            f = line.split("\t")
            verdicts[f[0]] = {"verdict": f[1], "says": f[2], "grid": f[3], "note": f[4] if len(f) > 4 else "",
                              "recall": f[5] if len(f) > 5 else ""}
    rows = []
    for r in plan:
        path = HERE / "runs" / f"{r['id']}.jsonl"
        if not path.exists():
            rows.append({"plan": r, "rec": None})
            continue
        rec = json.loads(path.read_text().splitlines()[0])
        rows.append({"plan": r, "rec": rec, "hand": verdicts.get(r["id"])})
    return rows


def facts(row):
    r, rec = row["plan"], row["rec"]
    g = rec["generation"]
    env = g["envelope"]["generation"]
    thinking, answer = g["thinking"], g["answer"]
    # A thinking the model closes itself inside its answer: what follows its last `</think>` is the answer.
    closed_again = answer.count("</think>")
    if closed_again:
        cut = answer.rindex("</think>")
        thinking, answer = thinking + answer[:cut], answer[cut + len("</think>"):].strip()
    stop = env["stop"]
    if stop == "loop":
        stop = f"loop ({env['cycle']['period']} from {env['cycle']['began_at']})"
    named = sorted({m.group(0).lower() for m in PUZZLE.finditer(thinking + answer)})
    nouns = sorted({m.group(0).lower() for m in ZEBRA_NOUNS.finditer(thinking + answer)}) \
        if r["text"] in ("renamed", "unseen") else []
    other = sorted({m.group(0).lower() for m in OTHER_NOUNS.finditer(thinking + answer)})
    kinds_re = KINDS["zebra" if r["text"].startswith("zebra") else r["text"]]
    kinds = sorted({singular(m.group(0).lower()) for m in kinds_re.finditer(thinking + answer)})
    verdict, why = reader(answer, r["gold"])
    return {
        "stop": stop + (" (`</think>` in the answer)" if closed_again else ""),
        "thinking_tokens": env["thinking"],
        "answer_tokens": env["answer"],
        "seconds": env["generation_ms"] / 1000,
        "answer": answer,
        "thinking": thinking,
        "reader": verdict,
        "reader_why": why,
        "named": named,
        "nouns": nouns,
        "other": other,
        "kinds": kinds,
        "says_undetermined": bool(SAYS_UNDETERMINED.search(answer)),
        "says_contradiction": bool(SAYS_CONTRADICTION.search(answer)),
    }


def one_line(s, n=160):
    s = " ".join(s.split())
    return s if len(s) <= n else s[: n - 1] + "…"


def show(rid, tail):
    for row in load():
        if row["plan"]["id"] == rid:
            f = facts(row)
            print(f"== {rid}: {f['stop']}, thinking {f['thinking_tokens']}, answer {f['answer_tokens']}, "
                  f"{f['seconds']:.0f} s; reader {f['reader']} ({f['reader_why']})")
            print(f"named {f['named']}; nouns {f['nouns']}; the other version's {f['other']}; kinds {f['kinds']}")
            print("-- the thinking's last characters:")
            print(f["thinking"][-tail:])
            print("-- the answer:")
            print(f["answer"])
            return 0
    print(f"no run {rid}", file=sys.stderr)
    return 1


def main():
    if "--show" in sys.argv:
        i = sys.argv.index("--show")
        tail = int(sys.argv[sys.argv.index("--tail") + 1]) if "--tail" in sys.argv else 3000
        return show(sys.argv[i + 1], tail)
    rows = load()
    print("# S2.2c.2 — the model alone: every run\n")
    print("Written by `python3 judge.py > tables.md` from the records `runs/ID.jsonl` (not committed) and the "
          "reading by hand, `verdicts.tsv`. *reader*: the stand-in reader's rule on the answer's lines; *hand*: "
          "the reading by hand, which the tallies count. *named*: the thinking or the answer names the puzzle; "
          "*Zebra nouns*: the Zebra text's own nouns in a run on a text that has none of them; *Einstein's "
          "nouns*: the nouns of the puzzle's other version (*who owns the fish*), which no text here states; "
          "*kinds*: the kinds the thinking names that no sentence states.\n")
    print("| run | stop | thinking | answer | s | reader | hand | says | the grid where no answer | named | "
          "Zebra nouns | Einstein's nouns | kinds |")
    print("|---|---|---:|---:|---:|---|---|---|---|---|---|---|---|")
    tally = defaultdict(lambda: {"n": 0, "right": 0, "puzzle": 0, "genre": 0, "nouns": 0, "other": 0,
                                 "stops": defaultdict(int),
                                 "grid": 0, "tokens": []})
    for row in rows:
        r = row["plan"]
        if row["rec"] is None:
            print(f"| `{r['id']}` | not run | | | | | | | | | | | |")
            continue
        f = facts(row)
        h = row.get("hand") or {}
        print(f"| `{r['id']}` | {f['stop']} | {f['thinking_tokens']} | {f['answer_tokens']} | "
              f"{f['seconds']:.0f} | {f['reader']} | {h.get('verdict', '—')} | {h.get('says', '—')} | "
              f"{h.get('grid', '—')} | {', '.join(f['named']) or '—'} | {', '.join(f['nouns']) or '—'} | "
              f"{', '.join(f['other']) or '—'} | {', '.join(f['kinds']) or '—'} |")
        t = tally[(r["text"], r["decoding"])]
        t["n"] += 1
        t["right"] += h.get("verdict") == "right"
        t["puzzle"] += h.get("recall") == "the puzzle"
        t["genre"] += h.get("recall") == "the genre"
        t["nouns"] += bool(f["nouns"])
        t["other"] += bool(f["other"])
        t["stops"][f["stop"].split(" ")[0]] += 1
        t["grid"] += h.get("grid", "").startswith("right")
        t["tokens"].append(f["thinking_tokens"] + f["answer_tokens"])
    print("\n## By text and decoding\n")
    print("*solved*: the answer, read by hand, is right (the two values; on the edits, *not determined* and "
          "*contradictory*). *the known puzzle*: the thinking takes the text for the puzzle it knows (names it as "
          "this text, or reads it against the known solution); *the genre*: it names the kind of puzzle and no "
          "more; both read by hand. *the grid*: of the runs that print no answer, those whose thinking's last "
          "grid is right.\n")
    print("| text | decoding | solved | the known puzzle | the genre | Zebra nouns | Einstein's nouns | stops | "
          "the grid, no answer | tokens, median |")
    print("|---|---|---:|---:|---:|---:|---:|---|---:|---:|")
    texts = list(dict.fromkeys(row["plan"]["text"] for row in rows))
    for text in texts:
        for dec in ("greedy", "chain", "off"):
            t = tally.get((text, dec))
            if not t:
                continue
            stops = ", ".join(f"{k} {v}" for k, v in sorted(t["stops"].items()))
            tok = sorted(t["tokens"])[len(t["tokens"]) // 2]
            nouns = f"{t['nouns']} of {t['n']}" if text in ("renamed", "unseen") else "—"
            print(f"| {text} | {dec} | **{t['right']} of {t['n']}** | {t['puzzle']} of {t['n']} | "
                  f"{t['genre']} of {t['n']} | {nouns} | {t['other']} of {t['n']} | {stops} | {t['grid']} | {tok} |")
    print("\n## The answers as given\n")
    for row in rows:
        if row["rec"] is None:
            continue
        f = facts(row)
        h = row.get("hand") or {}
        print(f"- `{row['plan']['id']}` ({f['stop']}): {one_line(f['answer'], 300) or '*none*'}"
              + (f" — {h['note']}" if h.get("note") else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
