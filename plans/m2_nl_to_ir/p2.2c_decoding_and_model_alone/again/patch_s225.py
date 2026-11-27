#!/usr/bin/env python3
"""Patch S2.2.5's one shot (einaf/src/from_text.rs at commit 8c2037b0, in a checkout of its own) to write each call
whole, `calls.whole.jsonl`, beside the slim `generations.jsonl` its record keeps: `python3 patch_s225.py FILE`. Only
for requests.sh, which reads the requests S2.2.5's slim records do not keep; nothing of it is committed to that code."""
import sys

p = sys.argv[1]
s = open(p).read()
old = '    let mut f = std::fs::File::create(dir.join("generations.jsonl"))?;\n    for c in calls {'
new = ('    let mut whole = std::fs::File::create(dir.join("calls.whole.jsonl"))?;\n    for c in calls {\n'
       '        writeln!(whole, "{}", serde_json::to_string(c).expect("a call is JSON"))?;\n    }\n' + old)
assert old in s, "not S2.2.5's from_text.rs"
open(p, "w").write(s.replace(old, new, 1))
