//! Where `std.*` comes from
//! ([03-design/02-shared-assets.md](../../../../docs/ein/ein.rs/03-design/02-shared-assets.md)).
//!
//! The stdlib is checked in **once**, at repo-root `stdlib/`, and everything
//! reads those bytes. It is not test data: it is the library programs import
//! (`zebra2.ein` imports `std.algebra` and `std.bijection`). A second copy
//! would let two runs disagree because the *programs* differ.
//!
//! Two sources behind one trait, resolved in three steps:
//!
//! 1. `$EIN_STDLIB` — an explicit override, always wins. It is what points a
//!    run at a stdlib that is not the checkout's, which is how a test can
//!    prove the resolution order rather than assume it.
//! 2. **The checkout**, found by walking up for a `stdlib/` carrying
//!    [`MARKER`]. A source tree is authoritative, so editing a module takes
//!    effect with no rebuild.
//! 3. **The embedded copy**, compiled in by `include_dir!`. This is what makes
//!    `ein` one self-contained binary.
//!
//! `Missing` is a fourth outcome, not an error here: the caller reports
//! "module not found at `<path>`", which names the path it looked at.

use include_dir::{Dir, include_dir};
use std::path::{Path, PathBuf};

/// Identifies a directory as the stdlib. *Presence* is what the walk tests,
/// because a directory called `stdlib/` proves nothing on its own; the
/// content is checked by `tests::the_embedded_copy_matches_the_manifest`.
/// The manifest is generated and not edited by hand, which is the half no
/// test can do (a test that rewrote the file it checks would check nothing).
pub const MARKER: &str = "MANIFEST.sha256";

/// **The folder of the library's described programs** (Q-M2.37): a program
/// a selecting word, a request or a result of a module, its description in
/// its header and a claim it runs with. It ships with the library, and the
/// manifest lists its files, but none is a module: each is named by the full
/// name it describes, `std.algebra.symmetric.ein`, a dot in its name, and a
/// module's name `std.x.y` is the file `x/y.ein`, so no import reaches one.
pub const DESCRIBED: &str = "described";

/// The compiled-in tree. Path is relative to this crate's manifest, so it is
/// resolved at build time and the bytes land in the binary.
static EMBEDDED: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../../stdlib");

/// Where a module's text came from — kept so a diagnostic can say which.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// An explicit `$EIN_STDLIB`.
    Override(PathBuf),
    /// A checkout found by walking up from the executable.
    Checkout(PathBuf),
    /// Compiled into this binary.
    Embedded,
}

impl Source {
    /// The directory this source reads from, for a message that names a path.
    /// The embedded copy has none, and reports itself as `<embedded>`.
    pub fn describe(&self) -> String {
        match self {
            Source::Override(p) | Source::Checkout(p) => p.display().to_string(),
            Source::Embedded => "<embedded>".to_string(),
        }
    }

    /// The path a module *would* live at — what "module not found at …"
    /// prints. For the embedded copy there is no filesystem path, so this
    /// composes one from the describe string.
    pub fn module_path(&self, rel: &str) -> String {
        format!("{}/{rel}", self.describe())
    }

    /// Why this source cannot be a stdlib — `None` when it can.
    ///
    /// **Only `$EIN_STDLIB` can answer anything but `None`**, and that
    /// asymmetry is why this exists. The checkout walk *requires* [`MARKER`] —
    /// the marker exists precisely because a directory called `stdlib/` proves
    /// nothing — and the embedded copy is checked against the manifest by
    /// `tests::the_embedded_copy_matches_the_manifest`. Without this the
    /// highest-precedence source would be the one that skips the proof: an
    /// override taken on faith turns a typo or a stale tree into
    /// *"module not found at &lt;path&gt;/algebra.ein"* — a true sentence that
    /// names the module and never mentions the variable that chose the
    /// directory.
    ///
    /// So the override has to prove itself the way the walk does, and the
    /// message is the fix rather than the check: what it costs a reader is
    /// the diagnosis, not the wrong answer.
    ///
    /// `ein --version` deliberately does **not** consult this — it reports the
    /// manifest as `unreadable` and keeps printing, because a version line
    /// that refused to render would be a worse way to learn the same thing.
    pub fn problem(&self) -> Option<String> {
        let Source::Override(path) = self else {
            return None;
        };
        let at = path.display();
        if !path.is_dir() {
            return Some(format!("$EIN_STDLIB names {at}, which is not a directory"));
        }
        if !path.join(MARKER).is_file() {
            return Some(format!(
                "$EIN_STDLIB names {at}, which has no {MARKER} — a directory is \
                 the stdlib only if it carries the marker, which is the same \
                 test the checkout walk applies (unset $EIN_STDLIB to use the \
                 checkout or the embedded copy, or name a directory that holds \
                 the stdlib and its {MARKER})"
            ));
        }
        None
    }

