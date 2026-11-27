#!/usr/bin/env python3
"""S2.2g.1's census: what of the corpus and the library would read otherwise
if a module's constants, its declarator or some of its names were its own.

    EIN_BIN=PATH python3 census.py       # the census, into out/
    python3 census.py --bin PATH --jobs 8
    python3 census.py --no-engine        # every program the script reads, no engine asked

**What is read.** Every corpus entry (`corpus/corpus.toml`) but the groups
`parse-negative` and `load-negative`, each read as a program; and, apart, the
programs of EinAf's tree (`einaf/contract/`, `einaf/catalogue/`,
`einaf/prompts/`, `einaf/tests/fixtures/`), which are no corpus entry but are
the shape P2.3's programs take. Each program is read with its imports, every
module once, `std.core` added last as the loader adds it, by an S-expression
reader of the script's own. **The engine is asked one thing**, whether it
loads the program, by `ein solve --no-search --dump-answer` (`$EIN_BIN`, or
`--bin`): a program it refuses is left out of every count (the corpus's
`regression` group holds the witnesses of a refusal), and every other one's
modules, as the saved file carries them, are held to the script's.

**Names, as the loader reads them today** (`ein-ir/src/imports.rs`, Q-M1f.231,
.236, .250, .251): a name a file declares (`relation`, `rule`, `macro`) has a
full name, the module's name, a dot and the name (the main file's are its
own); a name a file lists is the listed module's full name, or, for a name the
module states facts of and does not declare, the name as the module's own
text reads it; `a.x` under `:as a` and `m.x` are m's `x`; a reserved name is
never renamed; and **every other name is one atom in every file**. The script
resolves every name a file writes so, and classifies it: *reserved* (the
kernel's words and the library's two names), *declared* (a full name of some
declaration of the program), or *constant* (a name no file declares: an
object, a label, or a relation nobody declares).

**What is counted**, per program:

- **C1, constants that meet across files**: a constant written by the main
  file and by a module, or by two modules. A module-scoped constant (the
  user's reading, `m.Cy`, `m.Person`) makes the two writings two atoms. Each
  meeting is classed by where the name stands: in a rule's `:match` (a rule
  that matches a literal another file writes), as a label of a declaration,
  as the relation of a fact or a pattern (a relation nobody declares), or as
  an object (an argument).
- **C2, declarations read across files**: a rule whose `:match` reads
  `(relation …)` in one file, and a declaration of a compatible count in
  another. A module-scoped declarator (`m.relation`) makes the rule read its
  own file's declarations alone. Beside it, **C2k**: the programs in which a
  module declares a relation, whose declarations the kernel reads today (the
  blind enumerator, the labels it never guesses, the `:why` texts).
- **C3, the public face**: the names a program writes of each module (by
  kind and spelling); the module's *circuit*, a relation the module's own
  rules both conclude and read and the module states no fact of, and who
  writes it, programs and other modules; and Q-M1f.319's case, a relation a
  program states facts of that the library only derives.
- **C4**: a name listed from a module that does not declare it, bound through
  that module's own import (Q-M1f.250's reach through a lower module).
- **C5**: a program that writes a name of `std.core`.
- **The import graph** of the standard library: its edges, its bottoms and
  tops, and which pairs of modules have no common upper bound in it, for
  Q-M2.45's *is it a lattice*.

Everything the script writes is under `out/`, which git ignores:
`out/census.md` (the counts, each with the programs it names),
`out/census.json` (one record a program) and `out/engine.txt` (what the
engine said of each).

**What it does not see.** A name a macro's call writes into another module's
rule (`std.math.positional`'s rules, which a base connects by one call, read
every relation as a parameter): the circuit those rules conclude is no
module's circuit here. A rule with parameters reads a declaration only where
it is activated, and the script takes it as activated where a file states a
fact of its name or an active rule concludes one; the relations it reads are
then every declaration of a compatible count, an upper bound.
"""
from __future__ import annotations

import argparse
import concurrent.futures as cf
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
OUT = HERE / "out"
STDLIB = REPO / "stdlib"

RESERVED = {"__closed__", "absent", "and", "eq", "false", "neq", "not", "open", "or", "relation"}
# Words of a claim, which a claim's grammar reads and no file declares.
CLAIM_WORDS = {"model", "region", "owing", "merged"}
DECLARATORS = ("rule", "relation", "macro")
DIRECTIVES = ("query", "solve", "config", "trace", "import")
CORE = "std.core"
FLAGS = {":no-search"}
EINAF_DIRS = ["einaf/contract", "einaf/catalogue", "einaf/prompts", "einaf/tests/fixtures"]


# ───────────────────────────── reading ─────────────────────────────

class Str(str):
    """A string literal, apart from a name that spells the same."""


class ReadError(Exception):
    pass


def read_forms(text: str) -> list:
    forms, stack = [], []
    i, n = 0, len(text)
    while i < n:
        ch = text[i]
        if ch in " \t\r\n\f\v\x1c\x1d\x1e\x1f":
            i += 1
        elif ch == ";":
            while i < n and text[i] != "\n":
                i += 1
        elif ch == "#" and i + 1 < n and text[i + 1] == "|":
            j = text.find("|#", i + 2)
            if j < 0:
                raise ReadError("a block comment is not closed")
            i = j + 2
        elif ch == "(":
            stack.append([])
            i += 1
        elif ch == ")":
            if not stack:
                raise ReadError("a ) closes nothing")
            done = stack.pop()
            (stack[-1] if stack else forms).append(done)
            i += 1
        elif ch == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            if not stack:
                raise ReadError("a string at the top level")
            stack[-1].append(Str(text[i + 1:j]))
            i = j + 1
        else:
            j = i
            while j < n and text[j] not in " \t\r\n\f\v\x1c\x1d\x1e\x1f();":
                j += 1
            if not stack:
                raise ReadError(f"{text[i:j]!r} at the top level")
            stack[-1].append(text[i:j])
            i = j
    if stack:
        raise ReadError("a ( is not closed")
    return forms


