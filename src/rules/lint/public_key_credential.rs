//! lint's `PublicKeyCredentialDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PublicKeyCredentialDetector.kt`.
//! Issues: none ported. PublicKeyCredential is in `UNPORTED`.
//!
//! The detector reports constructor calls of `androidx.credentials.CreatePublicKeyCredentialRequest`
//! only in a project that depends (directly or transitively) on
//! `androidx.credentials:credentials-play-services-auth` (`project.dependsOn`, from the build's
//! resolved dependency graph), below `minSdkVersion` 28, and when lint's `VersionChecks` do not
//! find the call inside an `SDK_INT >= 28` conditional or after an early exit
//! (`isWithinVersionCheckConditional`, `isPrecededByVersionCheckExit`, which evaluate API
//! constants and `@ChecksSdkIntAtLeast` methods resolved across files and libraries). dittomark has
//! no dependency graph and no `VersionChecks`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "PublicKeyCredential",
    "needs the project's resolved dependency graph (does it depend on androidx.credentials:credentials-play-services-auth) and lint's VersionChecks (SDK_INT conditions, early exits, @ChecksSdkIntAtLeast methods resolved across files and libraries)",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
