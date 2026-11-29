//! Import resolution and macro expansion, imports by full name
//! (`imports_full_names.rs` holds the model's own cases: short names, aliases,
//! the refusals, a dependency graph of modules).
//!
//! Where each part is checked:
//!
//! | claim | where |
//! |---|---|
//! | the corpus-wide ops (`resolve` / `expand`) | `corpus_shapes.md5`'s `ir[resolve]` and `ir[expand]` lines, through `dump_canonical`; no import is tree-shaken |
//! | `std.macro`'s exported names | [`stdlib_macro_names_reads_the_module_rather_than_a_hardcoded_list`], which re-parses `stdlib/macro.ein` at test time |
//! | the 14-module mangling | a checked-in table |
//! | one module under two spellings is one copy | [`one_module_under_two_spellings_is_one_copy`] |
//! | what each import form brings of a module's relations, rules, macros and facts | [`what_each_import_form_brings_of_a_module`] |
//! | a facts library reached by two flat paths | [`a_diamond_of_flat_imports_yields_each_fact_once`] |
//! | a relation's every declaration comes as written, a rule or a macro written twice the same once, and one with two bodies refused | [`every_declaration_of_a_relation_comes_and_a_rule_or_a_macro_once`] |
//! | the 9 `.expected` fixtures of the resolver and the expander | [`the_import_and_macro_failures_are_byte_identical`]; three more, refused at the parse, are under `examples/broken/` |
//! | a theory's selecting words are its module's relations, each declared with no label and none closed (Q-M2.82) | [`every_selecting_word_a_module_declares_has_no_label`] |

use std::path::{Path, PathBuf};

use ein_core::Value;
use ein_corpus::{Scratch, golden, golden_path, repo_root};
use ein_ir::dump::dump_canonical;
use ein_ir::imports::Resolver;
use ein_ir::macros::{collect_macros, expand_rule_clauses};
use ein_ir::{Ast, parse};

fn parse_file(ast: &mut Ast, path: &Path) -> Vec<ein_ir::NodeId> {
    let text = std::fs::read_to_string(path).expect("readable");
    parse(ast, &text, Some(path.to_str().expect("utf-8"))).expect("the corpus parses")
}

/// **`stdlib_macro_names` reads the module rather than a hard-coded list.**
///
/// The claim the function's name makes, checked directly: the answer is
/// exactly the `(macro …)` heads declared in `stdlib/macro.ein`, re-derived
/// here by parsing the file at test time. A list that drifted from
/// the module — the failure this exists for — fails on both sides of the
/// comparison at once.
#[test]
fn stdlib_macro_names_reads_the_module_rather_than_a_hardcoded_list() {
    let got = Resolver::new().stdlib_macro_names();
    let module = std::env::var("EIN_STDLIB")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root().join("stdlib"))
        .join("macro.ein");
    let text =
        std::fs::read_to_string(&module).unwrap_or_else(|e| panic!("{}: {e}", module.display()));
    let mut ast = Ast::new();
    let forms = parse(&mut ast, &text, module.to_str()).expect("std.macro parses");
    let mut declared: Vec<String> = Vec::new();
    for &f in &forms {
        let ein_ir::Node::SForm { head, args } = ast.node(f) else {
            continue;
        };
        if ast.atom_name(head) != Some("macro") {
            continue;
        }
        let Some(&name) = ast.args(args).first() else {
            continue;
        };
        if let Some(name) = ast.atom_name(name) {
            declared.push(name.to_string());
        }
    }
    declared.sort();
    let mut got_sorted = got.clone();
    got_sorted.sort();
    assert_eq!(
        got_sorted, declared,
        "stdlib_macro_names does not answer what std/macro.ein declares"
    );
    assert!(got.contains(&"forall".to_string()), "{got:?}");
}

/// The checked-in messages, compared against the **fixture files** — the same
/// text the corpus sweep holds the binary to.
#[test]
fn the_import_and_macro_failures_are_byte_identical() {
    let root = repo_root();
    let dir = root.join("examples/broken/load");
    let stdlib = std::env::var("EIN_STDLIB")
        .map(PathBuf::from)
        .unwrap_or_else(|_| root.join("stdlib"));

    let expand_placeholders = |text: String, path: &Path| {
        text.trim_end()
            .replace("{FILE}", path.to_str().expect("utf-8"))
            .replace("{DIR}", dir.to_str().expect("utf-8"))
            .replace("{STDLIB}", stdlib.to_str().expect("utf-8"))
    };

    // Only the fixtures whose message the resolver or the expander owns. The
    // rest — relation/rule/config/derivation, the duplicate and reserved
    // macro names, the guard on a `std.macro` macro the program does not
    // import — are the loader's. `import_alias_not_a_name` (a string),
    // `import_symbols_empty` and `import_symbols_not_a_list` (`:symbols` is a
    // list of one name or more) are refused at the parse, under
    // `examples/broken/`, where `grammar_decisions.rs` holds their reports.
    for name in [
        "import_as_and_symbols",
        "import_bare_std",
        "import_conflicting_definitions",
        "import_cycle",
        "import_cycle_b",
        "import_module_not_found",
        "import_relative_not_found",
        "import_symbols_not_provided",
    ] {
        let path = dir.join(format!("{name}.ein"));
        let expected = expand_placeholders(
            std::fs::read_to_string(dir.join(format!("{name}.expected")))
                .expect("an .expected beside every fixture"),
            &path,
        );
        let mut ast = Ast::new();
        let forms = parse_file(&mut ast, &path);
        let err = Resolver::new()
            .resolve_imports(&mut ast, &forms, Some(&dir))
            .expect_err(&format!("{name} must fail"));
        assert_eq!(err.to_string(), expected, "{name}");
    }

    // The macro fixture's message is a `MacroError`; the loader prefixes it
    // with `({head} {name}): ` and the prefix arrives with the loader. Asserting the composition here is what
    // makes the remaining half a one-line wiring job rather than a discovery.
    let path = dir.join("macro_arity_mismatch.ein");
    let expected = expand_placeholders(
        std::fs::read_to_string(dir.join("macro_arity_mismatch.expected")).expect("expected"),
        &path,
    );
    let mut ast = Ast::new();
    let forms = parse_file(&mut ast, &path);
    let resolved = Resolver::new()
        .resolve_imports(&mut ast, &forms, Some(&dir))
        .expect("resolves");
    let macros = collect_macros(&ast, &resolved).expect("the fixture declares no bad macro");
    let err = expand_rule_clauses(&mut ast, &resolved, &macros).expect_err("arity mismatch");
    assert_eq!(format!("(rule x): {}", err.0), expected);
}