def is_name(x) -> bool:
    return isinstance(x, str) and not isinstance(x, Str) and not x.startswith(("?", ":"))


def is_kw(x) -> bool:
    return isinstance(x, str) and not isinstance(x, Str) and x.startswith(":")


def kw_pairs(form: list, start: int):
    """`(key, value)` for the keyword clauses of a form from `start`, a flag
    with no value as `(key, None)`, and `(None, x)` for a positional item."""
    i = start
    while i < len(form):
        x = form[i]
        if is_kw(x):
            if x in FLAGS:
                yield x, None
                i += 1
            else:
                yield x, form[i + 1] if i + 1 < len(form) else None
                i += 2
        else:
            yield None, x
            i += 1


# ───────────────────────────── the program ─────────────────────────────

class LoadRefused(Exception):
    pass


def decl_name(form):
    if form and is_name(form[0]) and form[0] in DECLARATORS and len(form) > 1 and is_name(form[1]):
        return form[1]
    return None


def fact_relation(form):
    while isinstance(form, list) and form:
        head = form[0]
        if not is_name(head) or head in DECLARATORS or head in DIRECTIVES:
            return None
        if head != "not":
            return head
        form = form[1] if len(form) > 1 else None
    return None


class File:
    def __init__(self, name, path: Path, forms: list):
        self.name = name                  # None for the main file
        self.path = path
        self.forms = forms
        self.imports = []                 # (spec, j)
        self.declared = {}                # short → kind
        self.stated = set()
        for f in forms:
            d = decl_name(f)
            if d is not None:
                self.declared.setdefault(d, f[0])
            else:
                r = fact_relation(f)
                if r is not None:
                    self.stated.add(r)

    def full(self, short: str) -> str:
        if self.name is None or short in RESERVED:
            return short
        return f"{self.name}.{short}"

    @property
    def label(self) -> str:
        return self.name or "<main>"


def import_spec(form):
    module = form[1]
    alias = symbols = None
    for k, v in kw_pairs(form, 2):
        if k == ":as":
            alias = v
        elif k == ":symbols":
            symbols = list(v) if isinstance(v, list) else [v]
    return {"module": module, "alias": alias, "symbols": symbols}


def module_path(module: str, base: Path) -> Path:
    seg = module.split(".")
    if seg[0] == "std":
        return STDLIB.joinpath(*seg[1:]).with_suffix(".ein")
    return base.joinpath(*seg).with_suffix(".ein")


class Program:
    """A program and every module it reads, its names resolved as the loader
    resolves them."""

    def __init__(self, path: Path):
        self.path = path
        base = path.parent
        forms = read_forms(path.read_text())
        main = File(None, path, forms)
        self.files = [main]
        self.by_name = {}
        self.walk(0, [], base)
        # std.core, as an import of it the main file writes last.
        if CORE in self.by_name:
            j = self.by_name[CORE]
        else:
            j = self.read_module(CORE, base)
            self.walk(j, [j], base)
        main.imports.append(({"module": CORE, "alias": None, "symbols": None, "given": True}, j))
        self.tables()

    def read_module(self, module: str, base: Path) -> int:
        p = module_path(module, base)
        if not p.is_file():
            raise LoadRefused(f"module not found: {module}")
        f = File(module, p, read_forms(p.read_text()))
        self.files.append(f)
        j = len(self.files) - 1
        self.by_name[module] = j
        return j

    def walk(self, i: int, chain: list, base: Path):
        for form in self.files[i].forms:
            if not (form and form[0] == "import"):
                continue
            spec = import_spec(form)
            m = spec["module"]
            if m in self.by_name:
                j = self.by_name[m]
                if j in chain:
                    raise LoadRefused(f"import cycle at {m}")
            else:
                j = self.read_module(m, base)
                self.walk(j, chain + [j], base)
            self.files[i].imports.append((spec, j))

    def tables(self):
        order, seen = [], set()

        def post(i):
            if i in seen:
                return
            seen.add(i)
            for _, j in self.files[i].imports:
                post(j)
            order.append(i)

        post(0)
        self.names = [dict() for _ in self.files]
        self.aliases = [dict() for _ in self.files]
        # A listed name a module does not declare, bound through its table.
        self.reexports = []
        for i in order:
            f = self.files[i]
            t = self.names[i]
            for short in f.declared:
                t[short] = f.full(short)
            for spec, j in f.imports:
                m = self.files[j]
                if spec["symbols"] is not None:
                    for s in spec["symbols"]:
                        if s in m.declared:
                            full = m.full(s)
                        elif s in m.stated:
                            full = self.names[j].get(s, s)
                            if full != s:
                                self.reexports.append((f.label, m.label, s, full))
                        else:
                            raise LoadRefused(f"not provided by {m.label}: {s}")
                        if t.get(s, full) != full:
                            raise LoadRefused(f"{s} bound to two full names in {f.label}")
                        t[s] = full
                else:
                    self.aliases[i][spec["alias"] or m.name] = j

    def resolve(self, i: int, n: str) -> str:
        if n in RESERVED:
            return n
        t = self.names[i]
        if n in t:
            return t[n]
        if "." in n:
            for alias in sorted(self.aliases[i], key=len, reverse=True):
                if n.startswith(alias + "."):
                    rest = n[len(alias) + 1:]
                    m = self.files[self.aliases[i][alias]]
                    if rest not in m.declared:
                        raise LoadRefused(f"{n} names nothing")
                    return m.full(rest)
        return n

    def declared_full(self) -> dict:
        out = {}
        for f in self.files:
            for short, kind in f.declared.items():
                out[f.full(short)] = (kind, f.label)
        return out


