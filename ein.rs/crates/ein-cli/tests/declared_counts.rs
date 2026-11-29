//! **A relation is overloaded by its count of arguments, and a declaration
//! holds no form to its count** (Q-M1f.447).
//!
//! Ein has no types, and a declaration is an ordinary fact
//! (Q-M1f.372, Q-M1f.522): a form headed by a declared relation may have
//! another count of arguments than the declaration has labels, and loads in
//! silence, a fact of that count, which no pattern of another count matches.
//! A relation may be declared more than once, at one count or at several,
//! and each declaration is a fact of `relation`; none is refused as a
//! duplicate of another.
//!
//! What is held here: every shape the loader once refused for its count
//! loads on every command that answers a program; the seven witnesses of
//! `corpus/regressions.toml` that held the refusal load; a relation declared
//! twice, and at two counts, loads, and a query at each count answers that
//! count's facts; what reads a declaration reads each, the blind
//! enumerator at each count and `std.contradiction`'s activators; a
//! program and a module that declare one short name, under a bare import or
//! an alias, declare two relations; a program's declaration of a relation it
//! binds to a module's is one more declaration of the module's (Q-M2.43); a
//! module's rule reads the program's declarations under every import shape;
//! a module's label is no candidate of the program (Q-M2.83); and a relation
//! declared with no label is never guessed, which is what keeps a library's
//! selecting words out of H with no closure (Q-M2.82).
//!
//! **Each case is held as written and with an import**, [`IMPORT`] written
//! first: a program that imports is read by the pass that brings its modules,
//! which a program that imports nothing never meets, and it reads a
//! program's own declarations as they are written.

use std::path::Path;
use std::process::Command;