/// One module, imported **twice under two spellings**, an alias and a list,
/// is **one copy** (Q-M1f.247): every path to a module reaches the same
/// declarations under the same full names; an alias renames no copy of its
/// own, no `m.forall` beside `forall`. The one copy prints by the main file's listed name, the short name
/// coming before an alias's spelling (Q-M1f.237, Q-M1f.253).
#[test]
fn one_module_under_two_spellings_is_one_copy() {
    let base = repo_root().join("examples");
    let src = "(import std.macro :as m)\n(import std.macro :symbols (forall))\n";
    let mut ast = Ast::new();
    let forms = parse(&mut ast, src, Some("<string>")).expect("parses");
    let got = Resolver::new()
        .resolve_imports(&mut ast, &forms, Some(&base))
        .map(|f| {
            f.iter()
                .map(|&n| ein_ir::dump::dump_compact(&ast, n))
                .collect::<Vec<_>>()
        })
        .expect("resolves");
    let foralls: Vec<&String> = got.iter().filter(|l| l.contains("forall")).collect();
    assert_eq!(foralls.len(), 1, "one copy of the macro: {got:#?}");
    assert!(foralls[0].starts_with("(macro forall "), "{got:#?}");
    // The other macro of the module, which neither spelling lists, prints
    // under the alias.
    assert!(
        got.iter().any(|l| l.starts_with("(macro m.unknown ")),
        "{got:#?}"
    );
}

/// **Module-name → file-path mangling**, and the places it is surprising only
/// show up in the "module not found" text.
///
/// `std.nope.`, `std..nope`, `a.` and `std.__x` are the interesting rows: a
/// module's name is its identity, and one with an empty segment — a doubled
/// or a trailing dot — or a `/` is refused (Q-M1f.252), rather than dropped
/// into a file name nobody would have guessed. Checked in as a table because the message *is* the
/// observable — resolution either finds a module or says which file it
/// looked for.
///
/// The path in each message is machine-specific, so the checkout root is
/// replaced by `{ROOT}` the way `examples/broken/load/`'s fixtures use
/// `{FILE}`.
#[test]
fn module_names_mangle_into_these_file_paths() {
    const MODULES: [&str; 14] = [
        "std.nope",
        "std.a.b",
        "std.a.b.c",
        "nope",
        "nope.missing",
        "a.b.c",
        "std",
        "std.a-b",
        "std.a*b",
        "x--y",
        "std.nope.",
        "std..nope",
        "a.",
        "std.__x",
    ];
    let root = repo_root();
    let base = root.join("examples");
    let mut out = String::new();
    let mut resolvable = 0;
    for module in MODULES {
        let src = format!("(import {module})");
        let mut ast = Ast::new();
        out.push_str(&format!("=== {src}\n"));
        let Ok(forms) = parse(&mut ast, &src, Some("<string>")) else {
            out.push_str("  <not a legal module name>\n");
            continue;
        };
        resolvable += 1;
        let answer = match Resolver::new().resolve_imports(&mut ast, &forms, Some(&base)) {
            Ok(f) => dump_canonical(&ast, &f),
            Err(e) => e.to_string(),
        };
        for line in answer
            .replace(root.to_str().expect("utf-8"), "{ROOT}")
            .lines()
        {
            out.push_str(&format!("  {line}\n"));
        }
    }
    assert!(resolvable >= 6, "only {resolvable} module names parsed");
    if let Some(msg) = golden(&golden_path("ein-ir", "module_paths.txt"), &out) {
        panic!("{msg}");
    }
}

// ── One reserved-name list ─────────────────────────────────────────

/// A scratch module directory one test owns and deletes.
///
/// Tagged per test for `primitive_arity.rs`'s reason: these run as threads of
/// one binary, and an untagged directory means the second `new()` deletes the
/// first test's modules out from under it — which reads as *"module not
/// found"* in a test whose whole subject is what a module may declare.
struct Modules(PathBuf);

