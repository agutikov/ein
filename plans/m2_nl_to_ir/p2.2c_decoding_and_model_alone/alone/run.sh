#!/bin/bash
# S2.2c.2's runs with the model: each line of plan.jsonl, in its order, one `einaf generate` a run, its record
# runs/ID.jsonl (one line, einaf-generation/1, whole: the request, the generation with its ids, the envelope), its
# progress runs/ID.stderr.txt, the device's memory before it runs/ID.gpu.txt. A run whose record is there is not
# made again. EINAF: a build with `--features cuda`; MODEL: the GGUF. ONLY=PREFIX runs the ids that begin so.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${MODEL:-/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50}
mkdir -p "$HERE/runs/requests"
python3 - "$HERE" <<'EOF'
import json, sys
from pathlib import Path
here = Path(sys.argv[1])
for line in (here / "plan.jsonl").read_text().splitlines():
    r = json.loads(line)
    (here / "runs" / "requests" / f"{r['id']}.json").write_text(json.dumps(r["request"], ensure_ascii=False))
EOF
python3 -c 'import json,sys; [print(json.loads(l)["id"]) for l in open(sys.argv[1])]' "$HERE/plan.jsonl" |
while read -r id; do
    if [ -n "${ONLY:-}" ] && [ "${id#"$ONLY"}" = "$id" ]; then continue; fi
    [ -s "$HERE/runs/$id.jsonl" ] && continue
    nvidia-smi --query-gpu=name,memory.used,memory.total,utilization.gpu --format=csv > "$HERE/runs/$id.gpu.txt" 2>&1 || true
    echo "$(date +%H:%M:%S) $id" >&2
    "$EINAF" generate --model "$MODEL" "$HERE/runs/requests/$id.json" \
        > "$HERE/runs/$id.jsonl.part" 2> "$HERE/runs/$id.stderr.txt" < /dev/null
    mv "$HERE/runs/$id.jsonl.part" "$HERE/runs/$id.jsonl"
    tail -1 "$HERE/runs/$id.stderr.txt" >&2
done
