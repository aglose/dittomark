//! lint's `WrongImportDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongImportDetector.java`.
//! Issues:
//! - SuspiciousImport: 'import android.R' statement (kotlin-syntactic)
//!
//! lint resolves each import and reports one that resolves to the class `android.R` and has no
//! alias, at the import directive. In Kotlin `import android.R` and `import android.R.*` both
//! resolve to the class (measured); `import android.R.string` is the nested class and
//! `import android.*` the package. `android.R` is in every `android.jar`, so the import always
//! resolves: greenlight compares the imported path (whitespace between its tokens does not matter).
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SUSPICIOUS_IMPORT: RuleMeta = RuleMeta {
    id: "SuspiciousImport",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SUSPICIOUS_IMPORT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // import android . R [. *]   — anything else (an alias, another path) is not reported.
        let mut want: &[&[u8]] = &[b"android", b"R"];
        let r = f.tok_range(n);
        let mut i = r.start + 1;
        let mut dot = false;
        while i < r.end {
            let t = f.tok(i);
            match t.kind {
                T::Semi => break,
                T::Dot if !dot && want.len() < 2 => dot = true,
                T::Mul if dot && want.is_empty() => dot = false,
                _ if !dot && want.len() == 2 || dot && !want.is_empty() => {
                    if f.tok_text(i) != want[0] {
                        return;
                    }
                    want = &want[1..];
                    dot = false;
                }
                _ => return,
            }
            i += 1;
        }
        if want.is_empty() && !dot {
            out.report(&SUSPICIOUS_IMPORT, n, f.span(n).0, MESSAGE);
        }
    }
}

const MESSAGE: &str = "Don't include `android.R` here; use a fully qualified name for each usage instead";
