#!/usr/bin/env python3
"""S2.2c.2: the search that found the unseen puzzle's clues (texts/unseen.txt), with no model.

A puzzle of the Zebra puzzle's size and kinds of clue that is not the Zebra puzzle: five stalls in a row and five
kinds of five values; fourteen clues of the Zebra puzzle's four sorts (two values together, a stall immediately to
the right of another, a value at a place, the first and the middle, two values next to each other); every value
named by a clue but the two the questions ask about; one solution, and every clue needed for it (with any one left
out there is more than one), as the Zebra puzzle's are (`count` gives the Zebra puzzle 1, and 32 without its
fifteenth sentence, the kernel's count of states). The solution is drawn; the clues start in the Zebra puzzle's
counts of each sort (8, 1, 2, 3) and are found by simulated annealing, a clue swapped for another true of the
solution, of its sort or of another within BOUNDS, the energy the log of the count of solutions and three a value
the clues fail to name. The clues are printed as the text's sentences, which texts/unseen.txt holds as printed, and
checked again here against the text's own file (--check).

    python3 unseen_search.py --seed 20261132   # the search that found it (its second attempt): the solution and
                                               # the clues as sentences, in the text's order
    python3 unseen_search.py --check      # texts/unseen.txt's clues: one solution, each clue needed
"""
import itertools
import math
import random
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
SEED = 20261127

KINDS = {
    "person": ["Agnes", "Bruno", "Cecil", "Dora", "Emil"],
    "pattern": ["striped", "checked", "dotted", "plain", "fringed"],
    "goods": ["apples", "cheese", "honey", "bread", "wool"],
    "hat": ["beret", "cap", "bonnet", "helmet", "turban"],
    "game": ["chess", "cards", "dice", "darts", "dominoes"],
}
ASKED = {("goods", "wool"), ("hat", "turban")}
PLACES = {0: "first", 2: "middle"}
COUNTS = {"together": 8, "right": 1, "at": 2, "next": 3}  # the Zebra puzzle's, where the walk starts
BOUNDS = {"together": (6, 9), "right": (1, 2), "at": (2, 2), "next": (2, 4)}  # where the walk may go

PERMS = list(itertools.permutations(range(5)))


def holds(clue, pos):
    """Whether a clue holds of an assignment `pos[kind][value] = place`."""
    sort = clue[0]
    if sort == "together":
        _, k1, v1, k2, v2 = clue
        return pos[k1][v1] == pos[k2][v2]
    if sort == "next":
        _, k1, v1, k2, v2 = clue
        return abs(pos[k1][v1] - pos[k2][v2]) == 1
    if sort == "right":
        _, a, b = clue
        return pos["pattern"][a] == pos["pattern"][b] + 1
    _, k, v, p = clue
    return pos[k][v] == p


def kinds_of(clue):
    if clue[0] in ("together", "next"):
        return {clue[1], clue[3]}
    if clue[0] == "right":
        return {"pattern"}
    return {clue[1]}


PLACE = np.array(PERMS)  # PLACE[p, i]: the place of a kind's i-th value under its p-th arrangement
INDEX = {k: {v: i for i, v in enumerate(vs)} for k, vs in KINDS.items()}


def tables(clues):
    """Each kind's arrangements a clue of it alone allows (a mask of 120), and each pair of kinds' (120 by 120)."""
    one = {k: np.ones(120, bool) for k in KINDS}
    two = {}
    for c in clues:
        if c[0] == "right":
            a, b = INDEX["pattern"][c[1]], INDEX["pattern"][c[2]]
            one["pattern"] &= PLACE[:, a] == PLACE[:, b] + 1
        elif c[0] == "at":
            one[c[1]] &= PLACE[:, INDEX[c[1]][c[2]]] == c[3]
        else:
            _, k1, v1, k2, v2 = c
            x = PLACE[:, INDEX[k1][v1]][:, None]
            y = PLACE[:, INDEX[k2][v2]][None, :]
            t = (x == y) if c[0] == "together" else (np.abs(x - y) == 1)
            if (k1, k2) in two:
                two[(k1, k2)] &= t
            elif (k2, k1) in two:
                two[(k2, k1)] &= t.T
            else:
                two[(k1, k2)] = t
    return one, two