# ───────────────────────────── where a name stands ─────────────────────────────

def occurrences(prog: Program, i: int):
    """`(resolved, raw, where, rule)` for every name file `i` writes, `where`
    one of decl-relation, decl-rule, decl-macro, label, list, or a context
    (fact, match, assert, body, query) and a place: `-rel` the relation of a
    literal, `-term` the head of a fact standing as an argument, `-arg` a name
    in an argument's place; `rule` the rule's name in a rule."""
    out = []

    def rec(raw, where, rule=None):
        if is_name(raw):
            out.append((prog.resolve(i, raw), raw, where, rule))

    declared = prog.declared_full()
    connectives = {"and", "or", "absent", "not", "open"} | CLAIM_WORDS

    def args(rest, ctx, rule, literal):
        skip = False
        for a in rest:
            if skip:
                skip = False
                continue
            if is_kw(a):
                skip = a not in FLAGS
                continue
            if isinstance(a, list):
                (expr if literal else term)(a, ctx, rule)
            else:
                rec(a, ctx + "-arg", rule)

    def expr(x, ctx, rule=None):
        """A literal: a fact a state could hold, a premise, a conclusion, a
        claim's fact; under a connective, a claim's word or a macro's call,
        each list argument a literal too."""
        if not isinstance(x, list):
            rec(x, ctx + "-arg", rule)
            return
        if not x:
            return
        head, rest = x[0], x[1:]
        if not is_name(head):
            expr(head, ctx, rule)
            args(rest, ctx, rule, False)
            return
        rec(head, ctx + "-rel", rule)
        through = head in connectives or declared.get(prog.resolve(i, head), ("",))[0] == "macro"
        args(rest, ctx, rule, through)

    def term(x, ctx, rule=None):
        """A fact that stands as an argument: its head is a term's."""
        if not x:
            return
        head, rest = x[0], x[1:]
        if is_name(head):
            rec(head, ctx + "-term", rule)
        elif isinstance(head, list):
            term(head, ctx, rule)
        args(rest, ctx, rule, False)

    for form in prog.files[i].forms:
        if not form or not is_name(form[0]):
            continue
        head = form[0]
        if head in ("import", "config", "trace"):
            continue
        if head == "relation":
            rec(form[1], "decl-relation")
            for k, v in kw_pairs(form, 2):
                if k is None:
                    rec(v, "label")
        elif head == "rule":
            name = form[1]
            rec(name, "decl-rule")
            for k, v in kw_pairs(form, 3):
                if k == ":match":
                    expr(v, "match", name)
                elif k == ":assert":
                    expr(v, "assert", name)
        elif head == "macro":
            rec(form[1], "decl-macro")
            for k, v in kw_pairs(form, 3):
                if k is None:
                    expr(v, "body")
        elif head == "query":
            for k, v in kw_pairs(form, 1):
                if k in (":goal", ":expect"):
                    expr(v, "query")
        elif head == "solve":
            for k, v in kw_pairs(form, 1):
                if k == ":expect":
                    expr(v, "query")
                elif k in (":hypothesis-relations", ":no-hypothesis") and isinstance(v, list):
                    for a in v:
                        rec(a, "list")
        else:
            expr(form, "fact")
    return out


def decl_patterns(prog: Program, i: int):
    """The `(relation …)` patterns a rule of file `i` matches: `(rule, count
    of labels, labels as written, the rule has parameters)`."""
    out = []

    def find(x, rule, params):
        if isinstance(x, list) and x:
            if x[0] == "relation" and len(x) >= 2:
                out.append((rule, len(x) - 2, x[2:], params))
            for a in x:
                find(a, rule, params)

    for form in prog.files[i].forms:
        if form and form[0] == "rule" and len(form) > 2:
            params = bool(form[2]) if isinstance(form[2], list) else False
            for k, v in kw_pairs(form, 3):
                if k == ":match":
                    find(v, form[1], params)
    return out


def declarations(prog: Program, i: int):
    """`(full name, labels)` of every declaration file `i` writes."""
    out = []
    for form in prog.files[i].forms:
        if form and form[0] == "relation" and len(form) > 1:
            labels = [prog.resolve(i, v) for k, v in kw_pairs(form, 2) if k is None and is_name(v)]
            out.append((prog.files[i].full(form[1]), labels))
    return out


# ───────────────────────────── one program ─────────────────────────────

