//! **Step 1's facts read off a parse by Ein rules, with no model and no
//! parser**: the dependency parse the recorded analyses hold, as Ein facts
//! the kernel loads; the rule files held to their parses' closed
//! vocabularies; the rules run on the six texts with steps by hand under each
//! AMR parser and the dependency parse, the reading read off root, EinAf's
//! pass, the program loaded again deriving exactly what the step-1 program
//! states, and the step-1 program judged; one fact a sentence and a thing
//! written as the text names it; the first rules beside; the step-1 program
//! completed by a theory written after it and solved, on the six texts under
//! SPRING and the dependency parse; and `einaf rules` end to end.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;

use einaf::analysis::{self, Choice, Given};
use einaf::by_rules::{self, Parse, Run, Version, sexpr::Sx, theory};
use einaf::kernel::{self, Bounds, Outcome, Part, Question, Source};
use einaf::prompts::Template;

const TEXTS: [&str; 6] = ["apples", "more", "seating", "together", "youngest", "zebra"];
const PARSES: [&str; 4] = ["spring", "xfm", "ibm", "spacy"];

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn file(text: &str) -> PathBuf {
    package()
        .join("tests/fixtures/analysis")
        .join(format!("{text}.json"))
}

fn given(text: &str, parse: &Parse) -> Given {
    let parser = match parse {
        Parse::Amr(p) => p.clone(),
        Parse::Spacy => analysis::DEFAULT_PARSER.to_string(),
    };
    let choice = Choice {
        parser,
        ..Choice::default()
    };
    Given::read(&file(text), choice).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn bounds() -> Bounds {
    Bounds {
        clock: Some(ein_corpus::FAR),
        ..Bounds::default()
    }
}

fn run(text: &str, parse: &str, version: Version) -> (Given, Run) {
    let p = Parse::from_word(parse).unwrap();
    let g = given(text, &p);
    let r = by_rules::run(&g, &p, version, bounds())
        .unwrap_or_else(|e| panic!("{text} under {parse}, {}: {e}", version.word()));
    (g, r)
}

/// **Every recorded analysis holds its dependency parse, and it loads as
/// facts**: a sentence's tokens a sentence, at positions 1 to n, each head a
/// token of its sentence or 0 at the root alone; the facts form judged at
/// root alone with no diagnostic, each fact quoting a sentence of the text.
#[test]
fn every_recorded_dependency_parse_reads_and_loads_as_facts() {
    let mut tokens = 0;
    for t in TEXTS {
        let g = given(t, &Parse::Spacy);
        let d = g.dependencies().unwrap();
        for (k, sentence) in d.sentences.iter().enumerate() {
            assert!(!sentence.is_empty(), "{t}: sentence {} has no token", k + 1);
            for (i, tok) in sentence.iter().enumerate() {
                assert_eq!(tok.i, i + 1, "{t}: sentence {}", k + 1);
                assert!(tok.head <= sentence.len(), "{t}: {tok:?}");
                assert_eq!(tok.head == 0, tok.dep == "ROOT", "{t}: {tok:?}");
                assert!(!tok.tag.is_empty(), "{t}: {tok:?} has no fine tag");
            }
            assert_eq!(
                sentence.iter().filter(|x| x.dep == "ROOT").count(),
                1,
                "{t}: sentence {} has one root",
                k + 1
            );
            tokens += sentence.len();
        }
        let p = analysis::dependencies::program(&g).unwrap();
        let name = format!("{t}.dependencies.ein");
        let src = Source::Text {
            text: &p.text,
            name: &name,
            base_dir: None,
        };
        let f = kernel::call(src, &[Question::NoSearch], bounds());
        assert_eq!(
            f[0].outcome.as_ref().unwrap()[0].outcome,
            Outcome::NotDecided,
            "{name}: {:?}",
            f[0].diagnostics
        );
        assert!(
            f[0].diagnostics.is_empty(),
            "{name}: {:?}",
            f[0].diagnostics
        );
        let facts: Vec<&str> = p.text.lines().filter(|l| l.starts_with("(dep-")).collect();
        assert_eq!(facts.len(), p.facts, "{name}");
        for l in facts {
            let source = l
                .split(":source \"")
                .nth(1)
                .and_then(|s| s.strip_suffix("\")"))
                .unwrap_or_else(|| panic!("{name}: no :source: {l}"));
            assert!(
                g.analysis.sentences.iter().any(|s| s == source),
                "{name}: {l}"
            );
        }
    }
    assert_eq!(tokens, 258, "the six texts' tokens");
}

/// **Each rule file names only its parse's closed vocabulary**, the names
/// EinAf declares and Ein's words; and the check finds a rule that names a
/// word or a concept.
#[test]
fn the_rule_files_name_only_their_parses_closed_vocabulary() {
    for (file, list) in by_rules::rule_files() {
        let found = by_rules::vocabulary_check(&file, list.as_ref()).unwrap();
        assert!(found.is_empty(), "{}: {found:?}", file.file);
        let parsed = kernel::parse(file.text, file.file);
        assert!(
            parsed.findings.is_empty(),
            "{}: {:?}",
            file.file,
            parsed.findings
        );
    }
    let amr = by_rules::list_names(&by_rules::AMR_LIST);
    assert!(amr.contains("ARG0") && amr.contains("and_") && amr.contains("have-degree-91"));
    assert!(!amr.contains("person"), "no named-entity type is listed");
    let spacy = by_rules::list_names(&by_rules::SPACY_LIST);
    for n in [
        "nsubjpass",
        "PROPN",
        "WRB",
        "VerbForm",
        "Part",
        "PRODUCT",
        "B",
    ] {
        assert!(spacy.contains(n), "{n}");
    }
    // A rule that matches a preposition's word, or a concept, is caught.
    let text = format!(
        "{}\n(rule dep-with () :match (and (dep-arc ?x prep ?q) (dep-lemma ?q with)) \
         :assert (called ?x ?q) :why \"{{?x}}\")\n",
        by_rules::SPACY.text
    );
    let leaked: &'static str = Box::leak(text.into_boxed_str());
    let bad = Template {
        file: "spacy.bad.ein",
        text: leaked,
    };
    let found = by_rules::vocabulary_check(&bad, Some(&by_rules::SPACY_LIST)).unwrap();
    assert_eq!(
        found.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
        ["with"]
    );
    let text = format!(
        "{}\n(rule amr-drink () :match (amr-node ?s ?n drink-01) :assert (amr-event ?n) :why \"{{?n}}\")\n",
        by_rules::AMR.text
    );
    let leaked: &'static str = Box::leak(text.into_boxed_str());
    let bad = Template {
        file: "amr.bad.ein",
        text: leaked,
    };
    let found = by_rules::vocabulary_check(&bad, Some(&by_rules::AMR_LIST)).unwrap();
    assert_eq!(
        found.iter().map(|o| o.name.as_str()).collect::<Vec<_>>(),
        ["drink-01"]
    );
}

/// **A run's program, its program again and its step-1 program, judged**:
/// the program monotone and judged at root alone; every thing called or
/// described one way; the program again derives, under the relations the
/// pass made, exactly the facts the step-1 program states; the step-1
/// program loads, is *not decided* at root and *several* under `--single`
/// (no mechanism: H from the blind enumerator), the contract's check finds
/// nothing at step 1 nor, of a fact inside a fact, at step 2; and every
/// `:source` is a sentence of the text.
fn judged(name: &str, g: &Given, run: &Run) {
    assert!(run.root.monotone, "{name}: the program is monotone");
    assert_eq!(run.root.writer.as_deref(), Some("no-search"), "{name}");
    let c = &run.written.counts;
    assert_eq!((c.uncalled, c.ambiguous, c.cut), (0, 0, 0), "{name}");
    assert!(
        run.agrees(),
        "{name}: again derived {:?}, the step-1 program states {:?}",
        run.made,
        run.written.facts
    );
    assert_eq!(run.made.len(), c.statements + c.denials, "{name}");
    let j = by_rules::judge(
        &run.written.step1,
        &g.analysis.sentences.join(" "),
        bounds(),
    );
    assert_eq!(j.refused, None, "{name}");
    assert_eq!(j.no_search, "not decided", "{name}");
    assert_eq!(j.single, "several", "{name}");
    assert_eq!(j.writer.as_deref(), Some("blind"), "{name}");
    assert!(j.findings.is_empty(), "{name}: {:?}", j.findings);
    assert!(
        j.nested_findings.is_empty(),
        "{name}: {:?}",
        j.nested_findings
    );
    for l in run.written.step1.lines().filter(|l| l.contains(":source")) {
        let source = l
            .split(":source \"")
            .nth(1)
            .and_then(|s| s.strip_suffix("\")"))
            .unwrap();
        assert!(
            g.analysis.sentences.iter().any(|s| s == source),
            "{name}: {l}"
        );
    }
}

/// What each run of the first rules comes to, by text and parse:
/// statements, denials, questions, relations made, memberships.
const COUNTS_V1: [(&str, &str, [usize; 5]); 24] = [
    ("apples", "spring", [2, 0, 1, 2, 5]),
    ("apples", "xfm", [2, 0, 1, 2, 5]),
    ("apples", "ibm", [2, 0, 1, 2, 4]),
    ("apples", "spacy", [2, 0, 1, 2, 3]),
    ("more", "spring", [3, 0, 1, 2, 4]),
    ("more", "xfm", [3, 0, 1, 2, 4]),
    ("more", "ibm", [2, 0, 2, 1, 4]),
    ("more", "spacy", [2, 0, 1, 2, 4]),
    ("seating", "spring", [5, 2, 1, 3, 7]),
    ("seating", "xfm", [5, 2, 1, 3, 7]),
    ("seating", "ibm", [5, 2, 1, 3, 7]),
    ("seating", "spacy", [4, 2, 1, 3, 6]),
    ("together", "spring", [2, 0, 1, 3, 6]),
    ("together", "xfm", [2, 0, 1, 3, 6]),
    ("together", "ibm", [2, 0, 1, 3, 5]),
    ("together", "spacy", [2, 0, 1, 3, 3]),
    ("youngest", "spring", [2, 0, 1, 2, 3]),
    ("youngest", "xfm", [2, 0, 1, 2, 3]),
    ("youngest", "ibm", [2, 0, 1, 2, 3]),
    ("youngest", "spacy", [2, 0, 1, 2, 3]),
    ("zebra", "spring", [17, 0, 2, 10, 34]),
    ("zebra", "xfm", [18, 0, 2, 12, 31]),
    ("zebra", "ibm", [16, 0, 2, 10, 32]),
    ("zebra", "spacy", [18, 0, 2, 11, 32]),
];

/// **The first rules read every text under every parse into a step-1
/// program**, judged, each count pinned: a sentence's preposition and
/// relative clause facts of their own, every thing called.
#[test]
fn the_first_rules_read_every_text_under_every_parse_into_a_step_1_program() {
    for t in TEXTS {
        for p in PARSES {
            assert!(
                COUNTS_V1.iter().any(|(a, b, _)| *a == t && *b == p),
                "{t} under {p}"
            );
        }
    }
    for (t, p, counts) in COUNTS_V1 {
        let (g, run) = run(t, p, Version::V1);
        let name = format!("{t} under {p}, v1");
        let c = &run.written.counts;
        assert_eq!(
            [
                c.statements,
                c.denials,
                c.questions,
                c.relations,
                c.memberships
            ],
            counts,
            "{name}"
        );
        assert_eq!((c.descriptions, c.clauses), (0, 0), "{name}");
        judged(&name, &g, &run);
    }
}

/// What each run comes to, by text and parse: statements, denials,
/// questions, relations made (a clause's among them), memberships, things
/// described, of them with no clause, and clauses.
const COUNTS: [(&str, &str, [usize; 8]); 24] = [
    ("apples", "spring", [2, 0, 1, 2, 2, 1, 1, 0]),
    ("apples", "xfm", [2, 0, 1, 2, 2, 1, 1, 0]),
    ("apples", "ibm", [2, 0, 1, 2, 2, 1, 1, 0]),
    ("apples", "spacy", [2, 0, 1, 2, 2, 0, 0, 0]),
    ("more", "spring", [3, 0, 1, 2, 2, 0, 0, 0]),
    ("more", "xfm", [3, 0, 1, 2, 3, 1, 1, 0]),
    ("more", "ibm", [2, 0, 2, 1, 2, 0, 0, 0]),
    ("more", "spacy", [2, 0, 1, 2, 3, 0, 0, 0]),
    ("seating", "spring", [4, 2, 1, 3, 5, 1, 0, 1]),
    ("seating", "xfm", [4, 2, 1, 3, 5, 1, 0, 1]),
    ("seating", "ibm", [4, 2, 1, 3, 5, 1, 0, 1]),
    ("seating", "spacy", [4, 2, 1, 3, 5, 1, 0, 1]),
    ("together", "spring", [2, 0, 1, 3, 2, 2, 2, 0]),
    ("together", "xfm", [2, 0, 1, 3, 2, 2, 2, 0]),
    ("together", "ibm", [2, 0, 1, 3, 2, 2, 2, 0]),
    ("together", "spacy", [2, 0, 1, 3, 2, 0, 0, 0]),
    ("youngest", "spring", [2, 0, 1, 2, 3, 0, 0, 0]),
    ("youngest", "xfm", [2, 0, 1, 2, 3, 0, 0, 0]),
    ("youngest", "ibm", [2, 0, 1, 2, 3, 0, 0, 0]),
    ("youngest", "spacy", [2, 0, 1, 2, 3, 0, 0, 0]),
    ("zebra", "spring", [15, 0, 2, 15, 17, 19, 11, 8]),
    ("zebra", "xfm", [15, 0, 2, 16, 13, 21, 13, 8]),
    ("zebra", "ibm", [15, 0, 2, 13, 17, 17, 12, 6]),
    ("zebra", "spacy", [15, 0, 2, 13, 18, 17, 11, 6]),
];

/// The sentences that give more than one fact, by text, parse and sentence,
/// with the count: each a conjunction, things joined (*Ann, Bob and Cy sit
/// …*, a fact a conjunct) or AMR's `and` of two events (*Who has more
/// apples, and by how many?*, a question and a statement).
const SEVERAL: [(&str, &str, usize, usize); 7] = [
    ("seating", "spring", 1, 3),
    ("seating", "xfm", 1, 3),
    ("seating", "ibm", 1, 3),
    ("seating", "spacy", 1, 3),
    ("more", "spring", 3, 2),
    ("more", "xfm", 3, 2),
    ("more", "ibm", 3, 2),
];

/// **The rules read every text under every parse into a step-1 program**,
/// judged, each count pinned; and **one fact a sentence**: every sentence
/// gives exactly one statement, denial or question, but the conjunctions
/// [`SEVERAL`] names.
#[test]
fn the_rules_read_every_text_under_every_parse_into_a_step_1_program() {
    for t in TEXTS {
        for p in PARSES {
            assert!(
                COUNTS.iter().any(|(a, b, _)| *a == t && *b == p),
                "{t} under {p}"
            );
        }
    }
    for (t, p, counts) in COUNTS {
        let (g, run) = run(t, p, Version::V2);
        let name = format!("{t} under {p}");
        let c = &run.written.counts;
        assert_eq!(
            [
                c.statements,
                c.denials,
                c.questions,
                c.relations,
                c.memberships,
                c.descriptions,
                c.bare,
                c.clauses
            ],
            counts,
            "{name}"
        );
        judged(&name, &g, &run);
        let mut per: BTreeMap<usize, usize> = BTreeMap::new();
        for s in &run.reading.said {
            *per.entry(s.sentence).or_default() += 1;
        }
        for n in 1..=g.analysis.sentences.len() {
            let want = SEVERAL
                .iter()
                .find(|(a, b, k, _)| *a == t && *b == p && *k == n)
                .map(|x| x.3)
                .unwrap_or(1);
            assert_eq!(
                per.get(&n).copied().unwrap_or(0),
                want,
                "{name}: sentence {n}, {:?}",
                g.analysis.sentences[n - 1]
            );
        }
    }
}

/// The rules of a file that conclude what a sentence says, and what their
/// `:match` reads.
fn saying_rules(file: &Template) -> Vec<(String, BTreeSet<String>)> {
    let mut out = Vec::new();
    for f in by_rules::sexpr::read_all(file.text).unwrap() {
        if f.head() != Some("rule") {
            continue;
        }
        let items = f.items().unwrap();
        let at = |k: &str| {
            items
                .iter()
                .position(|x| x.atom() == Some(k))
                .and_then(|i| items.get(i + 1))
        };
        let heads = |x: Option<&Sx>| -> BTreeSet<String> {
            let mut out = BTreeSet::new();
            fn walk(x: &Sx, out: &mut BTreeSet<String>) {
                if let Some(h) = x.head() {
                    out.insert(h.to_string());
                }
                for i in x.items().into_iter().flatten() {
                    walk(i, out);
                }
            }
            if let Some(x) = x {
                walk(x, &mut out);
            }
            out
        };
        let concludes = heads(at(":assert"));
        if ["statement", "denial", "question"]
            .iter()
            .any(|h| concludes.contains(*h))
        {
            out.push((items[1].to_string(), heads(at(":match"))));
        }
    }
    out
}

/// **No fact is a preposition's, an adverb's or a relative clause's**: every
/// rule of the two rule files that concludes a statement, a denial or a
/// question reads the sentence's root (`dep-root`), its stated event
/// (`amr-stated`) or its top (`amr-top`); a preposition, an adverb and a
/// relative clause conclude a `clause` of the thing they describe. The first
/// rules did not keep to it.
#[test]
fn no_fact_is_a_prepositions_an_adverbs_or_a_relative_clauses() {
    for file in [by_rules::SPACY, by_rules::AMR] {
        let rules = saying_rules(&file);
        assert!(rules.len() >= 14, "{}: {}", file.file, rules.len());
        for (rule, reads) in rules {
            assert!(
                ["dep-root", "amr-stated", "amr-top"]
                    .iter()
                    .any(|h| reads.contains(*h)),
                "{}: {rule} concludes what a sentence says and reads {reads:?}",
                file.file
            );
        }
    }
    let first: Vec<String> = [by_rules::SPACY_V1, by_rules::AMR_V1]
        .iter()
        .flat_map(saying_rules)
        .filter(|(_, reads)| {
            !["dep-root", "amr-stated", "amr-top"]
                .iter()
                .any(|h| reads.contains(*h))
        })
        .map(|(r, _)| r)
        .collect();
    assert_eq!(
        first,
        [
            "dep-thing-adverb",
            "dep-thing-preposition",
            "dep-thing-preposition-quantity",
            "amr-thing-related",
            "amr-thing-related-via",
            "amr-thing-related-quantity"
        ]
    );
}

/// The things a run's reading writes, the statements' and their clauses',
/// each once.
fn every_thing(run: &Run) -> BTreeSet<Sx> {
    let mut out = BTreeSet::new();
    let mut walk: Vec<Sx> = run
        .reading
        .said
        .iter()
        .flat_map(|s| s.things.clone())
        .collect();
    while let Some(t) = walk.pop() {
        if out.insert(t.clone()) {
            for c in run.reading.clauses.get(&t).into_iter().flatten() {
                walk.extend(c.things.iter().cloned());
            }
        }
    }
    out
}

/// **A thing is written as the text names it**, on the six texts under
/// every parse: no thing a clause describes is called, so none is named by
/// its clause's object; and no thing is the bare atom of a common noun, a
/// spaCy noun's lemma or an AMR node's concept with no name and no modifier,
/// but a thing a number counts, the kind counted, and a quantity's node.
#[test]
fn a_thing_is_written_as_the_text_names_it() {
    let mut counted = 0;
    for t in TEXTS {
        for p in PARSES {
            let (g, run) = run(t, p, Version::V2);
            let name = format!("{t} under {p}");
            let r = &run.reading;
            for x in r.clauses.keys() {
                assert!(r.described.contains_key(x), "{name}: {x} has a clause");
                assert!(!r.called.contains_key(x), "{name}: {x} is called");
            }
            let words = |x: &Sx| -> Option<(usize, usize)> {
                let a = x.atom()?.strip_prefix('s')?;
                let (s, i) = a.split_once('-')?;
                Some((s.parse().ok()?, i.get(1..)?.parse().ok()?))
            };
            let amr_facts: Vec<Sx> = match &run.parse {
                Parse::Amr(_) => by_rules::sexpr::read_all(&analysis::facts::program(&g).text)
                    .unwrap()
                    .into_iter()
                    .map(|f| {
                        // The fact without its :source.
                        let items = f.items().unwrap();
                        let end = items
                            .iter()
                            .position(|x| x.atom() == Some(":source"))
                            .unwrap_or(items.len());
                        Sx::List(items[..end].to_vec())
                    })
                    .collect(),
                Parse::Spacy => Vec::new(),
            };
            for x in every_thing(&run) {
                let Some(called) = r.called.get(&x).and_then(|c| c.iter().next()) else {
                    continue;
                };
                match &run.parse {
                    Parse::Spacy => {
                        let Some((s, i)) = words(&x) else { continue };
                        let sentence = &g.dependencies().unwrap().sentences[s - 1];
                        let tok = &sentence[i - 1];
                        if tok.pos != "NOUN" || called.atom() != Some(&analysis::name(&tok.lemma)) {
                            continue;
                        }
                        let counts = sentence.iter().any(|d| {
                            d.head == i
                                && (d.dep == "nummod"
                                    || (d.dep == "amod"
                                        && sentence
                                            .iter()
                                            .any(|w| w.head == d.i && w.tag == "WRB")))
                        });
                        assert!(counts, "{name}: {x} is the bare noun {called}");
                        counted += 1;
                    }
                    Parse::Amr(_) => {
                        let concept = amr_facts.iter().find_map(|f| {
                            let i = f.items().unwrap();
                            (f.head() == Some("amr-node") && i.get(2) == Some(&x))
                                .then(|| i[3].clone())
                        });
                        if concept.as_ref() != Some(called) {
                            continue;
                        }
                        let quant = Sx::Atom("quant".to_string());
                        let counts = amr_facts.iter().any(|f| {
                            let i = f.items().unwrap();
                            (matches!(f.head(), Some("amr-const" | "amr-role"))
                                && i.get(1) == Some(&x)
                                && i.get(2) == Some(&quant))
                                || (f.head() == Some("amr-role")
                                    && i.get(2) == Some(&quant)
                                    && i.get(3) == Some(&x))
                        });
                        assert!(counts, "{name}: {x} is the bare concept {called}");
                        counted += 1;
                    }
                }
            }
        }
    }
    assert_eq!(counted, 40, "things called by the kind a number counts");
}

/// **The Zebra puzzle's two sentences that describe things**, sentence 11
/// and sentence 12, each one fact over both parses, its things descriptions
/// nested as the parse nests them; and the cases a reading of the failure
/// classes turns on.
#[test]
fn the_zebra_puzzles_descriptions_and_the_cases_the_record_reads() {
    let step1 = |t: &str, p: &str| run(t, p, Version::V2).1.written.step1;
    let has = |program: &str, fact: &str| program.lines().any(|l| l.starts_with(fact));
    let z = step1("zebra", "spacy");
    for f in [
        "(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))) :source \"The man who smokes Chesterfields lives in the house next to the man with the fox.\")",
        "(be_smoked_in (the kool) (the house (next_to (the house (be_kept (the horse))))) :source \"Kools are smoked in the house next to the house where the horse is kept.\")",
        "(be five house :source",
        "(own Spaniard (the dog) :source",
        "(be_drunk_in (the coffee) green_house :source",
        "(be_immediately_to green_house (the right (of ivory_house)) :source",
        "(drink Lucky_Strike_smoker orange_juice :source",
        "(live_next_to Norwegian blue_house :source",
        "  :goal (and (drink ?x16 (the water)) (own ?x17 (the zebra)))",
        "(relation the Thing Clause :why \"the {?3}, {?4}\")",
        "(relation next_to Thing :why \"next to {?3}\")",
        "(instance Chesterfields PRODUCT :source",
        "(instance orange_juice juice :source",
    ] {
        assert!(has(&z, f), "zebra, spacy: {f}\n{z}");
    }
    for f in [
        "(next_to ",
        "(with ",
        "(instance house house",
        "(instance dog",
    ] {
        assert!(!has(&z, f), "zebra, spacy: {f}\n{z}");
    }
    let z = step1("zebra", "spring");
    for f in [
        "(live-01_ARG0_location (the man (smoke-02_location Chesterfields)) (the house (location_next-to (the man (have-03_ARG1 (the fox))))) :source \"The man who smokes Chesterfields lives in the house next to the man with the fox.\")",
        "(smoke-02_ARG1_location Kools (the house (location_next-to (the house (keep-01_ARG1 (the horse))))) :source \"Kools are smoked in the house next to the house where the horse is kept.\")",
        "(quant (n z 5) house :source",
        "(own-01_ARG0_ARG1 (the person (smoke-02_ARG1 old_gold)) (the snail) :source",
        "(drink-01_ARG0_ARG1 (the person (smoke-02_ARG1 Lucky_Strike)) (the juice (source (the orange))) :source",
        "(drink-01_ARG1_location (the coffee) green_house :source",
        "(live-01_ARG0_location_next-to Norway_person blue_house :source",
        "  :goal (and (drink-01_ARG0_ARG1 ?x16 (the water)) (own-01_ARG0_ARG1 ?x17 (the zebra)))",
    ] {
        assert!(has(&z, f), "zebra, spring: {f}\n{z}");
    }
    assert!(!has(&z, "(location_next-to "), "zebra, spring:\n{z}");
    let s = step1("seating", "spacy");
    assert!(
        has(&s, "(sit_in Bob (the row (of three chair)) :source"),
        "{s}"
    );
    assert!(has(&s, "(not (sit_in Cy first_chair) :source"), "{s}");
    assert!(has(&s, "(sit_next_to Ann Bob :source"), "{s}");
    let s = step1("seating", "spring");
    assert!(
        has(
            &s,
            "(sit-01_ARG1_ARG2 Cy (the row (consist-of (n z 3) chair)) :source"
        ),
        "{s}"
    );
    assert!(!has(&s, "(consist-of "), "{s}");
    assert!(has(&s, "(not (sit-01_ARG1_ARG2 Cy 1_chair) :source"), "{s}");
    let a = step1("apples", "spring");
    assert!(
        has(
            &a,
            "(give-01_ARG0_ARG1_ARG2 (the he) (n z 2) thing Alice :source"
        ),
        "AMR's pronoun a concept: {a}"
    );
    let a = step1("apples", "spacy");
    assert!(has(&a, "(give_to He (n z 2) Alice :source"), "{a}");
    assert!(has(&a, "  :goal (have Bob ?x3 apple)"), "{a}");
    let z = step1("zebra", "ibm");
    assert!(
        has(
            &z,
            "(smoke-01_ARG1_location Kool-Aid (the house (keep-01_ARG1 (the horse)) (location_next-to (the house))) :source"
        ),
        "a description of two clauses, IBM's: {z}"
    );
    assert!(
        has(&z, "(relation the Thing Clause Clause :why"),
        "the at its count of three: {z}"
    );
}

/// **The first rules' cases**, as their record reads them: the passive of
/// *drink* in the sentence's voice, *next to* in the key, a denial, a
/// number as a numeral and a number as a word, a multi-word name, the two
/// questions with an unknown each, and the facts of a preposition and a
/// relative clause of their own.
#[test]
fn the_cases_the_first_rules_record_reads_are_in_their_programs() {
    let step1 = |t: &str, p: &str| run(t, p, Version::V1).1.written.step1;
    let has = |program: &str, fact: &str| program.lines().any(|l| l.starts_with(fact));
    let z = step1("zebra", "spring");
    for f in [
        "(drink-01_ARG1_location coffee green_house :source",
        "(drink-01_ARG0_ARG1 Ukraine_person tea :source",
        "(live-01_ARG0_location_next-to Norway_person blue_house :source",
        "(own-01_ARG0_ARG1 old_gold snail :source",
        "(drink-01_ARG0_ARG1 Lucky_Strike juice :source",
        "(quant (n z 5) house :source",
        "  :goal (and (drink-01_ARG0_ARG1 ?x16 water) (own-01_ARG0_ARG1 ?x17 zebra))",
        "(instance Lucky_Strike product :source",
        "(location_next-to house fox :source",
    ] {
        assert!(has(&z, f), "zebra, spring: {f}\n{z}");
    }
    let z = step1("zebra", "spacy");
    for f in [
        "(be_drunk_in coffee green_house :source",
        "(be_smoked_in kool yellow_house :source",
        "(live_next_to Norwegian blue_house :source",
        "(own Old_Gold_smoker snail :source",
        "(be five house :source",
        "  :goal (and (drink ?x16 water) (own ?x17 zebra))",
        "(instance Old_Gold_smoker PRODUCT :source",
        "(instance Chesterfields PRODUCT :source",
        "(live_in Chesterfields house :source",
        "(next_to house man :source",
        "(with man fox :source",
    ] {
        assert!(has(&z, f), "zebra, spacy: {f}\n{z}");
    }
    let s = step1("seating", "spacy");
    assert!(has(&s, "(not (sit_in Cy first_chair) :source"), "{s}");
    assert!(has(&s, "(sit_next_to Ann Bob :source"), "{s}");
    let s = step1("seating", "spring");
    assert!(has(&s, "(not (sit-01_ARG1_ARG2 Cy 1_chair) :source"), "{s}");
    assert!(
        has(&s, "(sit-01_ARG2_next-to Bob :source"),
        "SPRING drops Ann: {s}"
    );
    let m = step1("more", "spring");
    assert!(
        has(&m, "(have-03_ARG0_ARG1 Alice (n (n z 1) 2) apple :source"),
        "{m}"
    );
    let a = step1("apples", "spacy");
    assert!(has(&a, "(give_to He (n z 2) Alice :source"), "{a}");
    assert!(has(&a, "  :goal (have Bob ?x3 apple)"), "{a}");
}

fn einaf(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_einaf"))
        .args(args)
        .output()
        .expect("einaf runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// **`einaf rules` and `einaf analysis show --dependencies`, end to end**:
/// the rules by default, the first ones on asking.
#[test]
fn einaf_rules_run_and_check_end_to_end() {
    let (code, out, err) = einaf(&["rules", "check"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.matches(": 0 names outside").count(), 6, "{out}");
    let zebra = file("zebra");
    let zebra = zebra.to_str().unwrap();
    let (code, out, err) = einaf(&["rules", "run", zebra, "--parse", "spacy"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("(live_in (the man (smoke Chesterfields)) (the house (next_to (the man (with (the fox))))) :source"),
        "{out}"
    );
    assert!(err.contains("einaf rules · zebra · spacy · v2"), "{err}");
    assert!(
        err.contains("derives the 15 facts the step-1 program states: yes"),
        "{err}"
    );
    assert!(
        err.contains("17 described (11 with no clause), 6 clauses"),
        "{err}"
    );
    let (code, out, err) = einaf(&["rules", "run", zebra, "--parse", "spacy", "--rules", "v1"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("(next_to house man :source"), "{out}");
    assert!(
        err.contains("derives the 18 facts the step-1 program states: yes"),
        "{err}"
    );
    let dir = std::env::temp_dir().join(format!("einaf-by-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (code, out, err) = einaf(&["rules", "run", zebra, "--out", dir.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("einaf rules · zebra · spring · v2"), "{out}");
    for f in ["reading.ein", "again.ein", "step1.ein", "summary.json"] {
        assert!(dir.join(f).is_file(), "{f}");
    }
    let summary: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["agrees"], true);
    assert_eq!(summary["rules"], "v2");
    assert_eq!(summary["judged"]["no_search"], "not decided");
    let _ = std::fs::remove_dir_all(&dir);
    let (code, _, err) = einaf(&["rules", "run", zebra, "--parse", "stanza"]);
    assert_eq!(code, 2, "{err}");
    let (code, _, err) = einaf(&["rules", "run", zebra, "--rules", "v3"]);
    assert_eq!(code, 2, "{err}");
    let (code, out, err) = einaf(&["analysis", "show", zebra, "--dependencies"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains(
            "(dep-arc s8-t3 nsubjpass s8-t1 :source \"Kools are smoked in the yellow house.\")"
        ),
        "{out}"
    );
    assert!(out.trim_end().ends_with("(solve :no-search)"));
    let youngest = file("youngest");
    let theory = package().join("tests/fixtures/theories/youngest.spacy.ein");
    let (code, out, err) = einaf(&[
        "rules",
        "run",
        youngest.to_str().unwrap(),
        "--parse",
        "spacy",
        "--theory",
        theory.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("(be_older_than Ann Bob :source"), "{out}");
    assert!(out.contains("(transitive be_older_than)"), "{out}");
    assert!(
        err.contains("describe: one, 1 state") && err.contains("?x3 = Cy"),
        "{err}"
    );
    let (code, _, err) = einaf(&["rules", "run", youngest.to_str().unwrap(), "--theory"]);
    assert_eq!(code, 2, "{err}");
}

// ---- the step-1 program completed by a theory ---------------------------------

/// The files of the theory written after a text's step 1 over a parse: the
/// Zebra puzzle's shared part first, then the parse's.
fn theory_files(text: &str, parse: &str) -> Vec<theory::File> {
    let dir = package().join("tests/fixtures/theories");
    let mut names = Vec::new();
    if text == "zebra" {
        names.push("zebra.ein".to_string());
    }
    names.push(format!("{text}.{parse}.ein"));
    names
        .into_iter()
        .map(|n| theory::File {
            text: std::fs::read_to_string(dir.join(&n)).unwrap_or_else(|e| panic!("{n}: {e}")),
            name: n,
        })
        .collect()
}

/// A class's rows, each `?v=x` joined by a space, the variables in order.
fn rows(c: &theory::Class) -> Vec<String> {
    c.rows
        .iter()
        .map(|r| {
            r.iter()
                .map(|(v, x)| format!("?{v}={x}"))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn complete(text: &str, parse: &str, files: &[theory::File]) -> (String, theory::Completed) {
    let (_, r) = run(text, parse, Version::V2);
    let (whole, c) = theory::complete(&r.written.step1, files, bounds())
        .unwrap_or_else(|e| panic!("{text} under {parse}: {e}"));
    assert!(
        whole.starts_with(&r.written.step1),
        "{text} under {parse}: the step-1 program is not the whole's start"
    );
    (whole, c)
}

/// **The rules' step 1 completed by a theory written once after it**, on the
/// six texts under SPRING and the dependency parse: the step-1 program as the
/// pass wrote it, none of its facts edited, then the theory, which quotes no
/// sentence and asks nothing; the whole program monotone, and its
/// description's outcome, its states and the answer query's classes, each a
/// count of states and its rows. The Zebra puzzle reaches the published
/// answer as the one state of R over both parses; the seating over spaCy,
/// the youngest and *more* over both; the seating over SPRING, whose graph
/// of *Ann sits next to Bob* has no sitter, has three states; *apples*
/// answers every count Bob has, no fact carrying a moment; *together* has
/// no row, as the steps by hand have none. What each theory brings is
/// pinned by section.
#[test]
fn the_rules_step_1_completed_by_a_theory_written_after_it() {
    type Classes = &'static [(usize, &'static [&'static str])];
    let cases: [(&str, &str, &str, u64, Classes, &str); 12] = [
        (
            "zebra",
            "spacy",
            "one",
            1,
            &[(1, &["?x16=Norwegian ?x17=Japanese"])],
            "count 5, descriptions 19, kinds 37, names 4, row 4, theory 66, verbs 10",
        ),
        (
            "zebra",
            "spring",
            "one",
            1,
            &[(1, &["?x16=Norway_person ?x17=Japan_person"])],
            "coreference 1, count 5, descriptions 21, kinds 35, names 2, row 4, theory 66, verbs 10",
        ),
        (
            "youngest",
            "spacy",
            "one",
            1,
            &[(1, &["?x3=Cy"])],
            "theory 4",
        ),
        (
            "youngest",
            "spring",
            "one",
            1,
            &[(1, &["?x3=Cy"])],
            "theory 4",
        ),
        (
            "seating",
            "spacy",
            "one",
            1,
            &[(1, &["?x5=Bob"])],
            "count 1, kinds 2, row 2, theory 13, verbs 2",
        ),
        (
            "seating",
            "spring",
            "several",
            3,
            &[(1, &["?x5=Ann"]), (2, &["?x5=Bob"])],
            "count 1, kinds 2, row 2, theory 13, verbs 1",
        ),
        (
            "more",
            "spacy",
            "one",
            1,
            &[(1, &["?x3=Alice ?x3_2=(n z 7)"])],
            "theory 6",
        ),
        (
            "more",
            "spring",
            "one",
            1,
            &[(1, &["?x3=Alice"])],
            "theory 6",
        ),
        (
            "apples",
            "spacy",
            "one",
            1,
            &[(1, &["?x3=(n z 1)", "?x3=(n z 3)", "?x3=(n z 5)"])],
            "coreference 2, theory 6",
        ),
        (
            "apples",
            "spring",
            "one",
            1,
            &[(1, &["?x3=(n z 1)", "?x3=(n z 3)", "?x3=(n z 5)"])],
            "coreference 2, theory 6",
        ),
        (
            "together",
            "spacy",
            "one",
            1,
            &[(1, &[])],
            "coreference 4, theory 10",
        ),
        (
            "together",
            "spring",
            "one",
            1,
            &[(1, &[])],
            "coreference 4, theory 10",
        ),
    ];
    for (text, parse, outcome, states, classes, brings) in cases {
        let name = format!("{text} under {parse}");
        let files = theory_files(text, parse);
        for f in &files {
            let found = theory::offences(&f.text).unwrap();
            assert!(found.is_empty(), "{}: {found:?}", f.name);
        }
        let (_, c) = complete(text, parse, &files);
        assert_eq!(c.refused, None, "{name}");
        assert_eq!(c.fault, None, "{name}");
        assert!(!c.flagged, "{name}: flagged");
        assert_eq!(c.outcome, outcome, "{name}");
        assert_eq!(c.states, Some(states), "{name}");
        let got: Vec<(usize, Vec<String>)> =
            c.classes.iter().map(|k| (k.states, rows(k))).collect();
        let want: Vec<(usize, Vec<String>)> = classes
            .iter()
            .map(|(n, r)| (*n, r.iter().map(|s| s.to_string()).collect()))
            .collect();
        assert_eq!(got, want, "{name}");
        let b = c
            .brings
            .iter()
            .map(|(k, n)| format!("{k} {n}"))
            .collect::<Vec<_>>()
            .join(", ");
        assert_eq!(b, brings, "{name}");
    }
}

/// **zebra4.ein's partition over the rules' own kinds dies at root**: read
/// through the step-1 program's `instance`, which gives a house the text
/// names by its place, or a second time, its head's kind, the partition
/// counts it one more of the five houses, and the core holds that
/// membership. **And over SPRING, the clue of the man who smokes
/// Chesterfields holds by the theory's reading of a `location`**: SPRING read
/// him as smoking at a road named Chesterfields, and the theory reads where
/// a thing is smoked as the same house; without that reading R has two
/// states.
#[test]
fn what_the_zebra_puzzles_answer_rests_on() {
    let houses = [
        "(instance first_house house)",
        "(instance middle_house house)",
        "(instance 1_house house)",
        "(instance green-03_house house)",
    ];
    for parse in ["spacy", "spring"] {
        let files: Vec<theory::File> = theory_files("zebra", parse)
            .into_iter()
            .map(|f| theory::File {
                text: f.text.replace("is-a", "instance"),
                name: f.name,
            })
            .collect();
        let (_, c) = complete("zebra", parse, &files);
        assert_eq!(c.outcome, "inconsistent", "{parse}");
        assert!(
            c.core
                .iter()
                .any(|(f, s)| houses.contains(&f.as_str()) && s.is_some()),
            "{parse}: {:?}",
            c.core
        );
    }
    let reading = ":assert (same-house (the ?h (smoke-02_location ?x)) ?x)";
    let files: Vec<theory::File> = theory_files("zebra", "spring")
        .into_iter()
        .map(|f| {
            assert!(
                f.name == "zebra.ein" || f.text.contains(reading),
                "{}",
                f.name
            );
            theory::File {
                text: f.text.replace(reading, ":assert (mentioned ?x)"),
                name: f.name,
            }
        })
        .collect();
    let (_, c) = complete("zebra", "spring", &files);
    assert_eq!((c.outcome.as_str(), c.states), ("several", Some(2)));
}

/// The rules' program loads under every question that searches nothing, and
/// `Part` is the reading asked.
#[test]
fn the_reading_program_is_judged_at_root_alone() {
    let g = given("youngest", &Parse::Spacy);
    for v in [Version::V1, Version::V2] {
        let program = by_rules::program(&g, &Parse::Spacy, v).unwrap();
        let f = kernel::call(
            Source::Text {
                text: &program,
                name: "youngest.reading.ein",
                base_dir: None,
            },
            &[Question::NoSearch, Question::Single(Part::All)],
            bounds(),
        );
        assert_eq!(
            f[0].outcome.as_ref().unwrap()[0].outcome,
            Outcome::NotDecided
        );
        assert_eq!(f[1].outcome.as_ref().unwrap()[0].outcome, Outcome::One);
        assert!(f[0].diagnostics.is_empty(), "{:?}", f[0].diagnostics);
    }
}
