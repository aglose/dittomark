//! lint's `InstantAppDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InstantAppDetector.kt`.
//! Issues:
//! - InstantAppCall: Instant App call (kotlin-syntactic)
//!
//! Not ported. lint reports a call of `com.google.android.gms.instantapps.InstantApps
//! .showInstallPrompt` unless the method is annotated `@Deprecated` in the version of
//! `play-services-instantapps` on the classpath (the detector expects later versions to deprecate
//! it, and stays silent then): that depends on the resolved library, not on the source. The call
//! must also resolve to that library's class.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("InstantAppCall", "depends on whether the play-services-instantapps version on the classpath marks showInstallPrompt @Deprecated (lint is silent then); needs the classpath"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