def analyse(path: Path) -> dict:
    rec = {"program": str(path.relative_to(REPO))}
    try:
        prog = Program(path)
    except (LoadRefused, ReadError, OSError) as e:
        rec["error"] = str(e)
        return rec
    files = prog.files
    declared = prog.declared_full()
    rec["modules"] = sorted(f.name for f in files[1:])
    rec["imports"] = [s["module"] for s, _ in files[0].imports if not s.get("given")]
    occ = [occurrences(prog, i) for i in range(len(files))]

    # C1 — constants, by file and position.
    where = defaultdict(lambda: defaultdict(set))       # c → file label → positions
    for i, os_ in enumerate(occ):
        for resolved, raw, w, rule in os_:
            if resolved in RESERVED or resolved in CLAIM_WORDS or resolved.startswith("#"):
                continue
            if resolved in declared or w.startswith("decl-"):
                continue
            where[resolved][files[i].label].add(w)
    meets_main, meets_modules = {}, {}
    for c, by in where.items():
        mods = [f for f in by if f != "<main>"]
        kinds = set()
        allpos = set().union(*by.values())
        if any(p.endswith("-rel") for p in allpos):
            kinds.add("relation")
        if "label" in allpos:
            kinds.add("label")
        if any(p.endswith("-arg") for p in allpos):
            kinds.add("object")
        if any(p.endswith("-term") for p in allpos):
            kinds.add("term")
        if "<main>" in by and mods:
            lit = []
            for f, ps in by.items():
                if any(p.startswith("match") for p in ps) and any(g != f for g in by):
                    lit.append(f)
            meets_main[c] = {"kinds": sorted(kinds), "files": {f: sorted(ps) for f, ps in by.items()},
                             "match_literal_in": sorted(lit)}
        if len(mods) >= 2:
            meets_modules[c] = {"kinds": sorted(kinds), "files": {f: sorted(by[f]) for f in mods}}
    rec["C1_main_module"] = meets_main
    rec["C1_module_module"] = meets_modules

    # C1, a module's constant that is a name the main file declares.
    main_decl = set(files[0].declared)
    rec["C1_module_writes_main_declared"] = sorted({
        (files[i].label, resolved) for i in range(1, len(files))
        for resolved, raw, w, rule in occ[i] if resolved in main_decl and not w.startswith("decl-")
        and resolved not in RESERVED})

    # C2 — declarations read across files.
    decls = [declarations(prog, i) for i in range(len(files))]
    # A rule with parameters reads a declaration only where a fact of its
    # name activates it: one a file states, or one an active rule concludes,
    # to the fixpoint. A rule with none is active.
    params_of, concludes = {}, defaultdict(set)
    for i, f in enumerate(files):
        for form in f.forms:
            if form and form[0] == "rule" and len(form) > 2:
                params_of[f.full(form[1])] = bool(form[2]) if isinstance(form[2], list) else False
        for resolved, raw, w, rule in occ[i]:
            if w == "assert-rel" and rule is not None:
                concludes[f.full(rule)].add(resolved)
    activated = {r for r, p in params_of.items() if not p}
    activated |= {resolved for os_ in occ for resolved, raw, w, rule in os_ if w == "fact-rel"}
    while True:
        more = set().union(*(concludes[r] for r in activated)) - activated
        if not more:
            break
        activated |= more
    reads = []
    for i in range(len(files)):
        for rule, count, labels, params in decl_patterns(prog, i):
            if params and files[i].full(rule) not in activated:
                continue
            for j in range(len(files)):
                if j == i:
                    continue
                hit = [d for d, ls in decls[j]
                       if count == 0 or (len(ls) == count and all(
                           not is_name(p) or prog.resolve(i, p) == l for p, l in zip(labels, ls)))]
                if hit:
                    reads.append({"reader": files[i].label, "rule": files[i].full(rule), "count": count,
                                  "parameters": params, "declarer": files[j].label, "relations": sorted(set(hit))})
    rec["C2_reads"] = reads
    rec["C2k_module_declares"] = sorted({files[i].label for i in range(1, len(files)) if decls[i]})

    # C3 — what the main file writes of each module, and the circuits.
    writes = defaultdict(lambda: defaultdict(set))       # module → full name → spellings
    for resolved, raw, w, rule in occ[0]:
        if resolved in declared and declared[resolved][1] != "<main>":
            kind, owner = declared[resolved]
            how = "full" if raw == resolved else ("listed" if "." not in raw else "alias")
            writes[owner][resolved].add(f"{kind}:{how}:{w}")
    rec["C3_main_writes"] = {m: {n: sorted(s) for n, s in d.items()} for m, d in writes.items()}
    # A module's circuit: a relation it declares that its own rules conclude
    # and read, of which it states no fact.
    circuit = {}
    concluded_anywhere = defaultdict(set)                  # relation → files whose rules conclude it
    stated_anywhere = defaultdict(set)
    for i, f in enumerate(files):
        concl, read = set(), set()
        for resolved, raw, w, rule in occ[i]:
            if w == "assert-rel":
                concl.add(resolved)
                concluded_anywhere[resolved].add(f.label)
            elif w == "match-rel":
                read.add(resolved)
            elif w == "fact-rel":
                stated_anywhere[resolved].add(f.label)
        if i:
            own = {f.full(s) for s, k in f.declared.items() if k == "relation"}
            circuit[f.label] = sorted((own & concl & read) - {r for r in stated_anywhere if f.label in stated_anywhere[r]})
    rec["C3_circuit_written"] = {}
    for i, f in enumerate(files):
        for resolved, raw, w, rule in occ[i]:
            for m, names in circuit.items():
                if m != f.label and resolved in names:
                    rec["C3_circuit_written"].setdefault(f.label, {}).setdefault(m, set()).add(resolved)
    rec["C3_circuit_written"] = {a: {m: sorted(s) for m, s in d.items()} for a, d in rec["C3_circuit_written"].items()}
    # Q-M1f.319: the main file states facts of a module's relation that the
    # library concludes and no module states.
    rec["C3_states_derived"] = sorted(
        r for r in stated_anywhere
        if "<main>" in stated_anywhere[r] and r in declared and declared[r][1] != "<main>"
        and declared[r][0] == "relation"
        and concluded_anywhere[r] - {"<main>"} and not (stated_anywhere[r] - {"<main>"}))
    rec["C3_rules_activated"] = sorted(
        resolved for resolved, raw, w, rule in occ[0]
        if w == "fact-rel" and resolved in declared and declared[resolved][0] == "rule"
        and declared[resolved][1] != "<main>")
    # Every relation a module declares that the main file states facts of,
    # with whether some module's rule concludes it by name and whether a
    # module states facts of it.
    rec["C3_states_of_module"] = {
        r: {"owner": declared[r][1], "concluded": bool(concluded_anywhere[r] - {"<main>"}),
            "module_states": bool(stated_anywhere[r] - {"<main>"})}
        for r in stated_anywhere
        if "<main>" in stated_anywhere[r] and r in declared and declared[r][1] != "<main>"
        and declared[r][0] == "relation"}

    # C4, C5.
    rec["C4_reexports"] = prog.reexports
    rec["C5_core"] = sorted({raw for resolved, raw, w, rule in occ[0] if resolved.startswith(CORE + ".")})
    rec["has_import"] = bool(rec["imports"])
    return rec


