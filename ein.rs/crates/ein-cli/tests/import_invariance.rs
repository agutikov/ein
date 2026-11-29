//! **The answer does not depend on how a program imports** (Q-M1f.247): two
//! programs that differ only in their imports have one answer, up to name
//! prefixes, or the import is wrong.
//!
//! Every corpus program that imports, in three forms, each solved by the `ein`
//! binary with `--json-summary`:
//!
//! - **S**, the program as written, its imports selective, `:symbols (…)`;
//! - **W**, every selective import of the program whole, `(import M)`, and
//!   every name the program wrote short written in full, `std.math.decimal-arith.add`
//!   (`ein_ir::Resolver::short_names` says which);
//! - **A**, every selective import `(import M :as impK)`, and every such name
//!   written `impK.add`.
//!
//! R — the states as sets of facts, `k_s`, `k_c`, root's verdict and debts,
//! whether the run exhausted — every query's classes, and every claim's
//! outcome, are compared with every module prefix and alias taken off. Every
//! import brings its module whole and the forms differ only in names, so the
//! three are one program by construction: this is the guard that keeps them
//! so. A program S refuses is held to be
//! refused in W and A too.
//!
//! **And the work of a search, where a form leaves the universe's order as
//! it is.** Where the program as written answers `--single` by the
//! obligation tree, each form is asked `--single` too, and the verdict, the
//! saturations and the facts beyond root are compared. The tree orders its
//! branches by the structure and, among equals, by rendered text, and it
//! takes a branch's alternatives in the universe's order, which is rendered
//! text too; a form respells a name, and where that moves one candidate
//! past another the same answer is found by other work. The programs on
//! which it does are named ([`RESPELLED_PAST`]), each with why, and every
//! other program's work is the same in all three forms, the `slow` entries
//! among them where `EIN_CORPUS_SLOW=1` adds them.
//!
//! **And what an import loads chooses no rung.** Every import brings its
//! module whole, obligation rules among it, and the ladder's second rung is
//! taken where an obligation is activated at root, not where one is loaded:
//! a program that imports a module for one rule and the same program with
//! that rule written out take the same rung, the same H and the same R
//! ([`a_module_imported_for_one_rule_takes_the_rung_of_the_rule_written_out`]).
//!
//! **And an import of the module every program gets changes nothing.** A
//! program with `(import std.core)` added, in each of an import's three
//! shapes, first or last, has the answer and the rules of the program as
//! written, the module's one rule last
//! ([`an_import_of_the_module_every_program_gets_changes_no_answer`]).
//!
//! The forms are written into a scratch directory beside links to the
//! program's directory's modules, since a module is found from the program
//! file's directory. `EIN_CORPUS_SLOW=1` adds the slow entries, as
//! `corpus_cli.rs`'s sweep does.

mod import_forms;

use std::path::{Path, PathBuf};
use std::process::Command;

use ein_corpus::{Scratch, corpus, repo_root};
use ein_ir::{Ast, parse};
use import_forms::{beside_its_modules, form, module_prefixes, strip};

mod said;

fn include_slow() -> bool {
    std::env::var("EIN_CORPUS_SLOW").as_deref() == Ok("1")
}

/// The JSON summary of `ein solve FILE`, run in `dir`, or the exit code of a
/// run that wrote none or one with no answer, a refused program's.
fn summary(dir: &Path, file: &str) -> Result<serde_json::Value, i32> {
    summary_of(dir, file, &[])
}

/// What `ein solve FILE --single` says of its search, run in `dir`: the
/// route, the verdict and the work. `None` where the run wrote no summary.
fn single(dir: &Path, file: &str) -> Option<(String, String)> {
    let v = summary_of(dir, file, &["--single"]).ok()?;
    let route = v["region"]["route"].as_str().unwrap_or("").to_string();
    Some((
        route,
        format!(
            "{} · {} saturations · {} facts",
            v["verdict"]["word"], v["work"]["saturations"], v["work"]["facts"]
        ),
    ))
}

