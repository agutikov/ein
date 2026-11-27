//! **Step 1's facts read off a parse by Ein rules, with no model and no
//! parser**: the dependency parse the recorded analyses hold, as Ein facts
//! the kernel loads; the rule files held to their parses' closed
//! vocabularies; the rules run on the six texts with steps by hand under each
//! AMR parser and the dependency parse, the reading read off root, EinAf's
//! pass, the program loaded again deriving exactly what the step-1 program
//! states, and the step-1 program judged; and `einaf rules` end to end.

use std::path::PathBuf;
use std::process::Command;

use einaf::analysis::{self, Choice, Given};
use einaf::by_rules::{self, Parse};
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
        clock: Some(std::time::Duration::from_secs(60)),
        ..Bounds::default()
    }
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
    for (file, list) in [
        (by_rules::AMR, Some(by_rules::AMR_LIST)),
        (by_rules::SPACY, Some(by_rules::SPACY_LIST)),
        (by_rules::READING, None),
    ] {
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

/// What each run comes to, by text and parse: statements, denials,
/// questions, relations made, memberships.
const COUNTS: [(&str, &str, [usize; 5]); 24] = [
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

/// **The rules read every text under every parse into a step-1 program**:
/// the program loads with root alive; every thing is called one name; the
/// program loaded again with the pass's part derives, under the relations the
/// pass made, exactly the facts the step-1 program states; and the step-1
/// program loads, is judged at root (*not decided*) and under `--single`
/// (*several*: no mechanism, H from the blind enumerator), and the
/// contract's check finds nothing at step 1. The counts are pinned.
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
        let parse = Parse::from_word(p).unwrap();
        let g = given(t, &parse);
        let name = format!("{t} under {p}");
        let run = by_rules::run(&g, &parse, bounds()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(run.root.monotone, "{name}: the program is monotone");
        assert_eq!(run.root.writer.as_deref(), Some("no-search"), "{name}");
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
        assert_eq!((c.uncalled, c.ambiguous), (0, 0), "{name}");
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
}

/// **What the two parses read alike and otherwise**, a statement each where
/// a failure class turns on it: the passive of *drink* in the sentence's
/// voice, *next to* in the key, a denial, a number as a numeral and a number
/// as a word, a multi-word name, the two questions with an unknown each.
#[test]
fn the_cases_the_record_reads_are_in_the_programs() {
    let step1 = |t: &str, p: &str| {
        let parse = Parse::from_word(p).unwrap();
        by_rules::run(&given(t, &parse), &parse, bounds())
            .unwrap()
            .written
            .step1
    };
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

/// **`einaf rules` and `einaf analysis show --dependencies`, end to end.**
#[test]
fn einaf_rules_run_and_check_end_to_end() {
    let (code, out, err) = einaf(&["rules", "check"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(out.matches(": 0 names outside").count(), 3, "{out}");
    let zebra = file("zebra");
    let zebra = zebra.to_str().unwrap();
    let (code, out, err) = einaf(&["rules", "run", zebra, "--parse", "spacy"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("(be_drunk_in coffee green_house :source"),
        "{out}"
    );
    assert!(
        err.contains("derives the 18 facts the step-1 program states: yes"),
        "{err}"
    );
    let dir = std::env::temp_dir().join(format!("einaf-by-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (code, out, err) = einaf(&["rules", "run", zebra, "--out", dir.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("einaf rules · zebra · spring"), "{out}");
    for f in ["reading.ein", "again.ein", "step1.ein", "summary.json"] {
        assert!(dir.join(f).is_file(), "{f}");
    }
    let summary: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["agrees"], true);
    assert_eq!(summary["judged"]["no_search"], "not decided");
    let _ = std::fs::remove_dir_all(&dir);
    let (code, _, err) = einaf(&["rules", "run", zebra, "--parse", "stanza"]);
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
}

/// The facts form and the dependency parse load under every question that
/// searches nothing, and `Part` is the reading asked.
#[test]
fn the_reading_program_is_judged_at_root_alone() {
    let g = given("youngest", &Parse::Spacy);
    let program = by_rules::program(&g, &Parse::Spacy).unwrap();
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
