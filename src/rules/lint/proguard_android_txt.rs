//! lint's `ProguardAndroidTxtDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardAndroidTxtDetector.kt`.
//! Issues:
//! - ProguardAndroidTxtUsage: Use proguard-android-optimize.txt to enable optimizations (gradle)
//!
//! Any call named `getDefaultProguardFile` in a build script (`checkMethodCall`, whatever its
//! parents) one of whose arguments' source text contains `proguard-android.txt`, in a module
//! that is not a library. Reported at the call. lint 9.6 runs inside AGP 9.6, so the downgrade
//! to a warning (`gradleModelVersion.major < 9`) never applies: the issue's own severity.
//!
//! Not a library: greenlight takes the module's kind from the plugins its `build.gradle.kts` applies;
//! a module whose plugins come from a convention plugin (kind unknown) is left out.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PROGUARD_ANDROID_TXT_USAGE: RuleMeta = RuleMeta {
    id: "ProguardAndroidTxtUsage",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROGUARD_ANDROID_TXT_USAGE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `getDefaultProguardFile(…"proguard-android.txt"…)` call, at the call.
const CALL: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !dsl::is_lint_build_script(f.path) || dsl::method_name(f, n) != Some(b"getDefaultProguardFile") {
            return;
        }
        let (named, unnamed) = dsl::arguments(f, n);
        let hit = |s: &[u8]| s.windows(20).any(|w| w == b"proguard-android.txt");
        if unnamed.iter().any(|s| hit(s)) || named.iter().any(|(_, s)| hit(s)) {
            // `context.getLocation(cookie)`: the call, with the receiver written before it
            // (`android.getDefaultProguardFile(…)` starts at `android`).
            let at = match f.tree.parent_of(n) {
                Some(q) if matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) && f.tree.last_child(q) == Some(n) => q,
                _ => n,
            };
            out.fact(CALL, n, f.span(at).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(CALL) {
            if dsl::is_application(p, fact.file) {
                out.report(&PROGUARD_ANDROID_TXT_USAGE, fact, "Avoid `getDefaultProguardFile('proguard-android.txt')`");
            }
        }
    }
}

use super::wrong_gradle_method::dsl;
