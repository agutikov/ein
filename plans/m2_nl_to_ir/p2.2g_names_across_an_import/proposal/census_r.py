#!/usr/bin/env python3
"""S2.2g.2's companion to S2.2g.1's census: what the proposal's designs would
refuse or move that the census does not count.

    python3 ../census/census.py          # first: writes ../census/out/census.json
    python3 census_r.py                  # then: writes out/census_r.md, out/census_r.json

It reads every program S2.2g.1's census reads (the corpus but its
`parse-negative` and `load-negative` groups, and EinAf's programs apart),
keeps those the census's engine run loaded (`census.json`, `engine` =
`loads`), and resolves each one's names with the census's own reader
(`census.Program`, `census.occurrences`), as the loader resolves them today.
The engine is asked nothing here.

**What is counted**, per program and per library module:

- **S, a short name a module of the file declares, written unbound.** A short
  name a file writes (no dot), which a module *the file itself* imports
  declares, and which the file neither lists from an import nor declares: it
  is the file's own today, in silence (Q-M1f.236), and the proposal's
  recommended design refuses it (*explicit shadowing*). Counted in the main
  file of each program, and in each library module apart; std.core, which
  every program gets with no import line, is not one of a file's imports
  here, and a saved file (`(module …)` forms, which the census's reader takes
  for facts) is left out. Counted too, apart, in the model's own programs:
  the final `program.ein` of each of P2.2's tracked runs, read as written.
- **W, a theory's word.** A name the main file writes as the relation of a
  literal, or as the head of a fact that stands as an argument, which a
  library module also writes so and no file declares: the interface E-170
  names, which the recommended design has the module declare and the program
  list.
- **A, a declaration under an alias's prefix**: the main file declares `a.x`
  where `a` is the alias of one of its imports (Q-M2.43's aliased case, a
  relation of the file's own today).
- **X, a dotted name under another file's alias**: the main file writes
  `p.x`, bound to nothing, where `p` is an alias a module of the program
  writes (E-173's fourth way).

Everything it writes is under `out/`, which git ignores.
"""
from __future__ import annotations

import importlib.util
import json
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
CENSUS = HERE.parent / "census"
OUT = HERE / "out"
MODEL_RUNS = HERE.parents[1] / "p2.2_formalizer"

spec = importlib.util.spec_from_file_location("census", CENSUS / "census.py")
census = importlib.util.module_from_spec(spec)
spec.loader.exec_module(census)

SKIP = census.RESERVED | census.CLAIM_WORDS


def skip(name: str) -> bool:
    return name in SKIP or name.startswith("#")


def one(path: Path) -> dict:
    prog = census.Program(path)
    files = prog.files
    declared = prog.declared_full()
    occ = [census.occurrences(prog, i) for i in range(len(files))]
    rec = {"S_main": [], "S_modules": [], "W": defaultdict(set), "A": [], "X": []}
    # A saved file (`--dump-answer`) holds `(module NAME …)` forms the
    # census's reader reads as facts: its names are not counted under S.
    rec["saved"] = any(form and form[0] == "module" for form in files[0].forms)

    for i, f in enumerate(files):
        if i == 0 and rec["saved"]:
            continue
        for resolved, raw, w, rule in occ[i]:
            if w.startswith("decl-") or skip(raw) or "." in raw:
                continue
            if raw in f.declared or resolved != raw:
                continue
            # The imports the file writes; std.core, which every program gets
            # with no import line, is not one.
            by = sorted({files[j].label for spec, j in f.imports
                         if not spec.get("given") and raw in files[j].declared})
            if by:
                row = (f.label, raw, w, by[0])
                (rec["S_main"] if i == 0 else rec["S_modules"]).append(row)

    module_words = defaultdict(set)
    for k in range(1, len(files)):
        if not (files[k].name or "").startswith("std."):
            continue
        for resolved, raw, w, rule in occ[k]:
            if (w.endswith("-rel") or w.endswith("-term")) and resolved == raw and not skip(raw) \
                    and raw not in declared:
                module_words[raw].add(files[k].label)
    for resolved, raw, w, rule in occ[0]:
        if (w.endswith("-rel") or w.endswith("-term")) and resolved == raw and not skip(raw) \
                and raw not in declared and raw in module_words:
            rec["W"][raw] |= module_words[raw]

    aliases0 = prog.aliases[0]
    for short in files[0].declared:
        if "." in short and short.rsplit(".", 1)[0] in aliases0:
            rec["A"].append(short)
    others = set()
    for k in range(1, len(files)):
        others |= set(prog.aliases[k])
    for resolved, raw, w, rule in occ[0]:
        if "." in raw and resolved == raw and not w.startswith("decl-"):
            prefix = raw.rsplit(".", 1)[0]
            if prefix in others and prefix not in aliases0 and prefix not in prog.by_name:
                rec["X"].append(raw)

    rec["W"] = {k: sorted(v) for k, v in rec["W"].items()}
    rec["S_main"] = sorted(set(rec["S_main"]))
    rec["S_modules"] = sorted(set(rec["S_modules"]))
    rec["A"] = sorted(set(rec["A"]))
    rec["X"] = sorted(set(rec["X"]))
    return rec


