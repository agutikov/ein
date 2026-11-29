#!/bin/sh
# S2.2b.1's test 3, by hand: llama.cpp's grammar sampler reads each joined grammar (the thinking's, `</think>`, the
# step's in its fence) as EinAf's acceptor does. For each of the contract's six texts and each step: the grammar a held
# request carries, rendered from the first heading (`einaf grammar render N --thinking`), and the analysis by hand
# joined to the step's part by hand (`einaf thinking joined`), which the acceptor accepts; then two texts it refuses,
# the analysis with its second heading renamed, and with a `<` in its first line. `einaf grammar llama --special`
# tokenises each text with the model's special tokens parsed, so `</think>` is the one token the model writes, and
# feeds the tokens to llama.cpp's sampler made from the same grammar. Everything it writes goes under runs/llama/,
# which git ignores; the record is runs/llama/llama.txt.
#
#   EINAF_MODEL=/var/lib/ollama/blobs/sha256-a9d0a3e1… sh plans/m2_nl_to_ir/p2.2b_guided_thinking/tools/llama_check.sh
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${EINAF_MODEL:?the file of the model}
OUT=$HERE/../runs/llama
mkdir -p "$OUT"
cd "$ROOT"
: > "$OUT/llama.txt"
for t in youngest zebra seating apples together more; do
    for n in 1 2 3; do
        d=einaf/contract/$t
        case $n in
        1) "$EINAF" grammar render 1 --text $d/text.txt --thinking > "$OUT/$t.$n.gbnf" ;;
        2) "$EINAF" grammar render 2 --text $d/text.txt --program $d/step1.ein --thinking > "$OUT/$t.$n.gbnf" ;;
        3) "$EINAF" grammar render 3 --text $d/text.txt --program $d/step2.ein --thinking > "$OUT/$t.$n.gbnf" ;;
        esac
        "$EINAF" thinking joined $d --step $n > "$OUT/$t.$n.txt"
        second=$("$EINAF" thinking questions $n --headings | sed -n 2p)
        sed "s/^$second\$/## Nothing/" "$OUT/$t.$n.txt" > "$OUT/$t.$n.swapped.txt"
        awk 'NR==2 {print $0 " <x"; next} {print}' "$OUT/$t.$n.txt" > "$OUT/$t.$n.angle.txt"
        for f in "$t.$n.txt" "$t.$n.swapped.txt" "$t.$n.angle.txt"; do
            accept=$("$EINAF" grammar accept --grammar "$OUT/$t.$n.gbnf" --root guided "$OUT/$f" 2>&1 | tail -1)
            llama=$("$EINAF" grammar llama --model "$MODEL" --grammar "$OUT/$t.$n.gbnf" --root guided --special "$OUT/$f" 2>/dev/null | tail -1)
            printf '%s\n  acceptor: %s\n  llama.cpp: %s\n' "$f" "$accept" "$llama" >> "$OUT/llama.txt"
        done
    done
done
cat "$OUT/llama.txt"
