#!/usr/bin/env python3
"""Writes S2.2b.3's plan of generations, plan.tsv beside this file: `python3 mkplan.py MODE GUIDE [BUDGET]`, MODE
the way of guiding S2.2b.2 found best on step 1 (a request mode of `einaf steps run`), GUIDE its guide's version,
BUDGET its thinking budget where it has one. Run once, before the plan's first generation, and committed with the
plan it writes."""

import sys

ITEMS = [("zebra", "zebra", "Norwegian water|Japanese zebra"), ("youngest", "generic", "Cy"),
         ("seating", "generic", "Bob"), ("apples", "word", "3"), ("together", "word", "@undetermined"),
         ("more", "word", "Alice 7"), ("gap_fact", "word", "Bob 3|Alice 6|9"), ("contra", "word", "@contradiction"),
         ("unused", "word", "3"), ("bystander", "word", "9"), ("before", "word", "7"), ("kinds", "word", "@undetermined"),
         ("kinds_full", "word", "8"), ("boxes12", "word", "4"), ("boxes13", "word", "@undetermined"),
         ("pencils", "word", "47|21")]

mode = sys.argv[1]
guide = sys.argv[2]
budget = sys.argv[3] if len(sys.argv) > 3 else None
guided = f"--request-mode {mode} --guide {guide} --max-tokens 16384" + (f" --think-budget {budget}" if budget else "")
CONDS = [
    ("steps-off", "--request-mode thinking-off"),
    ("steps-guided", guided),
    ("whole-off", "--mode whole --request-mode thinking-off"),
    ("whole-guided", "--mode whole " + guided),
]
HEAD = f"""# S2.2b.3's plan of generations, fixed and committed before its first generation: a line a run, in the order run.
# condition, item, answer line, gold short answer (S2.2.5's, the stand-in reader's: @undetermined, @contradiction, or
# claims separated by |), and the options of `einaf from-text` beside the ones run.sh gives every run:
#   einaf from-text TEXT --id ITEM --answer-line LINE --record runs/COND/ITEM --gold-answer GOLD --loop-stop -T 60
# TEXT as S2.2b.2's: einaf/contract/ITEM/text.txt for the contract's six, plans/m2_nl_to_ir/p2.2_formalizer/steps/
# texts/ITEM.txt for the ten others.
#
# Every call: qwen3.5:4b (the GGUF sha256:a9d0a3e1...), greedy, seed 1, a context of 65 536 tokens, the whole
# catalogue, each step under its grammar in its fence, the chain's choice checked first, the stop on a loop, an output
# the budget or the stop cut read as the forms written before it (from-text's --cut keep-forms), each kernel call under
# a clock of 60 s; the one shot's questions and its answer as einaf from-text asks and prints them. EinAf at this file's
# commit, built with `--features cuda`; the watchdog kills an einaf past 12 GB.
#
# The conditions:
#   steps-off     the three steps, thinking off: S2.2.4's and S2.2.5's one shot, taken again today;
#   steps-guided  the three steps, each step's thinking guided by its questions (step 2's second call by step 3's),
#                 the way S2.2b.2 found best on step 1: {mode}, the guide's version {guide}{', a budget of ' + budget + ' thinking tokens' if budget else ''}
#                 (step1/README.md says why: of the guided ways, the one whose step 1 ended and parsed on the most
#                 items, its thinking an analysis of the questions' shape); 16 384 generated tokens a call at most;
#   whole-off     the program in one call, thinking off (S2.2.4's T2.2.4.9);
#   whole-guided  the program in one call, its thinking asked every question of the three steps, the same way.
"""
lines = [HEAD.rstrip("\n")]
for cond, flags in CONDS:
    for item, line, gold in ITEMS:
        lines.append(f"{cond}\t{item}\t{line}\t{gold}\t{flags}")
open(__file__.replace("mkplan.py", "plan.tsv"), "w").write("\n".join(lines) + "\n")
