#!/bin/bash
# plan.tsv's calls made again with the model, one `einaf generate --under` a condition, the model loaded once a
# condition: out/CONDITION.jsonl, a record line a call in plan order (out/CONDITION.order names them), the progress on
# out/CONDITION.stderr.txt, the device's memory before on out/CONDITION.gpu.txt. A condition whose record is there is
# not made again. EINAF: a build with `--features cuda`; MODEL: the GGUF. ONLY=CONDITION runs one.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${MODEL:-/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50}
for cond in stop stop-bound stop-dry; do
    if [ -n "${ONLY:-}" ] && [ "$cond" != "$ONLY" ]; then continue; fi
    [ -s "$HERE/out/$cond.jsonl" ] && continue
    calls=$(grep '^call' "$HERE/plan.tsv" | awk -F'\t' -v c="$cond" '{ n = split($6, a, " "); for (i = 1; i <= n; i++) if (a[i] == c) print $2 }')
    echo "$calls" > "$HERE/out/$cond.order"
    reqs=$(for c in $calls; do echo "$HERE/out/requests/$c.json"; done)
    nvidia-smi --query-gpu=name,memory.used,memory.total,utilization.gpu --format=csv > "$HERE/out/$cond.gpu.txt" 2>&1 || true
    # shellcheck disable=SC2086
    "$EINAF" generate --model "$MODEL" --under "$HERE/conditions/$cond.json" $reqs \
        > "$HERE/out/$cond.jsonl.part" 2> "$HERE/out/$cond.stderr.txt"
    mv "$HERE/out/$cond.jsonl.part" "$HERE/out/$cond.jsonl"
done
