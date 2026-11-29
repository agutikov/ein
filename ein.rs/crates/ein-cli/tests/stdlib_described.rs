//! **A module's public face is described by programs in the library's tree**
//! (Q-M2.37): under `stdlib/described/`, one program a selecting word, a
//! request or a result, its description in its header and a claim it runs
//! with. Held here:
//!
//! - the header names the module and the word, then says, field by field,
//!   `For:`, `Write:`, `Gives:`, `Gives H:` and `Needs:`;
//! - the program imports the module it describes, states at least one claim,
//!   and `ein test` holds every claim it states;
//! - no import reaches it as a module: its name holds a dot, and a module's
//!   name `std.x.y` is the file `x/y.ein`, so `(import std.described.…)`
//!   finds no described program, and the library's list of modules holds
//!   none (`ein_ir::stdlib::Source::modules`).

use std::process::Command;

use ein_corpus::{ein_files_under, repo_root};

/// The fields of a description, in their order.
const FIELDS: [&str; 5] = ["For:", "Write:", "Gives:", "Gives H:", "Needs:"];

#[test]
fn every_described_program_says_what_it_describes_and_holds_its_claims() {
    let root = repo_root().join("stdlib");
    let dir = root.join(ein_ir::stdlib::DESCRIBED);
    let files = ein_files_under(&dir);
    assert!(
        files.len() >= 19,
        "the library describes {} words",
        files.len()
    );
    let modules = ein_ir::stdlib::Source::Checkout(root.clone()).modules();
    for path in &files {
        let rel = path.strip_prefix(repo_root()).expect("in the checkout");
        let name = rel.display().to_string();
        let stem = path.file_stem().and_then(|s| s.to_str()).expect("a name");
        // No import reaches it.
        assert!(stem.contains('.'), "{name}: its name holds no dot");
        let from_root = path
            .strip_prefix(&root)
            .expect("under stdlib/")
            .display()
            .to_string();
        assert!(
            !modules.contains(&from_root),
            "{name} is listed as a module"
        );

        let text = std::fs::read_to_string(path).expect("readable");
        let header: Vec<&str> = text.lines().take_while(|l| l.starts_with(";;;")).collect();
        let first = header.first().copied().unwrap_or("");
        let (module, word) = first
            .strip_prefix(";;; ")
            .and_then(|l| l.split_once(" · "))
            .unwrap_or_else(|| panic!("{name}: the first line names no module and word: {first}"));
        assert!(module.starts_with("std."), "{name}: {module}");
        assert!(stem.starts_with(module), "{name}: not named for {module}");
        assert!(!word.trim().is_empty(), "{name}: no word");
        let mut at = 0;
        for field in FIELDS {
            let found = header
                .iter()
                .skip(at)
                .position(|l| l.strip_prefix(";;; ").is_some_and(|l| l.starts_with(field)))
                .unwrap_or_else(|| panic!("{name}: no {field} after line {at}"));
            at += found + 1;
        }
        assert!(
            text.lines()
                .any(|l| l.starts_with(&format!("(import {module}"))),
            "{name}: it does not import {module}"
        );
        assert!(text.contains(":expect"), "{name}: it states no claim");

        let out = Command::new(env!("CARGO_BIN_EXE_ein"))
            .args(["test", &name])
            .current_dir(repo_root())
            .output()
            .expect("the `ein` binary runs");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            stdout.contains(" held, 0 FAILED, 0 not checked, 0 errors"),
            "{name}: {stdout}"
        );
    }
}