    /// Read one module, by its path relative to the stdlib root
    /// (`"algebra.ein"`, `"sub/mod.ein"`).
    pub fn read(&self, rel: &str) -> Option<String> {
        match self {
            Source::Override(root) | Source::Checkout(root) => {
                std::fs::read_to_string(root.join(rel)).ok()
            }
            Source::Embedded => EMBEDDED
                .get_file(rel)
                .and_then(|f| f.contents_utf8())
                .map(str::to_string),
        }
    }

    /// Every module in this source, at any depth, as its path from the root
    /// (`algebra.ein`, `math/decimal-arith.ein`), sorted, and none of the
    /// described programs under [`DESCRIBED`]. Sorted because the caller may
    /// report them and iteration order must not reach an observable
    /// ([03-design/01-determinism-and-order.md](../../../../docs/ein/ein.rs/03-design/01-determinism-and-order.md)).
    /// At any depth because `std.math.x` is `math/x.ein`: a
    /// list of one directory would leave such a module out of the check that
    /// reads this, in silence. Read by tests; no command lists the stdlib.
    pub fn modules(&self) -> Vec<String> {
        self.files()
            .into_iter()
            .filter(|f| !is_described(f))
            .collect()
    }

    /// The library's described programs (Q-M2.37), as their paths from the
    /// root (`described/std.algebra.symmetric.ein`), sorted.
    pub fn described(&self) -> Vec<String> {
        self.files()
            .into_iter()
            .filter(|f| is_described(f))
            .collect()
    }

    /// Every `.ein` of this source, modules and described programs alike, at
    /// any depth, as its path from the root, sorted: what the manifest lists.
    pub fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = match self {
            Source::Override(root) | Source::Checkout(root) => {
                let mut found = Vec::new();
                let mut stack = vec![root.clone()];
                while let Some(dir) = stack.pop() {
                    for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            stack.push(path);
                        } else if path.extension().is_some_and(|x| x == "ein")
                            && let Ok(rel) = path.strip_prefix(root)
                        {
                            let parts: Vec<String> = rel
                                .components()
                                .map(|c| c.as_os_str().to_string_lossy().to_string())
                                .collect();
                            found.push(parts.join("/"));
                        }
                    }
                }
                found
            }
            Source::Embedded => {
                let mut found = Vec::new();
                let mut stack = vec![&EMBEDDED];
                while let Some(dir) = stack.pop() {
                    stack.extend(dir.dirs());
                    found.extend(
                        dir.files()
                            .map(|f| f.path().display().to_string().replace('\\', "/"))
                            .filter(|n| n.ends_with(".ein")),
                    );
                }
                found
            }
        };
        out.sort();
        out
    }
}

/// Whether a path from the library's root is a described program's, under
/// [`DESCRIBED`].
pub fn is_described(rel: &str) -> bool {
    rel.split('/').next() == Some(DESCRIBED)
}

/// [`resolve`] starting from the running executable — what a caller with no
/// opinion about where to look should use.
///
/// In a test the executable lives under `target/`, which is inside the
/// checkout, so the walk finds the source tree; in an installed binary it does
/// not, and the embedded copy answers.
pub fn resolve_default() -> Source {
    let from = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    resolve(&from)
}

/// Resolve the stdlib source, in the three steps above.
///
/// `from` is where to start the checkout walk — the running executable's
/// directory in the binary, the crate directory in a test.
pub fn resolve(from: &Path) -> Source {
    resolve_with(from, std::env::var_os("EIN_STDLIB").map(PathBuf::from))
}

/// [`resolve`] with the override supplied rather than read.
///
/// The three tiers as a **pure function**, so a test can drive each of them
/// without writing to the process environment — which, in a `#[test]` running
/// as one thread of a shared binary, is a write every other test can see. A
/// tier test guarded on `EIN_STDLIB` being unset would answer *nothing* when
/// the harness sets it; driven through this function, each of the three tiers
/// is checked whatever the environment holds.
pub fn resolve_with(from: &Path, over: Option<PathBuf>) -> Source {
    if let Some(over) = over {
        return Source::Override(over);
    }
    for parent in from.ancestors() {
        let candidate = parent.join("stdlib");
        if candidate.join(MARKER).is_file() {
            return Source::Checkout(candidate);
        }
    }
    Source::Embedded
}

#[cfg(test)]
mod tests {
    use super::*;
    use ein_corpus::Scratch;
    use sha2::{Digest, Sha256};

