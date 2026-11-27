#!/usr/bin/env python3
"""S2.2c.3's plan of episodes with the model, written before the first generation: plan.jsonl, a line an episode, in
the order run, each with the command that runs it and the digests of what its first request is made of.

**The tool, probed** (`einaf tool-probe run`, docs/einaf/13-tool-probe.md): the function `ein_solve` declared to the
model, its description the excerpt of Ein, the whole catalogue and the three examples whole
(einaf/prompts/tool/ein_solve.v1.md); a system message that offers it, recommended and optional
(einaf/prompts/tool/system.v1.md); the user's message the text and its answer line, word for word S2.2c.2's (the text,
a blank line, the line). The model qwen3.5:4b (the GGUF whose SHA-256 is a9d0a3e1…ac50), on the GPU, **a context of
98 304 tokens** (131 072 leaves 387 MiB of the card free, 98 304 leaves 1 443).

**An episode**: thinking on, **the model's own chain** (`Sampler::model_default()`), seeded; every request asks for the
stop on a loop (`LoopStop::STAGE`); each turn on the context the one before kept. A call's program goes through the
bounded call, the description of R as the bare `ein solve` asks it, the kernel's default bounds and **a clock of 60
s**; the reply is what `ein solve program.ein` prints, **cut to 12 000 characters** (the first and the last 6 000,
whole lines, a line of EinAf's between). It ends at the model's answer (a turn with no call), at **a guard of 8
calls**, at **a budget of 65 000 generated tokens** over its turns (S2.2c.2's budget of a run), at a stop that is not
the end of a turn (a loop, the context full), or at a failure; only the first gives an answer.

**The texts**, three: the ones S2.2c.2 found the model fails alone on, every run of seven, the renamed puzzle
(gold *The Potter drinks mead. The Weaver owns the llama.*) and the Zebra text's two edits, `zebra-minus-15`
(@undetermined: 32 solutions) and `zebra-contradiction` (@contradiction: none). **Three seeds a text, 1 to 3**: nine
episodes. The order: a seed at a time over the three texts.

How an episode is read is judge.py's, beside the plan.

    python3 plan.py           # writes plan.jsonl (needs an einaf of this tree: $EINAF or einaf/target/release/einaf)
    python3 plan.py --check   # plan.jsonl is what this writes
"""
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
EINAF = os.environ.get("EINAF", str(ROOT / "einaf/target/release/einaf"))
MODEL_SHA = "sha256:a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50"

SEEDS = [1, 2, 3]
CTX = 98_304
OPTIONS = {"max_calls": 8, "budget": 65_000, "reply_chars": 12_000, "clock_s": 60.0}
ALONE = "plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts"
ZEBRA_LINE = "einaf/prompts/answer-lines/zebra.v1.md"
TEXTS = [
    ("renamed", f"{ALONE}/renamed.txt", f"{ALONE}/renamed.line.txt", "potter mead|weaver llama"),
    ("zebra-minus-15", "nl2smt/puzzles/zebra-minus-15.txt", ZEBRA_LINE, "@undetermined"),
    ("zebra-contradiction", "nl2smt/puzzles/zebra-contradiction.txt", ZEBRA_LINE, "@contradiction"),
]


def sha(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def einaf(*args):
    out = subprocess.run([EINAF, *args], capture_output=True, text=True, check=True, cwd=ROOT)
    return out.stdout


def episodes():
    decl = einaf("tool-probe", "declaration", "--json").rstrip("\n")
    out = []
    n = 0
    for seed in SEEDS:
        for tid, tpath, lpath, gold in TEXTS:
            n += 1
            eid = f"{tid}.s{seed}"
            args = [
                "tool-probe", "run", "--text", tpath, "--line", lpath, "--id", eid, "--seed", str(seed),
                "--max-calls", str(OPTIONS["max_calls"]), "--budget", str(OPTIONS["budget"]),
                "--reply-chars", str(OPTIONS["reply_chars"]), "-T", str(int(OPTIONS["clock_s"])),
                "--ctx", str(CTX),
            ]
            request = einaf("tool-probe", "request", "--text", tpath, "--line", lpath, "--seed", str(seed),
                            "--budget", str(OPTIONS["budget"])).rstrip("\n")
            out.append({
                "n": n,
                "id": eid,
                "text": tid,
                "text_path": tpath,
                "text_sha256": sha((ROOT / tpath).read_bytes()),
                "line_path": lpath,
                "line_sha256": sha((ROOT / lpath).read_bytes()),
                "gold": gold,
                "seed": seed,
                "model_sha256": MODEL_SHA,
                "ctx": CTX,
                "options": OPTIONS,
                "declaration_sha256": sha(decl.encode()),
                "first_request_sha256": sha(request.encode()),
                "args": args,
            })
    return out


def main():
    lines = "".join(json.dumps(e, ensure_ascii=False) + "\n" for e in episodes())
    path = HERE / "plan.jsonl"
    if "--check" in sys.argv:
        same = path.exists() and path.read_text() == lines
        print(f"plan.jsonl {'is' if same else 'is NOT'} what plan.py writes")
        return 0 if same else 1
    path.write_text(lines)
    for e in episodes():
        print(f"{e['n']}  {e['id']:24} seed {e['seed']}  gold {e['gold']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
