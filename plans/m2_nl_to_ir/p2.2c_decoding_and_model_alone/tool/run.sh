#!/bin/bash
# S2.2c.3's episodes with the model: each line of plan.jsonl, in its order, one `einaf tool-probe run` an episode,
# its record under runs/ID/ (calls.jsonl whole, calls.slim.jsonl, episode.json), its progress runs/ID.stderr.txt,
# its answer runs/ID.answer.txt, the device's memory before it runs/ID.gpu.txt. An episode whose episode.json is
# there is not run again. EINAF: a build with `--features cuda`; MODEL: the GGUF. ONLY=PREFIX runs the ids that
# begin so.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${MODEL:-/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50}
mkdir -p "$HERE/runs"
cd "$ROOT"
python3 -c 'import json,sys; [print(json.loads(l)["id"]) for l in open(sys.argv[1])]' "$HERE/plan.jsonl" |
while read -r id; do
    if [ -n "${ONLY:-}" ] && [ "${id#"$ONLY"}" = "$id" ]; then continue; fi
    [ -s "$HERE/runs/$id/episode.json" ] && continue
    args=$(python3 -c 'import json,sys,shlex
for l in open(sys.argv[1]):
    e = json.loads(l)
    if e["id"] == sys.argv[2]: print(shlex.join(e["args"]))' "$HERE/plan.jsonl" "$id")
    nvidia-smi --query-gpu=name,memory.used,memory.total,utilization.gpu --format=csv > "$HERE/runs/$id.gpu.txt" 2>&1 || true
    echo "$(date +%H:%M:%S) $id" >&2
    eval "\"$EINAF\" $args --out \"$HERE/runs/$id\" --model \"$MODEL\"" \
        > "$HERE/runs/$id.answer.txt" 2> "$HERE/runs/$id.stderr.txt" < /dev/null
    tail -1 "$HERE/runs/$id.stderr.txt" >&2
done
echo "run.sh exit 0" >&2
