#!/usr/bin/env bash
# P2.2c's report material, written from the binaries into out/ (which git ignores): every command the report quotes,
# its stdout, stderr, exit code and wall time; the renderings, DOT drawn to SVG by Graphviz. No model and no GPU:
# what the model did is replayed from its records. Re-run it on any checkout:
#
#   ./build.sh --engine --einaf
#   plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/report/make_report.sh            # everything; the re-judging is most of it
#   plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/report/make_report.sh --quick    # leaves out the re-judging of
#                     # S2.2c.1's 62 judgements, the scan of every record of P2.2 and EinAf's two test files
#
# EIN_BIN and EINAF_BIN name the binaries (default: the release builds; an einaf built with `cuda` answers the same,
# and CUDA_VISIBLE_DEVICES is empty for every command). Every command runs from the repository's root, with `ein` and
# `einaf` on PATH as those binaries (out/bin/), so each is written as you would type it; out/INDEX.tsv lists each with
# its exit code and seconds, out/NAME.cmd holds it as run, out/NAME.out its stdout and out/NAME.err its stderr.
#
# Two kinds of input. **Committed** (any checkout): P2.2's records under p2.2_formalizer/, EinAf's fixtures, the
# stages' plans, texts and programs, and the episode renamed.s1 (EinAf's fixture). **This host's alone** (git ignores
# them, the user's rule): again/out/ (the calls made again, S2.2c.1), alone/runs/ (the 35 runs, S2.2c.2) and
# tool/runs/ (the nine episodes, S2.2c.3). A command that reads a host's record is skipped where the record is
# missing, and out/SKIPPED.txt says which. At the end the checkout's absolute path is written out of every output.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(git -C "$HERE" rev-parse --show-toplevel)
OUT="$HERE/out"
EIN=${EIN_BIN:-$ROOT/ein.rs/target/release/ein}
EINAF=${EINAF_BIN:-$ROOT/einaf/target/release/einaf}
P=plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone   # the phase, from the root
P22=plans/m2_nl_to_ir/p2.2_formalizer                # P2.2, whose records S2.2c.1 reads
L=$P/loops; A1=$P/again; A2=$P/alone; T=$P/tool      # the stages' folders
FT=einaf/tests/fixtures                               # EinAf's committed fixtures
TPL=$FT/model/chat_template.jinja                     # the model's chat template, as the runtime read it
cd "$ROOT"
OUT=${OUT#"$ROOT"/}

QUICK=0
while [ $# -gt 0 ]; do
  case "$1" in
    --quick) QUICK=1; shift ;;
    -h|--help) sed -n '2,20p' "$HERE/$(basename "$0")"; exit 0 ;;
    *) echo "make_report.sh: unknown option $1" >&2; exit 2 ;;
  esac
done
for b in "$EIN" "$EINAF"; do [ -x "$b" ] || { echo "make_report.sh: no binary $b (./build.sh --engine --einaf)" >&2; exit 2; }; done
command -v dot >/dev/null || { echo "make_report.sh: Graphviz's dot is not on PATH" >&2; exit 2; }
full() { [ "$QUICK" = 0 ]; }

[ "$QUICK" = 0 ] && rm -rf "$OUT"
mkdir -p "$OUT/bin" "$OUT/tmp"
touch "$OUT/INDEX.tsv"
: >"$OUT/SKIPPED.txt"
ln -sf "$EIN" "$OUT/bin/ein"
ln -sf "$EINAF" "$OUT/bin/einaf"
export PATH="$ROOT/$OUT/bin:$PATH"
export TMPDIR="$ROOT/$OUT/tmp"
export CUDA_VISIBLE_DEVICES=""                        # a guard: nothing below touches the GPU, and nothing can
export PYTHONDONTWRITEBYTECODE=1                      # the stages' scripts write no __pycache__ beside themselves
unset EIN_STDLIB

