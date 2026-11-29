#!/usr/bin/env python3
"""S2.2b.1's reading of the joined grammars by llama.cpp's sampler beside EinAf's acceptor, summed from the record
tools/llama_check.sh writes (runs/llama/llama.txt, this host's): `python3 llama_summary.py RECORD`. A line a text:
its name, whether the two read it alike, whether EinAf's acceptor accepts it, its tokens. Standard library only."""

import json
import sys


def main():
    lines = open(sys.argv[1]).read().split("\n")
    rows, i = [], 0
    while i < len(lines):
        if lines[i] and not lines[i].startswith(" "):
            j = json.loads(lines[i + 2].split("llama.cpp: ", 1)[1])
            rows.append((lines[i], j["agree"], j["einaf"]["accepted"], j["llama"]["tokens"]))
            i += 3
        else:
            i += 1
    print(f"{sum(r[1] for r in rows)} of {len(rows)} read alike; {sum(r[2] for r in rows)} accepted by both, "
          f"{sum(not r[2] for r in rows)} refused by both")
    for r in rows:
        print(*r, sep="\t")


if __name__ == "__main__":
    main()
