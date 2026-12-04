//! lint's `CredentialManagerDependencyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerDependencyDetector.kt`.
//! Issues:
//! - CredentialDependency: credentials-play-services-auth is Required (gradle)
//!
//! Not ported. Reported on the merged manifest's `<application>` of an app module whose resolved
//! dependencies include `androidx.credentials:credentials` but not
//! `androidx.credentials:credentials-play-services-auth` (`project.dependsOn`, transitive
//! dependencies and prebuilt AARs included), with minSdk <= 33 and no Wear OS feature in the merged
//! manifest.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("CredentialDependency", "needs the resolved dependency graph (project.dependsOn, transitive dependencies included) and the merged manifest"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