# rel ARG…: the arguments as a shell line, paths from the root, a word with a character the shell reads quoted.
rel() {
  local a out=()
  for a in "$@"; do
    a=${a//"$ROOT/"/}
    if [[ $a =~ ^[A-Za-z0-9_./=:@+-]+$ ]]; then out+=("$a")
    elif [[ $a != *"'"* ]]; then out+=("'$a'")
    elif [[ $a != *[\"\$\`]* ]]; then out+=("\"$a\"")
    else out+=("'${a//\'/\'\\\'\'}'"); fi
  done
  echo "${out[*]}"
}

# run NAME SECONDS CMD...: stdout to out/NAME.out, stderr to .err, exit code to .exit, wall seconds to .time, the
# command as run to .cmd, and a line of out/INDEX.tsv.
run() {
  local name=$1 limit=$2; shift 2
  local base="$OUT/$name"; mkdir -p "$(dirname "$base")"
  rel "$@" >"$base.cmd"
  local t0 t1 code
  t0=$(date +%s.%N)
  timeout "$limit" "$@" >"$base.out" 2>"$base.err"; code=$?
  t1=$(date +%s.%N)
  echo "$code" >"$base.exit"
  awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.2f\n", b - a }' >"$base.time"
  printf '%s\t%s\t%s\t%s\n' "$name" "$code" "$(cat "$base.time")" "$(cat "$base.cmd")" >>"$OUT/INDEX.tsv"
  echo "$(date +%H:%M:%S) $name: exit $code, $(cat "$base.time") s" >&2
}

# have NAME PATH…: whether every PATH is on this host; where one is not, a line of out/SKIPPED.txt.
have() {
  local name=$1 p; shift
  for p in "$@"; do
    if [ ! -e "$p" ]; then echo "$name: skipped, this host holds no $p" >>"$OUT/SKIPPED.txt"; return 1; fi
  done
}

# svg NAME: out/render/NAME.out, one DOT digraph, drawn to out/render/NAME.svg.
svg() {
  local f="$OUT/render/$1"
  dot -Tsvg "$f.out" -o "$f.svg" 2>"$f.dot-err" || echo "dot failed on $f.out" >&2
  [ -s "$f.dot-err" ] || rm -f "$f.dot-err"
}
# view NAME CMD...: an `ein render` command whose stdout is one digraph, run and drawn.
view() { local name=$1; shift; run "render/$name" 300 "$@"; svg "$name"; }
# program NAME FILE: `ein render program FILE`, each of its digraphs a .dot of its own under out/render/NAME/, drawn.
program() {
  local name=$1 file=$2 d="$OUT/render/$1"
  rm -rf "$d"; mkdir -p "$d"
  run "render/$name/render-program" 300 ein render program "$file"
  awk -v pre="$d/" '/^(strict )?digraph /{ g=$0; sub(/^(strict )?digraph /, "", g); sub(/[ {].*$/, "", g); f = pre g ".dot" } f { print > f }' \
    "$d/render-program.out"
  local g
  for g in "$d"/*.dot; do
    [ -e "$g" ] || continue
    dot -Tsvg "$g" -o "${g%.dot}.svg" 2>"${g%.dot}.dot-err" || echo "dot failed on $g" >&2
    [ -s "${g%.dot}.dot-err" ] || rm -f "${g%.dot}.dot-err"
  done
}

# ── The helpers the commands below name, written into out/bin/ ───────────────────────────────────────────────
cat >"$OUT/bin/show-generation" <<'PY'
#!/usr/bin/env python3
"""show-generation RECORD.jsonl [LINE]: one generation of a record (`einaf generate`'s stdout, or a record file and
its line, from 1), as text: its stop, its tokens, the cycle the stop found; then what it wrote, the thinking apart,
the repeated tail marked by characters: the text up to where it starts repeating, one period, and how much more."""
import json, sys

path = sys.argv[1]
n = int(sys.argv[2]) if len(sys.argv) > 2 else 1
d = json.loads([l for l in open(path) if l.strip()][n - 1])
g = d["generation"]
e = g["envelope"]["generation"]
toks = len(e["tokens"]) if isinstance(e.get("tokens"), list) else e.get("thinking", 0) + e.get("answer", 0)
cyc = e.get("cycle")
print(f"request   {d['digest']}")
print(f"stop      {e['stop']}" + (f", a cycle of {cyc['period']} tokens begun at token {cyc['began_at']}" if cyc else ""))
print(f"tokens    {toks} generated ({e.get('thinking', 0)} thinking, {e.get('answer', 0)} answer), "
      f"{e['generation_ms'] / 1000:.1f} s of generation")


def tail_period(t):
    """The shortest period q whose last three repeats are equal, and where the q-periodic tail begins."""
    for q in range(1, len(t) // 3 + 1):
        if t[-q:] == t[-2 * q:-q] == t[-3 * q:-2 * q]:
            k = len(t) - 3 * q
            while k > 0 and t[k - 1] == t[k - 1 + q]:
                k -= 1
            return q, k
    return None, None


for part in ("thinking", "answer"):
    t = g.get(part) or ""
    if not t:
        continue
    print(f"\n── the {part}, {len(t)} characters " + "─" * 40)
    q, k = tail_period(t) if e["stop"] in ("loop", "max-tokens") else (None, None)
    if q is None or len(t) - k < 4 * q:
        print(t)
        continue
    print(t[:k], end="")
    print(f"\n⟦ the text repeats from here: one period of {q} characters ⟧")
    print(t[k:k + q], end="")
    print(f"\n⟦ … the same {q} characters again, {(len(t) - k) / q:.1f} periods in all, "
          f"{len(t) - k - q} characters more, to the stop ({e['stop']}) ⟧")
PY
cat >"$OUT/bin/with-out" <<'PY'
#!/usr/bin/env python3
"""with-out SCRIPT OUTDIR ARGS…: a stage's script run as itself, its `OUT = os.path.join(HERE, "out")` read as
OUTDIR, so that what it writes lands in the report's out/ and not in the stage's."""
import os, sys

script, out, args = sys.argv[1], os.path.abspath(sys.argv[2]), sys.argv[3:]
src = open(script).read()
line = 'OUT = os.path.join(HERE, "out")'
assert src.count(line) == 1, f"{script}: no line {line!r}"
sys.argv = [script] + args
sys.path.insert(0, os.path.dirname(os.path.abspath(script)))
exec(compile(src.replace(line, f"OUT = {out!r}"), script, "exec"), {"__name__": "__main__", "__file__": script})
PY
cat >"$OUT/bin/episode-calls" <<'PY'
#!/usr/bin/env python3
"""episode-calls EPISODE.json: a tool episode call by call, as the model met it: each turn's thinking (its first
and last lines), the line of its program the kernel stopped at (or the count of its forms), what the function
returned (its first lines, or the read-out's rows that say what R is and what each query answers), and the outcome
the record judged."""
import json, re, sys

e = json.load(open(sys.argv[1]))
calls = {str(c["turn"]): c for c in e["calls"]}


def lines(t):
    return [l for l in (t or "").splitlines() if l.strip()]


def short(s, n=150):
    s = " ".join(s.split())
    return s if len(s) <= n else s[:n] + " …"


print(f"{e['id']}: {len(e['turns'])} turns, {len(e['calls'])} calls, {e['generated']} tokens generated, "
      f"ended {e['ended']}, answer {e['answer']!r}")
for t in e["turns"]:
    th = lines(t["thinking"])
    print(f"\nturn {t['n']}  ({t['thinking_tokens']} thinking tokens, {t['answer_tokens']} answer tokens, "
          f"{t['prompt_tokens']} prompt tokens of which {t['reused']} kept)")
    if th:
        print(f"  thinks   “{short(th[0])}”")
        if len(th) > 1:
            print(f"  …ends    “{short(th[-1])}”")
    c = calls.get(str(t["n"]))
    if not c:
        continue
    prog = c["read"]["program"] or ""
    pl = prog.splitlines()
    m = re.match(r"(?:kb load error: )?program\.ein:(\d+):(\d+)", c["reply"])
    if m:
        ln = int(m.group(1))
        print(f"  call {c['n']}   {len(pl)} lines; line {ln}: {short(pl[ln - 1] if ln <= len(pl) else '', 120)}")
    else:
        print(f"  call {c['n']}   {len(pl)} lines, {(c['parsed'] or {}).get('forms', '?')} forms")
    rl = lines(c["reply"])
    if rl and rl[0].startswith("solve ·"):
        keep = [l for l in rl if re.match(r"\s*(states \(k_s\)|universe|query \d|class \d|“)", l)]
    else:
        keep = rl[:4]
    for l in keep:
        print(f"  reply    {short(l, 160)}")
    print(f"  outcome  {c['outcome']} ({short(c['why'], 100)})")
PY
cat >"$OUT/bin/episode-programs" <<'PY'
#!/usr/bin/env python3
"""episode-programs EPISODE.json DIR: each call of a tool episode, DIR/callN/program.ein (the program the model wrote,
as the harness read it) and DIR/callN/reply.recorded.txt (what the episode recorded the function returned)."""
import json, os, sys

e = json.load(open(sys.argv[1]))
for c in e["calls"]:
    d = os.path.join(sys.argv[2], f"call{c['n']}")
    os.makedirs(d, exist_ok=True)
    open(os.path.join(d, "program.ein"), "w").write(c["read"]["program"] or "")
    open(os.path.join(d, "reply.recorded.txt"), "w").write(c["reply"])
    print(f"call{c['n']}  turn {c['turn']}  {c['outcome']:8} {len(c['read']['program'] or '')} characters of program, "
          f"{len(c['reply'])} of reply")
PY
cat >"$OUT/bin/compare-episodes" <<'PY'
#!/usr/bin/env python3
"""compare-episodes REPLAYED.json RECORDED.json…(pairs): an episode replayed with no model against the one recorded,
field for field, but each call's kernel_ms (the kernel's wall time, measured again) and a wall time read back from
JSON in its last digit."""
import json, sys


def diffs(a, b, path=""):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            yield from diffs(a.get(k), b.get(k), f"{path}.{k}")
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from diffs(x, y, f"{path}[{i}]")
    elif a != b:
        if path.endswith(".kernel_ms"):
            return
        if isinstance(a, float) and isinstance(b, float) and abs(a - b) <= 1e-6 * max(abs(a), abs(b)):
            return
        yield path


args = sys.argv[1:]
bad = 0
for replayed, recorded in zip(args[::2], args[1::2]):
    a, b = json.load(open(replayed)), json.load(open(recorded))
    d = list(diffs(a, b))
    bad += bool(d)
    print(f"{b['id']:24} {len(b['turns'])} turns, {len(b['calls'])} calls, ended {b['ended']}: "
          + ("the episode recorded, but the kernel's wall times" if not d else "DIFFERS at " + ", ".join(d[:8])))
print(f"{len(args) // 2} episodes replayed; {len(args) // 2 - bad} as recorded")
sys.exit(1 if bad else 0)
PY
cat >"$OUT/bin/replies-again" <<'PY'
#!/usr/bin/env python3
"""replies-again DIR…: in each DIR/callN/ (episode-programs' layout), `einaf tool-probe reply program.ein`, run in that
directory as the harness names the file, set against reply.recorded.txt byte for byte."""
import os, subprocess, sys

same = total = 0
for root in sys.argv[1:]:
    for call in sorted(os.listdir(root), key=lambda c: int(c[4:])):
        d = os.path.join(root, call)
        p = subprocess.run(["einaf", "tool-probe", "reply", "program.ein"], cwd=d, capture_output=True, text=True)
        open(os.path.join(d, "reply.txt"), "w").write(p.stdout)
        rec = open(os.path.join(d, "reply.recorded.txt")).read()
        total += 1
        ok = p.stdout == rec or p.stdout == rec + "\n"
        same += ok
        if not ok:
            print(f"{d}: DIFFERS from the recorded reply")
print(f"{total} programs: the reply today is the recorded one, byte for byte, in {same}")
sys.exit(0 if same == total else 1)
PY
cat >"$OUT/bin/replay-alone" <<'PY'
#!/usr/bin/env python3
"""replay-alone PLAN.jsonl RUNS OUT: each run of S2.2c.2's plan answered from its record with no model (`einaf
generate --replay`, its request taken whole from the plan), the generation set against the record's, field for
field, but a wall time read back from JSON in its last digit."""
import json, os, subprocess, sys



def diffs(a, b, path=""):
    """Where two generations differ, but a float read back from JSON in its last digit (a wall time)."""
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            yield from diffs(a.get(k), b.get(k), f"{path}.{k}")
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from diffs(x, y, f"{path}[{i}]")
    elif a != b and not (isinstance(a, float) and isinstance(b, float) and abs(a - b) <= 1e-6 * max(abs(a), abs(b))):
        yield path


plan, runs, out = sys.argv[1:4]
os.makedirs(out, exist_ok=True)
same = 0
rows = [json.loads(l) for l in open(plan)]
for r in rows:
    req = os.path.join(out, r["id"] + ".json")
    json.dump(r["request"], open(req, "w"))
    p = subprocess.run(["einaf", "generate", "--replay", os.path.join(runs, r["id"] + ".jsonl"), req],
                       capture_output=True, text=True)
    got = json.loads(p.stdout.splitlines()[0])["generation"] if p.returncode == 0 and p.stdout.strip() else None
    rec = json.loads(open(os.path.join(runs, r["id"] + ".jsonl")).readline())["generation"]
    ok = got is not None and not list(diffs(got, rec))
    same += ok
    e = rec["envelope"]["generation"]
    ans = " ".join((rec.get("answer") or "").split())
    print(f"{r['id']:28} {'same' if ok else 'DIFFERS'}  {e['stop']:11} {e['thinking']:6} thinking {e['answer']:6} answer  "
          f"{(ans[:90] + '…') if len(ans) > 90 else ans}")
print(f"{len(rows)} runs replayed with no model; the generation the record's in {same}")
sys.exit(0 if same == len(rows) else 1)
PY
chmod +x "$OUT"/bin/*

{
  echo "written by make_report.sh on $(date '+%Y-%m-%d %H:%M %Z')$([ "$QUICK" = 1 ] && echo ', --quick')"
  echo "checkout   $(git rev-parse HEAD) ($(git log -1 --format=%s | cut -c1-60)…)"
  echo "code       last commit under ein.rs/ or stdlib/: $(git log -1 --format='%h' -- ein.rs stdlib); under einaf/src, einaf/Cargo.*: $(git log -1 --format='%h' -- einaf/src einaf/Cargo.toml einaf/Cargo.lock); under einaf/: $(git log -1 --format='%h' -- einaf)"
  echo "code dirty $(git status --short -- einaf ein.rs stdlib | wc -l) paths under einaf/, ein.rs/, stdlib/"
  echo "ein        $(rel "$EIN"), built $(date -r "$EIN" '+%Y-%m-%d %H:%M')"; "$EIN" --version | sed "s|$ROOT/||; s/^/           /"
  echo "einaf      built $(date -r "$EINAF" '+%Y-%m-%d %H:%M'), $(du -h "$EINAF" | cut -f1); $(ldd "$EINAF" 2>/dev/null | grep -q libcuda && echo 'linked with CUDA (the cuda feature)' || echo 'no CUDA, no llama (no feature)')"
  echo "graphviz   $(dot -V 2>&1)"
  echo "python     $(python3 --version 2>&1), numpy $(python3 -c 'import numpy; print(numpy.__version__)' 2>/dev/null || echo 'absent')"
  echo "power      AC online=$(cat /sys/class/power_supply/A*/online 2>/dev/null | head -1)"
  echo "gpu        $(nvidia-smi --query-compute-apps=pid,process_name --format=csv,noheader 2>/dev/null | tr '\n' ';' || echo 'no nvidia-smi'); CUDA_VISIBLE_DEVICES is empty for every command"
  echo "records    this host's: again/out $( [ -d $A1/out ] && echo yes || echo no), alone/runs $( [ -d $A2/runs ] && echo yes || echo no), tool/runs $( [ -d $T/runs ] && echo yes || echo no)"
} >"$OUT/RUN.txt"

# ── S2.2c.1 — a generation that ends ─────────────────────────────────────────────────────────────────────────
# The stop over one record of P2.2 (youngest's three calls; the second ran to its budget), with no model.
run s1/scan-youngest                60 bash -c "zcat $P22/steps/runs/steps/youngest/calls.jsonl.gz | einaf loops scan --name youngest -"
# The stop over every record of P2.2 (loops/scan.sh's loop, into out/), the stage's tables written again from it and
# set against the committed ones.
if full; then
  run s1/scan-all                   600 bash -c "cd $P22 && find . -name '*.jsonl*' -not -path './report/out/*' -not -path './from_text/replayed/*' | sort | while read -r f; do case \$f in *.gz) zcat \"\$f\" | einaf loops scan --name \"\$f\" - ;; *) einaf loops scan \"\$f\" ;; esac; done"
  run s1/scan-all-tables            300 python3 $L/analyse.py $OUT/s1/scan-all.out
  run s1/scan-all-tables-diff       60 diff $L/tables.md $OUT/s1/scan-all-tables.out
fi
run s1/invariance                   60 python3 $L/invariance.py
full && run s1/test-loops           900 cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test loops -- --nocapture
# One call that looped, youngest's step 2 (the call a1 of again/plan.tsv): its request as P2.2 recorded it, answered
# by P2.2's record (the budget's generation) and by each condition's record (S2.2c.1's calls made again), no model.
mkdir -p "$OUT/s1/a1"
zcat $P22/steps/runs/steps/youngest/calls.jsonl.gz >"$OUT/s1/a1/budget-record.jsonl"
sed -n 2p "$OUT/s1/a1/budget-record.jsonl" | python3 -c 'import json, sys; json.dump(json.loads(sys.stdin.read())["request"], sys.stdout)' >"$OUT/s1/a1/a1.json"
run s1/a1-budget                    60 einaf generate --replay $OUT/s1/a1/budget-record.jsonl $OUT/s1/a1/a1.json
run s1/a1-budget-text               60 show-generation $OUT/s1/a1-budget.out
for c in stop stop-bound stop-dry; do
  if have s1/a1-$c $A1/out/$c.jsonl; then
    run s1/a1-$c                    60 einaf generate --replay $A1/out/$c.jsonl --under $A1/conditions/$c.json $OUT/s1/a1/a1.json
    run s1/a1-$c-text               60 show-generation $OUT/s1/a1-$c.out
  fi
done
run s1/a1-conditions                60 bash -c "for c in $A1/conditions/*.json; do echo \"== \$c\"; cat \"\$c\"; echo; done"
# Every judgement of S2.2c.1 made again on today's binaries: again/judge.py (each row's run answered in order up to
# its call, the call's generation in its place) and again/analyse.py, into out/s1/again/; the tables set against the
# committed ones.
if full && have s1/again-judge $A1/out/stop.jsonl $A1/out/stop-bound.jsonl $A1/out/stop-dry.jsonl $A1/out/bound.jsonl; then
  mkdir -p "$OUT/s1/again"
  for c in stop stop-bound stop-dry; do
    ln -sf "$ROOT/$A1/out/$c.jsonl" "$OUT/s1/again/$c.jsonl"; ln -sf "$ROOT/$A1/out/$c.order" "$OUT/s1/again/$c.order"
  done
  ln -sf "$ROOT/$A1/out/bound.jsonl" "$OUT/s1/again/bound.jsonl"
  # one condition at a time: a judgement of the one shot's `unused` holds some 10 GB while it describes R, and four
  # at once once ran this host out of memory
  for c in budget stop stop-bound stop-dry; do
    run s1/again-judge-$c           5400 with-out $A1/judge.py $OUT/s1/again --einaf $EINAF --only $c
  done
  run s1/again-tables              300 with-out $A1/analyse.py $OUT/s1/again
  run s1/again-tables-diff          60 diff $A1/tables.md $OUT/s1/again-tables.out
  # youngest's step 2 as its stage read it, under each condition (the in-order records the re-judging wrote)
  for c in budget stop stop-bound stop-dry; do
    rm -rf "$OUT/s1/a1/judged-$c"
    run s1/a1-judged-$c             300 einaf steps run $P22/steps/texts/youngest.txt --id youngest --answer-line generic \
        --out $OUT/s1/a1/judged-$c --replay-in-order $OUT/s1/again/judged/$c/r01/in-order.jsonl
  done
  rm -rf "$OUT/s1/r07"
  run s1/r07-stop-bound             300 einaf steps run $P22/steps/texts/pencils.txt --id pencils --answer-line word \
      --out $OUT/s1/r07 --replay-in-order $OUT/s1/again/judged/stop-bound/r07/in-order.jsonl
fi

# ── S2.2c.2 — the model alone ────────────────────────────────────────────────────────────────────────────────
run s2/unseen-search-check          120 python3 $A2/unseen_search.py --check
run s2/difficulty                   60 python3 $A2/difficulty.py
run s2/plan-check                   60 python3 $A2/plan.py --check
run s2/test-programs                120 ein test $A2/programs/renamed.ein $A2/programs/unseen.ein
run s2/solve-renamed                300 ein solve $A2/programs/renamed.ein
run s2/solve-unseen                 300 ein solve $A2/programs/unseen.ein
run s2/solve-zebra3.1               300 ein solve examples/zebra3.1.ein
run s2/unseen-maximal               300 ein solve $A2/programs/unseen.ein --maximal
run s2/outcome-renamed              120 einaf outcome $A2/programs/renamed.ein --single
run s2/outcome-unseen               120 einaf outcome $A2/programs/unseen.ein --single
# E-150: the kernel on the Zebra text's two edits, the target shape by hand with sentence (15) dropped or one added.
grep -v 'lives-next-to Norwegian Blue' examples/zebra3.1.ein >"$OUT/s2/zebra3.1-minus-15.ein"
sed '/lives-next-to Norwegian Blue/a (drinks Norwegian Milk :source "The Norwegian drinks milk.")' examples/zebra3.1.ein >"$OUT/s2/zebra3.1-contradiction.ein"
run s2/edits-diff                   60 bash -c "diff examples/zebra3.1.ein $OUT/s2/zebra3.1-minus-15.ein; diff examples/zebra3.1.ein $OUT/s2/zebra3.1-contradiction.ein; true"
run s2/outcome-minus-15             300 einaf outcome $OUT/s2/zebra3.1-minus-15.ein --single
run s2/solve-minus-15               600 ein solve $OUT/s2/zebra3.1-minus-15.ein
run s2/outcome-contradiction        300 einaf outcome $OUT/s2/zebra3.1-contradiction.ein --single
run s2/solve-contradiction          300 ein solve $OUT/s2/zebra3.1-contradiction.ein
# The prompt the model alone was given (the plan's request whole, rendered by the model's template), and its runs
# answered again from their records.
mkdir -p "$OUT/s2/requests"
python3 -c 'import json, os, sys
for l in open(sys.argv[1]):
    r = json.loads(l)
    json.dump(r["request"], open(os.path.join(sys.argv[2], r["id"] + ".json"), "w"))' $A2/plan.jsonl "$OUT/s2/requests"
run s2/prompt-renamed               60 einaf render --template $TPL $OUT/s2/requests/renamed.chain.s1.json
run s2/request-renamed-chain        60 python3 -c 'import json, sys; r = json.load(open(sys.argv[1])); r["prompt"]["messages"][0]["content"] = "…"; print(json.dumps(r, indent=1))' $OUT/s2/requests/renamed.chain.s1.json
for id in zebra.chain.s1 zebra.chain.s5 renamed.chain.s1 renamed.chain.s3 unseen.chain.s2 zebra-minus-15.chain.s5 zebra-contradiction.chain.s5 zebra.greedy zebra.off; do
  have s2/replay-$id $A2/runs/$id.jsonl && run s2/replay-$id 60 einaf generate --replay $A2/runs/$id.jsonl $OUT/s2/requests/$id.json
done
have s2/replay-all $A2/runs/zebra.chain.s1.jsonl && run s2/replay-all 600 replay-alone $A2/plan.jsonl $A2/runs $OUT/s2/replayed
if have s2/show $A2/runs/zebra.chain.s5.jsonl; then
  run s2/show-zebra.chain.s5        60 python3 $A2/judge.py --show zebra.chain.s5 --tail 300
  run s2/show-renamed.chain.s3      60 python3 $A2/judge.py --show renamed.chain.s3 --tail 1500
  run s2/show-zebra-minus-15.chain.s5 60 python3 $A2/judge.py --show zebra-minus-15.chain.s5 --tail 600
  run s2/show-zebra.greedy          60 python3 $A2/judge.py --show zebra.greedy --tail 800
  run s2/tables                     120 python3 $A2/judge.py
  run s2/tables-diff                60 diff $A2/tables.md $OUT/s2/tables.out
fi

# ── S2.2c.3 — the tool, probed ───────────────────────────────────────────────────────────────────────────────
run s3/plan-check                   120 env EINAF=$EINAF python3 $T/plan.py --check
run s3/declaration                  60 einaf tool-probe declaration
run s3/declaration-json             60 einaf tool-probe declaration --json
run s3/request-renamed.s1           60 einaf tool-probe request --text $A2/texts/renamed.txt --line $A2/texts/renamed.line.txt \
    --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60
run s3/prompt-renamed.s1            60 einaf render --template $TPL $OUT/s3/request-renamed.s1.out
# What the function returns for the programs by hand, and for E-150's two edits.
run s3/reply-hand-renamed           120 einaf tool-probe reply $A2/programs/renamed.ein
run s3/reply-hand-unseen            300 einaf tool-probe reply $A2/programs/unseen.ein
run s3/reply-minus-15               300 einaf tool-probe reply $OUT/s2/zebra3.1-minus-15.ein
run s3/reply-contradiction          300 einaf tool-probe reply $OUT/s2/zebra3.1-contradiction.ein
# Every call's program, each episode's: renamed.s1 from EinAf's committed fixture, the other eight from this host's
# records; each program's reply made again and set against the one recorded.
run s3/programs-renamed.s1          60 episode-programs $FT/tool_probe/episode.json $OUT/s3/programs/renamed.s1
EPISODES="renamed.s1 zebra-minus-15.s1 zebra-contradiction.s1 renamed.s2 zebra-minus-15.s2 zebra-contradiction.s2 renamed.s3 zebra-minus-15.s3 zebra-contradiction.s3"
DIRS=("$OUT/s3/programs/renamed.s1")
for id in $EPISODES; do
  [ "$id" = renamed.s1 ] && continue
  if have s3/programs-$id $T/runs/$id/episode.json; then
    run s3/programs-$id             60 episode-programs $T/runs/$id/episode.json $OUT/s3/programs/$id
    DIRS+=("$OUT/s3/programs/$id")
  fi
done
run s3/replies-again                600 replies-again "${DIRS[@]}"
# Three episodes call by call: renamed.s1 (the fixture), and two of this host's.
run s3/calls-renamed.s1             60 episode-calls $FT/tool_probe/episode.json
for id in zebra-contradiction.s2 zebra-minus-15.s1; do
  have s3/calls-$id $T/runs/$id/episode.json && run s3/calls-$id 60 episode-calls $T/runs/$id/episode.json
done
# One call three ways: what `ein solve program.ein` prints, what the function returns, and what was recorded.
for n in 1 2 3; do
  run s3/renamed.s1-call$n-ein-solve 60 bash -c "cd $OUT/s3/programs/renamed.s1/call$n && ein solve program.ein"
  run s3/renamed.s1-call$n-reply    60 bash -c "cd $OUT/s3/programs/renamed.s1/call$n && einaf tool-probe reply program.ein"
done
# The episodes replayed with no model: the committed fixture (renamed.s1) on any checkout, the nine from this host.
rm -rf "$OUT/s3/replay"
run s3/replay-fixture               300 einaf tool-probe run --text $A2/texts/renamed.txt --line $A2/texts/renamed.line.txt \
    --id renamed.s1 --seed 1 --max-calls 8 --budget 65000 --reply-chars 12000 -T 60 --ctx 98304 \
    --out $OUT/s3/replay/fixture --replay $FT/tool_probe/calls.slim.jsonl
run s3/replay-fixture-compare       60 compare-episodes $OUT/s3/replay/fixture/episode.json $FT/tool_probe/episode.json
PAIRS=()
for id in $EPISODES; do
  have s3/replay-$id $T/runs/$id/calls.slim.jsonl || continue
  args=$(python3 -c 'import json, shlex, sys
for l in open(sys.argv[1]):
    e = json.loads(l)
    if e["id"] == sys.argv[2]: print(shlex.join(e["args"][2:]))' $T/plan.jsonl $id)
  eval "run s3/replay-$id 300 einaf tool-probe run $args --out $OUT/s3/replay/$id --replay $T/runs/$id/calls.slim.jsonl"
  PAIRS+=("$OUT/s3/replay/$id/episode.json" "$T/runs/$id/episode.json")
done
[ ${#PAIRS[@]} -gt 0 ] && run s3/replays-compare 60 compare-episodes "${PAIRS[@]}"
if have s3/show $T/runs/zebra-contradiction.s2/episode.json; then
  run s3/show-renamed.s1            60 python3 $T/judge.py --show renamed.s1 --tail 300
  run s3/show-zebra-contradiction.s2 60 python3 $T/judge.py --show zebra-contradiction.s2 --tail 3000
  run s3/show-zebra-minus-15.s1     60 python3 $T/judge.py --show zebra-minus-15.s1 --tail 600
  run s3/tables                     120 python3 $T/judge.py
  run s3/tables-diff                60 diff $T/tables.md $OUT/s3/tables.out
fi
full && run s3/test-tool-probe      900 cargo test --offline --manifest-path einaf/Cargo.toml --profile gate --test tool_probe

# ── Renderings: `ein render`, drawn by Graphviz ──────────────────────────────────────────────────────────────
mkdir -p "$OUT/render"
# The two programs by hand: as written; and their one state, dumped, its answer and its placement drawn.
for p in renamed unseen; do
  program hand-$p $A2/programs/$p.ein
  rm -rf "$OUT/render/hand-$p-answer"
  run render/hand-$p-dump-answer    300 ein solve $A2/programs/$p.ein --dump-answer $OUT/render/hand-$p-answer
  view hand-$p-answer-query         ein render kb --fold --query 1 $OUT/render/hand-$p-answer/models/01.ein
done
view hand-renamed-answer-lives-in   ein render kb --fold --goal '(lives-in ?w ?c)' $OUT/render/hand-renamed-answer/models/01.ein
view hand-unseen-answer-works-at    ein render kb --fold --goal '(works-at ?p ?s)' $OUT/render/hand-unseen-answer/models/01.ein
# The model's programs that loaded in the tool probe: renamed.s1's call 2 (the fixture's) and zebra-minus-15.s2's call 4.
program model-renamed.s1-call2      $OUT/s3/programs/renamed.s1/call2/program.ein
view model-renamed.s1-call2-kb      ein render kb --fold $OUT/s3/programs/renamed.s1/call2/program.ein
if [ -e "$OUT/s3/programs/zebra-minus-15.s2/call4/program.ein" ]; then
  program model-zebra-minus-15.s2-call4 $OUT/s3/programs/zebra-minus-15.s2/call4/program.ein
  view model-zebra-minus-15.s2-call4-kb ein render kb --fold $OUT/s3/programs/zebra-minus-15.s2/call4/program.ein
fi
{
  printf 'picture\tedges\tsvg bytes\n'
  for s in $(cd "$OUT/render" && find . -name '*.svg' | sort); do
    s=${s#./}; d="$OUT/render/${s%.svg}"
    if [ -e "$d.out" ]; then src="$d.out"; else src="$d.dot"; fi
    printf '%s\t%s\t%s\n' "$s" "$(grep -c -- '->' "$src")" "$(stat -c %s "$OUT/render/$s")"
  done
} >"$OUT/render/SIZES.tsv"

rm -rf "$OUT/tmp"
# INDEX.tsv: one row a name, its last run's, in the order the names first ran
awk -F'\t' '!($1 in row) { order[++n] = $1 } { row[$1] = $0 } END { for (i = 1; i <= n; i++) print row[order[i]] }' \
  "$OUT/INDEX.tsv" >"$OUT/INDEX.tsv.new" && mv "$OUT/INDEX.tsv.new" "$OUT/INDEX.tsv"
grep -rlF --include='*.out' --include='*.err' --include='*.txt' --include='*.tsv' --include='*.cmd' "$ROOT/" "$OUT" | xargs -r sed -i "s|$ROOT/||g"
skipped=$(wc -l <"$OUT/SKIPPED.txt")
[ "$skipped" = 0 ] && echo "no command was skipped: this host holds every record the script reads" >"$OUT/SKIPPED.txt"
find "$OUT" -type f -empty -delete
echo "make_report.sh: done, $(wc -l <"$OUT/INDEX.tsv") commands, $skipped skipped; $OUT/INDEX.tsv" >&2
