#!/bin/sh
# S2.2f.3's runs with the model: each line of plan.tsv, one command, its record under runs/ (which git ignores, the
# user's rule: what a script or a model run writes again is not committed). A run already recorded is not made
# again. ONLY=KIND runs one kind (amr, step1, oneshot); ARM=ARM one arm. Before the first line, the rules' step-1
# programs over spaCy's parse, with no model (runs/rules/TEXT/). Each run's line in runs/log.tsv: the time, the
# kind, the arm, the text, the exit code, the card's memory in use before it (nvidia-smi) and whether the host is on
# AC power.
#
#   EINAF_MODEL=/var/lib/ollama/blobs/sha256-a9d0a3e1… sh plans/m2_nl_to_ir/p2.2f_text_analysis/arms/run.sh
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${EINAF_MODEL:?the file of the model}
RUNS=$HERE/runs
cd "$ROOT"
mkdir -p "$RUNS/rules"
# A text is one of the six with steps by hand (einaf/contract/), or one of S2.2.4's texts; its recorded analysis is
# the committed fixture, or the one the phase's tools wrote of it under runs/analysis/ (tools/more_texts.sh).
text_file() {
    if [ -f "einaf/contract/$1/text.txt" ]; then echo "einaf/contract/$1/text.txt"
    else echo "plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/$1.txt"; fi
}
analysis_file() {
    if [ -f "einaf/tests/fixtures/analysis/$1.json" ]; then echo "einaf/tests/fixtures/analysis/$1.json"
    else echo "$RUNS/analysis/$1.json"; fi
}
others=$(ls "$RUNS/analysis" 2>/dev/null | sed -n 's/\.json$//p')
for t in apples more seating together youngest zebra $others; do
    d=$RUNS/rules/$t
    if [ ! -f "$d/step1.ein" ]; then
        "$EINAF" rules run "$(analysis_file "$t")" --parse spacy --out "$d" > "$d.summary.txt" 2>&1
    fi
    grep -v '^;;;' "$d/step1.ein" | sed '/./,$!d' > "$d/start.ein"
done
power() { cat /sys/class/power_supply/AC*/online 2>/dev/null | head -1; }
gpu() { nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits 2>/dev/null | head -1; }
grep -v '^#' "$HERE/plan.tsv" | while IFS='	' read -r kind arm text line gold flags; do
    [ -n "$kind" ] || continue
    if [ -n "${ONLY:-}" ] && [ "$kind" != "$ONLY" ]; then continue; fi
    if [ -n "${ARM:-}" ] && [ "$arm" != "$ARM" ]; then continue; fi
    flags=$(printf '%s' "$flags" | sed \
        -e "s|@ANALYSIS@|$(analysis_file "$text")|g" \
        -e "s|@MODEL_AMR@|$RUNS/model-amr/$text.json|g" \
        -e "s|@START@|$RUNS/rules/$text/start.ein|g" \
        -e "s|@STEP1@|$RUNS/rules/$text/step1.ein|g")
    case $kind in
    amr)
        out=$RUNS/model-amr
        [ -f "$out/$text.json" ] && continue
        mkdir -p "$out"
        ;;
    *)
        out=$RUNS/$kind/$arm/$text
        [ -f "$out/done" ] && continue
        mkdir -p "$out"
        ;;
    esac
    before=$(gpu)
    echo "$(date +%H:%M:%S) $kind $arm $text (card ${before:-?} MiB in use)" >&2
    set +e
    case $kind in
    amr)
        "$EINAF" analysis model "$(analysis_file "$text")" --out "$out/$text.json" \
            --calls "$out/$text.calls.jsonl" --model "$MODEL" > /dev/null 2> "$out/$text.stderr.txt"
        code=$?
        ;;
    step1)
        # shellcheck disable=SC2086
        "$EINAF" steps run "$(text_file "$text")" --id "$text" --answer-line "$line" --out "$out" \
            --through 1 --loop-stop --cut keep-forms --model "$MODEL" $flags > "$out/summary.txt" 2> "$out/stderr.txt"
        code=$?
        ;;
    oneshot)
        # shellcheck disable=SC2086
        "$EINAF" from-text "$(text_file "$text")" --id "$text" --answer-line "$line" --record "$out" \
            --gold-answer "$gold" --loop-stop --model "$MODEL" $flags > "$out/stdout.txt" 2> "$out/stderr.txt"
        code=$?
        ;;
    esac
    set -e
    [ "$kind" = amr ] || [ "$code" -ne 0 ] || touch "$out/done"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date +%FT%T)" "$kind" "$arm" "$text" "$code" "${before:-}" "$(power)" >> "$RUNS/log.tsv"
    [ "$code" -eq 0 ] || echo "  failed: $code" >&2
done
