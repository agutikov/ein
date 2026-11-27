#!/bin/bash
# The requests of plan.tsv's calls, each as P2.2 recorded it, written to out/requests/CALL.json (git ignores out/).
#
# S2.2.4's records keep each call whole, its request among it. S2.2.5's keep each call slim, with no request body, and
# today's code no longer renders their prompts (the catalogue a prompt shows has changed since), so the four calls only
# S2.2.5 made are rendered again by S2.2.5's own code: OLD_EINAF, an einaf built from a checkout of its commit 8c2037b0
# whose one shot writes its calls whole beside the slim ones, which this script then reads. To make one, in a scratch
# directory:
#
#   git worktree add --detach DIR 8c2037b0
#   python3 again/patch_s225.py DIR/einaf/src/from_text.rs          # also write calls.whole.jsonl
#   cargo build --profile gate --manifest-path DIR/einaf/Cargo.toml # no model
#
# and OLD_EINAF=DIR/einaf/target/gate/einaf. Each of S2.2.5's three runs is replayed from its committed record by it,
# into out/old/; every request is held to the digest the plan names. Needs python3; no model.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
P22=$ROOT/plans/m2_nl_to_ir/p2.2_formalizer
OUT=$HERE/out/requests
mkdir -p "$OUT" "$HERE/out/old"
for run in library/boxes13 module-dir/boxes12 module-dir/boxes13 module-dir/bystander; do
    cond=${run%%/*}; id=${run##*/}
    [ -f "$HERE/out/old/$cond-$id/calls.whole.jsonl" ] && continue
    : "${OLD_EINAF:?the einaf of S2.2.5, see the head of this script}"
    OLD=$(cd "$(dirname "$OLD_EINAF")/../../.." && pwd)
    line=$(grep -v '^#' "$P22/from_text/plan.tsv" | awk -F'\t' -v c="$cond" -v i="$id" '$1==c && $2==i')
    IFS=$'\t' read -r _ _ text al gold flags <<< "$line"
    flags=${flags//examples\/word_problems/$ROOT\/examples\/word_problems}
    # shellcheck disable=SC2086
    (cd "$OLD" && "$OLD_EINAF" from-text "$ROOT/$text" --id "$id" --answer-line "$al" \
        --record "$HERE/out/old/$cond-$id" --gold-answer "$gold" \
        --replay "$P22/from_text/runs/$cond/$id/generations.jsonl" $flags \
        > "$HERE/out/old/$cond-$id.stdout.txt" 2> "$HERE/out/old/$cond-$id.stderr.txt")
done
python3 - "$HERE/plan.tsv" "$P22" "$HERE/out/old" "$OUT" <<'PY'
import gzip, json, sys
plan, p22, old, out = sys.argv[1:]
def lines(path):
    op = gzip.open if path.endswith(".gz") else open
    return [l for l in op(path, "rt") if l.strip()]
for l in open(plan):
    f = l.rstrip("\n").split("\t")
    if f[0] != "call":
        continue
    call, step, digest, source = f[1], f[2], f[3], f[4]
    path, n = source.rsplit(":", 1)
    if path.startswith("from_text/runs/"):
        cond, item = path.split("/")[2:4]
        rec = json.loads(lines(f"{old}/{cond}-{item}/calls.whole.jsonl")[int(n) - 1])
    else:
        v = json.loads(lines(f"{p22}/{path}")[int(n) - 1])
        rec = v.get("recorded", v)
    assert rec["digest"] == digest, (call, rec["digest"], digest)
    json.dump(rec["request"], open(f"{out}/{call}.json", "w"))
    print(call, step, digest[:23], "written")
PY
