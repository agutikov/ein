#!/usr/bin/env python3
"""S2.2c.2: how much search the Zebra puzzle (and so the renamed one) and the unseen puzzle ask of a solver that
propagates, with no model.

Each value's place is a domain of the five places. Propagation, to its fixpoint: a clue between two values keeps
in each domain the places some place of the other allows; a place one value of a kind holds is taken from the
others of its kind, and a place only one value of a kind can still hold is that value's (the two rules a person
reasoning on a grid uses). Where propagation stops short of a solution, the value with the fewest places left is
tried at each, and the search goes on. Printed: what propagation alone fixes, the search's nodes, its guesses
along the way to the solution, and the depth.

    python3 difficulty.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import unseen_search as u  # noqa: E402

ZEBRA_KINDS = {
    "nationality": ["Englishman", "Spaniard", "Ukrainian", "Norwegian", "Japanese"],
    "colour": ["red", "green", "ivory", "yellow", "blue"],
    "drink": ["coffee", "tea", "milk", "orange juice", "water"],
    "pet": ["dog", "snails", "fox", "horse", "zebra"],
    "cigarette": ["Old Gold", "Kools", "Chesterfields", "Lucky Strike", "Parliaments"],
}
ZEBRA = [
    ("together", "nationality", "Englishman", "colour", "red"),
    ("together", "nationality", "Spaniard", "pet", "dog"),
    ("together", "drink", "coffee", "colour", "green"),
    ("together", "nationality", "Ukrainian", "drink", "tea"),
    ("right", "colour", "green", "ivory"),
    ("together", "cigarette", "Old Gold", "pet", "snails"),
    ("together", "cigarette", "Kools", "colour", "yellow"),
    ("at", "drink", "milk", 2),
    ("at", "nationality", "Norwegian", 0),
    ("next", "cigarette", "Chesterfields", "pet", "fox"),
    ("next", "cigarette", "Kools", "pet", "horse"),
    ("together", "cigarette", "Lucky Strike", "drink", "orange juice"),
    ("together", "nationality", "Japanese", "cigarette", "Parliaments"),
    ("next", "nationality", "Norwegian", "colour", "blue"),
]


def unseen_clues():
    """texts/unseen.txt's clues, in this file's shape (the right-of clue names its kind)."""
    out = []
    for c in u.read_text(Path(__file__).resolve().parent / "texts" / "unseen.txt"):
        out.append(("right", "pattern", c[1], c[2]) if c[0] == "right" else c)
    return out


def binary(c):
    """A clue as (value, value, the pairs of places it allows), or a unary (value, places)."""
    if c[0] == "at":
        return ("unary", (c[1], c[2]), {c[3]})
    if c[0] == "right":
        a, b = (c[1], c[2]), (c[1], c[3])
        return ("binary", a, b, {(p, q) for p in range(5) for q in range(5) if p == q + 1})
    a, b = (c[1], c[2]), (c[3], c[4])
    if c[0] == "together":
        return ("binary", a, b, {(p, p) for p in range(5)})
    return ("binary", a, b, {(p, q) for p in range(5) for q in range(5) if abs(p - q) == 1})


def propagate(dom, kinds, cons):
    changed = True
    while changed:
        changed = False
        for c in cons:
            if c[0] == "unary":
                new = dom[c[1]] & c[2]
                if new != dom[c[1]]:
                    dom[c[1]], changed = new, True
                continue
            _, a, b, ok = c
            na = {p for p in dom[a] if any((p, q) in ok for q in dom[b])}
            nb = {q for q in dom[b] if any((p, q) in ok for p in dom[a])}
            if na != dom[a] or nb != dom[b]:
                dom[a], dom[b], changed = na, nb, True
        for k, vs in kinds.items():
            for v in vs:
                if len(dom[(k, v)]) == 1:
                    (p,) = dom[(k, v)]
                    for w in vs:
                        if w != v and p in dom[(k, w)]:
                            dom[(k, w)] = dom[(k, w)] - {p}
                            changed = True
            for p in range(5):
                holders = [v for v in vs if p in dom[(k, v)]]
                if len(holders) == 1 and len(dom[(k, holders[0])]) > 1:
                    dom[(k, holders[0])] = {p}
                    changed = True
        if any(not d for d in dom.values()):
            return False
    return True


def solve(kinds, clues):
    cons = [binary(c) for c in clues]
    start = {(k, v): set(range(5)) for k, vs in kinds.items() for v in vs}
    first = dict(start)
    propagate(first, kinds, cons)
    fixed = sum(1 for d in first.values() if len(d) == 1)
    stats = {"nodes": 0, "solutions": 0, "depth": 0, "guesses_on_path": None}

    def go(dom, depth, guesses):
        stats["nodes"] += 1
        stats["depth"] = max(stats["depth"], depth)
        if not propagate(dom, kinds, cons):
            return
        open_ = [(len(d), key) for key, d in dom.items() if len(d) > 1]
        if not open_:
            stats["solutions"] += 1
            stats["guesses_on_path"] = guesses
            return
        _, key = min(open_)
        for p in sorted(dom[key]):
            d2 = {k: set(v) for k, v in dom.items()}
            d2[key] = {p}
            go(d2, depth + 1, guesses + 1)

    go({k: set(v) for k, v in start.items()}, 0, 0)
    return fixed, stats


def main():
    for name, kinds, clues in (("the Zebra puzzle (and the renamed one)", ZEBRA_KINDS, ZEBRA),
                               ("the unseen puzzle", u.KINDS, unseen_clues())):
        fixed, s = solve(kinds, clues)
        print(f"{name}: propagation alone fixes {fixed} of 25 values; the search: {s['nodes']} nodes, "
              f"{s['solutions']} solution(s), {s['guesses_on_path']} guesses on the way to it, depth {s['depth']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
