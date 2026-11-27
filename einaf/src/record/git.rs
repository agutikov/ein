// The repository's state as git says it, read by the build script when
// EinAf is built and by `einaf run` when a record is made, through this one
// file: the build script includes it (`include!`), so the two read the tree
// by the same commands. Standard library only.
//
// What names the code a binary runs is three trees: `ein.rs/` (the kernel),
// `stdlib/` (the library its programs import) and `einaf/` less
// `einaf/experiments/` (EinAf, its prompts and grammars; the experiments are
// records and plans, which run no code). A commit names them, and the state
// of the working tree says whether the files differ from it.

use std::path::Path;
use std::process::Command;

/// The trees whose content is the code a record names, from the
/// repository's root; `einaf/` is read entry by entry, less
/// [`EXPERIMENTS`].
pub const CODE: [&str; 3] = ["ein.rs", "stdlib", "einaf"];

/// The one folder of `einaf/` that holds no code: the records' plans and
/// their index.
pub const EXPERIMENTS: &str = "einaf/experiments";

/// **The repository as git says it**: the commit checked out, each code
/// tree's object at that commit, and every path of the code trees the
/// working tree changes, adds or deletes against it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitState {
    /// The repository's root; `None` where `dir` is in no repository or git
    /// is not at hand.
    pub root: Option<String>,
    /// `HEAD`, the full hex id.
    pub commit: Option<String>,
    /// `<object> <path>` a line, for `ein.rs`, `stdlib` and each entry of
    /// `einaf/` but `einaf/experiments`, as `git ls-tree HEAD` lists them.
    pub trees: Vec<String>,
    /// `git status --porcelain=v1` of the code trees, a line a path.
    pub dirty: Vec<String>,
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// **The state of the repository `dir` is in.**
pub fn git_state(dir: &Path) -> GitState {
    let Some(root) = git(dir, &["rev-parse", "--show-toplevel"]) else {
        return GitState::default();
    };
    let root = root.trim().to_string();
    let at = Path::new(&root);
    let commit = git(at, &["rev-parse", "HEAD"]).map(|s| s.trim().to_string());
    let trees = git(at, &["ls-tree", "HEAD", "ein.rs", "stdlib", "einaf/"])
        .map(|s| {
            s.lines()
                .filter_map(|l| {
                    // `<mode> <type> <object>\t<path>`
                    let (meta, path) = l.split_once('\t')?;
                    let object = meta.split_whitespace().nth(2)?;
                    if path == EXPERIMENTS || path.starts_with("einaf/experiments/") {
                        return None;
                    }
                    Some(format!("{object} {path}"))
                })
                .collect()
        })
        .unwrap_or_default();
    let exclude = format!(":(exclude){EXPERIMENTS}");
    let dirty = git(
        at,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--",
            CODE[0],
            CODE[1],
            CODE[2],
            &exclude,
        ],
    )
    .map(|s| s.lines().map(str::to_string).collect())
    .unwrap_or_default();
    GitState {
        root: Some(root),
        commit,
        trees,
        dirty,
    }
}