/// [`summary`], with `flags` after the file.
fn summary_of(dir: &Path, file: &str, flags: &[&str]) -> Result<serde_json::Value, i32> {
    let scratch = Scratch::new("ein-invariance-json");
    let json = scratch.path().join("s.json");
    let out = Command::new(env!("CARGO_BIN_EXE_ein"))
        .arg("solve")
        .arg(file)
        .args(flags)
        .arg("--json-summary")
        .arg(&json)
        .current_dir(dir)
        .output()
        .expect("the `ein` binary runs");
    let code = out.status.code().unwrap_or(-1);
    match std::fs::read_to_string(&json) {
        Ok(text) if code == 0 || code == 1 => {
            serde_json::from_str(&text).map_err(|_| code).and_then(|v| {
                if said::unanswered(&v) {
                    Err(code)
                } else {
                    Ok(v)
                }
            })
        }
        _ => Err(code),
    }
}

/// R, the queries and the claims of a summary, names normalized.
fn signature(v: &serde_json::Value, prefixes: &[String]) -> String {
    let prefixes: Vec<Vec<char>> = prefixes.iter().map(|p| p.chars().collect()).collect();
    let n = |s: &str| strip(s, &prefixes);
    let strs = |v: &serde_json::Value| -> Vec<String> {
        let mut out: Vec<String> = v
            .as_array()
            .map(|a| a.iter().map(|x| n(&x.to_string())).collect())
            .unwrap_or_default();
        out.sort();
        out
    };
    let g = &v["region"];
    let mut states: Vec<Vec<String>> = g["states"]
        .as_array()
        .map(|a| a.iter().map(|s| strs(&s["facts"])).collect())
        .unwrap_or_default();
    states.sort();
    let mut queries = Vec::new();
    for q in v["queries"].as_array().into_iter().flatten() {
        let mut classes: Vec<(Vec<String>, Vec<String>)> = q["classes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| (strs(&c["facts"]), strs(&c["rows"])))
                    .collect()
            })
            .unwrap_or_default();
        classes.sort();
        queries.push(format!(
            "{} {:?} {}",
            n(&q["goal"].to_string()),
            classes,
            q["expect"]["outcome"]
        ));
    }
    format!(
        "k_s {} k_c {} exhausted {} root {} owes {} owed {:?} states {:?} queries {:?} claim {}",
        g["k_s"],
        g["k_c"],
        g["exhausted"],
        g["root"],
        g["root_owes"],
        strs(&g["root_owed"]),
        states,
        queries,
        v["claim"]["outcome"]
    )
}

/// **The programs whose tree does other work in another import form**, and
/// why. A branch's alternatives are taken in the universe's order, rendered
/// text, and the forms spell the names of an imported module otherwise.
///
/// - `binary_logic/synthesis.ein`: the hole's sixteen alternatives are the
///   functions of `std.bool.gates`, of which the file lists `Xor`, `And` and
///   `Or` short. As written those three sort before the thirteen spelled in
///   full, the two that fit are among them, and `--single` has its two
///   states after 4 saturations; with every name in full, or under an
///   alias, the sixteen are in one alphabet and it takes 16.
const RESPELLED_PAST: &[&str] = &["examples/binary_logic/synthesis.ein"];

/// The program as written: its summary and, where its `--single` is answered
/// by the obligation tree, that run's route and work.
struct AsWritten {
    summary: Result<serde_json::Value, i32>,
    tree: Option<(String, String)>,
}

/// The program as written, run: a unit of the sweep's first pass.
fn as_written(path: &Path) -> Result<AsWritten, String> {
    std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let dir = path.parent().expect("a directory");
    let file = path.file_name().expect("a name").to_str().expect("utf-8");
    Ok(AsWritten {
        summary: summary(dir, file),
        tree: single(dir, file).filter(|(route, _)| route == "tree"),
    })
}

