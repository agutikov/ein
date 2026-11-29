# E-147 — A description is a fact inside a fact, which Ein loads, builds at root through an activator and holds to its declaration, at no cost the step-1 program feels

**Kind:** strength
**Status:** standing (a strength)
**Filed:** by [S2.2f.2b](../../p2.2f_text_analysis/s2.2f.2b_one_fact_a_sentence.md), 2026-11-29, on `99ad8114`'s engine with the
stage's EinAf
**Owner:** —

## What

**A thing the text describes is written as the text builds it**, a fact inside a fact nested as deep as the parse
nests it: `(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))))`, one argument
each. Ein takes it as it is:

- **It loads with no diagnostic**, in all 24 step-1 programs (the six texts under SPRING, XFM, IBM and spaCy), with
  `the` declared at each count written (one, two, three: IBM's house of two clauses) and each clause's relation at its
  own count beside the statement's (`smoke` at one place in a description and at two in *The Japanese smokes
  Parliaments*; a relation is overloaded by its count, Q-M1f.447).
- **It is built at root by a rule**, through the same door a relation made of words takes (E-145): `(rule
  make-description-1 (?t ?r ?k) :match (and (clause ?t ?k ?a) (headed ?t ?h) (named ?a ?x)) :assert (named ?t (the ?h
  (?r ?x))))`, the clause's relation `?r` an activator's parameter, written as the head of a fact inside the
  conclusion. Descriptions three deep are built bottom-up in one saturation, and the program again derives exactly
  the step-1 program's facts on the 24 (once the activators bind a name first, E-146).
- **Two descriptions written alike are one object** by the identity of a tuple
  ([Q-M1f.380](../../../../docs/decisions/language/Q-M1f.380-an-objects-identity-is-its-name-or-its-tuple.md)):
  `(the kool)` in sentences 8 and 12 of the Zebra puzzle (spaCy, XFM) is one term, the brand Kools, which no rule had
  to join; IBM's two bare houses are one too, its misparse. Which descriptions name one thing is left to a theory.
- **The contract's check reads it**: its finding 4 holds a fact inside a fact to a declaration from step 2, where a
  theory that reads it is imported; the step-1 programs have none.

## What it costs

From `einaf rules run … --out DIR`'s `summary.json`, v1 against v2 (the stage's record has the 24 rows): the
parse's rules derive at root 0 to 112 facts more (the Zebra puzzle under spaCy, 791 → 903: the relative clause's
walk and the clauses), in the same 20 to 63 ms a program; the step-1 program states fewer facts (the Zebra puzzle,
18 → 15) and fewer memberships (32 → 18), and **H, the blind enumerator's, shrinks on the Zebra puzzle** (14 242 →
12 522 under spaCy, 13 822 → 13 313 under SPRING): the enumerator guesses over the program's names, and a description
is no name, so `(own (the man …) zebra)` is never a candidate. On the seating it grows (162 → 354 under spaCy): `the`
and `of` are relations of their own, guessed about at their counts.

## Evidence

`einaf/tests/by_rules.rs`' `the_rules_read_every_text_under_every_parse_into_a_step_1_program` (the 24 judged,
`nested_findings` empty, `Run::agrees`) and `the_zebra_puzzles_descriptions_and_the_cases_the_record_reads`;
`einaf::by_rules`' `a_description_is_written_as_a_nested_term`; `ein saturate --dump DIR/again.ein`, the `named` facts
`make-description-1` derives.
