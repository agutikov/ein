#!/bin/sh
# P2.2f's phase report: every command report/README.md shows, run again, its stdout in out/NAME.out and its stderr in
# out/NAME.err, a line each in out/INDEX.tsv (name, exit code, seconds, the command); and the pictures it shows, under
# out/svg/. With no model, no parser and no GPU: what the model wrote is replayed from S2.2f.3's records (arms/runs/,
# this host's alone, which git ignores: a command that reads them is skipped where they are absent, and
# out/SKIPPED.txt says which), what the parsers wrote is read from the committed recorded analyses. out/ is
# gitignored (the user's rule: what a script writes again is not committed).
#
#   EINAF=einaf/target/release/einaf EIN=ein.rs/target/gate/ein sh plans/m2_nl_to_ir/p2.2f_text_analysis/report/make_report.sh
set -u
LC_ALL=C
export LC_ALL
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
P=plans/m2_nl_to_ir/p2.2f_text_analysis
A=$P/arms
R=$A/runs
O=$P/report/out
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
EIN=${EIN:-$ROOT/ein.rs/target/gate/ein}
cd "$ROOT"
rm -rf "$O"
mkdir -p "$O/svg" "$O/bin"
ln -s "$EINAF" "$O/bin/einaf"
ln -s "$EIN" "$O/bin/ein"
PATH=$ROOT/$O/bin:$PATH
export PATH
: > "$O/INDEX.tsv"
: > "$O/SKIPPED.txt"

run() {  # NAME COMMAND (a shell line)
    name=$1
    shift
    t0=$(date +%s.%N)
    sh -c "$*" > "$O/$name.out" 2> "$O/$name.err"
    code=$?
    t1=$(date +%s.%N)
    printf '%s\t%s\t%.1f\t%s\n' "$name" "$code" "$(echo "$t1 - $t0" | bc)" "$*" >> "$O/INDEX.tsv"
}

needs() {  # NAME PATH: skip NAME where this host has no record at PATH
    if [ -e "$2" ]; then return 0; fi
    echo "$1: $2 is not on this host" >> "$O/SKIPPED.txt"
    return 1
}

T=einaf/tests/fixtures/analysis
Z=einaf/contract/zebra/text.txt

# S2.2f.1: the check.
run s1-tally "python3 $P/check/tally.py | grep -E '^\| (class|\*\*all)'"
run s1-penman "einaf analysis show $T/zebra.json --parser spring | sed -n '/Coffee is drunk/,/^\$/p;/Kools are smoked in the yellow/,/^\$/p'"
run s1-ibm-lines "einaf analysis show $T/zebra.json --form lines --parser ibm | sed -n '/Sentence 4/,/^\$/p'"

# S2.2f.2: the analysis as facts, loaded.
run s2-counts "einaf analysis counts $T/zebra.json"
run s2-facts "einaf analysis show $T/zebra.json --form facts > $O/zebra.facts.ein && ein solve --no-search $O/zebra.facts.ein | sed -n '3,9p'"

# S2.2f.2a to S2.2f.2c: the rules, their step 1, and the step 1 completed by a theory.
run s2a-check "einaf rules check"
run s2b-zebra-spacy "einaf rules run $T/zebra.json --parse spacy --out $O/rules-zebra-spacy 2>&1 >/dev/null; sed -n '/statements ──/,/answer query ──/p' $O/rules-zebra-spacy/step1.ein"
run s2b-tally "python3 $P/check/rules_v2_tally.py | sed -n '1,14p'"
run s2c-zebra "einaf rules run $T/zebra.json --parse spacy --theory einaf/tests/fixtures/theories/zebra.ein --theory einaf/tests/fixtures/theories/zebra.spacy.ein --out $O/theory-zebra 2>/dev/null | tail -5"

# S2.2f.3: the model's own analysis, replayed.
if needs s3-model-amr "$R/model-amr/zebra.calls.jsonl"; then
    run s3-model-amr "einaf analysis model $T/zebra.json --out $O/zebra.model.json --calls $O/zebra.model.calls.jsonl --replay $R/model-amr/zebra.calls.jsonl 2>&1 | grep -v '^einaf:'"
    run s3-model-amr-same "cmp $O/zebra.model.json $R/model-amr/zebra.json && echo 'the replay writes the recorded analysis, byte for byte'"
    run s3-model-amr-show "einaf analysis show $O/zebra.model.json --parser model | sed -n '/Coffee is drunk/,/^\$/p;/Kools are smoked in the yellow/,/^\$/p;/Norwegian lives in the first/,/^\$/p' | head -60"
fi