/// One import form of a program, run: the form as written and the module
/// prefixes it adds, its summary, and its `--single` where the program as
/// written was answered by the tree. `None` where the form could not be
/// written.
struct InForm {
    written: String,
    extra: Vec<String>,
    summary: Result<serde_json::Value, i32>,
    single: Option<Option<(String, String)>>,
}

/// Form `mode` of the program, run: a unit of the sweep's second pass, one
/// a form, so that a program's two forms run side by side.
fn in_form(path: &Path, mode: char, tree: bool) -> Option<InForm> {
    let text = std::fs::read_to_string(path).ok()?;
    let file = path.file_name().expect("a name").to_str().expect("utf-8");
    let (written, extra) = form(path, &text, mode)?;
    let scratch = beside_its_modules(path, &written);
    Some(InForm {
        summary: summary(scratch.path(), file),
        single: tree.then(|| single(scratch.path(), file)),
        written,
        extra,
    })
}

/// One program, from its runs: `Ok((compared forms, forms whose tree's work
/// was compared, forms whose tree's work is another))` or the first
/// difference in an answer, the forms read in order.
fn check(
    path: &Path,
    s: &Result<AsWritten, String>,
    forms: [&Option<InForm>; 2],
) -> Result<(usize, usize, usize), String> {
    let AsWritten { summary: s, tree } = s.as_ref().map_err(|e| e.clone())?;
    let dir = path.parent().expect("a directory");
    let mut prefixes = module_prefixes(dir);
    let (mut compared, mut trees, mut moved) = (0, 0, 0);
    for (mode, run) in ['W', 'A'].into_iter().zip(forms) {
        let Some(InForm {
            written,
            extra,
            summary: f,
            single,
        }) = run
        else {
            // Its imports refused: S is refused too, and there is no form.
            if s.is_err() {
                compared += 1;
                continue;
            }
            return Err(format!(
                "{}: form {mode} could not be written",
                path.display()
            ));
        };
        for p in extra {
            if !prefixes.contains(p) {
                prefixes.push(p.clone());
            }
        }
        prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
        match (s, f) {
            (Ok(a), Ok(b)) => {
                let (a, b) = (signature(a, &prefixes), signature(b, &prefixes));
                if a != b {
                    return Err(format!(
                        "{}: S and {mode} differ\n  S: {a}\n  {mode}: {b}\n--- form {mode} ---\n{written}",
                        path.display()
                    ));
                }
            }
            (Err(a), Err(b)) if a == b => {}
            _ => {
                return Err(format!(
                    "{}: S {:?} and {mode} {:?} end differently",
                    path.display(),
                    s.as_ref().map(|_| 0),
                    f.as_ref().map(|_| 0)
                ));
            }
        }
        if let Some((_, as_written)) = tree {
            match single.clone().flatten() {
                Some((route, in_form)) if route == "tree" && in_form == *as_written => trees += 1,
                // The same verdict by other work: counted, and held to the
                // list by the caller.
                Some((route, in_form))
                    if route == "tree"
                        && in_form.split(" · ").next() == as_written.split(" · ").next() =>
                {
                    trees += 1;
                    moved += 1;
                }
                other => {
                    return Err(format!(
                        "{}: `--single` is {as_written} as written and {:?} in form {mode}",
                        path.display(),
                        other
                    ));
                }
            }
        }
        compared += 1;
    }
    Ok((compared, trees, moved))
}

/// The corpus programs that import, in manifest order.
fn programs() -> Vec<PathBuf> {
    let root = repo_root();
    corpus()
        .select(&[], None, include_slow())
        .into_iter()
        .map(|e| root.join(&e.path))
        .filter(|p| {
            let Ok(text) = std::fs::read_to_string(p) else {
                return false;
            };
            let mut ast = Ast::new();
            parse(&mut ast, &text, p.to_str())
                .map(|forms| forms.iter().any(|&f| ast.head_name(f) == Some("import")))
                .unwrap_or(false)
        })
        .collect()
}