# ───────────────────────────── the import graph ─────────────────────────────

def stdlib_graph() -> dict:
    mods = {}
    for p in sorted(STDLIB.rglob("*.ein")):
        rel = p.relative_to(STDLIB).with_suffix("")
        name = "std." + ".".join(rel.parts)
        forms = read_forms(p.read_text())
        mods[name] = sorted({f[1] for f in forms if f and f[0] == "import"})
    up = {m: set() for m in mods}        # m → every module that imports it, directly or not
    down = {m: set() for m in mods}      # m → every module below it

    def below(m, seen=None):
        out = set()
        for d in mods.get(m, []):
            out.add(d)
            out |= below(d)
        return out

    for m in mods:
        down[m] = below(m)
        for d in down[m]:
            up[d].add(m)
    names = sorted(mods)
    no_upper = [(a, b) for k, a in enumerate(names) for b in names[k + 1:]
                if not ((up[a] | {a}) & (up[b] | {b}))]
    no_lower = [(a, b) for k, a in enumerate(names) for b in names[k + 1:]
                if not ((down[a] | {a}) & (down[b] | {b}))]
    edges = sum(len(v) for v in mods.values())
    return {
        "modules": names,
        "edges": {m: mods[m] for m in names},
        "edge_count": edges,
        "bottoms": [m for m in names if not mods[m]],
        "tops": [m for m in names if not up[m]],
        "pairs": len(names) * (len(names) - 1) // 2,
        "pairs_with_no_common_upper_bound": len(no_upper),
        "pairs_with_no_common_lower_bound": len(no_lower),
        "height": max(len(down[m]) for m in names),
        "core_imported_by": [m for m in names if CORE in mods[m]],
    }


# ───────────────────────────── the census ─────────────────────────────

def corpus_programs() -> list[tuple[Path, str]]:
    manifest = tomllib.loads((REPO / "corpus/corpus.toml").read_text())
    out = []
    for e in manifest["entry"]:
        if e["group"] in ("parse-negative", "load-negative"):
            continue
        out.append((REPO / e["path"], e["group"]))
    return out


def einaf_programs() -> list[tuple[Path, str]]:
    out = []
    for d in EINAF_DIRS:
        for p in sorted((REPO / d).rglob("*.ein")):
            out.append((p, "einaf"))
    return out


def engine(records: list[dict], bin_: str, jobs: int) -> None:
    """Whether the engine loads each program, and its modules as the engine's
    saved file carries them against the script's: `r["engine"]` is `loads`,
    `refused` (with the line) or `differs`."""
    def one(r):
        path = REPO / r["program"]
        with tempfile.TemporaryDirectory() as d:
            try:
                p = subprocess.run([bin_, "solve", "--no-search", "--dump-answer", d, str(path)],
                                   capture_output=True, text=True, timeout=120, cwd=path.parent)
            except subprocess.TimeoutExpired:
                return "refused", "timed out"
            saved = Path(d) / "root.ein"
            if not saved.is_file():
                return "refused", first(p.stderr)
            got = sorted(set(re.findall(r"^\(module (\S+)", saved.read_text(), re.M)))
        if "error" in r:
            return "differs", f"the engine loads it with {got}; the script refused it: {r['error']}"
        if got != r["modules"]:
            return "differs", f"engine {got}, script {r['modules']}"
        return "loads", ""

    with cf.ThreadPoolExecutor(jobs) as ex:
        for r, (status, why) in zip(records, ex.map(one, records)):
            r["engine"], r["engine_line"] = status, why


def first(text: str) -> str:
    for ln in text.splitlines():
        if ln.strip():
            return ln.strip()[:240]
    return ""


