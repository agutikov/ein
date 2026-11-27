//! **The repository a build of EinAf is made from**, for the experiment
//! record (`einaf::record`): the commit checked out when the binary was
//! built, each code tree's object at that commit, and the paths of the code
//! trees the working tree differed in. A record names the kernel by the
//! commit, so it has to know which commit the binary it runs was built at;
//! `einaf run` compares this with the checkout it runs in.
//!
//! Git is read by `src/record/git.rs`, the same file `einaf run` reads it
//! with. Where git is not at hand the three are empty, and a record made
//! with such a build says it names no commit.

use std::path::Path;
use std::process::Command;

#[allow(dead_code)]
mod git {
    include!("src/record/git.rs");
}

fn main() {
    let here = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest's directory");
    let here = Path::new(&here);
    let state = git::git_state(here);
    println!(
        "cargo:rustc-env=EINAF_BUILD_COMMIT={}",
        state.commit.unwrap_or_default()
    );
    println!(
        "cargo:rustc-env=EINAF_BUILD_TREES={}",
        state.trees.join(";")
    );
    println!(
        "cargo:rustc-env=EINAF_BUILD_DIRTY={}",
        state.dirty.join(";")
    );

    // Read again where the commit, the index or a code tree may have moved:
    // git's own files for the first two, and every code tree's directories.
    // A path that does not exist is not named, or cargo would read it as
    // changed at every build.
    let mut watch: Vec<String> = Vec::new();
    for p in ["HEAD", "index", "packed-refs"] {
        if let Some(path) = git_path(here, p) {
            watch.push(path);
        }
    }
    if let Some(head) = output(here, &["symbolic-ref", "-q", "HEAD"])
        && let Some(path) = git_path(here, head.trim())
    {
        watch.push(path);
    }
    for rel in [
        "build.rs",
        "Cargo.toml",
        "Cargo.lock",
        "src",
        "tests",
        "prompts",
        "grammars",
        "catalogue",
        "contract",
        "../ein.rs/Cargo.toml",
        "../ein.rs/Cargo.lock",
        "../ein.rs/crates",
        "../ein.rs/vendor",
        "../stdlib",
    ] {
        watch.push(here.join(rel).display().to_string());
    }
    for path in watch {
        if Path::new(&path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

fn output(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8(out.stdout).ok())
        .flatten()
}

/// Where git keeps `name` for the repository `dir` is in, a worktree's own
/// files and the common ones alike.
fn git_path(dir: &Path, name: &str) -> Option<String> {
    let p = output(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-path", name],
    )?;
    Some(p.trim().to_string())
}