impl Modules {
    fn new(tag: &str) -> Modules {
        let dir = std::env::temp_dir().join(format!("ein-reserved-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        Modules(dir)
    }

    /// Write `m.ein` and load `src` against it — `Ok(())`, or the message.
    fn load(&self, module: &str, src: &str) -> Result<(), String> {
        std::fs::write(self.0.join("m.ein"), module).expect("the module is written");
        let mut ast = Ast::new();
        let mut terms = ein_core::Terms::new();
        let forms = parse(&mut ast, src, Some("<probe>")).map_err(|e| format!("parse: {e}"))?;
        ein_ir::load(&mut ast, &mut terms, &forms, Some(&self.0))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

impl Drop for Modules {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One declaration of `name` under `decl`, as a module body.
fn declaration(decl: &str, name: &str) -> String {
    let body = match decl {
        "rule" => {
            format!(
                "({decl} {name} ()\n  :match (p ?x)\n  :assert (q ?x)\n  :why \"p holds of {{?x}}, so q is taken to hold of {{?x}}\")"
            )
        }
        "relation" => format!(
            "(relation {name} T :why \"the relation this module declares holds of {{?3}}\")"
        ),
        "macro" => format!("(macro {name} (?x) (p ?x) :why \"p holds of {{?x}}\")"),
        other => unreachable!("{other}"),
    };
    format!(
        "(relation p T :why \"p holds of {{?3}}\")\n(relation q T :why \"q holds of {{?3}}\")\n{body}\n"
    )
}

/// **A declarator may not bind a reserved name, by whichever route it
/// arrives**.
///
/// Forty-eight cells: four declarators × three names × four import routes,
/// direct, flat `:symbols`, qualified and `:as`. A module's declaration takes
/// its full name, but a reserved one is never renamed — no `m.open` — so the
/// loader refuses it under its own name; the resolver asks
/// `ein_core::is_reserved`, the one list, rather than a list of its own.
///
/// **`open` and `absent` are refused at the parse wherever a declarator binds
/// one**, each a word a position gives a meaning to and no name a declarator
/// takes: in the program on the direct route, in the module on the other
/// three; a list of names takes either, so the flat route's `:symbols
/// (open)` reads the module and is refused there. The loader's
/// route-independence is held by a third name the
/// grammar reads as a name, the kernel dunder `__closed__` (Q-M1f.7), refused
/// as a reserved name through every route.
#[test]
fn reserved_names_are_reserved_through_every_import_route() {
    let m = Modules::new("routes");
    let mut loaded: Vec<String> = Vec::new();
    for decl in ["rule", "relation", "macro"] {
        for name in ["open", "absent", "__closed__"] {
            let module = declaration(decl, name);
            for (route, src) in [
                ("direct", format!("{module}(p A)\n")),
                (
                    "symbols",
                    format!("(import m :symbols ({name} p))\n(p A)\n"),
                ),
                ("qualified", "(import m)\n(m.p A)\n".to_string()),
                ("aliased", "(import m :as z)\n(z.p A)\n".to_string()),
            ] {
                let cell = format!("{decl} {name} via {route}");
                // A word below every module is no module's to list
                // (Q-M2.80): the list is refused before the module's
                // declaration is read.
                let want = if name.starts_with("__") && route == "symbols" {
                    format!("{name} is below every module")
                } else if name.starts_with("__") {
                    "shadows a reserved kernel name".to_string()
                } else {
                    format!(":3:{}: unexpected `{name}`", decl.len() + 3)
                };
                match m.load(&module, &src) {
                    Ok(()) => loaded.push(cell),
                    Err(e) => assert!(
                        e.contains(&want),
                        "{cell}: refused, but not with {want:?}: {e}"
                    ),
                }
            }
        }
    }
    assert!(
        loaded.is_empty(),
        "{} of 48 cells bound a reserved name:\n  {}",
        loaded.len(),
        loaded.join("\n  ")
    );
}

/// The same four routes over a name that is **not** reserved, so the test
/// above is a guard and not a blanket refusal.
///
/// It also pins what qualification does with the name it is allowed to touch:
/// flat and direct keep it, `(import m)` prefixes it with the module name and
/// `:as z` with the alias. A fix that refused everything, or renamed nothing,
/// passes the previous test and fails this one.
#[test]
fn an_unreserved_name_still_qualifies_through_all_four_routes() {
    let m = Modules::new("control");
    let module = declaration("macro", "opennnn");
    for (route, src) in [
        ("direct", format!("{module}(p A)\n")),
        (
            "symbols",
            "(import m :symbols (opennnn p))\n(p A)\n".to_string(),
        ),
        ("qualified", "(import m)\n(m.p A)\n".to_string()),
        ("aliased", "(import m :as z)\n(z.p A)\n".to_string()),
    ] {
        m.load(&module, &src)
            .unwrap_or_else(|e| panic!("{route}: an unreserved name must load: {e}"));
    }
}

/// **There is one reserved-name list, and it is [`ein_core::RESERVED`]**.
///
/// *The lists are one* is trivial for a shared constant, and therefore worth
/// stating as a behaviour instead: every name in `ein_core::RESERVED` is
/// unbindable, checked one name at a time through a qualified import, where a
/// module's declaration takes its full name. A re-forked list fails here the moment the two
/// disagree, and it fails naming the name.
///
/// Two outcomes count as reserved, and the split is the grammar's rather than
/// the loader's. Every name of the list that is a token of its own and that
/// no declarator takes is refused at the parse where a declarator binds it
/// (`absent`, `and`, `eq`, `neq`, `open`, `or`, `relation`); the kernel's
/// dunder, a name the grammar reads, reaches the loader and is refused there
/// (Q-M1f.7), as are `false` and `not`, the standard library's names, which
/// a relation, a rule, a hypothesis rule and an alias may bind and a macro may not
/// (a macro named after either would turn every `(false)` or `(not X)`,
/// `std.core`'s among them, into its call). What no name may do is **load**
/// as a macro.
#[test]
fn every_ein_core_reserved_name_is_unbindable_through_a_qualified_import() {
    let m = Modules::new("all-names");
    let mut bound: Vec<&str> = Vec::new();
    let mut refused_at_parse: Vec<&str> = Vec::new();
    for name in ein_core::RESERVED {
        let module = declaration("macro", name);
        match m.load(&module, "(import m)\n") {
            Ok(()) => bound.push(name),
            // The module's own parse error, surfaced through `resolve_imports`
            // as a `LoadError` — the grammar refused the name where a
            // declarator binds one, before any declaration existed to check.
            Err(e) if e.contains(&format!(":3:8: unexpected `{name}`")) => {
                refused_at_parse.push(name)
            }
            Err(e) => assert!(
                e.contains("shadows a reserved kernel name"),
                "{name}: refused, but not as a reserved name: {e}"
            ),
        }
    }
    assert!(
        bound.is_empty(),
        "reserved names a qualified import still binds: {bound:?}"
    );
    assert_eq!(
        refused_at_parse,
        ["absent", "and", "eq", "neq", "open", "or", "relation"],
        "the grammar's refusals are not every token of the list"
    );
}

/// **`false` and `not` are the standard library's names**
/// ([`ein_core::LIBRARY_NAMES`]): a module declares a relation, a rule and an
/// hypothesis rule under either, and a program loads it through a qualified import,
/// each under the name itself, which no import qualifies.
#[test]
fn the_librarys_two_names_are_bound_by_a_relation_and_a_rule() {
    let m = Modules::new("library-names");
    for name in ein_core::LIBRARY_NAMES {
        for decl in ["relation", "rule"] {
            let module = declaration(decl, name);
            m.load(&module, "(import m)\n")
                .unwrap_or_else(|e| panic!("{decl} {name}: must load: {e}"));
        }
    }
}

// ── The third resolution tier ──────────────────────────────────────

/// **A `std.*` module may import only `std.*` modules**, and the refusal is
/// the same in all three tiers.
///
/// A module's file-relative imports are found from a directory on disk.
/// Under the embedded root a module is `<embedded>/x.ein`, which is no path,
/// so a stdlib module with a file-relative import would resolve under a
/// checkout and under `$EIN_STDLIB`, and fail **only** under the embedded copy
/// — that is, only in an installed binary, and never in this harness, which
/// always sets the override.
///
/// Refusing the shape is what makes the three tiers agree. The stdlib does not
/// contain one today; this builds one, because a check nothing can trip is not
/// a check.
#[test]
fn a_stdlib_module_may_not_import_a_file_relative_one() {
    let dir = Scratch::new("ein-stdlib-rel");
    std::fs::write(dir.join("MANIFEST.sha256"), "").expect("the marker");
    std::fs::write(dir.join("sibling.ein"), "(relation s T)\n").expect("the sibling");
    std::fs::write(dir.join("hasrel.ein"), "(import sibling)\n(relation h T)\n")
        .expect("the offender");

    let resolver = Resolver::with_stdlib(ein_ir::stdlib::Source::Override(dir.to_path_buf()));
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(import std.hasrel)\n", Some("<probe>")).expect("parses");
    let err = resolver
        .resolve_imports(&mut ast, &forms, None)
        .expect_err("a std module importing a file-relative one is refused");
    assert!(
        err.to_string().contains("may import only std.* modules"),
        "the refusal has to say what is wrong: {}",
        err
    );
    // The control: the same shape one level out is *fine*, because a puzzle
    // importing a file-relative module is the ordinary case.
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(import sibling)\n", Some("<probe>")).expect("parses");
    resolver
        .resolve_imports(&mut ast, &forms, Some(&dir))
        .expect("a file-relative import from a file is not a stdlib import");
}

/// **The embedded stdlib resolves**, which nothing here had ever asked.
///
/// Three tiers — `$EIN_STDLIB`, the checkout walk, the `include_dir!` copy —
/// and the third is the one a release binary uses and the one the harness can
/// never reach, because it always sets the override. So the tier with no
/// coverage was the tier that ships. This is the smallest thing that exercises it end to end: a
/// program importing a stdlib module, resolved against `Source::Embedded`, and
/// the declaration it brings in has to arrive.
#[test]
fn the_embedded_stdlib_is_a_resolution_tier_that_works() {
    let resolver = Resolver::with_stdlib(ein_ir::stdlib::Source::Embedded);
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(import std.algebra)\n", Some("<probe>")).expect("parses");
    let resolved = resolver
        .resolve_imports(&mut ast, &forms, None)
        .expect("std.algebra resolves from the embedded copy");
    assert!(
        !resolved.is_empty(),
        "the embedded module resolved to nothing"
    );
    // Under full names, the way an unaliased import is — so this also pins
    // that a module from the embedded copy is named like the other two tiers'.
    let names: Vec<String> = resolved
        .iter()
        .filter_map(|&f| {
            let ein_ir::Node::SForm { head, args } = ast.node(f) else {
                return None;
            };
            let _ = head;
            ast.args(args)
                .first()
                .and_then(|&a| ast.atom_name(a))
                .map(str::to_string)
        })
        .collect();
    assert!(
        names.iter().any(|n| n.starts_with("std.algebra.")),
        "nothing arrived under the module's prefix: {names:?}"
    );
}

/// **A `$EIN_STDLIB` that cannot prove itself is refused at the first
/// `std.*` import**.
///
/// The override is held to the test the checkout walk applies:
/// `MANIFEST.sha256` is required because *a directory called `stdlib/` proves
/// nothing*. Without it, a typo'd or stale override would produce *"module not
/// found at &lt;path&gt;/algebra.ein"* — true, but it names the module rather
/// than the variable that chose the directory, so the cost of the mistake
/// would be the diagnosis and not the wrong answer.
///
/// Driven through `with_stdlib` rather than the environment: a `#[test]` is a
/// thread of a shared binary, and a `set_var` there is a write every other
/// test can see.
#[test]
fn an_override_without_the_marker_is_refused_by_name() {
    let dir = Scratch::new("ein-bad-stdlib");
    // A module is *there*, so this is a refusal on the marker and not a
    // "module not found" wearing a new coat.
    std::fs::write(dir.join("algebra.ein"), "(relation q T)\n").expect("write");

    let resolver = Resolver::with_stdlib(ein_ir::stdlib::Source::Override(dir.to_path_buf()));
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(import std.algebra)\n", Some("<probe>")).expect("parses");
    let err = resolver
        .resolve_imports(&mut ast, &forms, None)
        .expect_err("a markerless override is refused");
    assert!(
        err.to_string().contains("$EIN_STDLIB") && err.to_string().contains("MANIFEST.sha256"),
        "the refusal names neither the variable nor what is missing: {}",
        err
    );
    assert!(
        !err.to_string().contains("module not found"),
        "still the old message: {}",
        err
    );

    // …and a program that imports nothing from the stdlib is not refused for
    // the shape of a variable it never reads.
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(relation p T)\n(p A)\n", Some("<probe>")).expect("parses");
    assert!(resolver.resolve_imports(&mut ast, &forms, None).is_ok());
}

/// **The route that inlines a puzzle's imports into a standalone program.**
///
/// The route is a library call with no CLI in front of it: `stdlib/README.md`
/// shows three functions, and this is the test that says they compose,
/// because a documented route nothing runs is a route nobody can trust.
///
/// The claim is not just that the dump has no `(import …)` left in it: it is
/// that the standalone text is the **same program**. Every import brings its
/// module whole, nothing is dropped as unreached, and the inlined text is the
/// program as resolved. Loading both and comparing the KBs is the cheap way to
/// say it.
#[test]
fn the_inlining_route_the_stdlib_readme_documents_round_trips() {
    let puzzle = repo_root().join("examples/zebra2.ein");
    let base = puzzle.parent();

    // The three calls, in the order the README prints them.
    let mut ast = Ast::new();
    let forms = parse_file(&mut ast, &puzzle);
    let inlined = ein_ir::resolve_imports(&mut ast, &forms, base).expect("resolves");
    let standalone = dump_canonical(&ast, &inlined);

    assert!(
        !standalone.contains("(import "),
        "the dump still imports something"
    );
    // A `:why` template only `std.algebra` writes — the rule's *name* is no
    // evidence, since the dump line-breaks a form wider than 80 columns and
    // `(rule\n  symmetric` is what it actually prints.
    assert!(
        standalone.contains(r#":why "{?rel} is symmetric"#),
        "std.algebra's rules were not inlined"
    );

    // …and it is the same program. `base_dir` is `None` on the reload, which
    // is the point of a standalone file: nothing left to resolve against.
    let mut terms = ein_core::Terms::new();
    let want = ein_ir::load(&mut ast, &mut terms, &forms, base).expect("the original loads");

    let mut ast2 = Ast::new();
    let forms2 = parse(&mut ast2, &standalone, Some("<inlined>")).expect("the dump re-parses");
    let mut terms2 = ein_core::Terms::new();
    let got = ein_ir::load(&mut ast2, &mut terms2, &forms2, None).expect("the dump loads");

    // `<KnowledgeBase relations=N rules=N facts=N>` — the three counts, in
    // one comparison.
    assert_eq!(format!("{got:?}"), format!("{want:?}"));
}

/// **An import brings its module whole, and the inlined program is it**
/// (Q-M1f.247: every import form imports everything, and differs only in
/// names).
///
/// A selection names; it keeps no closure of the listed names, and no state
/// file's program is tree-shaken to what a live name reaches. Every
/// relation, rule and macro of the library comes,
/// the listed one under its short name and the rest under their full names,
/// and the inlined text loads to the same program with nothing left to
/// resolve against.
#[test]
fn an_import_brings_its_module_whole_and_the_inlined_program_is_it() {
    let lib = "(relation color Thing :why \"{?3} is a colour\")\n\
         (relation shade Thing :why \"{?3} is a shade\")\n\
         (rule palette () :match () :assert (and (color Red) (color Green)) :why \"colours\")\n\
         (rule shades () :match (color ?x) :assert (shade ?x) :why \"{?x} has a shade\")\n\
         (macro both (?a ?b) (and ?a ?b) :why \"{?a} and {?b}\")\n";
    let scratch = Scratch::new("ein-import-whole");
    std::fs::write(scratch.path().join("lib.ein"), lib).expect("written");
    let heads = |src: &str| -> Vec<String> {
        let mut ast = Ast::new();
        let forms = parse(&mut ast, src, Some("<program>")).expect("parses");
        let kept =
            ein_ir::resolve_imports(&mut ast, &forms, Some(scratch.path())).expect("resolves");
        kept.iter()
            .map(|&f| {
                let line = ein_ir::dump::dump_compact(&ast, f);
                line.split_whitespace()
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    };
    let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        heads("(import lib :symbols (palette))"),
        v(&[
            "(relation lib.color",
            "(relation lib.shade",
            "(rule palette",
            "(rule lib.shades",
            "(macro lib.both"
        ])
    );
    assert_eq!(
        heads("(import lib :symbols (shade both))"),
        v(&[
            "(relation lib.color",
            "(relation shade",
            "(rule lib.palette",
            "(rule lib.shades",
            "(macro both"
        ])
    );
    assert_eq!(
        heads("(import lib :as l)\n(l.shade Blue)"),
        v(&[
            "(relation l.color",
            "(relation l.shade",
            "(rule l.palette",
            "(rule l.shades",
            "(macro l.both",
            "(l.shade Blue)"
        ])
    );
    // And it is the same program: loaded from the import and from the
    // inlined text, the same relations, rules and facts.
    let src = "(import lib :symbols (palette))";
    let mut ast = Ast::new();
    let forms = parse(&mut ast, src, Some("<program>")).expect("parses");
    let inlined =
        ein_ir::resolve_imports(&mut ast, &forms, Some(scratch.path())).expect("resolves");
    let standalone = dump_canonical(&ast, &inlined);
    let mut terms = ein_core::Terms::new();
    let want = ein_ir::load(&mut ast, &mut terms, &forms, Some(scratch.path())).expect("loads");
    let mut ast2 = Ast::new();
    let forms2 = parse(&mut ast2, &standalone, Some("<inlined>")).expect("re-parses");
    let mut terms2 = ein_core::Terms::new();
    let got = ein_ir::load(&mut ast2, &mut terms2, &forms2, None).expect("the dump loads");
    assert_eq!(format!("{got:?}"), format!("{want:?}"));
}

// ── A flat import brings a module's facts ────────────────────────────────────

/// The ontology library the import forms are read over: a declared relation with two
/// facts, one carrying a `:source`; a relation nothing mentions; a fact and a
/// stored negation of a relation the module does not declare; two rules over
/// `is-a`; a macro; and the three forms that are neither declaration nor fact.
const ONTO: &str = "(relation is-a Thing Type :why \"{?3} is a {?4}\")\n\
     (relation unused Thing :why \"{?3} is never mentioned\")\n\
     (is-a Tea Drink)\n\
     (is-a Milk Drink :source \"the ontology\")\n\
     (likes Tea Milk)\n\
     (not (likes Milk Tea))\n\
     (rule things () :match (is-a ?x Drink) :assert (thing ?x) :why \"{?x} is a thing\")\n\
     (rule liquids () :match (is-a ?x Drink) :assert (liquid ?x) :why \"{?x} is a liquid\")\n\
     (macro both (?a ?b) (and ?a ?b) :why \"{?a} and {?b}\")\n\
     (query :goal (is-a ?x Drink))\n\
     (solve :hypothesis-relations ())\n\
     (config :record-alternative-justifications false)\n";

/// Each form `src` resolves to against `modules`, one a line, in order, with
/// every `:why` dropped so a row reads as the form it is.
fn resolved(modules: &[(&str, &str)], src: &str) -> Result<Vec<String>, String> {
    let scratch = Scratch::new("ein-import-facts");
    for (name, text) in modules {
        std::fs::write(scratch.path().join(format!("{name}.ein")), text).expect("written");
    }
    let mut ast = Ast::new();
    let forms = parse(&mut ast, src, Some("<program>")).map_err(|e| e.to_string())?;
    let out = Resolver::new()
        .resolve_imports(&mut ast, &forms, Some(scratch.path()))
        .map_err(|e| e.to_string())?;
    Ok(out
        .iter()
        .map(|&n| {
            let line = ein_ir::dump::dump_compact(&ast, n);
            match line.find(" :why ") {
                Some(i) => format!("{})", &line[..i]),
                None => line,
            }
        })
        .collect())
}

/// **Every declaration of a relation comes, and a rule or a macro once**
/// (Q-M1f.447). The resolved list drops a rule or a macro a file writes twice
/// the same and refuses one written twice with two bodies, placed where the
/// second is written; a relation's declarations it leaves as they are
/// written, at one count or at several, the same one twice among them, each
/// a fact of `relation`. So a program that imports reads its own declarations
/// as a program that imports nothing does, and a module its own as the
/// module read as a program does.
#[test]
fn every_declaration_of_a_relation_comes_and_a_rule_or_a_macro_once() {
    let declarations = "(relation likes Person Drink :why \"{?3} likes {?4}\")\n\
         (relation likes Person Thing :why \"{?3} is fond of {?4}\")\n\
         (relation likes Person :why \"{?3} likes something\")\n\
         (relation likes Person Drink :why \"{?3} likes {?4}\")\n";
    let written = |p: &str| -> Vec<String> {
        vec![
            format!("(relation {p}likes Person Drink)"),
            format!("(relation {p}likes Person Thing)"),
            format!("(relation {p}likes Person)"),
            format!("(relation {p}likes Person Drink)"),
        ]
    };
    let m = "(relation owns Person Thing :why \"{?3} owns {?4}\")\n";
    // The program's, with no import and with one.
    assert_eq!(resolved(&[], declarations).expect("resolves"), written(""));
    let mut with = vec!["(relation m.owns Person Thing)".to_string()];
    with.extend(written(""));
    assert_eq!(
        resolved(&[("m", m)], &format!("(import m)\n{declarations}")).expect("resolves"),
        with
    );
    // A module's, under its full names, and under the names a list gives.
    assert_eq!(
        resolved(&[("k", declarations)], "(import k)").expect("resolves"),
        written("k.")
    );
    assert_eq!(
        resolved(&[("k", declarations)], "(import k :symbols (likes))").expect("resolves"),
        written("")
    );
    // A rule and a macro: the same form twice comes once, two bodies are
    // refused.
    let rule = "(rule r () :match (p ?a) :assert (q ?a) :why \"q holds of {?a}\")\n";
    let other_rule = "(rule r () :match (p ?a) :assert (s ?a) :why \"s holds of {?a}\")\n";
    let mac = "(macro pp (?a) (p ?a) :why \"pp of {?a}\")\n";
    let other_mac = "(macro pp (?a) (q ?a) :why \"pp of {?a}\")\n";
    assert_eq!(
        resolved(&[("k", &format!("{rule}{rule}{mac}{mac}"))], "(import k)").expect("resolves"),
        [
            "(rule k.r () :match (p ?a) :assert (q ?a))",
            "(macro k.pp (?a) (p ?a))",
        ]
    );
    // Placed at the second one's name.
    for (module, name, at) in [
        (format!("{rule}{other_rule}"), "k.r", "k.ein:2:7)"),
        (format!("{mac}{other_mac}"), "k.pp", "k.ein:2:8)"),
    ] {
        let refused = resolved(&[("k", &module)], "(import k)").expect_err("refused");
        assert!(
            refused.starts_with(&format!(
                "conflicting definitions of '{name}': same name, different body (at "
            )) && refused.ends_with(at),
            "{refused}"
        );
    }
}

/// **What each import form brings of a module**, a case per cell, one
/// answer for every form: the module whole, its declarations and its facts,
/// under the names the form gives them (Q-M1f.247: every form imports
/// everything, and differs only in names).
///
/// A bare import writes every declared name in full, `onto.is-a`; `:as o`
/// under the alias; a selection writes the names it lists short and every
/// other in full. A name no file declares (`likes`, `thing`, a constant) is
/// one name everywhere. What a module states as a program, its `(query …)`,
/// `(solve …)` and `(config …)`, never comes (Q-M1f.215).
#[test]
fn what_each_import_form_brings_of_a_module() {
    let onto = [("onto", ONTO)];
    // The module whole, `short` the names the form lets the program write
    // short and `p` the prefix of every other.
    let whole = |p: &str, short: &[&str]| -> Vec<String> {
        let n = |x: &str| {
            if short.contains(&x) {
                x.to_string()
            } else {
                format!("{p}.{x}")
            }
        };
        vec![
            format!("(relation {} Thing Type)", n("is-a")),
            format!("(relation {} Thing)", n("unused")),
            format!("({} Tea Drink)", n("is-a")),
            format!("({} Milk Drink :source \"the ontology\")", n("is-a")),
            "(likes Tea Milk)".to_string(),
            "(not (likes Milk Tea))".to_string(),
            format!(
                "(rule {} () :match ({} ?x Drink) :assert (thing ?x))",
                n("things"),
                n("is-a")
            ),
            format!(
                "(rule {} () :match ({} ?x Drink) :assert (liquid ?x))",
                n("liquids"),
                n("is-a")
            ),
            format!("(macro {} (?a ?b) (and ?a ?b))", n("both")),
        ]
    };
    for (import, p) in [("(import onto)", "onto"), ("(import onto :as o)", "o")] {
        assert_eq!(
            resolved(&onto, import).expect("resolves"),
            whole(p, &[]),
            "{import}"
        );
    }
    for listed in [
        &["is-a"][..],
        &["things"],
        &["likes"],
        &["both", "unused"],
        &["both", "likes", "liquids", "unused", "things"],
    ] {
        let import = format!("(import onto :symbols ({}))", listed.join(" "));
        assert_eq!(
            resolved(&onto, &import).expect("resolves"),
            whole("onto", listed),
            "{import}"
        );
    }
    // A name the module neither declares nor states a fact of is still
    // refused: `thing` is written only in a rule's `:assert`, and `Tea` only
    // as a value.
    for name in ["thing", "Tea", "nope"] {
        assert_eq!(
            resolved(&onto, &format!("(import onto :symbols ({name}))")),
            Err(format!(
                "(import onto :symbols …) — not provided by the module: {name} at None"
            )),
            "{name}"
        );
    }
}

/// **No import brings what a module states as a program** (Q-M1f.215).
///
/// A module may be a program of its own, with a query, a lattice and a
/// configuration. An import that kept them would have the importer answer the
/// module's query, renamed; be solved under the module's `(solve …)`, so its
/// own hypotheses were gone; run under the module's `(config …)` flags; and
/// refuse a second qualified import of the same module, *2 (solve …) forms — a
/// program states its lattice once*, of a program that wrote none. A
/// `(trace …)` form is the fourth such form and stays behind the same way.
#[test]
fn no_import_brings_a_modules_query_solve_or_config() {
    let m = "(relation is-a Thing Type :why \"{?3} is a {?4}\")\n\
         (is-a Tea Drink)\n\
         (query :goal (is-a ?x Drink))\n\
         (solve :hypothesis-relations ())\n\
         (config :record-alternative-justifications false)\n\
         (trace (step s :rule r :derives (is-a Tea Drink)))\n";
    let lines = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    for (import, p) in [
        ("(import m)", "m."),
        ("(import m :as k)", "k."),
        ("(import m :symbols (is-a))", ""),
    ] {
        assert_eq!(
            resolved(&[("m", m)], import).expect("resolves"),
            lines(&[
                &format!("(relation {p}is-a Thing Type)"),
                &format!("({p}is-a Tea Drink)"),
            ]),
            "{import}"
        );
    }
    // Twice, under two names: one copy (Q-M1f.247), printed under the
    // first alias, and no second lattice.
    assert_eq!(
        resolved(&[("m", m)], "(import m :as a)\n(import m :as b)").expect("resolves"),
        lines(&["(relation a.is-a Thing Type)", "(a.is-a Tea Drink)"])
    );
    // Through a module that imports it under an alias of its own: the
    // module's own directives are dropped as the program's, and its names
    // print in full, the program giving them no spelling of its own.
    let outer = "(import m :as inner)\n(solve :hypothesis-relations ())\n";
    assert_eq!(
        resolved(&[("m", m), ("outer", outer)], "(import outer :as o)").expect("resolves"),
        lines(&["(relation m.is-a Thing Type)", "(m.is-a Tea Drink)"])
    );
    // The importer's own three are its own, and are kept where it wrote them.
    let own = "(import m :as k)\n(solve :hypothesis-relations (k.is-a))\n\
               (config :lattice-sanity-check true)\n(query :goal (k.is-a ?x Tea))";
    assert_eq!(
        resolved(&[("m", m)], own).expect("resolves"),
        lines(&[
            "(relation k.is-a Thing Type)",
            "(k.is-a Tea Drink)",
            "(solve :hypothesis-relations (k.is-a))",
            "(config :lattice-sanity-check true)",
            "(query :goal (k.is-a ?x Tea))",
        ])
    );
    // Loaded: the importer has no query, no lattice of the module's and the
    // default configuration.
    let scratch = Scratch::new("ein-import-directives");
    let untraced: String = m
        .lines()
        .filter(|l| !l.starts_with("(trace"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(scratch.path().join("m.ein"), untraced).expect("written");
    let mut ast = Ast::new();
    let mut terms = ein_core::Terms::new();
    let forms = parse(&mut ast, "(import m :as k)\n(import m)", Some("<program>")).expect("parses");
    let kb = ein_ir::load(&mut ast, &mut terms, &forms, Some(scratch.path())).expect("loads");
    assert!(kb.program().queries.is_empty(), "the module's query came");
    assert!(kb.program().solve.is_none(), "the module's lattice came");
    assert!(kb.program().config.is_none(), "the module's config came");
}

/// **A selection names; the module comes whole** (Q-M1f.247). No closure of
/// the listed names decides what comes, so no name inside a fact is left
/// behind and a fact of the marker comes whether or not the marker is listed
/// or written. Every form, the facts
/// of the marker among them; a value the module declares as a relation, the
/// `cat` of `(owns Ann cat)`, is read under its full name as the relation is.
#[test]
fn a_selection_names_and_the_module_comes_whole() {
    let m = "(relation owns Person Thing :why \"{?3} owns {?4}\")\n\
         (relation cat Thing :why \"{?3} is a cat\")\n\
         (owns Ann cat)\n\
         (cat Tom)\n\
         (__closed__ owns)\n\
         (__closed__ cat)\n\
         (rule close () :match () :assert (__closed__ pets) :why \"pets is closed\")\n";
    let whole = |short: &[&str]| -> Vec<String> {
        let n = |x: &str| {
            if short.contains(&x) {
                x.to_string()
            } else {
                format!("m.{x}")
            }
        };
        vec![
            format!("(relation {} Person Thing)", n("owns")),
            format!("(relation {} Thing)", n("cat")),
            format!("({} Ann {})", n("owns"), n("cat")),
            format!("({} Tom)", n("cat")),
            format!("(__closed__ {})", n("owns")),
            format!("(__closed__ {})", n("cat")),
            format!(
                "(rule {} () :match () :assert (__closed__ pets))",
                n("close")
            ),
        ]
    };
    for listed in [&["owns"][..], &["close"]] {
        let import = format!("(import m :symbols ({}))", listed.join(" "));
        assert_eq!(
            resolved(&[("m", m)], &import).expect("resolves"),
            whole(listed),
            "{import}"
        );
    }
    // The marker is below every module, and no import lists it (Q-M2.80):
    // its facts come with the module all the same.
    let e = resolved(&[("m", m)], "(import m :symbols (owns __closed__))")
        .expect_err("__closed__ listed");
    assert!(
        e.contains(
            "__closed__ is below every module, one word in every file, which no import lists"
        ),
        "{e}"
    );
}

/// **A diamond of imports of one facts library yields each fact once**
/// (one copy of the module, Q-M1f.143).
///
/// A module is read once per program whoever imports it, so a statement of
/// it arrives once, where the module first arrives. A fact the program itself
/// writes beside the library's is another statement and stays, for the
/// loader, to which a fact stated twice is one fact. The program names the
/// library's `is-a` by listing it; a name another module lists is that
/// module's to write (no re-export).
#[test]
fn a_diamond_of_flat_imports_yields_each_fact_once() {
    let modules = [
        ("onto", ONTO),
        (
            "left",
            "(import onto :symbols (is-a))\n(is-a Cola Drink)\n\
             (rule fizzy () :match (is-a ?x Drink) :assert (fizzy ?x) :why \"{?x} is fizzy\")\n",
        ),
        (
            "right",
            "(import onto :symbols (is-a likes))\n(is-a Water Drink)\n\
             (rule wet () :match (is-a ?x Drink) :assert (wet ?x) :why \"{?x} is wet\")\n",
        ),
    ];
    let lines = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let library = [
        "(relation is-a Thing Type)",
        "(relation onto.unused Thing)",
        "(is-a Tea Drink)",
        "(is-a Milk Drink :source \"the ontology\")",
        "(likes Tea Milk)",
        "(not (likes Milk Tea))",
        "(rule onto.things () :match (is-a ?x Drink) :assert (thing ?x))",
        "(rule onto.liquids () :match (is-a ?x Drink) :assert (liquid ?x))",
        "(macro onto.both (?a ?b) (and ?a ?b))",
    ];
    let src = "(import left :symbols (fizzy))\n(import right :symbols (wet))\n\
               (import onto :symbols (is-a))\n(is-a Tea Drink)\n";
    let mut want = lines(&library);
    want.extend(lines(&[
        "(is-a Cola Drink)",
        "(rule fizzy () :match (is-a ?x Drink) :assert (fizzy ?x))",
        "(is-a Water Drink)",
        "(rule wet () :match (is-a ?x Drink) :assert (wet ?x))",
        // The program's own statement of a fact the library states.
        "(is-a Tea Drink)",
    ]));
    assert_eq!(resolved(&modules, src).expect("resolves"), want);
    // One library, imported twice by one program.
    let mut once = lines(&library);
    once[6] = "(rule things () :match (is-a ?x Drink) :assert (thing ?x))".to_string();
    assert_eq!(
        resolved(
            &modules,
            "(import onto :symbols (is-a))\n(import onto :symbols (things))\n"
        )
        .expect("resolves"),
        once
    );
    // And loaded, the diamond's program holds each fact once.
    let scratch = Scratch::new("ein-import-facts-diamond");
    for (name, text) in modules {
        std::fs::write(scratch.path().join(format!("{name}.ein")), text).expect("written");
    }
    let mut ast = Ast::new();
    let mut terms = ein_core::Terms::new();
    let forms = parse(
        &mut ast,
        "(import left :symbols (fizzy))\n(import right :symbols (wet))\n\
         (import onto :symbols (is-a))\n",
        Some("<program>"),
    )
    .expect("parses");
    let kb = ein_ir::load(&mut ast, &mut terms, &forms, Some(scratch.path())).expect("loads");
    let mut facts: Vec<String> = kb
        .facts()
        .map(|f| terms.display(Value::fact(f)))
        .filter(|f| !f.starts_with("(relation "))
        .collect();
    facts.sort();
    assert_eq!(
        facts,
        lines(&[
            "(is-a Cola Drink)",
            "(is-a Milk Drink)",
            "(is-a Tea Drink)",
            "(is-a Water Drink)",
            "(likes Tea Milk)",
            "(not (likes Milk Tea))",
        ])
    );
}

/// **An import of `std.core` is an import like any other** (Q-M1f.551): in
/// each of its three shapes, first in the program or last, it binds the
/// module's names as an import does, brings no second copy, and leaves the
/// module where every load puts it, after the program's forms and its
/// imports'. The program resolves to the one with no such line, but for how
/// the shape spells the module's one rule, and the loader reads that rule as
/// the module's under the spelling (`Resolver::implicit_names`). A module
/// the program imports may import it too, and a list a container stores
/// (`resolve_imports`) brings none of it either way.
#[test]
fn an_import_of_the_module_every_program_gets_is_an_import_like_any_other() {
    let scratch = Scratch::new("ein-import-core");
    std::fs::write(
        scratch.path().join("m.ein"),
        "(import std.core)\n(relation q T :why \"q holds of {?3}\")\n",
    )
    .expect("written");
    let base = "(relation p T :why \"p holds of {?3}\")\n(p a)\n";
    let resolve = |src: &str, load: bool| -> (Vec<String>, Vec<String>) {
        let mut ast = Ast::new();
        let forms = parse(&mut ast, src, Some("<program>")).expect("parses");
        let r = Resolver::new();
        let out = match load {
            true => r.resolve_program(&mut ast, &forms, Some(scratch.path())),
            false => r.resolve_imports(&mut ast, &forms, Some(scratch.path())),
        }
        .unwrap_or_else(|e| panic!("{src}: {e}"));
        (
            out.iter()
                .map(|&n| ein_ir::dump::dump_compact(&ast, n))
                .collect(),
            r.implicit_names(),
        )
    };
    let (want, implicit) = resolve(base, true);
    assert_eq!(implicit, ["std.core.inconsistent"]);
    assert!(
        want.last()
            .is_some_and(|l| l.starts_with("(rule std.core.inconsistent ")),
        "{want:?}"
    );
    for (line, spelt) in [
        ("(import std.core)", "std.core.inconsistent"),
        ("(import std.core :as c)", "c.inconsistent"),
        ("(import std.core :symbols (inconsistent))", "inconsistent"),
    ] {
        let respelt: Vec<String> = want
            .iter()
            .map(|l| l.replace("std.core.inconsistent", spelt))
            .collect();
        for src in [format!("{line}\n{base}"), format!("{base}{line}\n")] {
            assert_eq!(
                resolve(&src, true),
                (respelt.clone(), vec![spelt.to_string()]),
                "{src}"
            );
            // What a container stores: the program, and none of the module.
            assert_eq!(resolve(&src, false).0, resolve(base, false).0, "{src}");
        }
    }
    // A module that imports it: the module's forms, then the program's, then
    // the one copy, last.
    let (got, implicit) = resolve(&format!("(import m)\n{base}"), true);
    assert_eq!(implicit, ["std.core.inconsistent"]);
    assert_eq!(
        got.iter().filter(|l| l.contains("inconsistent")).count(),
        1,
        "{got:?}"
    );
    assert!(
        got.last()
            .is_some_and(|l| l.starts_with("(rule std.core.inconsistent ")),
        "{got:?}"
    );
}

/// **A library `$EIN_STDLIB` names, with no `std.core`, is refused in the
/// user's words** (Q-M1f.551): *std.core was not found in $EIN_STDLIB*, with
/// the directory, wherever the module is read from it, by the load that
/// brings it to every program and by a file's import of it. The library is
/// held to its marker first: a directory with no `MANIFEST.sha256` keeps its
/// own line. And a `core.ein` there is the module every program gets.
///
/// Driven through `with_stdlib`, as the marker's test is.
#[test]
fn a_library_with_no_std_core_is_refused_and_one_with_another_is_read() {
    let dir = Scratch::new("ein-stdlib-no-core");
    std::fs::write(dir.join("MANIFEST.sha256"), "").expect("write");
    let resolver = Resolver::with_stdlib(ein_ir::stdlib::Source::Override(dir.to_path_buf()));
    for src in ["(relation p T)\n(p A)\n", "(import std.core)\n(p A)\n"] {
        let mut ast = Ast::new();
        let forms = parse(&mut ast, src, Some("<probe>")).expect("parses");
        let err = resolver
            .resolve_program(&mut ast, &forms, None)
            .expect_err("no std.core in the library");
        assert_eq!(
            err.to_string(),
            format!(
                "std.core was not found in $EIN_STDLIB: {} holds no core.ein — every program \
                 gets std.core, and a library $EIN_STDLIB names is where it is read from \
                 (Q-M1f.551): write core.ein there, or unset $EIN_STDLIB to use the checkout or \
                 the embedded copy",
                dir.path().display()
            ),
            "{src}"
        );
    }
    // Another std.core, read in the place of the library's own.
    std::fs::write(
        dir.join("core.ein"),
        "(rule absurd () :match (absurd) :ein inconsistent :why \"a state that holds (absurd) \
         is inconsistent\")\n",
    )
    .expect("write");
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(p A)\n", Some("<probe>")).expect("parses");
    let out = resolver
        .resolve_program(&mut ast, &forms, None)
        .expect("a library with a std.core");
    assert!(
        out.last().is_some_and(
            |&f| ein_ir::dump::dump_compact(&ast, f).starts_with("(rule std.core.absurd ")
        ),
        "the library's std.core is not the one read"
    );
    assert_eq!(resolver.implicit_names(), ["std.core.absurd"]);
    // No marker: the marker's own line, first.
    let bare = Scratch::new("ein-stdlib-no-marker");
    let resolver = Resolver::with_stdlib(ein_ir::stdlib::Source::Override(bare.to_path_buf()));
    let mut ast = Ast::new();
    let forms = parse(&mut ast, "(p A)\n", Some("<probe>")).expect("parses");
    let err = resolver
        .resolve_program(&mut ast, &forms, None)
        .expect_err("no marker");
    assert!(
        err.to_string().contains("MANIFEST.sha256") && !err.to_string().contains("was not found"),
        "{}",
        err.to_string()
    );
}

/// **A theory's selecting words are its module's, declared with no label**
/// (Q-M2.82): each module a program selects by declared words declares each
/// word, so that it has the module's full name, with no label, so that no
/// search guesses a fact of it, and closes none of them; and the words the
/// table names are exactly the module's relations.
#[test]
fn every_selecting_word_a_module_declares_has_no_label() {
    for (module, words) in [
        ("std.algebra", &["bijective", "join"][..]),
        ("std.slots", &["slot-partition", "slot-spatial"]),
        (
            "std.bijection",
            &["bijection-hierarchy", "typecheck-hierarchy"],
        ),
        ("std.elim", &["functional", "total"]),
        ("std.typing", &["type-hierarchy", "reflexive"]),
        (
            "std.debts",
            &[
                "debts-of-owed",
                "debt-due",
                "debt-paid",
                "debts-discharged",
                "total-owed-of",
                "surjective-owed-of",
                "slot-owed-room-of",
                "slot-owed-fill-of",
            ],
        ),
    ] {
        let got = resolved(&[], &format!("(import {module})\n")).expect("resolves");
        let declared: std::collections::BTreeSet<String> = got
            .iter()
            .filter_map(|l| l.strip_prefix("(relation "))
            .filter_map(|l| l.split([' ', ')']).next())
            .filter(|n| n.starts_with(&format!("{module}.")))
            .map(str::to_string)
            .collect();
        let want: std::collections::BTreeSet<String> =
            words.iter().map(|w| format!("{module}.{w}")).collect();
        assert_eq!(declared, want, "{module}'s declared relations");
        for full in &want {
            let declarations: Vec<&String> = got
                .iter()
                .filter(|l| {
                    l.strip_prefix("(relation ")
                        .and_then(|l| l.split([' ', ')']).next())
                        == Some(full.as_str())
                })
                .collect();
            assert_eq!(
                declarations,
                [&format!("(relation {full})")],
                "{module} declares {full} with a label"
            );
            assert!(
                !got.contains(&format!("(__closed__ {full})")),
                "{module} closes {full}"
            );
        }
    }
}
