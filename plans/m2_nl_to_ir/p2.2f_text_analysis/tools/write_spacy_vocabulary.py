#!/usr/bin/env python3
"""spaCy's closed vocabulary, the label sets its model declares, as the list EinAf's check holds the rules over a
dependency parse to (`einaf/rules/vocabulary/spacy.txt`).

    python3 write_spacy_vocabulary.py [--labels FILE] [--out FILE] [--check]

Reads `labels.json`, which `run_spacy.py` writes beside its parses (S2.2f.2a's run on the CPU, in this checkout's
`check/runs/spacy-en_core_web_trf/` by default, gitignored): each label set read off the model's components at its
pinned version. Writes a category and an item a line: `dep` (the parser's labels), `tag` (the tagger's, Penn
Treebank's), `pos` (the coarse tags the attribute ruler assigns, Universal Dependencies'), `morph` (each
`Feature=Value` the attribute ruler assigns), `ent` (the entity recognizer's types), and `iob`, the two places a
token takes in an entity, `B` and `I`, the scheme of spaCy's `Token.ent_iob_` (its third value, `O`, is a token in
no entity, which EinAf writes no fact of). Standard library only. `--check` writes nothing and fails where the
committed list is not what it would write.
"""

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import texts  # noqa: E402

LABELS = os.path.join(texts.ROOT, "plans", "m2_nl_to_ir", "p2.2f_text_analysis", "check", "runs",
                      "spacy-en_core_web_trf", "labels.json")
OUT = os.path.join(texts.ROOT, "einaf", "rules", "vocabulary", "spacy.txt")


def written(labels):
    s = {
        "dep": "the parser's labels, nlp.get_pipe('parser').labels (ROOT, the label of a sentence's root, among them)",
        "tag": "the tagger's labels, nlp.get_pipe('tagger').labels",
        "pos": "the POS the attribute ruler's patterns assign, nlp.get_pipe('attribute_ruler').patterns",
        "morph": "each Feature=Value of the MORPH the attribute ruler's patterns assign",
        "ent": "the entity recognizer's labels, nlp.get_pipe('ner').labels",
    }
    head = f"""# spaCy's closed vocabulary: every name a rule over a dependency parse may write (einaf/rules/spacy.v*.ein), each
# as spaCy writes it; EinAf's check spells each by EinAf's spelling of a parse in Ein names (a character a name
# does not take is `_`; `Feature=Value` is two names) and holds the rules to the list. Generated, not edited by
# hand, from the label sets the model declares, each read off its components: the model {labels["model"]} under
# spaCy {labels["spacy"]}.
#
# dep: {s["dep"]}.
# tag: {s["tag"]}.
# pos: {s["pos"]}.
# morph: {s["morph"]}.
# ent: {s["ent"]}.
# iob: the places a token takes in an entity, spaCy's Token.ent_iob_: B and I (O, a token in no entity, has no fact).
#
# A line is a category, a tab, and the item.
"""
    lines = [head]
    for cat in ["dep", "tag", "pos", "morph", "ent"]:
        for item in labels[cat]:
            lines.append(f"{cat}\t{item}\n")
    for item in ["B", "I"]:
        lines.append(f"iob\t{item}\n")
    return "\n".join([lines[0]]) + "\n" + "".join(lines[1:])


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--labels", default=LABELS)
    ap.add_argument("--out", default=OUT)
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args()
    with open(a.labels, encoding="utf-8") as f:
        text = written(json.load(f))
    if a.check:
        old = open(a.out, encoding="utf-8").read() if os.path.exists(a.out) else None
        if old != text:
            print(f"{a.out}: not what write_spacy_vocabulary.py writes")
            return 1
        return 0
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    with open(a.out, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"{a.out}: {text.count(chr(10)) - head_lines(text)} items")
    return 0


def head_lines(text):
    return sum(1 for line in text.splitlines() if line.startswith("#") or not line.strip())


if __name__ == "__main__":
    sys.exit(main())