use ein_corpus::{Scratch, repo_root};

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn ein(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_ein"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("the `ein` binary runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&out.stdout).into_owned(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// An import that brings its module whole and activates nothing a case here
/// reads: `std.algebra`'s two relations, its selecting words, are declared
/// with no label, so no search guesses them, and its rules wait for an
/// activator no case writes. Every case is run with this line first too.
const IMPORT: &str = "(import std.algebra)\n";

/// A case as written, and the same with [`IMPORT`] first: `(suffix, prefix)`.
const WITH_AND_WITHOUT: [(&str, &str); 2] = [("", ""), ("-imported", IMPORT)];

/// Two declared relations, a fact of each, and a rule `r`.
const HEAD: &str = "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
     (relation fan Person :why \"{?3} is a fan\")\n\
     (relation flag :why \"the flag is up\")\n\
     (likes Ann Tea)\n(fan Ann)\n(flag)\n\
     (rule r ()\n  :match (likes ?a ?b)\n  :assert (seen ?a)\n  :why \"{?a} likes {?b}, so {?a} is seen\")\n";

/// `(shape, what is added to [`HEAD`])`: a form of a declared relation at
/// another count than its declaration's, in each place a program writes one.
const OTHER_COUNTS: [(&str, &str); 22] = [
    ("top-level-fact-short", "(likes Bob)\n"),
    ("top-level-fact-long", "(fan Bob Tea)\n"),
    ("top-level-fact-none", "(likes)\n"),
    ("a-bare-declaration-declares-none", "(flag up)\n"),
    (
        "a-keyword-pair-is-no-argument",
        "(likes Bob :source \"said\")\n",
    ),
    ("nested-fact", "(says Ann (likes Bob))\n"),
    ("nested-two-deep", "(says Ann (thinks Bob (fan Cy Dee)))\n"),
    ("under-a-stored-negation", "(not (likes Bob))\n"),
    ("a-facts-using", "(seen Bob :rule r :using ((likes Bob)))\n"),
    (
        "a-rules-match",
        "(rule s ()\n  :match (likes ?a)\n  :assert (seen ?a)\n  :why \"{?a} is seen\")\n",
    ),
    (
        "a-rules-match-under-absent",
        "(rule s ()\n  :match (and (fan ?a) (absent (likes ?a)))\n  :assert (seen ?a)\n  \
         :why \"{?a} is seen\")\n",
    ),
    (
        "a-rules-match-under-not",
        "(rule s ()\n  :match (and (fan ?a) (not (likes ?a ?a ?a)))\n  :assert (seen ?a)\n  \
         :why \"{?a} is seen\")\n",
    ),
    (
        "a-rules-match-inside-a-pattern",
        "(rule s ()\n  :match (says ?a (likes ?b))\n  :assert (seen ?a)\n  \
         :why \"{?a} is seen, {?b}\")\n",
    ),
    (
        "a-rules-assert",
        "(rule s ()\n  :match (likes ?a ?b)\n  :assert (fan ?a ?b)\n  \
         :why \"{?a} likes {?b}\")\n",
    ),
    (
        "a-rules-assert-inside-a-conclusion",
        "(rule s ()\n  :match (likes ?a ?b)\n  :assert (and (seen ?a) (says ?a (fan)))\n  \
         :why \"{?a} likes {?b}\")\n",
    ),
    (
        "a-hypothesis-rules-match",
        "(rule h ()\n  :match (fan ?a ?b)\n  :assert (open (seen ?a))\n  \
         :why \"guess that {?a} is seen, {?b}\")\n",
    ),
    (
        "a-hypothesis-rules-assert",
        "(rule h ()\n  :match (fan ?a)\n  :assert (open (likes ?a))\n  \
         :why \"guess that {?a} likes\")\n",
    ),
    (
        "an-obligations-match",
        "(rule owed (?R)\n  :match (and (fan ?a) (likes ?a) (absent (?R ?a ?b)))\n  :assert (open ?R)\n  \
         :why \"{?a} owes a {?R}\")\n(owed fan)\n",
    ),
    (
        "a-macros-body-where-a-rule-calls-it",
        "(macro liked (?a) (likes ?a) :why \"{?a} is liked\")\n\
         (rule s ()\n  :match (liked ?a)\n  :assert (seen ?a)\n  :why \"{?a} is seen\")\n",
    ),
    ("a-goal", "(query :goal (likes ?a))\n"),
    (
        "a-queries-claim",
        "(query :goal (says ?a ?b) :expect (model (says Ann Bob)))\n(says Ann Bob)\n",
    ),
    (
        "a-region-claim",
        "(solve :hypothesis-relations () :expect (region (model (likes Ann Tea) (fan Ann) \
         (flag) (seen Ann))))\n",
    ),
];

/// `file` answered on every command that reads a program and asks it no
/// claim, exit 0 and nothing on stderr. `ein test` asks a claim, which these
/// files state none of, and `ein oracle` refuses a cube past its limit, which
/// is no load.
fn loads_everywhere(file: &Path, dir: &Path) -> Vec<String> {
    let f = file.display().to_string();
    let einb = dir.join("x.einb").display().to_string();
    let runs: [Vec<&str>; 7] = [
        vec!["saturate", &f],
        vec!["solve", &f],
        vec!["solve", "--count", &f],
        vec!["solve", "--single", &f],
        vec!["show", "hyps", &f],
        vec!["render", "program", &f],
        vec!["kb", "save", &f, &einb],
    ];
    let mut bad = Vec::new();
    for argv in runs {
        let r = ein(&argv);
        if r.code != 0 || r.err.lines().any(|l| l.contains("error")) {
            bad.push(format!(
                "ein {argv:?}: exit {}: {}",
                r.code,
                r.err.lines().next().unwrap_or("")
            ));
        }
    }
    bad
}

#[test]
fn a_form_of_another_count_loads_on_every_command() {
    let scratch = Scratch::new("ein-declared-counts");
    let mut bad = Vec::new();
    for (shape, added) in OTHER_COUNTS {
        for (suffix, import) in WITH_AND_WITHOUT {
            let file = scratch.path().join(format!("{shape}{suffix}.ein"));
            std::fs::write(&file, format!("{import}{HEAD}{added}")).expect("written");
            for b in loads_everywhere(&file, scratch.path()) {
                bad.push(format!("{shape}{suffix}: {b}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The regressions' seven witnesses of a form at another count than its
/// relation's declaration, each read from its file, and a copy with
/// [`IMPORT`] first (each imports only the library, which is found from any
/// directory): each loads.
#[test]
fn the_regressions_witnesses_load_on_every_command() {
    let scratch = Scratch::new("ein-declared-count-witnesses");
    let mut bad = Vec::new();
    for stem in [
        "arity-top-level-fact",
        "arity-nested-fact",
        "arity-request",
        "arity-num9-eight-digits",
        "arity-in-match",
        "arity-in-assert",
        "arity-in-goal",
    ] {
        let shown = format!("examples/ein-bugs/wrong-answers/{stem}.ein");
        for b in loads_everywhere(Path::new(&shown), scratch.path()) {
            bad.push(format!("{stem}: {b}"));
        }
        let text = std::fs::read_to_string(repo_root().join(&shown)).expect("readable");
        let imported = scratch.path().join(format!("{stem}-imported.ein"));
        std::fs::write(&imported, format!("{IMPORT}{text}")).expect("written");
        for b in loads_everywhere(&imported, scratch.path()) {
            bad.push(format!("{stem}-imported: {b}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A relation declared twice, and at two counts**: every declaration loads,
/// each is a fact of `relation`, and a query at each count answers that
/// count's facts alone: overloading by the count of arguments. At two
/// arguments the relation is declared three times, twice the same labels
/// with two `:why`s and once with other labels.
#[test]
fn a_relation_declared_twice_loads_and_each_count_answers_its_own() {
    let scratch = Scratch::new("ein-declared-twice");
    for (suffix, import) in WITH_AND_WITHOUT {
        let file = scratch.path().join(format!("twice{suffix}.ein"));
        std::fs::write(
            &file,
            format!(
                "{import}(relation likes Person Drink :why \"{{?3}} likes {{?4}}\")\n\
                 (relation likes Person Drink :why \"{{?3}} is fond of {{?4}}\")\n\
                 (relation likes Person Thing :why \"{{?3}} likes the thing {{?4}}\")\n\
                 (relation likes Person :why \"{{?3}} likes something\")\n\
                 (likes Ann Tea)\n(likes Bob)\n\
                 (rule fond () :match (likes ?a ?b) :assert (fan ?a) :why \"{{?a}} likes {{?b}}\")\n\
                 (solve :no-search)\n\
                 (query :goal (likes ?a ?b) :expect (model (likes Ann Tea)))\n\
                 (query :goal (likes ?a) :expect (model (likes Bob)))\n\
                 (query :goal (fan ?a) :expect (model (fan Ann)))\n\
                 (query :goal (relation likes ?t) :expect (model (relation likes Person)))\n"
            ),
        )
        .expect("written");
        let f = file.display().to_string();
        let r = ein(&["test", &f]);
        assert_eq!(r.code, 0, "{suffix}: {}{}", r.out, r.err);
        assert!(r.out.contains("4 held, 0 FAILED"), "{suffix}: {}", r.out);
        let bad = loads_everywhere(&file, scratch.path());
        assert!(bad.is_empty(), "{suffix}: {}", bad.join("\n"));
    }
}

/// **What reads a declaration reads each, with an import as without**
/// (Q-M1f.447). The blind enumerator guesses `likes` at both the counts it
/// is declared at, and proposes the same candidates with an import as with
/// none. `std.contradiction`, which only an import brings, activates the
/// contradiction rule of each declared count from that count's declaration:
/// a fact beside its negation kills root at either count, and at a count no
/// declaration names it does not, since no rule of that count is activated.
#[test]
fn what_reads_a_declaration_reads_each_with_an_import_as_without() {
    let scratch = Scratch::new("ein-declared-readers");
    let declared = "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
         (relation likes Person Thing :why \"{?3} is fond of {?4}\")\n\
         (relation likes Person :why \"{?3} likes something\")\n";

    // The blind enumerator, at each count.
    let mut hyps = Vec::new();
    for (suffix, import) in WITH_AND_WITHOUT {
        let file = scratch.path().join(format!("blind{suffix}.ein"));
        std::fs::write(
            &file,
            format!(
                "{import}{declared}(likes Ann Tea)\n(likes Bob)\n\
                 (solve :hypothesis-relations (likes))\n"
            ),
        )
        .expect("written");
        let r = ein(&["show", "hyps", &file.display().to_string()]);
        assert_eq!(r.code, 0, "{suffix}: {}", r.err);
        hyps.push(r.out);
    }
    assert_eq!(hyps[0], hyps[1], "H with an import and without");
    let counts: std::collections::BTreeSet<usize> = hyps[0]
        .lines()
        .map(|l| l.trim_matches(['(', ')']).split(' ').count() - 1)
        .collect();
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [1, 2],
        "H at each declared count:\n{}",
        hyps[0]
    );

    // `std.contradiction`'s activators, one rule each declared count.
    let import = "(import std.contradiction :symbols (clash-1 clash-2 clash-3))\n";
    let root = |name: &str, text: String| -> String {
        let file = scratch.path().join(format!("{name}.ein"));
        std::fs::write(&file, text).expect("written");
        let summary = scratch.path().join(format!("{name}.json"));
        let r = ein(&[
            "solve",
            &file.display().to_string(),
            "--json-summary",
            &summary.display().to_string(),
        ]);
        assert_eq!(r.code, 0, "{name}: {}", r.err);
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&summary).expect("a summary"))
                .expect("JSON");
        v["region"]["root"]
            .as_str()
            .expect("root's verdict")
            .to_string()
    };
    for (name, pair, verdict) in [
        ("two", "(likes Ann Tea)\n(not (likes Ann Tea))\n", "dead"),
        ("one", "(likes Bob)\n(not (likes Bob))\n", "dead"),
        (
            "three",
            "(likes Ann Tea Cup)\n(not (likes Ann Tea Cup))\n",
            "in-r",
        ),
    ] {
        assert_eq!(
            root(
                name,
                format!("{import}{declared}{pair}(solve :no-search)\n")
            ),
            verdict,
            "a fact beside its negation, {name}"
        );
    }
}

/// What a declaration's count never read, each of which loads on every
/// command that answers a program.
#[test]
fn what_is_not_a_declared_relations_form_loads() {
    let scratch = Scratch::new("ein-declared-counts-accepted");
    let accepted: [(&str, &str); 11] = [
        ("the-declared-counts", "(likes Bob Tea)\n(fan Bob)\n"),
        (
            "a-keyword-pair-is-no-argument",
            "(likes Bob Tea :source \"said\")\n(seen Bob :rule r :using ((likes Bob Tea)))\n",
        ),
        // A relation nothing declares has no count to be held to.
        (
            "an-undeclared-relation",
            "(says Ann)\n(says Ann Bob)\n(says)\n",
        ),
        // A relation written through a parameter, at another count.
        (
            "through-a-parameter",
            "(rule mirror (?R)\n  :match (?R ?a)\n  :assert (?R ?a ?a ?a)\n  \
             :why \"{?R} holds of {?a}\")\n(mirror likes)\n",
        ),
        // The declaration's own fact, read at any count (`02-syntax.md`).
        (
            "the-declaration-as-a-pattern",
            "(rule s ()\n  :match (relation likes ?t)\n  :assert (seen ?t)\n  \
             :why \"{?t} is a type of likes\")\n",
        ),
        // A kernel marker at another count than the kernel reads.
        ("a-kernel-marker", "(__closed__ likes extra)\n"),
        // A name is not a form.
        (
            "a-relations-name-as-a-value",
            "(says likes fan)\n(tag flag)\n",
        ),
        // A `(solve …)` list is a list of names, not a form.
        (
            "a-solve-list",
            "(rule guess (?R ?T)\n  :match (is-a ?a ?T)\n  :assert (open (?R ?a))\n  \
             :why \"guess that {?R} holds of {?a}\")\n(is-a Bob Person)\n\
             (guess fan Person) (solve :no-hypothesis (likes))\n",
        ),
        (
            "a-solve-list-of-relations",
            "(solve :hypothesis-relations (likes fan flag))\n",
        ),
        // A macro no rule calls is not read (Q-M1f.67).
        (
            "an-unused-macro",
            "(macro liked (?a) (likes ?a) :why \"{?a} is liked\")\n",
        ),
        // The types are not checked against what is written.
        (
            "not-a-type-check",
            "(likes Tea Ann)\n(fan (likes Ann Tea))\n",
        ),
    ];
    let mut bad = Vec::new();
    for (shape, added) in accepted {
        for (suffix, import) in WITH_AND_WITHOUT {
            let file = scratch.path().join(format!("{shape}{suffix}.ein"));
            std::fs::write(&file, format!("{import}{HEAD}{added}")).expect("written");
            let f = file.display().to_string();
            let einb = scratch
                .path()
                .join(format!("{shape}{suffix}.einb"))
                .display()
                .to_string();
            let runs: [Vec<&str>; 5] = [
                vec!["saturate", &f],
                vec!["solve", "--count", &f],
                vec!["oracle", &f],
                vec!["render", "program", &f],
                vec!["kb", "save", &f, &einb],
            ];
            for argv in runs {
                let r = ein(&argv);
                if r.code != 0 {
                    bad.push(format!(
                        "{shape}{suffix}: ein {argv:?}: exit {}: {}",
                        r.code,
                        r.err.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A program and a module that declare one short name, under a bare
/// import or an alias, declare two relations** (Q-M1f.231, Q-M2.81): the
/// module's is `m.likes`, written `a.likes` under `(import m :as a)`, and the
/// program's own is `likes`, two atoms. Neither declaration is refused, at
/// the module's count or at another, and neither file's rule reads the
/// other's facts.
#[test]
fn under_a_bare_import_or_an_alias_a_program_and_a_module_declare_two_relations() {
    let scratch = Scratch::new("ein-declared-beside-a-module");
    std::fs::write(
        scratch.path().join("m.ein"),
        "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
         (rule mfan () :match (likes ?a ?b) :assert (mfan ?a) :why \"{?a} likes {?b}\")\n\
         (likes Cy Milk)\n",
    )
    .expect("written");
    for (import, m) in [("(import m)", "m"), ("(import m :as a)", "a")] {
        for (count, declared, fact, pattern, other) in [
            (
                "one",
                "likes Person",
                "(likes Ann)",
                "(likes ?a)",
                "(likes ?a ?b)",
            ),
            (
                "two",
                "likes Person Drink",
                "(likes Ann Tea)",
                "(likes ?a ?b)",
                "(likes ?a)",
            ),
        ] {
            let file = scratch.path().join(format!("{m}-{count}.ein"));
            std::fs::write(
                &file,
                format!(
                    "{import}\n\
                     (relation {declared} :why \"{{?3}} likes\")\n\
                     {fact}\n\
                     (rule pfan () :match {pattern} :assert (pfan ?a) :why \"{{?a}} likes\")\n\
                     (solve :no-search)\n\
                     (query :goal (pfan ?a) :expect (model (pfan Ann)))\n\
                     (query :goal ({m}.mfan ?a) :expect (model ({m}.mfan Cy)))\n\
                     (query :goal ({m}.likes ?a ?b) :expect (model ({m}.likes Cy Milk)))\n\
                     (query :goal {other} :expect (model))\n\
                     (query :goal (relation {m}.likes ?a ?b) \
                        :expect (model (relation {m}.likes Person Drink)))\n"
                ),
            )
            .expect("written");
            let r = ein(&["test", &file.display().to_string()]);
            assert_eq!(r.code, 0, "{import}, {count}: {}{}", r.out, r.err);
            assert!(
                r.out.contains("5 held, 0 FAILED"),
                "{import}, {count}: {}",
                r.out
            );
        }
    }
}

/// **A relation declared again under an import is the module's, in every
/// spelling** (Q-M2.43): listed, under the alias, in full, the program's
/// declaration is one more declaration of `m.likes`, its fact one the
/// module's rule reads, and the declaration one fact of `relation` where the
/// labels agree.
#[test]
fn a_relation_declared_again_under_an_import_is_the_modules_in_every_spelling() {
    let scratch = Scratch::new("ein-declared-again-under-an-import");
    std::fs::write(
        scratch.path().join("m.ein"),
        "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
         (rule mfan () :match (likes ?a ?b) :assert (mfan ?a) :why \"{?a} likes {?b}\")\n\
         (likes Cy Milk)\n",
    )
    .expect("written");
    for (name, import, p, fan) in [
        ("listed", "(import m :symbols (likes))", "", "m.mfan"),
        ("aliased", "(import m :as a)", "a.", "a.mfan"),
        ("full", "(import m)", "m.", "m.mfan"),
    ] {
        let file = scratch.path().join(format!("{name}.ein"));
        std::fs::write(
            &file,
            format!(
                "{import}\n\
                 (relation {p}likes Person Drink :why \"{{?3}} is fond of {{?4}}\")\n\
                 ({p}likes Ann Tea)\n\
                 (solve :no-search)\n\
                 (query :goal ({fan} ?a) :expect (model ({fan} Ann) ({fan} Cy)))\n\
                 (query :goal ({p}likes ?a ?b) \
                    :expect (model ({p}likes Ann Tea) ({p}likes Cy Milk)))\n\
                 (query :goal (relation {p}likes ?a ?b) \
                    :expect (model (relation {p}likes Person Drink)))\n"
            ),
        )
        .expect("written");
        let r = ein(&["test", &file.display().to_string()]);
        assert_eq!(r.code, 0, "{name}: {}{}", r.out, r.err);
        assert!(r.out.contains("3 held, 0 FAILED"), "{name}: {}", r.out);
    }
}

/// **A module's rule reads the program's declarations under every import
/// shape** (Q-M2.80): `std.contradiction`'s activators read `(relation ?R …)`,
/// the one declarator, so a fact beside its stored negation of a relation the
/// program declares is a contradiction under a bare import, an alias and a
/// list alike.
#[test]
fn a_modules_rule_reads_the_programs_declarations_under_every_import_shape() {
    let scratch = Scratch::new("ein-declarations-read-by-a-module");
    for (name, import) in [
        ("bare", "(import std.contradiction)"),
        ("aliased", "(import std.contradiction :as c)"),
        ("listed", "(import std.contradiction :symbols (clash-2))"),
    ] {
        let file = scratch.path().join(format!("{name}.ein"));
        std::fs::write(
            &file,
            format!(
                "{import}\n\
                 (relation likes Person Drink :why \"{{?3}} likes {{?4}}\")\n\
                 (likes Ann Tea)\n\
                 (not (likes Ann Tea))\n\
                 (solve :no-search :expect (false))\n"
            ),
        )
        .expect("written");
        let r = ein(&["test", &file.display().to_string()]);
        assert_eq!(r.code, 0, "{name}: {}{}", r.out, r.err);
        assert!(r.out.contains("1 held, 0 FAILED"), "{name}: {}", r.out);
    }
}

/// **A module's label is no candidate of the program** (Q-M2.83): a program
/// that writes `Thing` as an object guesses about it, and the same program
/// importing a module that writes `Thing` as a label guesses about nothing.
#[test]
fn a_modules_label_is_no_candidate_of_the_program() {
    let scratch = Scratch::new("ein-label-across-an-import");
    let dir = scratch.path();
    std::fs::write(
        dir.join("lab.ein"),
        "(relation owns Person Thing :why \"{?3} owns {?4}\")\n",
    )
    .expect("written");
    let body = "(relation kind T :why \"{?3} is a kind\")\n(kind Ann)\n(kind Bo)\n(seen Thing)\n";
    std::fs::write(dir.join("own.ein"), body).expect("written");
    std::fs::write(
        dir.join("hides.ein"),
        format!("(import lab :symbols (owns))\n{body}(__closed__ owns)\n"),
    )
    .expect("written");
    let own = ein(&["show", "hyps", &dir.join("own.ein").display().to_string()]);
    assert_eq!(own.code, 0, "{}", own.err);
    assert_eq!(own.out.trim(), "(kind Thing)", "{}", own.err);
    let hides = ein(&["show", "hyps", &dir.join("hides.ein").display().to_string()]);
    assert_eq!(hides.code, 0, "{}", hides.err);
    assert_eq!(hides.out.trim(), "", "{}", hides.err);
    assert!(hides.err.contains("no candidate"), "{}", hides.err);
}

/// **A relation declared with no label is never guessed** (Q-M2.82,
/// Q-M1f.447): the blind enumerator guesses facts of a declared relation at
/// the counts its declarations' labels give, and a declaration with no label
/// gives none, whatever count the program writes the relation at. So a
/// library's selecting word, declared with no label, is out of H with no
/// closure, and the same program with `flag` declared with a label guesses
/// about it. Held as written and with [`IMPORT`] first, whose module declares
/// two such words.
#[test]
fn a_relation_declared_with_no_label_is_never_guessed() {
    let scratch = Scratch::new("ein-declared-with-no-label");
    for (suffix, import) in WITH_AND_WITHOUT {
        let hyps = |name: &str, flag: &str| -> String {
            let file = scratch.path().join(format!("{name}{suffix}.ein"));
            std::fs::write(
                &file,
                format!(
                    "{import}{flag}\n\
                     (relation kind T :why \"{{?3}} is a kind\")\n\
                     (kind Ann)\n(flag Ann Bob)\n"
                ),
            )
            .expect("written");
            let r = ein(&["show", "hyps", &file.display().to_string()]);
            assert_eq!(r.code, 0, "{name}{suffix}: {}", r.err);
            r.out
        };
        let bare = hyps("bare", "(relation flag :why \"{?2} holds\")");
        assert!(
            !bare.contains("(flag "),
            "{suffix}: a relation declared with no label is guessed:\n{bare}"
        );
        assert!(bare.contains("(kind Bob)"), "{suffix}: {bare}");
        let labelled = hyps("labelled", "(relation flag T T :why \"{?3} flags {?4}\")");
        assert!(
            labelled.contains("(flag Bob Ann)"),
            "{suffix}: the same relation with labels is guessed:\n{labelled}"
        );
    }
}
