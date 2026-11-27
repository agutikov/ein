#!/bin/bash
# The bound on comment lines with no model (T2.2c.1.4): every call P2.2 recorded whole under a step's grammar (S2.2.4's
# steps under their grammars), and every call made again under the stop alone (out/stop.jsonl), read through its
# grammar bounded to N comment lines in a row (3, the stage's; N=… to change it) by llama.cpp's grammar sampler, token
# by token, with the model's vocabulary alone (`einaf loops bound`): the token it would have refused first, or none.
# Writes out/bound.jsonl, which analyse.py reads. EINAF: a build with `--features llama` or `cuda`; MODEL: the GGUF.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../.." && pwd)
P22=$ROOT/plans/m2_nl_to_ir/p2.2_formalizer
EINAF=${EINAF:-$ROOT/einaf/target/release/einaf}
MODEL=${MODEL:-/var/lib/ollama/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50}
N=${N:-3}
: > "$HERE/out/bound.jsonl"
for f in "$P22"/steps/runs/steps/*/calls.jsonl.gz; do
    name=${f#"$P22"/}
    zcat "$f" | "$EINAF" loops bound --vocab "$MODEL" --comment-lines "$N" --name "$name" - \
        >> "$HERE/out/bound.jsonl" 2>> "$HERE/out/bound.stderr.txt"
done
# S2.2.5's calls rendered again keep no ids (their records are slim); the calls made again under the stop alone keep
# them up to the stop, the recorded tokens (run.sh's out/stop.jsonl), which the bound is read on as far as they go.
"$EINAF" loops bound --vocab "$MODEL" --comment-lines "$N" --name stop.jsonl - < "$HERE/out/stop.jsonl" \
    >> "$HERE/out/bound.jsonl" 2>> "$HERE/out/bound.stderr.txt"
