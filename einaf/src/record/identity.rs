//! **The repository a record names**: the commit EinAf was built at, the
//! code it was built from, and whether either differs from what the run
//! finds checked out. One commit names the kernel, the library and EinAf,
//! since EinAf links the kernel by path in one repository; neither the `ein`
//! binary nor the library states a commit, so git does.
//!
//! The build's state is taken by the build script ([`git::git_state`], when
//! the binary is built); the checkout's by the same function when the run
//! starts. **A record is clean** where the build names a commit, neither the
//! build's tree nor the checkout's differs from its commit in a code tree, and
//! the two are the same code (each code tree the same object). Anything else
//! is a refusal of `einaf run`, unless it is told to go on, and then the
//! record says `dirty` and why.

use serde::{Deserialize, Serialize};

use super::digest;
use super::git::{self, GitState};

/// What a record says of the repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repository {
    /// **The commit the binary was built at**: the record's commit.
    pub commit: Option<String>,
    /// `sha256:` of the code trees' objects at that commit, a line each
    /// (`ein.rs`, `stdlib`, and `einaf/` less its experiments).
    pub code_sha256: Option<String>,
    /// Whether the record is not the code of its commit, as [`Self::why`]
    /// says.
    pub dirty: bool,
    /// What makes it so: each a sentence. Empty where it is clean.
    pub why: Vec<String>,
    /// The checkout the run found: its commit and the code trees' digest,
    /// which equal the build's where the binary is the checkout's code (the
    /// commit may be a later one that changed no code tree).
    pub checkout: Checkout,
}

/// The checkout as the run found it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkout {
    pub commit: Option<String>,
    pub code_sha256: Option<String>,
    /// Each path of a code tree that differs from the checkout's commit, as
    /// `git status --porcelain` writes it.
    pub differs: Vec<String>,
}

/// **The build's state**, as the build script took it.
pub fn build() -> GitState {
    let split = |s: &str| -> Vec<String> {
        s.split(';')
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .collect()
    };
    let commit = env!("EINAF_BUILD_COMMIT");
    GitState {
        root: None,
        commit: (!commit.is_empty()).then(|| commit.to_string()),
        trees: split(env!("EINAF_BUILD_TREES")),
        dirty: split(env!("EINAF_BUILD_DIRTY")),
    }
}

/// The digest of a state's code trees; `None` where git listed none.
pub fn code_digest(state: &GitState) -> Option<String> {
    if state.trees.is_empty() {
        return None;
    }
    let mut text = state.trees.join("\n");
    text.push('\n');
    Some(digest(text.as_bytes()))
}

/// **What a record says of the repository**, from the build's state and the
/// checkout's.
pub fn repository(build: &GitState, checkout: &GitState) -> Repository {
    let mut why = Vec::new();
    if build.commit.is_none() {
        why.push("the build names no commit: git was not at hand when EinAf was built".to_string());
    }
    if !build.dirty.is_empty() {
        why.push(format!(
            "the build's tree differed from its commit in {}",
            paths(&build.dirty)
        ));
    }
    if checkout.commit.is_none() {
        why.push("the run is in no repository git can read".to_string());
    } else if !checkout.dirty.is_empty() {
        why.push(format!(
            "the checkout differs from its commit in {}",
            paths(&checkout.dirty)
        ));
    }
    let (b, c) = (code_digest(build), code_digest(checkout));
    if build.commit.is_some() && checkout.commit.is_some() && b != c {
        why.push(
            "the binary was built from other code than the checkout holds: build it again"
                .to_string(),
        );
    }
    Repository {
        commit: build.commit.clone(),
        code_sha256: b,
        dirty: !why.is_empty(),
        why,
        checkout: Checkout {
            commit: checkout.commit.clone(),
            code_sha256: c,
            differs: checkout.dirty.clone(),
        },
    }
}

/// The repository as this binary and the checkout at `dir` make it.
pub fn now(dir: &std::path::Path) -> Repository {
    repository(&build(), &git::git_state(dir))
}

fn paths(lines: &[String]) -> String {
    let names: Vec<&str> = lines
        .iter()
        .map(|l| l.get(3..).unwrap_or(l).trim())
        .collect();
    if names.len() > 5 {
        format!("{} and {} more", names[..5].join(", "), names.len() - 5)
    } else {
        names.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(commit: Option<&str>, trees: &[&str], dirty: &[&str]) -> GitState {
        GitState {
            root: Some("/r".to_string()),
            commit: commit.map(str::to_string),
            trees: trees.iter().map(|s| s.to_string()).collect(),
            dirty: dirty.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn a_record_is_clean_only_where_the_build_and_the_checkout_are_one_clean_code() {
        let trees = ["a ein.rs", "b stdlib", "c einaf/src"];
        let clean = state(Some("c1"), &trees, &[]);
        assert!(!repository(&clean, &clean).dirty);
        // A later commit that changed no code tree is the same code.
        let later = state(Some("c2"), &trees, &[]);
        let r = repository(&clean, &later);
        assert!(!r.dirty, "{:?}", r.why);
        assert_eq!(r.commit.as_deref(), Some("c1"));
        // Each way to differ is a reason, named.
        let edited = state(Some("c1"), &trees, &[" M einaf/src/lib.rs"]);
        let r = repository(&edited, &clean);
        assert!(
            r.dirty && r.why[0].contains("einaf/src/lib.rs"),
            "{:?}",
            r.why
        );
        let r = repository(&clean, &edited);
        assert!(r.dirty && r.why[0].contains("checkout"), "{:?}", r.why);
        let other = state(Some("c3"), &["a ein.rs", "x stdlib", "c einaf/src"], &[]);
        let r = repository(&clean, &other);
        assert!(
            r.dirty && r.why[0].contains("build it again"),
            "{:?}",
            r.why
        );
        let r = repository(&state(None, &[], &[]), &clean);
        assert!(
            r.dirty && r.why[0].contains("names no commit"),
            "{:?}",
            r.why
        );
    }
}
