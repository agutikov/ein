#!/usr/bin/env python3
"""S2.2c.2's plan of runs with the model, written before the first generation: plan.jsonl, a line a run, in the
order run, each with its request whole (what `einaf generate` is given).

The model alone: the text and the answer line, as one user message, the text first and the line after a blank
line; nothing of Ein, no system message, no example. The model qwen3.5:4b (the GGUF whose SHA-256 is
a9d0a3e1…ac50), on the GPU, a context of 65 536 tokens, **65 000 generated tokens at most** a run, the thinking
included (S2.2.2's budget for the model alone, the record this stage reads against), and every run asks for the
stop on a loop (LoopStop::STAGE: a cycle four times over, over 64 tokens or more, of 2 048 tokens at most), which
changes no token before it.

The texts, five: the Zebra text and its two edits (nl2smt/puzzles/), with S2.2.5's answer line for them
(einaf/prompts/answer-lines/zebra.v1.md); the renamed puzzle and the unseen one (texts/), each with that line's
words, its two questions in place of the Zebra text's (texts/*.line.txt).

The decodings, three:
  greedy  thinking on, greedy, the stop on a loop; one run a text
  chain   thinking on, the model's own chain (`Sampler::model_default()`: a presence penalty of 1.5 over the last
          64 tokens, top-k 20, top-p 0.95, temperature 1, a draw), seeded; SEEDS runs a text, seeds 1 to SEEDS
  off     thinking off, greedy, the stop on a loop; one run a text
The order: every text's greedy run, then the chain a seed at a time over the five texts, then thinking off.

The gold short answer of each text is the stand-in reader's (`einaf::answer::score`): claims separated by `|`, or
@undetermined / @contradiction. How an answer is read is judge.py's, beside the plan.

    python3 plan.py           # writes plan.jsonl
    python3 plan.py --check   # plan.jsonl is what this writes
"""
import hashlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]

SEEDS = 5
BUDGET = 65_000
LOOP_STOP = {"repeats": 4, "min_tokens": 64, "max_period": 2048}
GREEDY = [{"sampler": "greedy"}]
CHAIN = [
    {"sampler": "penalties", "last_n": 64, "repeat": 1.0, "frequency": 0.0, "presence": 1.5},
    {"sampler": "top-k", "k": 20},
    {"sampler": "top-p", "p": 0.95, "min_keep": 1},
    {"sampler": "temp", "t": 1.0},
    {"sampler": "dist"},
]
ZEBRA_LINE = "einaf/prompts/answer-lines/zebra.v1.md"
TEXTS = [
    ("zebra", "nl2smt/puzzles/zebra.txt", ZEBRA_LINE, "Norwegian water|Japanese zebra"),
    ("zebra-minus-15", "nl2smt/puzzles/zebra-minus-15.txt", ZEBRA_LINE, "@undetermined"),
    ("zebra-contradiction", "nl2smt/puzzles/zebra-contradiction.txt", ZEBRA_LINE, "@contradiction"),
    ("renamed", "plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/renamed.txt",
     "plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/renamed.line.txt", "potter mead|weaver llama"),
    ("unseen", "plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/unseen.txt",
     "plans/m2_nl_to_ir/p2.2c_decoding_and_model_alone/alone/texts/unseen.line.txt", "Agnes wool|Emil turban"),
]


def sha(text):
    return "sha256:" + hashlib.sha256(text.encode()).hexdigest()


def request(content, thinking, sampler, seed):
    return {
        "prompt": {"kind": "chat", "messages": [{"role": "user", "content": content}], "tools": []},
        "thinking": thinking,
        "grammar": None,
        "sampler": sampler,
        "seed": seed,
        "max_tokens": BUDGET,
        "logprobs": None,
        "keep": None,
        "loop_stop": LOOP_STOP,
    }


def runs():
    texts = []
    for tid, tpath, lpath, gold in TEXTS:
        text = (ROOT / tpath).read_text()
        line = (ROOT / lpath).read_text()
        content = text.rstrip("\n") + "\n\n" + line.rstrip("\n")
        texts.append((tid, tpath, lpath, gold, text, line, content))
    order = []
    for t in texts:
        order.append((t, "greedy", True, GREEDY, 1))
    for seed in range(1, SEEDS + 1):
        for t in texts:
            order.append((t, "chain", True, CHAIN, seed))
    for t in texts:
        order.append((t, "off", False, GREEDY, 1))
    out = []
    for n, ((tid, tpath, lpath, gold, text, line, content), dec, thinking, sampler, seed) in enumerate(order, 1):
        rid = f"{tid}.{dec}" + (f".s{seed}" if dec == "chain" else "")
        out.append({
            "n": n,
            "id": rid,
            "text": tid,
            "text_path": tpath,
            "text_sha256": sha(text),
            "line_path": lpath,
            "line_sha256": sha(line),
            "gold": gold,
            "decoding": dec,
            "request": request(content, thinking, sampler, seed),
        })
    return out


def main():
    lines = "".join(json.dumps(r, ensure_ascii=False) + "\n" for r in runs())
    path = HERE / "plan.jsonl"
    if "--check" in sys.argv:
        same = path.exists() and path.read_text() == lines
        print(f"plan.jsonl {'is' if same else 'is NOT'} what plan.py writes")
        return 0 if same else 1
    path.write_text(lines)
    for r in runs():
        q = r["request"]
        print(f"{r['n']:2}  {r['id']:28} thinking {'on ' if q['thinking'] else 'off'}  "
              f"{q['sampler'][-1]['sampler']:6} seed {q['seed']}  gold {r['gold']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
