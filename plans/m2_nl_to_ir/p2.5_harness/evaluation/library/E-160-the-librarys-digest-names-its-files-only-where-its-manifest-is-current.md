# E-160 — The library's digest names its files only where its manifest is current

**Kind:** weakness
**Status:** open
**Filed:** by [S2.5.1](../../s2.5.1_experiment_record.md), 2026-11-27, on `cbca712a`
**Owner:** none. EinAf's record reads the library file by file against its manifest (`einaf::kernel::stdlib_id`,
`config.json`'s `kernel.stdlib_differ`), and a library that differs makes a record dirty; the kernel itself is as
designed ([`ein-ir/src/stdlib.rs`](../../../../../ein.rs/crates/ein-ir/src/stdlib.rs), `MARKER`: *Presence* is what the
walk tests)

## The weakness

**What names the standard library to a caller is the SHA-256 of its manifest, and the load tests that the manifest is
there, not that it lists the files as they are.** A library edited and its manifest not written again keeps its
digest: `ein --version` prints it unchanged beside the directory it read, and every feedback object's
`kernel.stdlib` with it. The gate holds the manifest to the files at a commit (`utils/stdlib_manifest.py`), so the
digest names the files of a clean build of a gated commit; anywhere else (`$EIN_STDLIB` naming a copy, a checkout
edited since its commit) it names whatever manifest is there. The audit of the record's plan found it by reading
([`audit_p2.5_p2.6.md`](../../../analysis/audit_p2.5_p2.6.md) § B.1); this stage is the first to rest a record on it.

## Evidence

A copy of the library with a comment added to `algebra.ein` and its manifest left as it was:

<!-- output -->
```text
$ ein --version | tail -1
stdlib     sha256:59b1794a…6b8  checkout …/stdlib
$ EIN_STDLIB=/tmp/lib/stdlib ein --version | tail -1
stdlib     sha256:59b1794a…6b8  $EIN_STDLIB /tmp/lib/stdlib
$ EIN_STDLIB=/tmp/lib/stdlib einaf identity    # kernel.stdlib
{'differ': ['algebra.ein'], 'files': 28, 'from': 'override', 'manifest_sha256': 'sha256:59b1794a…6b8', …}
```

(`ein.rs/target/gate/ein` and `einaf/target/gate/einaf` at `cbca712a`; the copy made with `cp -r stdlib` and one
line appended.)

## What it costs the application

A record names its library by a digest that does not by itself name the files, so EinAf checks them itself, 28 files
read and hashed when a run starts. Where the library is the checkout's and the record clean the commit names it
anyway; the digest carries the identity alone exactly where a run is given another library (`$EIN_STDLIB`), which is
where an ablation or a replay under a library that moved would be made.
