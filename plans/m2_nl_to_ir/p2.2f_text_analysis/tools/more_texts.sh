#!/usr/bin/env bash
# S2.2f.3: S2.2.4's word problems that no recorded analysis holds, read by the parsers S2.2f.3's arms are given
# (SPRING's and IBM's AMR on the GPU, spaCy's parse and entities on the CPU), each alone under gpumon.py, and written as
# recorded analyses, einaf-analysis/1, one file a text, under the arms' runs (gitignored): arms/runs/texts/ the texts,
# arms/runs/nlp/ the parsers' outputs, arms/runs/analysis/NAME.json the files. As run_all.sh runs S2.2f.1's tools.
# Usage: EIN_NLP=/home/…/build/nlp tools/more_texts.sh NAME…   (NAME a text of plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/)
set -euo pipefail
. "$(dirname "$0")/env.sh"
_arms="$(cd "$NLP_TOOLS/../arms" && pwd)"
_root="$(cd "$NLP_TOOLS/../../../.." && pwd)"
export NLP_TEXTS="$_arms/runs/texts"
export NLP_RUNS="$_arms/runs/nlp"
mkdir -p "$NLP_TEXTS" "$NLP_RUNS/gpu" "$_arms/runs/analysis"
for n in "$@"; do
  cp "$_root/plans/m2_nl_to_ir/p2.2_formalizer/steps/texts/$n.txt" "$NLP_TEXTS/$n.txt"
done

run() {  # tag command…
  local tag="$1"; shift
  echo "== $tag: $(date -Iseconds)"
  nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader
  python3 -I "$NLP_TOOLS/gpumon.py" "$NLP_RUNS/gpu/$tag.json" -- "$@" 2>&1 | tee "$NLP_RUNS/gpu/$tag.log"
}

run spring "$NLP_PY" "$NLP_TOOLS/run_amrlib.py" "$NLP/models/amrlib/parse_spring-v0_1_0" spring
run ibm "$NLP/venv-ibm/bin/python" "$NLP_TOOLS/run_ibm.py" AMR3-structbart-L
CUDA_VISIBLE_DEVICES= run spacy "$NLP_PY" "$NLP_TOOLS/run_spacy.py" en_core_web_trf
python3 "$NLP_TOOLS/write_analysis.py" --runs "$NLP_RUNS" --dependencies "$NLP_RUNS" \
  --out "$_arms/runs/analysis" --parsers spring,ibm