# S2.2f.3: step 1 under each arm, the Zebra puzzle, replayed.
for arm in none amr-text amr-facts amr-entities amr-ibm model-amr rules-start; do
    if needs "s3-step1-$arm" "$R/step1/$arm/zebra/calls.jsonl"; then
        case $arm in
        none) f= ;;
        amr-text) f="--analysis $T/zebra.json" ;;
        amr-facts) f="--analysis $T/zebra.json --analysis-form facts" ;;
        amr-entities) f="--analysis $T/zebra.json --analysis-entities" ;;
        amr-ibm) f="--analysis $T/zebra.json --analysis-parser ibm" ;;
        model-amr) f="--analysis $R/model-amr/zebra.json --analysis-parser model" ;;
        rules-start) f="--start $R/rules/zebra/start.ein" ;;
        esac
        run "s3-step1-$arm" "einaf steps run $Z --id zebra --answer-line zebra --through 1 --loop-stop --cut keep-forms --replay $R/step1/$arm/zebra/calls.jsonl --out $O/step1-$arm $f 2>/dev/null; cmp $O/step1-$arm/step1.out.ein $R/step1/$arm/zebra/step1.out.ein && echo 'step 1 as recorded'"
    fi
done
if needs s3-show "$R/step1/none/zebra/step1.out.ein"; then
    run s3-show "python3 $A/show.py zebra | sed -n '/zebra.4:/,/zebra.5:/p;/zebra.8:/,/zebra.9:/p'"
    run s3-tally "python3 $A/tally.py"
    run s3-runs "python3 $A/runs_table.py"
fi

# S2.2f.3: the one shots, replayed.
for arm in none rules-step1 rules-start amr-ibm model-amr; do
    if needs "s3-oneshot-$arm" "$R/oneshot/$arm/zebra/generations.jsonl"; then
        case $arm in
        none) f= ;;
        rules-step1) f="--step1 $R/rules/zebra/step1.ein" ;;
        rules-start) f="--start $R/rules/zebra/start.ein" ;;
        amr-ibm) f="--analysis $T/zebra.json --analysis-parser ibm" ;;
        model-amr) f="--analysis $R/model-amr/zebra.json --analysis-parser model" ;;
        esac
        run "s3-oneshot-$arm" "einaf from-text $Z --id zebra --answer-line zebra --loop-stop --gold-answer 'Norwegian water|Japanese zebra' --replay $R/oneshot/$arm/zebra/generations.jsonl --out $O/oneshot-$arm.ein $f 2>&1 | grep -v '^einaf: replaying'"
    fi
done

# The pictures: sentence 4's AMR as Ein facts, SPRING's beside the model's own, drawn by ein render kb.
pic() {  # NAME FILE PARSER N: sentence N's facts, the vocabulary above them
    einaf analysis show "$2" --form facts --parser "$3" > "$O/$1.all.ein" || return 1
    { sed -n '1,/^;; 1\. /p' "$O/$1.all.ein" | sed '$d'
      sed -n "/^;; $4\. /,/^\$/p" "$O/$1.all.ein"
      echo '(solve :no-search)'; } > "$O/$1.ein"
    ein render kb "$O/$1.ein" > "$O/svg/$1.dot" && dot -Tsvg "$O/svg/$1.dot" > "$O/svg/$1.svg"
}
pic zebra4-spring "$T/zebra.json" spring 4 && echo "zebra4-spring	0	-	ein render kb (SPRING, sentence 4)" >> "$O/INDEX.tsv"
pic zebra4-ibm "$T/zebra.json" ibm 4 && echo "zebra4-ibm	0	-	ein render kb (IBM, sentence 4)" >> "$O/INDEX.tsv"
if needs pic-model "$R/model-amr/zebra.json"; then
    pic zebra4-model "$R/model-amr/zebra.json" model 4 && echo "zebra4-model	0	-	ein render kb (the model, sentence 4)" >> "$O/INDEX.tsv"
    pic zebra8-model "$R/model-amr/zebra.json" model 8 && echo "zebra8-model	0	-	ein render kb (the model, sentence 8)" >> "$O/INDEX.tsv"
fi
pic zebra8-spring "$T/zebra.json" spring 8 && echo "zebra8-spring	0	-	ein render kb (SPRING, sentence 8)" >> "$O/INDEX.tsv"
if needs pic-oneshot "$R/oneshot/rules-step1/zebra/program.ein"; then
    ein render program "$R/oneshot/rules-step1/zebra/program.ein" > "$O/svg/oneshot-rules-step1.dot" 2>/dev/null \
        && dot -Tsvg "$O/svg/oneshot-rules-step1.dot" > "$O/svg/oneshot-rules-step1.svg"
fi
echo "report written under $O: $(wc -l < "$O/INDEX.tsv") commands, $(ls "$O/svg" | grep -c svg) pictures, $(wc -l < "$O/SKIPPED.txt") skipped"
