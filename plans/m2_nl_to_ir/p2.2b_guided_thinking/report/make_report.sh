#!/bin/sh
# P2.2b's report, written again with no model and no GPU: every output report/README.md shows, under report/out/
# (which git ignores, the user's rule: what a script writes again is not committed). What the model wrote is replayed
# from this host's records (step1/runs/ and steps/runs/, which git ignores too); a command that reads a record this
# host does not hold is skipped, and out/SKIPPED.txt says which. out/INDEX.tsv lists every command with its exit code
# and seconds; out/NAME.out is its stdout, out/NAME.err its stderr.
#
#   EINAF=einaf/target/release/einaf EIN=ein.rs/target/gate/ein sh plans/m2_nl_to_ir/p2.2b_guided_thinking/report/make_report.sh
set -u
export LC_ALL=C
HERE=$(cd "$(dirname "$0")" && pwd)
P=$(cd "$HERE/.." && pwd)
ROOT=$(cd "$P/../../.." && pwd)
cd "$ROOT"
EINAF=${EINAF:-einaf/target/release/einaf}
EIN=${EIN:-ein.rs/target/gate/ein}
OUT=$HERE/out
rm -rf "$OUT"
mkdir -p "$OUT/replay" "$OUT/svg"
: > "$OUT/INDEX.tsv"
: > "$OUT/SKIPPED.txt"
export EINAF
# run NAME COMMAND...: the command's stdout to out/NAME.out, its stderr to out/NAME.err, a line in out/INDEX.tsv.
run() {
    name=$1
    shift
    t0=$(date +%s.%N)
    "$@" > "$OUT/$name.out" 2> "$OUT/$name.err"
    code=$?
    t1=$(date +%s.%N)
    printf '%s\t%s\t%.1f\t%s\n' "$name" "$code" "$(echo "$t1 - $t0" | bc)" "$(echo "$*" | tr '\n' ' ')" >> "$OUT/INDEX.tsv"
}
# needs FILE NAME: skip NAME where this host holds no FILE.
needs() {
    if [ -e "$1" ]; then return 0; fi
    echo "$2: this host holds no $1" >> "$OUT/SKIPPED.txt"
    return 1
}
S1=$P/step1/runs
S3=$P/steps/runs
text_file() {
    if [ -f "einaf/contract/$1/text.txt" ]; then echo "einaf/contract/$1/text.txt"
    else echo "plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/$1.txt"; fi
}

# ── S2.2b.1: the questions, the analyses by hand, the grammar ──
run s1-questions "$EINAF" thinking questions 1
run s1-guide "$EINAF" thinking questions 1 --guide
run s1-scaffold "$EINAF" thinking questions 1 --scaffold
for t in youngest zebra seating apples together more; do
    run "s1-check-$t-1" "$EINAF" thinking check "einaf/contract/$t/thinking1.txt" "einaf/contract/$t/step1.ein" --step 1
done
run s1-joined-youngest-1 "$EINAF" thinking joined einaf/contract/youngest --step 1
run s1-grammar-youngest-1 "$EINAF" grammar render 1 --text einaf/contract/youngest/text.txt --thinking
run s1-accept-youngest-1 sh -c "'$EINAF' thinking joined einaf/contract/youngest --step 1 > '$OUT/youngest.1.txt' && \
    '$EINAF' grammar render 1 --text einaf/contract/youngest/text.txt --thinking > '$OUT/youngest.1.gbnf' && \
    '$EINAF' grammar accept --grammar '$OUT/youngest.1.gbnf' --root guided '$OUT/youngest.1.txt'"
if needs "$P/runs/llama/llama.txt" s1-llama; then
    run s1-llama python3 "$HERE/llama_summary.py" "$P/runs/llama/llama.txt"
fi