#[test]
fn every_corpus_program_answers_alike_under_every_import_form() {
    // On the pool, read back in the manifest's order, not in the order the
    // failures finished. Two passes, so that no unit runs a
    // program's every form: each program as written, then one unit per
    // (program, form), each asked `--single` where the first pass found the
    // tree.
    let todo = programs();
    let total = todo.len();
    let root = repo_root();
    let name = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
    let written = ein_corpus::pool::map(
        "import_invariance",
        &todo,
        |p| (name(p), "S".to_string()),
        |p| as_written(p),
    );
    let units: Vec<(usize, char)> = (0..todo.len()).flat_map(|i| [(i, 'W'), (i, 'A')]).collect();
    let forms = ein_corpus::pool::map(
        "import_invariance",
        &units,
        |&(i, mode)| (name(&todo[i]), mode.to_string()),
        |&(i, mode)| {
            let tree = written[i].as_ref().is_ok_and(|s| s.tree.is_some());
            in_form(&todo[i], mode, tree)
        },
    );
    let results: Vec<Result<(usize, usize, usize), String>> = todo
        .iter()
        .enumerate()
        .map(|(i, p)| check(p, &written[i], [&forms[2 * i], &forms[2 * i + 1]]))
        .collect();
    let mut failures = Vec::new();
    let (mut compared, mut trees) = (0usize, 0usize);
    let mut respelled: Vec<String> = Vec::new();
    for (p, r) in todo.iter().zip(results) {
        match r {
            Ok((n, t, moved)) => {
                compared += n;
                trees += t;
                if moved > 0 {
                    respelled.push(p.strip_prefix(&root).unwrap_or(p).display().to_string());
                }
            }
            Err(e) => failures.push(e),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    // The tree's work is the same in every form, but on the programs named.
    assert_eq!(
        respelled, RESPELLED_PAST,
        "the programs whose `--single` does other work in another import form"
    );
    // Not vacuous: the corpus's importing programs, every one in two forms,
    // and trees among them.
    assert!(total >= 250, "{total} programs that import");
    assert_eq!(compared, 2 * total);
    assert!(trees >= 40, "{trees} forms whose tree's work was compared");
}

/// The rung that built H, as `ein render h-space FILE` names it on its `H`
/// row, and H as `ein show hyps FILE` lists it, one fact a line.
fn hypotheses(path: &Path) -> (String, Vec<String>) {
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_ein"))
            .args(args)
            .arg(path)
            .output()
            .expect("the `ein` binary runs");
        assert!(
            out.status.success(),
            "ein {args:?} {}: exit {:?}\n{}",
            path.display(),
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).expect("utf-8")
    };
    let space = run(&["render", "h-space"]);
    let rung = space
        .lines()
        .find(|l| l.starts_with("H "))
        .and_then(|l| l.split("from `").nth(1))
        .and_then(|r| r.split('`').next())
        .unwrap_or_else(|| panic!("{}: no rung on the H row:\n{space}", path.display()))
        .to_string();
    let mut h: Vec<String> = run(&["show", "hyps"]).lines().map(str::to_string).collect();
    h.sort();
    (rung, h)
}

/// **A module imported for one rule takes the rung of that rule written
/// out.** `std.algebra` imported for `symmetric` loads the module's two
/// obligation rules, which nothing activates; with the import deleted and
/// `symmetric` written in its place, no obligation rule is loaded. Both are
/// on the blind enumerator's rung, with one H and one R. And the same of a
/// module imported for a name the program never writes, against the program
/// with the import deleted. These are the witnesses of the regressions
/// `rung-unactivated`, `symmetric-import` and `connex-import` and their
/// controls: a rung chosen by an obligation rule that is loaded and not
/// activated would be the second, and would answer `{∅}`.
#[test]
fn a_module_imported_for_one_rule_takes_the_rung_of_the_rule_written_out() {
    const PAIRS: &[(&str, &str, usize, u64)] = &[
        (
            "examples/ein-bugs/wrong-answers/rung-symmetric-import.ein",
            "examples/ein-bugs/wrong-answers/rung-symmetric-written.ein",
            4,
            8,
        ),
        (
            "examples/ein-bugs/wrong-answers/rung-unactivated.ein",
            "examples/ein-bugs/wrong-answers/rung-unactivated-no-import.ein",
            11,
            2048,
        ),
    ];
    let root = repo_root();
    for &(imported, written, n, k_s) in PAIRS {
        let (a, b) = (root.join(imported), root.join(written));
        let (rung_a, h_a) = hypotheses(&a);
        let (rung_b, h_b) = hypotheses(&b);
        assert_eq!(
            (rung_a.as_str(), rung_b.as_str()),
            ("blind", "blind"),
            "{imported} and {written}: the rung"
        );
        assert_eq!(h_a, h_b, "{imported} and {written}: H");
        assert_eq!(h_a.len(), n, "{imported}: H is {h_a:?}");
        let r = |p: &Path| {
            let v = summary(p.parent().expect("a directory"), p.to_str().expect("utf-8"))
                .unwrap_or_else(|code| panic!("{}: exit {code}, no summary", p.display()));
            assert_eq!(
                v["region"]["k_s"].as_u64(),
                Some(k_s),
                "{}: k_s",
                p.display()
            );
            signature(&v, &[])
        };
        assert_eq!(r(&a), r(&b), "{imported} and {written}: R");
    }
}

/// The rules `ein saturate --dump FILE`, run in `dir`, lists, one a line, in
/// its order: the program's and its modules', the module every program
/// gets among them.
fn rules_of(dir: &Path, file: &str) -> Vec<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_ein"))
        .args(["saturate", "--dump", file])
        .current_dir(dir)
        .output()
        .expect("the `ein` binary runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip_while(|l| !l.starts_with(";; Rules"))
        .skip(1)
        .take_while(|l| l.starts_with(";;   "))
        .map(str::to_string)
        .collect()
}

/// **An import of the module every program gets changes no answer**
/// (Q-M1f.551). `(import std.core)` is an import like any other: in each of
/// an import's three shapes, written first or last, it binds the module's
/// names, brings no second copy and leaves the module after the program's
/// forms and its imports', so the program lists the same rules in the same
/// order, the module's last, and answers what it answers with no such line:
/// R, the queries, the claims, root's verdict, and the rule `refuted by`
/// names, every module prefix and the alias taken off. The programs: the
/// module's own two, which import nothing, a dead root and an alive one; a
/// rule that states the engine's word itself; and three that import another
/// module.
#[test]
fn an_import_of_the_module_every_program_gets_changes_no_answer() {
    let root = repo_root();
    let mut compared = 0;
    for file in [
        "tests/stdlib/core/01_false_ends_the_state.ein",
        "tests/stdlib/core/02_loaded_and_alive.ein",
        "examples/features/18_ein_inconsistent.ein",
        "examples/features/12_expect_false.ein",
        "examples/features/13_mixed_solution_and_open.ein",
        "examples/beliefs/06_double_negation.ein",
    ] {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).expect("readable");
        let dir = path.parent().expect("a directory");
        let name = path.file_name().expect("a name").to_str().expect("utf-8");
        let want = summary(dir, name).unwrap_or_else(|code| panic!("{file}: exit {code}"));
        let rules = rules_of(dir, name);
        assert!(
            rules
                .last()
                .is_some_and(|r| r.contains("std.core.inconsistent ")),
            "{file}: {rules:?}"
        );
        for (line, alias) in [
            ("(import std.core)", None),
            ("(import std.core :as c)", Some("c")),
            ("(import std.core :symbols (inconsistent))", None),
        ] {
            let mut prefixes = module_prefixes(dir);
            prefixes.extend(alias.map(str::to_string));
            prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
            let chars: Vec<Vec<char>> = prefixes.iter().map(|p| p.chars().collect()).collect();
            let refuted =
                |v: &serde_json::Value| strip(&v["region"]["refuted_by"].to_string(), &chars);
            for written in [format!("{line}\n{text}"), format!("{text}\n{line}\n")] {
                let scratch = beside_its_modules(&path, &written);
                let got = summary(scratch.path(), name)
                    .unwrap_or_else(|code| panic!("{file} with {line}: exit {code}"));
                assert_eq!(
                    signature(&got, &prefixes),
                    signature(&want, &prefixes),
                    "{file} with {line}"
                );
                assert_eq!(refuted(&got), refuted(&want), "{file} with {line}");
                let strip_all = |rs: &[String]| -> Vec<String> {
                    rs.iter().map(|r| strip(r, &chars)).collect()
                };
                assert_eq!(
                    strip_all(&rules_of(scratch.path(), name)),
                    strip_all(&rules),
                    "{file} with {line}: the rules, in their order"
                );
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 6 * 3 * 2);
}

/// **A relation declared again answers alike in the three spellings**
/// (Q-M2.43, Q-M1f.249): a program that declares, under each import form, the
/// relation it takes from a module, and writes a fact of it, is one program.
/// The module's rule reads the program's fact, and the two rules that read
/// declarations, the module's and the program's, see one declaration of the
/// relation over its labels.
#[test]
fn a_relation_declared_again_answers_alike_in_the_three_spellings() {
    let module = "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
         (rule mfan () :match (likes ?a ?b) :assert (mfan ?a) :why \"{?a} likes {?b}\")\n\
         (rule mdecl () :match (relation ?R ?A ?B) :assert (mdecl ?R ?A ?B)\n  \
           :why \"{?R} is declared over {?A} and {?B}\")\n\
         (likes Cy Milk)\n";
    let program = |import: &str, p: &str| {
        format!(
            "{import}\n\
             (relation {p}likes Person Drink :why \"{{?3}} is fond of {{?4}}\")\n\
             ({p}likes Ann Tea)\n\
             (rule pdecl () :match (relation ?R ?A ?B) :assert (pdecl ?R ?A ?B)\n  \
               :why \"{{?R}} is declared over {{?A}} and {{?B}}\")\n\
             (query :goal ({p}mfan ?a))\n\
             (query :goal ({p}likes ?a ?b))\n\
             (query :goal ({p}mdecl ?R ?A ?B))\n\
             (query :goal (pdecl ?R ?A ?B))\n"
        )
    };
    let scratch = Scratch::new("ein-declared-again");
    let dir = scratch.path();
    std::fs::write(dir.join("m.ein"), module).expect("the module");
    let prefixes = vec!["m".to_string(), "a".to_string()];
    let chars: Vec<Vec<char>> = prefixes.iter().map(|p| p.chars().collect()).collect();
    let mut signatures = Vec::new();
    for (name, text) in [
        (
            "listed.ein",
            program("(import m :symbols (likes mfan mdecl))", ""),
        ),
        ("aliased.ein", program("(import m :as a)", "a.")),
        ("full.ein", program("(import m)", "m.")),
    ] {
        std::fs::write(dir.join(name), &text).expect("the program");
        let v = summary(dir, name).unwrap_or_else(|code| panic!("{name}: exit {code}"));
        let rows = |i: usize| -> Vec<String> {
            v["queries"][i]["classes"][0]["rows"]
                .as_array()
                .map(|a| a.iter().map(|r| strip(&r.to_string(), &chars)).collect())
                .unwrap_or_default()
        };
        // The module's rule reads the program's fact beside the module's.
        assert_eq!(rows(0).len(), 2, "{name}: (mfan ?a) {:?}", rows(0));
        // One declaration of the relation, over the labels both write, seen
        // by the module's rule and the program's.
        assert_eq!(rows(2).len(), 1, "{name}: (mdecl …) {:?}", rows(2));
        assert_eq!(rows(3).len(), 1, "{name}: (pdecl …) {:?}", rows(3));
        signatures.push((name, signature(&v, &prefixes)));
    }
    for (name, s) in &signatures[1..] {
        assert_eq!(s, &signatures[0].1, "{name} against listed.ein");
    }
}