    fn crate_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    /// The drift check, Rust side: what got compiled in is what is checked in.
    ///
    /// This is the whole point of the arrangement. `include_dir!` copies the
    /// tree at build time, so a binary built before an edit carries the old
    /// bytes — and a binary whose stdlib differs from the checkout's is
    /// *correct* about a different program, which no output diff can
    /// diagnose.
    #[test]
    fn the_embedded_copy_matches_the_manifest() {
        let manifest = crate_dir().join("../../../stdlib").join(MARKER);
        let text = std::fs::read_to_string(&manifest)
            .unwrap_or_else(|e| panic!("{}: {e}", manifest.display()));
        let mut checked = 0;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let (sha, name) = line.split_once("  ").expect("<sha256>  <name>");
            let content = Source::Embedded
                .read(name)
                .unwrap_or_else(|| panic!("{name} is in the manifest but not embedded"));
            let got = format!("{:x}", Sha256::digest(content.as_bytes()));
            assert_eq!(got, sha, "{name}: embedded copy differs from the manifest");
            checked += 1;
        }
        assert!(checked >= 7, "only {checked} modules checked");
    }

    #[test]
    fn the_embedded_copy_has_no_extra_modules() {
        let manifest = crate_dir().join("../../../stdlib").join(MARKER);
        let text = std::fs::read_to_string(manifest).expect("manifest");
        let listed: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split_once("  ").expect("<sha256>  <name>").1)
            .collect();
        assert_eq!(Source::Embedded.files(), listed);
    }

    /// The checkout's modules, at any depth, are the manifest's, and some are
    /// under a subdirectory. `std.math.x` is `math/x.ein`; a reader that listed
    /// one directory would leave a module there embedded and checked by
    /// nothing.
    #[test]
    fn the_checkout_has_no_module_the_manifest_does_not_list() {
        let root = crate_dir().join("../../../stdlib");
        let text = std::fs::read_to_string(root.join(MARKER)).expect("manifest");
        let listed: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.split_once("  ").expect("<sha256>  <name>").1)
            .collect();
        let found = Source::Checkout(root.clone()).files();
        assert_eq!(found, listed);
        // The described programs are the manifest's too, and no module.
        let described = Source::Checkout(root.clone()).described();
        assert!(!described.is_empty(), "no described program");
        for d in &described {
            assert!(!Source::Checkout(root.clone()).modules().contains(d), "{d}");
        }
        assert!(
            found.iter().any(|m| m.contains('/')),
            "no module under a subdirectory: {found:?}"
        );
    }

    /// **Tier 2 — the checkout walk**, driven with the override absent.
    ///
    /// Unconditional: the override is passed as absent rather than read, so
    /// the test answers whether or not `EIN_STDLIB` is set.
    #[test]
    fn a_checkout_wins_over_the_embedded_copy() {
        match resolve_with(&crate_dir(), None) {
            Source::Checkout(p) => assert!(p.join(MARKER).is_file(), "{}", p.display()),
            other => panic!("expected the checkout, got {other:?}"),
        }
    }

    /// **Tier 3 — the embedded copy**, which is what an installed binary uses:
    /// no override, and a walk that finds no marker.
    #[test]
    fn a_directory_without_the_marker_is_not_the_stdlib() {
        let tmp = Scratch::new("ein-stdlib-none");
        std::fs::create_dir_all(tmp.join("stdlib")).expect("mkdir");
        // A bare `stdlib/` with no marker, and every ancestor of `temp_dir`
        // above it — on a machine where `/tmp` sits inside a checkout the walk
        // would find *that* marker, so the claim is asserted as the rule
        // rather than as the outcome. A test run whose `TMPDIR` is inside the
        // checkout is such a machine.
        match resolve_with(&tmp, None) {
            Source::Embedded => {}
            Source::Checkout(p) => assert!(
                p.join(MARKER).is_file() && p != tmp.join("stdlib"),
                "the markerless {} was taken for the stdlib",
                tmp.join("stdlib").display()
            ),
            other => panic!("an absent override resolved to {other:?}"),
        }
    }

    /// **Tier 1 — the override**, and the three answers it can give.
    ///
    /// The *checkout* walk requires the marker, and so does the
    /// highest-precedence source: taken on faith, a typo would surface as
    /// "module not found at <typo>/algebra.ein" — a sentence that names the
    /// module and never the variable that chose the directory.
    #[test]
    fn an_override_has_to_prove_itself() {
        let root = crate_dir().join("../../../stdlib");
        assert!(
            resolve_with(&crate_dir(), Some(root.clone()))
                .problem()
                .is_none(),
            "the repo's own stdlib does not satisfy the check"
        );

        let missing = std::env::temp_dir().join("ein-stdlib-does-not-exist");
        let _ = std::fs::remove_dir_all(&missing);
        let why = resolve_with(&crate_dir(), Some(missing))
            .problem()
            .expect("a path that is not a directory is refused");
        assert!(
            why.contains("$EIN_STDLIB") && why.contains("not a directory"),
            "{why}"
        );

        let markerless = Scratch::new("ein-stdlib-markerless");
        let why = resolve_with(&crate_dir(), Some(markerless.to_path_buf()))
            .problem()
            .expect("a directory without the marker is refused");
        assert!(
            why.contains("$EIN_STDLIB") && why.contains(MARKER),
            "the refusal names neither the variable nor what is missing: {why}"
        );

        // The other two tiers can never answer anything but `None`: the walk
        // already tested the marker, and the embedded copy is checked against
        // the manifest by `the_embedded_copy_matches_the_manifest`.
        assert!(Source::Embedded.problem().is_none());
        assert!(Source::Checkout(crate_dir()).problem().is_none());
    }
}
