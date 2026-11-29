#!/bin/sh
# S2.2b.2's runs with the model: each line of plan.tsv one command, `einaf steps run TEXT --through 1`, its record
# under runs/COND/ITEM/ (which git ignores, the user's rule: what a model run writes again is not committed). A run
# already recorded is not made again. ONLY=COND runs one condition. Each run's line in runs/log.tsv: the time, the
# condition, the item, the exit code, the card's memory in use before it (nvidia-smi), whether the host is on AC
# power after it. A run starts on AC power only, and waits for it and for no gate of the coordinator's running.
# The watchdog (../tools/watchdog.sh) runs beside: an einaf of this worktree past 12 GB is killed, and
# runs/watchdog.log says so.
#
#   EINAF_MODEL=/var/lib/ollama/blobs/sha256-a9d0a3e1… sh plans/m2_nl_to_ir/p2.2b_guided_thinking/step1/run.sh
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${EINAF_MODEL:?the file of the model}
RUNS=$HERE/runs
mkdir -p "$RUNS"
cd "$ROOT"
sh "$HERE/../tools/watchdog.sh" "$RUNS/watchdog.log" "$EINAF" &
WATCHDOG=$!
trap 'kill $WATCHDOG 2>/dev/null' EXIT INT TERM
text_file() {
    if [ -f "einaf/contract/$1/text.txt" ]; then echo "einaf/contract/$1/text.txt"
    else echo "plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/$1.txt"; fi
}
power() { cat /sys/class/power_supply/AC*/online 2>/dev/null | head -1; }
gpu() { nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits 2>/dev/null | head -1; }
grep -v '^#' "$HERE/plan.tsv" | while IFS='	' read -r cond item line flags; do
    [ -n "$cond" ] || continue
    if [ -n "${ONLY:-}" ] && [ "$cond" != "$ONLY" ]; then continue; fi
    out=$RUNS/$cond/$item
    [ -f "$out/done" ] && continue
    mkdir -p "$out"
    # The host's battery, kept: a run starts on AC power only, and waits for it (and for no gate of the
    # coordinator's running beside), so that hours of the GPU never drain the laptop's battery.
    while [ "$(power)" != 1 ] || pgrep -f '[r]un_tests.sh' > /dev/null; do sleep 30; done
    before=$(gpu)
    echo "$(date +%H:%M:%S) $cond $item (card ${before:-?} MiB in use)" >&2
    set +e
    # shellcheck disable=SC2086
    "$EINAF" steps run "$(text_file "$item")" --id "$item" --answer-line "$line" --out "$out" \
        --through 1 --loop-stop --cut keep-forms -T 60 --model "$MODEL" $flags > "$out/summary.txt" 2> "$out/stderr.txt"
    code=$?
    set -e
    [ "$code" -ne 0 ] || touch "$out/done"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$(date +%FT%T)" "$cond" "$item" "$code" "${before:-}" "$(power)" >> "$RUNS/log.tsv"
    [ "$code" -eq 0 ] || echo "  failed: $code" >&2
done