def count(clues, cap=10**6):
    """The solutions of a set of clues, up to `cap`: the kinds' arrangements placed one at a time, the last two
    kinds counted as masks."""
    one, two = tables(clues)
    order = sorted(KINDS, key=lambda k: one[k].sum())
    full = np.ones((120, 120), bool)

    def pair(i, j):
        a, b = order[i], order[j]
        if (a, b) in two:
            return two[(a, b)]
        if (b, a) in two:
            return two[(b, a)].T
        return full

    m = [[pair(i, j) if i != j else None for j in range(5)] for i in range(5)]
    u = [one[k] for k in order]
    found = 0
    for a in np.flatnonzero(u[0]):
        m1 = u[1] & m[0][1][a]
        for b in np.flatnonzero(m1):
            m2 = u[2] & m[0][2][a] & m[1][2][b]
            for c in np.flatnonzero(m2):
                m3 = u[3] & m[0][3][a] & m[1][3][b] & m[2][3][c]
                if not m3.any():
                    continue
                base = u[4] & m[0][4][a] & m[1][4][b] & m[2][4][c]
                found += int((m[3][4][m3] & base).sum())
                if found >= cap:
                    return cap
    return found


def pool(sol):
    """Every clue of the four sorts that is true of the solution, by sort."""
    out = {s: [] for s in COUNTS}
    vals = [(k, v) for k in KINDS for v in KINDS[k]]
    for (k1, v1), (k2, v2) in itertools.combinations(vals, 2):
        if k1 == k2:
            continue
        if sol[k1][v1] == sol[k2][v2]:
            out["together"].append(("together", k1, v1, k2, v2))
        if abs(sol[k1][v1] - sol[k2][v2]) == 1:
            out["next"].append(("next", k1, v1, k2, v2))
    for a, b in itertools.permutations(KINDS["pattern"], 2):
        if sol["pattern"][a] == sol["pattern"][b] + 1:
            out["right"].append(("right", a, b))
    for k in KINDS:
        if k == "pattern":
            continue
        for v in KINDS[k]:
            if sol[k][v] in PLACES:
                out["at"].append(("at", k, v, sol[k][v]))
    return out


def named(clue):
    if clue[0] in ("together", "next"):
        return {(clue[1], clue[2]), (clue[3], clue[4])}
    if clue[0] == "right":
        return {("pattern", clue[1]), ("pattern", clue[2])}
    return {(clue[1], clue[2])}


def fits(clues):
    """Every value but the two asked named, the two asked not, one clue at each of the two places."""
    names = set().union(*(named(c) for c in clues))
    every = {(k, v) for k in KINDS for v in KINDS[k]}
    places = sorted(c[3] for c in clues if c[0] == "at")
    return names == every - ASKED and places == [0, 2]


def misfit(clues):
    """How far a set of clues is from naming every value but the two asked, with one clue at each place."""
    names = set().union(*(named(c) for c in clues))
    every = {(k, v) for k in KINDS for v in KINDS[k]}
    places = sorted(c[3] for c in clues if c[0] == "at")
    return len((every - ASKED) - names) + len(names & ASKED) + (places != [0, 2])


def search(rng, steps=20000):
    """A walk by simulated annealing: a clue swapped for another true of the solution, of its sort or (three times
    in ten) of any sort within BOUNDS, the energy the log of the count of solutions and three a value the clues fail
    to name; ended where the energy is 0."""
    sol = {k: dict(zip(KINDS[k], rng.sample(range(5), 5))) for k in KINDS}
    by_sort = pool(sol)
    for s in by_sort:
        by_sort[s] = [c for c in by_sort[s] if not (named(c) & ASKED)]
    clues = [c for s, n in COUNTS.items() for c in rng.sample(by_sort[s], n)]

    def energy(cs):
        n = count(cs, cap=4096)
        return math.log2(n) + 3 * misfit(cs) if n else 99.0, n

    e, n = energy(clues)
    for step in range(steps):
        if e == 0:
            break
        temp = 2.0 * (1 - step / steps) + 0.05
        i = rng.randrange(len(clues))
        new = rng.choice(by_sort[rng.choice(list(BOUNDS))] if rng.random() < 0.3 else by_sort[clues[i][0]])
        if new in clues:
            continue
        cand = clues[:i] + [new] + clues[i + 1:]
        if any(not lo <= sum(1 for c in cand if c[0] == s) <= hi for s, (lo, hi) in BOUNDS.items()):
            continue
        e2, n2 = energy(cand)
        if e2 <= e or rng.random() < math.exp((e - e2) / temp):
            clues, e, n = cand, e2, n2
    return sol, clues, (n if misfit(clues) == 0 else -1)


def needed(clues):
    return all(count(clues[:i] + clues[i + 1:], cap=2) > 1 for i in range(len(clues)))


def subject(k, v):
    return {
        "person": v,
        "goods": f"the {v} seller",
        "hat": f"the one who wears the {v}",
        "game": f"the {v} player",
    }[k]


def verb_object(k, v):
    plural = v in ("apples", "cards", "dice", "darts", "dominoes")
    return {
        "pattern": f"works at the {v} stall",
        "goods": f"sells {v}",
        "hat": f"wears the {v}",
        "game": f"plays {v}",
    }[k], plural


