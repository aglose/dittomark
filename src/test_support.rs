//! What the unit tests that need libraries share.
//!
//! `DITTOMARK_TEST_CLASSPATH` names a file listing kotlin-stdlib's jar, the JDK's `java.base.jmod`
//! and kotlinx-coroutines' jar (`tools/ci/classpath.sh` writes one). Without it such a test prints
//! why it did not run and passes, unless the libraries are required: `CI` is set (any value but
//! empty, `0` or `false`), or `DITTOMARK_REQUIRE_CLASSPATH` is. Then it fails, so that a
//! missing classpath cannot hide a regression.

use std::path::PathBuf;

fn flag(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false"))
}

/// Whether a missing library is a failure rather than a skip.
pub(crate) fn required() -> bool {
    flag("CI") || flag("DITTOMARK_REQUIRE_CLASSPATH")
}

/// Says why a test did not check anything. Fails instead when `needed` and the libraries are required.
pub(crate) fn skipped(test: &str, reason: &str, needed: bool) {
    assert!(!(needed && required()), "{test}: {reason}, and the libraries are required here (CI or DITTOMARK_REQUIRE_CLASSPATH is set)");
    println!("{test}: skipped ({reason})");
}

/// The classpath list file, if `DITTOMARK_TEST_CLASSPATH` names one.
pub(crate) fn classpath_file(test: &str) -> Option<PathBuf> {
    let found = std::env::var_os("DITTOMARK_TEST_CLASSPATH").map(PathBuf::from);
    if found.is_none() {
        skipped(test, "DITTOMARK_TEST_CLASSPATH is not set", true);
    }
    found
}

/// The entries of the classpath list file: one per line, or separated by colons.
pub(crate) fn classpath_entries() -> Vec<PathBuf> {
    let Some(file) = std::env::var_os("DITTOMARK_TEST_CLASSPATH") else { return Vec::new() };
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.split(['\n', ':']).map(str::trim).filter(|p| !p.is_empty()).map(PathBuf::from).collect()
}