def table_of(counter: Counter, n: int = 15) -> list[str]:
    return [f"| `{k}` | {v} |" for k, v in counter.most_common(n)]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=os.environ.get("EIN_BIN", str(REPO / "ein.rs/target/release/ein")))
    ap.add_argument("--no-engine", action="store_true",
                    help="count every program the script reads, the engine asked nothing")
    ap.add_argument("--jobs", type=int, default=8)
    a = ap.parse_args()
    OUT.mkdir(exist_ok=True)

    corpus = corpus_programs()
    einaf = einaf_programs()
    records = []
    for path, group in corpus + einaf:
        r = analyse(path)
        r["group"] = group
        records.append(r)
    if not a.no_engine:
        engine(records, a.bin, a.jobs)
    (OUT / "census.json").write_text(json.dumps(records, indent=1, default=list))

    def loads(r):
        return "error" not in r and r.get("engine", "loads") == "loads"

    ok = [r for r in records if loads(r) and r["group"] != "einaf"]
    ea = [r for r in records if loads(r) and r["group"] == "einaf"]
    err = [r for r in records if not loads(r)]
    refused = [r for r in records if r.get("engine") == "refused"]
    differs = [r for r in records if r.get("engine") == "differs"]
    lib = [r for r in ok if r["program"].startswith("stdlib/")]
    progs = [r for r in ok if not r["program"].startswith("stdlib/")]
    importing = [r for r in progs if r["has_import"]]

    def names(rs):
        return [r["program"] for r in rs]

    def count(label, rs, md, listing=True, limit=None):
        md.append(f"- **{label}**: {len(rs)}")
        if listing and rs:
            shown = rs if limit is None else rs[:limit]
            md.append("  <details><summary>the programs</summary>\n")
            md.extend(f"  - `{x}`" for x in names(shown))
            if limit is not None and len(rs) > limit:
                md.append(f"  - … and {len(rs) - limit} more (`out/census.json`)")
            md.append("\n  </details>")

    md = ["# S2.2g.1 census", "",
          f"Read by `census.py` from the tree it stands in"
          + (", no engine asked" if a.no_engine else f", the engine asked whether each loads (`{a.bin} --version`: "
             f"`{subprocess.run([a.bin, '--version'], capture_output=True, text=True).stdout.splitlines()[-1].strip()}`)")
          + f". Corpus entries read: {len(corpus)} (every group but `parse-negative` and `load-negative`); "
          f"EinAf's programs read: {len(einaf)}.", ""]
    md.append(f"- corpus programs counted: {len(ok)}, of which library modules (`stdlib/`) {len(lib)} and programs "
              f"{len(progs)}; programs with an import line of their own: {len(importing)}, the rest having "
              f"`std.core` alone; EinAf's programs counted: {len(ea)}")
    if a.no_engine:
        md.append(f"- the script refused: {len(err)}" + (": " + "; ".join(f"`{r['program']}` ({r['error']})" for r in err) if err else ""))
    else:
        md.append(f"- left out, the engine refusing them at load (`ein solve --no-search`): {len(refused)}, every one "
                  f"a witness of a refusal (corpus `regression` entries and EinAf's invalid fixtures); the script "
                  f"refused {sum(1 for r in refused if 'error' in r)} of them too")
        md.append(f"- every other program's modules, as the engine's saved file (`--dump-answer`) carries them, "
                  f"against the script's: {len(ok) + len(ea)} agree, {len(differs)} differ"
                  + ("".join(f"\n  - `{r['program']}`: {r['engine_line']}" for r in differs)))
        (OUT / "engine.txt").write_text("\n".join(f"{r['program']}\t{r['engine']}\t{r['engine_line']}" for r in records) + "\n")
    md.append("")

    # The three readings, at a glance.
    def constants(r):
        return bool(r["C1_main_module"] or r["C1_module_module"])

    def declarator(r):
        return bool(r["C2_reads"])

    def kernel(r):
        return bool(r["C2k_module_declares"])

    def writes_declared(r):
        return bool(r["C3_main_writes"])

    md += ["## At a glance", "",
           "Of the corpus's programs (library modules apart) and EinAf's, how many each reading would reach: a "
           "module-scoped constant (C1, either kind of meeting), a module-scoped declarator read by rules (C2) or by "
           "the kernel (C2k), and a module that hid its declared names (the program writes one, C3).", "",
           "| | corpus programs | of them importing | EinAf's |", "|---|---|---|---|",
           f"| counted | {len(progs)} | {len(importing)} | {len(ea)} |"]
    for label, sel in [("C1 constants", constants), ("C2 declarations read by a rule across files", declarator),
                       ("C2k a module declares a relation", kernel), ("C3 writes a module's declared name", writes_declared),
                       ("any of the four", lambda r: constants(r) or declarator(r) or kernel(r) or writes_declared(r)),
                       ("C1 or C2, the two that change what a rule matches", lambda r: constants(r) or declarator(r))]:
        md.append(f"| {label} | {sum(1 for r in progs if sel(r))} | {sum(1 for r in importing if sel(r))} | "
                  f"{sum(1 for r in ea if sel(r))} |")
    untouched = [r for r in importing if not (constants(r) or declarator(r) or kernel(r) or writes_declared(r))]
    count("importing programs none of the four reaches", untouched, md, limit=40)
    md.append("")

    # C1
    md += ["## C1 — constants that meet across files", ""]
    c1 = [r for r in progs if r["C1_main_module"]]
    count("programs in which a constant the program writes is one a module writes", c1, md, limit=40)
    by_kind = {k: [r for r in progs if any(k in v["kinds"] for v in r["C1_main_module"].values())]
               for k in ("object", "label", "relation", "term")}
    count("… of them, met as an object (a name in an argument's place)", by_kind["object"], md, listing=False)
    count("… met as a label of a declaration", by_kind["label"], md, listing=False)
    count("… met as the relation of a literal, which nobody declares", by_kind["relation"], md, listing=False)
    count("… met as the head of a fact that stands as an argument, which nobody declares", by_kind["term"], md, listing=False)
    lit = [r for r in progs if any(v["match_literal_in"] for v in r["C1_main_module"].values())]
    lit_mod = [r for r in progs if any(any(f != "<main>" for f in v["match_literal_in"]) for v in r["C1_main_module"].values())]
    lit_main = [r for r in progs if any("<main>" in v["match_literal_in"] for v in r["C1_main_module"].values())]
    count("… in which a rule's `:match` writes the constant as a literal, of one file or the other", lit, md, limit=40)
    count("…… a module's rule matching a literal the program writes", lit_mod, md, limit=40)
    count("…… a program's rule matching a literal a module writes", lit_main, md, limit=40)
    md.append("")
    cc = Counter(c for r in progs for c in r["C1_main_module"])
    md += ["The constants met in most programs (program ↔ module):", "", "| constant | programs |", "|---|---|"]
    md += table_of(cc, 25)
    md.append("")
    rel = defaultdict(set)
    for r in progs + ea:
        for c, v in r["C1_main_module"].items():
            if "relation" in v["kinds"] or "term" in v["kinds"]:
                for f in v["files"]:
                    if f != "<main>":
                        rel[(c, f)].add(r["program"])
    md += ["Every relation nobody declares (or head of a fact as an argument) that a program and a module both "
           "write, by programs (corpus and EinAf):", "", "| name | module | programs |", "|---|---|---|"]
    md += [f"| `{c}` | `{f}` | {len(ps)} |" for (c, f), ps in sorted(rel.items(), key=lambda kv: (-len(kv[1]), kv[0]))]
    md.append("")
    modules_met = Counter(m for r in progs for m in {f for v in r["C1_main_module"].values() for f in v["files"] if f != "<main>"})
    md += ["The modules whose constants a program meets, by programs:", "", "| module | programs |", "|---|---|"]
    md += table_of(modules_met, 30)
    md.append("")
    mm = [r for r in progs if r["C1_module_module"]]
    count("programs in which two modules write one constant", mm, md, listing=False)
    libpairs = defaultdict(set)
    for r in ok:
        # A library module read as a program: its own text is the main file.
        me = ("std." + ".".join(Path(r["program"]).relative_to("stdlib").with_suffix("").parts)
              if r["program"].startswith("stdlib/") else None)
        for c, v in list(r["C1_module_module"].items()) + (list(r["C1_main_module"].items()) if me else []):
            fs = sorted({me if f == "<main>" else f for f in v["files"]})
            for x in range(len(fs)):
                for y in range(x + 1, len(fs)):
                    if fs[x].startswith("std.") and fs[y].startswith("std."):
                        libpairs[(fs[x], fs[y])].add(c)
    md += ["", "Pairs of library modules that write one constant, over every program two of them meet in (and each "
           "module read as a program):", "", "| modules | constants | examples |", "|---|---|---|"]
    for k in sorted(libpairs, key=lambda k: (-len(libpairs[k]), k)):
        cs = sorted(libpairs[k])
        md.append(f"| {' · '.join(f'`{x}`' for x in k)} | {len(cs)} | {' '.join(f'`{x}`' for x in cs[:8])}{' …' if len(cs) > 8 else ''} |")
    md.append("")
    mwd = [r for r in progs if r["C1_module_writes_main_declared"]]
    count("programs in which a module writes, undeclared, a name the program declares", mwd, md, limit=40)
    md.append("")

    # C2
    md += ["## C2 — declarations read across files", ""]
    c2 = [r for r in progs if r["C2_reads"]]
    count("programs in which a rule of one file reads a declaration another file writes", c2, md, limit=40)
    m2p = [r for r in progs if any(x["reader"] != "<main>" and x["declarer"] == "<main>" for x in r["C2_reads"])]
    p2m = [r for r in progs if any(x["reader"] == "<main>" and x["declarer"] != "<main>" for x in r["C2_reads"])]
    m2m = [r for r in progs if any(x["reader"] != "<main>" and x["declarer"] != "<main>" for x in r["C2_reads"])]
    count("… a module's rule reading the program's declarations", m2p, md, listing=False)
    count("… the program's rule reading a module's declarations", p2m, md, limit=40)
    count("… a module's rule reading another module's declarations", m2m, md, listing=False)
    readers = Counter(x for r in progs for x in {y["reader"] for y in r["C2_reads"] if y["reader"] != "<main>"})
    rules = defaultdict(set)
    for r in progs:
        for y in r["C2_reads"]:
            if y["reader"] != "<main>":
                rules[y["reader"]].add(y["rule"].rsplit(".", 1)[-1] + (" (parameters)" if y["parameters"] else ""))
    md += ["", "The modules whose rules read another file's declarations, by programs:", "",
           "| module | programs | its rules that do |", "|---|---|---|"]
    md += [f"| `{k}` | {v} | {' '.join(f'`{x}`' for x in sorted(rules[k]))} |" for k, v in readers.most_common()]
    md.append("")
    c2k = [r for r in progs if r["C2k_module_declares"]]
    count("programs that import a module that declares a relation (the kernel reads that declaration today)", c2k, md, listing=False)
    md.append("")

    # C3
    md += ["## C3 — the public face", ""]
    used = defaultdict(lambda: defaultdict(set))
    for r in progs + ea:
        for m, d in r["C3_main_writes"].items():
            for n, how in d.items():
                used[m][n].add(r["program"])
    md += ["Per library module: its declared names, and how many of them some program (corpus or EinAf) writes.", "",
           "| module | declared | written by a program | of them rules | programs |", "|---|---|---|---|---|"]
    lib_decl = {}
    for r in lib:
        me = "std." + ".".join(Path(r["program"]).relative_to("stdlib").with_suffix("").parts)
        prog = Program(REPO / r["program"])
        lib_decl[me] = {f"{me}.{s}" if s not in RESERVED else s: k for s, k in prog.files[0].declared.items()}
    for me in sorted(lib_decl):
        d = lib_decl[me]
        w = {n for n in used.get(me, {})}
        rules_w = {n for n in w if d.get(n) == "rule"}
        progs_n = len(set().union(*used[me].values())) if me in used else 0
        md.append(f"| `{me}` | {len(d)} | {len(w)} | {len(rules_w)} | {progs_n} |")
    md.append("")
    cw = [r for r in progs if r["C3_circuit_written"].get("<main>")]
    count("programs that write a relation of a module's circuit (its rules conclude and read it, it states no fact of it)",
          cw, md, limit=40)
    circ_names = Counter(n for r in progs for m, ns in r["C3_circuit_written"].get("<main>", {}).items() for n in ns)
    if circ_names:
        md += ["", "| circuit relation | programs |", "|---|---|"] + table_of(circ_names, 25)
    md.append("")
    lib_circ = defaultdict(set)
    for r in ok:
        for who, d in r["C3_circuit_written"].items():
            if who == "<main>":
                if not r["program"].startswith("stdlib/"):
                    continue
                who = "std." + ".".join(Path(r["program"]).relative_to("stdlib").with_suffix("").parts)
            for m, ns in d.items():
                lib_circ[(who, m)] |= set(ns)
    md += ["What each library module writes of the other library modules' declared names (its own text read as a "
           "program):", "", "| module | writes of | names |", "|---|---|---|"]
    for r in lib:
        me = "std." + ".".join(Path(r["program"]).relative_to("stdlib").with_suffix("").parts)
        for m, d in sorted(r["C3_main_writes"].items()):
            ns = sorted(n.rsplit(".", 1)[-1] for n in d)
            md.append(f"| `{me}` | `{m}` | {len(ns)}: {' '.join(f'`{n}`' for n in ns[:12])}{' …' if len(ns) > 12 else ''} |")
    md.append("")
    md += ["Library modules that write another module's circuit (a relation concluded by another module's rule, "
           "`std.math.positional`'s through a base's macro call, is not counted as a circuit):", "",
           "| module | writes the circuit of | relations |", "|---|---|---|"]
    for (who, m), ns in sorted(lib_circ.items()):
        md.append(f"| `{who}` | `{m}` | {len(ns)}: {' '.join(f'`{n}`' for n in sorted(ns)[:8])}{' …' if len(ns) > 8 else ''} |")
    md.append("")
    sd = [r for r in progs if r["C3_states_derived"]]
    count("programs that state facts of a library relation the library only derives (Q-M1f.319's case)", sd, md, limit=40)
    sdn = Counter(n for r in progs for n in r["C3_states_derived"])
    if sdn:
        md += ["", "| relation | programs |", "|---|---|"] + table_of(sdn, 25)
    md.append("")
    so = [r for r in progs if r["C3_states_of_module"]]
    count("programs that state facts of a relation a module declares", so, md, listing=False)
    son = defaultdict(set)
    meta = {}
    for r in progs + ea:
        for n, v in r["C3_states_of_module"].items():
            son[n].add(r["program"])
            meta[n] = v
    md += ["", "Every relation a module declares that a program (corpus or EinAf) states facts of: whether a rule of "
           "the library concludes it by its name, and whether the library states facts of it too:", "",
           "| relation | programs | the library concludes it | the library states it |", "|---|---|---|---|"]
    md += [f"| `{n}` | {len(ps)} | {'yes' if meta[n]['concluded'] else 'no'} | {'yes' if meta[n]['module_states'] else 'no'} |"
           for n, ps in sorted(son.items(), key=lambda kv: (-len(kv[1]), kv[0]))]
    md.append("")
    ra = [r for r in progs if r["C3_rules_activated"]]
    count("programs that write a fact of a module's rule's name (an activator)", ra, md, listing=False)
    md.append("")

    # C4, C5
    md += ["## C4, C5", ""]
    c4 = [r for r in ok + ea if r["C4_reexports"]]
    count("programs and modules that list from a module a name it binds through its own import (Q-M1f.250 through a lower module)",
          c4, md, limit=40)
    re_ = sorted({tuple(x) for r in ok + ea for x in r["C4_reexports"]})
    if re_:
        md += ["", "| file | lists from | name | bound to |", "|---|---|---|---|"]
        md += [f"| `{a}` | `{b}` | `{c}` | `{d}` |" for a, b, c, d in re_[:30]]
    c5 = [r for r in progs if r["C5_core"]]
    count("programs that write a name of `std.core`", c5, md)
    md.append("")

    # P2.3
    md += ["## P2.3's programs", ""]
    p23 = [r for r in ok + ea if re.search(r"(examples/zebra|einaf/contract/zebra/)", r["program"])]
    md += ["| program | modules | C1 constants met (program ↔ module) | C2 declarations read across | C3 circuit written | states what the library derives |",
           "|---|---|---|---|---|---|"]
    for r in p23:
        md.append(f"| `{r['program']}` | {' '.join(f'`{m}`' for m in r['modules'])} | "
                  f"{len(r['C1_main_module'])}: {' '.join(f'`{c}`' for c in sorted(r['C1_main_module'])[:6])} | "
                  f"{len(r['C2_reads'])}: {' '.join(sorted({x['reader'] + '→' + x['declarer'] for x in r['C2_reads']}))} | "
                  f"{sum(len(v) for v in r['C3_circuit_written'].get('<main>', {}).values())} | "
                  f"{' '.join(f'`{x}`' for x in r['C3_states_derived'])} |")
    md.append("")
    md += ["EinAf's programs, as the corpus's:", ""]
    for label, sel in [("C1", lambda r: r["C1_main_module"]), ("C1, a literal of a rule", lambda r: any(v["match_literal_in"] for v in r["C1_main_module"].values())),
                       ("C2", lambda r: r["C2_reads"]), ("C3 circuit", lambda r: r["C3_circuit_written"].get("<main>")),
                       ("Q-M1f.319", lambda r: r["C3_states_derived"])]:
        count(f"{label}, of {len(ea)} EinAf programs", [r for r in ea if sel(r)], md, listing=False)
    md.append("")

    # The graph
    g = stdlib_graph()
    md += ["## The standard library's import graph", "",
           f"- modules: {len(g['modules'])}; import edges: {g['edge_count']}; the most modules below one module, directly or not: {g['height']}",
           f"- bottoms (import nothing): {' '.join(f'`{m}`' for m in g['bottoms'])}",
           f"- tops (no module imports them): {' '.join(f'`{m}`' for m in g['tops'])}",
           f"- pairs of modules: {g['pairs']}; with no common upper bound in the library: {g['pairs_with_no_common_upper_bound']}; "
           f"with no common lower bound: {g['pairs_with_no_common_lower_bound']}",
           f"- modules that import `std.core`: {' '.join(g['core_imported_by']) or 'none'}", "",
           "| module | imports |", "|---|---|"]
    md += [f"| `{m}` | {' '.join(f'`{x}`' for x in g['edges'][m]) or '—'} |" for m in g["modules"]]
    md.append("")

    (OUT / "census.md").write_text("\n".join(md) + "\n")
    print(f"wrote {OUT / 'census.md'} and {OUT / 'census.json'}: {len(ok)} corpus programs, {len(ea)} EinAf programs, "
          f"{len(err)} left out ({len(differs)} whose modules differ from the engine's)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