def sentence(clue):
    cap = lambda s: s[0].upper() + s[1:]
    if clue[0] == "right":
        return f"The {clue[1]} stall is immediately to the right of the {clue[2]} stall."
    if clue[0] == "at":
        _, k, v, p = clue
        where = PLACES[p]
        if k == "person":
            return f"{v} works at the {where} stall."
        if k == "goods":
            return cap(f"{v} {'are' if v == 'apples' else 'is'} sold at the {where} stall.")
        if k == "game":
            return cap(f"{v} {'are' if v in ('cards', 'dice', 'darts', 'dominoes') else 'is'} played at the {where} stall.")
        return f"The {v} is worn at the {where} stall."
    _, k1, v1, k2, v2 = clue
    if clue[0] == "together":
        if k2 == "person" or (k2 != "pattern" and k1 == "pattern"):
            k1, v1, k2, v2 = k2, v2, k1, v1
        if k2 == "pattern" and k1 in ("goods", "game", "hat"):
            if k1 == "goods":
                return cap(f"{v1} {'are' if v1 == 'apples' else 'is'} sold at the {v2} stall.")
            if k1 == "game":
                return cap(f"{v1} {'are' if v1 in ('cards', 'dice', 'darts', 'dominoes') else 'is'} played at the {v2} stall.")
            return f"The {v1} is worn at the {v2} stall."
        vo, _ = verb_object(k2, v2)
        return cap(f"{subject(k1, v1)} {vo}.")
    if k2 == "person" or k1 == "pattern":
        k1, v1, k2, v2 = k2, v2, k1, v1
    if k2 == "pattern":
        return cap(f"{subject(k1, v1)} works next to the {v2} stall.")
    other = {"person": v2, "goods": f"the one who sells {v2}", "hat": f"the one who wears the {v2}",
             "game": f"the one who plays {v2}"}[k2]
    return cap(f"{subject(k1, v1)} works at the stall next to {other}.")


def read_text(path):
    """The clues of texts/unseen.txt, by the sentences sentence() writes."""
    by_text = {}
    sol_free = [("together",) + p for p in []]
    vals = [(k, v) for k in KINDS for v in KINDS[k]]
    for (k1, v1), (k2, v2) in itertools.permutations(vals, 2):
        if k1 != k2:
            by_text[sentence(("together", k1, v1, k2, v2))] = ("together", k1, v1, k2, v2)
            by_text[sentence(("next", k1, v1, k2, v2))] = ("next", k1, v1, k2, v2)
    for a, b in itertools.permutations(KINDS["pattern"], 2):
        by_text[sentence(("right", a, b))] = ("right", a, b)
    for k in KINDS:
        if k != "pattern":
            for v in KINDS[k]:
                for p in PLACES:
                    by_text[sentence(("at", k, v, p))] = ("at", k, v, p)
    del sol_free
    clues = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.endswith("?") or line.startswith("There are"):
            continue
        clues.append(by_text[line])
    return clues


def show(clues):
    order = sorted(KINDS, key=lambda k: 0)
    sols = []

    def go(i, pos):
        if i == len(order):
            sols.append({k: dict(pos[k]) for k in pos})
            return
        k = order[i]
        placed = set(order[: i + 1])
        now = [c for c in clues if k in kinds_of(c) and kinds_of(c) <= placed]
        for perm in PERMS:
            pos[k] = dict(zip(KINDS[k], perm))
            if all(holds(c, pos) for c in now):
                go(i + 1, pos)
        del pos[k]

    go(0, {})
    for s in sols:
        for p in range(5):
            print(f"  {p + 1}: " + ", ".join(v for k in KINDS for v in KINDS[k] if s[k][v] == p))
    return sols


def main():
    if "--check" in sys.argv:
        clues = read_text(HERE / "texts" / "unseen.txt")
        n = count(clues)
        print(f"texts/unseen.txt: {len(clues)} clues, {n} solution(s); every clue needed: {needed(clues)}")
        print(f"  the sorts: " + ", ".join(f"{s} {sum(1 for c in clues if c[0] == s)}" for s in COUNTS))
        print(f"  every value named but the two asked: {fits(clues)}")
        show(clues)
        return 0 if n == 1 and needed(clues) and fits(clues) else 1
    seed = int(sys.argv[sys.argv.index("--seed") + 1]) if "--seed" in sys.argv else SEED
    rng = random.Random(seed)
    for attempt in range(1, 200):
        sol, clues, score = search(rng)
        if score == 1 and needed(clues):
            print(f"seed {seed}, attempt {attempt}: one solution, every clue needed")
            for p in range(5):
                print(f"  {p + 1}: " + ", ".join(v for k in KINDS for v in KINDS[k] if sol[k][v] == p))
            rng.shuffle(clues)
            for c in clues:
                print(sentence(c))
            return 0
        print(f"seed {seed}, attempt {attempt}: {score} solution(s) at the end of the walk", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