def main() -> int:
    loaded = json.loads((CENSUS / "out" / "census.json").read_text())
    OUT.mkdir(exist_ok=True)
    records = []
    for r in loaded:
        if r.get("engine") != "loads":
            continue
        rec = one(census.REPO / r["program"])
        rec["program"] = r["program"]
        rec["group"] = r["group"]
        rec["has_import"] = r.get("has_import", False)
        records.append(rec)
    (OUT / "census_r.json").write_text(json.dumps(records, indent=1, sort_keys=True))

    library = [r for r in records if r["program"].startswith("stdlib/")]
    einaf = [r for r in records if r["group"] == "einaf"]
    corpus = [r for r in records if r not in library and r not in einaf]
    importing = [r for r in corpus if r["has_import"]]

    md = ["# S2.2g.2: what the proposal's designs would refuse or move", "",
          f"Programs read: {len(records)} the census's engine run loaded: {len(corpus)} corpus programs "
          f"({len(importing)} with an import of their own), {len(library)} library modules (`stdlib/`) read as programs, "
          f"{len(einaf)} of EinAf's.", ""]

    def listing(title, rows, show):
        md.append(f"- **{title}**: {len(rows)}")
        if rows:
            md.append("  <details><summary>the programs</summary>")
            md.append("")
            for r in rows:
                md.append(f"  - `{r['program']}`: {show(r)}")
            md.append("")
            md.append("  </details>")

    def s_show(r):
        return ", ".join(f"`{raw}` ({w}, declared by `{m}`)" for _, raw, w, m in r["S_main"])

    md += ["## S — a short name a module of the file declares, written unbound", "",
           f"Saved files (`(module …)` forms), whose names are not counted: "
           f"{sum(1 for r in corpus + einaf if r['saved'])}.", ""]
    listing("corpus programs", [r for r in corpus if r["S_main"]], s_show)
    listing("EinAf's programs", [r for r in einaf if r["S_main"]], s_show)
    names = Counter(raw for r in corpus + einaf for raw in {x[1] for x in r["S_main"]})
    md += ["", "The names, by programs (corpus and EinAf):", "", "| name | declared by | programs |", "|---|---|---|"]
    by_mod = {}
    for r in corpus + einaf:
        for _, raw, _, m in r["S_main"]:
            by_mod[raw] = m
    md += [f"| `{k}` | `{by_mod[k]}` | {v} |" for k, v in names.most_common()]

    # The model's own programs: the final program of each of P2.2's tracked
    # runs, read as written (no engine), its modules from its own directory.
    model, unread = [], []
    for p in sorted(MODEL_RUNS.glob("*/runs/*/*/program.ein")):
        try:
            rec = one(p)
        except (census.LoadRefused, census.ReadError) as e:
            unread.append((str(p.relative_to(census.REPO)), str(e)))
            continue
        rec["program"] = str(p.relative_to(census.REPO))
        model.append(rec)
    md += ["", f"**The model's programs**: the final `program.ein` of each of P2.2's tracked runs "
               f"(`{MODEL_RUNS.relative_to(census.REPO)}/*/runs/*/*/`), {len(model) + len(unread)} in all, "
               f"{len(model)} read and {len(unread)} the reader refuses (a module the run read from "
               f"another directory, or a name it lists that the module does not provide)."]
    listing("the model's programs that write such a name", [r for r in model if r["S_main"]], s_show)
    model_names = Counter(raw for r in model for raw in {x[1] for x in r["S_main"]})
    md += ["", "| name | programs |", "|---|---|"] + [f"| `{k}` | {v} |" for k, v in model_names.most_common()]
    if unread:
        md += ["", "  <details><summary>the model's programs the reader refuses</summary>", ""]
        md += [f"  - `{p}`: {e}" for p, e in unread]
        md += ["", "  </details>"]
    lib_rows = sorted({tuple(x) for r in library for x in r["S_main"]})
    md += ["", f"- **library modules, each read as a program, that write such a name**: "
               f"{len({x[0] for x in lib_rows})}"]
    for label, raw, w, m in lib_rows:
        md.append(f"  - `{label}` writes `{raw}` ({w}), declared by `{m}`")

    md += ["", "## W — a theory's word, written by a program and read by a library module, declared by no file", ""]
    listing("corpus programs", [r for r in corpus if r["W"]],
            lambda r: ", ".join(f"`{k}` ({' '.join(v)})" for k, v in sorted(r["W"].items())))
    listing("EinAf's programs", [r for r in einaf if r["W"]],
            lambda r: ", ".join(f"`{k}` ({' '.join(v)})" for k, v in sorted(r["W"].items())))
    words = Counter(k for r in corpus + einaf for k in r["W"])
    mods = defaultdict(set)
    for r in corpus + einaf:
        for k, v in r["W"].items():
            mods[k] |= set(v)
    md += ["", "| word | read by | programs (corpus and EinAf) |", "|---|---|---|"]
    md += [f"| `{k}` | {' '.join(f'`{m}`' for m in sorted(mods[k]))} | {v} |" for k, v in words.most_common()]

    md += ["", "## A — a declaration under an alias's prefix", ""]
    listing("corpus and EinAf programs", [r for r in corpus + einaf if r["A"]],
            lambda r: ", ".join(f"`{x}`" for x in r["A"]))
    md += ["", "## X — a dotted name under another file's alias", ""]
    listing("corpus and EinAf programs", [r for r in corpus + einaf if r["X"]],
            lambda r: ", ".join(f"`{x}`" for x in r["X"]))
    (OUT / "census_r.md").write_text("\n".join(md) + "\n")
    print(f"wrote {OUT / 'census_r.md'}: S {sum(1 for r in corpus if r['S_main'])} corpus, "
          f"{sum(1 for r in einaf if r['S_main'])} EinAf; W {sum(1 for r in corpus if r['W'])} corpus, "
          f"{sum(1 for r in einaf if r['W'])} EinAf; library modules S {len({x[0] for x in lib_rows})}; "
          f"A {sum(1 for r in corpus + einaf if r['A'])}; X {sum(1 for r in corpus + einaf if r['X'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
