#!/bin/bash
# The stop on a loop held to every record of P2.2 a host holds, with no model: `einaf loops scan` (the stage's rule)
# over each JSON-lines record under plans/m2_nl_to_ir/p2.2_formalizer/ (packed ones unpacked on the way; the report's
# out/ and the one shot's replayed/ copies left out), one line a generation, to out/scan.jsonl; then analyse.py, which
# reads them beside the records and writes tables.md. EINAF: any einaf build (the gate's by default).
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
P22=$ROOT/plans/m2_nl_to_ir/p2.2_formalizer
EINAF=${EINAF:-$ROOT/einaf/target/gate/einaf}
mkdir -p "$HERE/out"
: > "$HERE/out/scan.jsonl"
cd "$P22"
find . -name '*.jsonl*' -not -path './report/out/*' -not -path './from_text/replayed/*' | sort | while read -r f; do
    case $f in
        *.gz) zcat "$f" | "$EINAF" loops scan --name "$f" - ;;
        *) "$EINAF" loops scan "$f" ;;
    esac >> "$HERE/out/scan.jsonl" 2>> "$HERE/out/scan.stderr.txt"
done
python3 "$HERE/analyse.py" "$HERE/out/scan.jsonl" > "$HERE/tables.md"