# ── S2.2b.2: step 1 under each condition ──
if needs "$S1" s2; then
    run s2-table python3 "$P/step1/table.py"
    run s2-runs python3 "$P/step1/table.py" --runs
    run s2-sample python3 "$P/step1/table.py" --sample
    for c in off alone instructed scaffolded held budget-alone budget-scaffolded held-guide2; do
        d=$S1/$c/zebra
        needs "$d/calls.jsonl" "s2-replay-$c" || continue
        r=$OUT/replay/step1-$c-zebra
        flags=$(grep -v '^#' "$P/step1/plan.tsv" | awk -F'\t' -v c="$c" '$1 == c && $2 == "zebra" {print $4}')
        # shellcheck disable=SC2086
        run "s2-replay-$c" sh -c "'$EINAF' steps run einaf/contract/zebra/text.txt --id zebra --answer-line zebra \
            --through 1 --loop-stop --cut keep-forms -T 60 $flags --replay '$d/calls.jsonl' --out '$r' && \
            cmp '$r/step1.out.ein' '$d/step1.out.ein' && echo 'step 1 as recorded'"
    done
    for c in alone held; do
        run "s2-thinking-$c-youngest" python3 "$P/step1/table.py" --thinking "$c" youngest
    done
    run s2-tally python3 "$P/step1/tally.py"
    run s2-matches python3 "$P/step1/matches.py"
    run s2-thinking-held-guide2-apples python3 "$P/step1/table.py" --thinking held-guide2 apples
    run s2-read-held-guide2-seating "$EINAF" thinking read "$S1/held-guide2/seating" --hand einaf/contract/seating
    run s2-show-zebra python3 "$P/step1/show.py" zebra
    run s2-show-seating python3 "$P/step1/show.py" seating
fi

# ── The committed record, which any checkout replays: step 1 held to the grammar, apples ──
run fixture-apples-held-guide2 sh -c "'$EINAF' steps run einaf/contract/apples/text.txt --id apples --answer-line word \
    --through 1 --loop-stop --cut keep-forms -T 60 --request-mode thinking-held --guide 2 --max-tokens 16384 \
    --replay einaf/tests/fixtures/steps/apples-held-guide2/calls.jsonl --out '$OUT/replay/fixture-apples' && \
    '$EINAF' thinking read '$OUT/replay/fixture-apples' --hand einaf/contract/apples"

# ── S2.2b.3: the one shots ──
if needs "$S3" s3; then
    run s3-table python3 "$P/steps/table.py"
    run s3-steps python3 "$P/steps/table.py" --steps
    run s3-thinking-steps-guided-zebra-2 python3 "$P/steps/table.py" --thinking steps-guided zebra 2
    run s3-thinking-whole-guided-youngest python3 "$P/steps/table.py" --thinking whole-guided youngest whole
    for c in steps-guided whole-guided; do
        for t in zebra youngest; do
            f=$S3/$c/$t/program.ein
            [ -s "$f" ] || continue
            run "s3-render-$c-$t" sh -c "'$EIN' render program '$f' | dot -Tsvg > '$OUT/svg/$c-$t.svg'"
        done
    done
    for c in steps-off steps-guided steps-budget step1-budget whole-off whole-guided whole-budget; do
        d=$S3/$c/zebra
        needs "$d/generations.jsonl" "s3-replay-$c" || continue
        line=$(grep -v '^#' "$P/steps/plan.tsv" | awk -F'\t' -v c="$c" '$1 == c && $2 == "zebra"')
        gold=$(printf '%s' "$line" | cut -f4)
        flags=$(printf '%s' "$line" | cut -f5)
        # shellcheck disable=SC2086
        run "s3-replay-$c" "$EINAF" from-text einaf/contract/zebra/text.txt --id zebra --answer-line zebra \
            --gold-answer "$gold" --loop-stop -T 60 $flags --replay "$d/generations.jsonl"
    done
fi
echo "written under $OUT; $(wc -l < "$OUT/INDEX.tsv") commands, $(awk -F'\t' '$2 != 0' "$OUT/INDEX.tsv" | wc -l) exited otherwise than 0"
