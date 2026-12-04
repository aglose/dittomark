//! lint's `WearableConfigurationActionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearableConfigurationActionDetector.kt`.
//! Issues: none ported. WearableActionDuplicate and WearableConfigurationAction are in `UNPORTED`.
//!
//! The detector works in `checkMergedProject` on the main project's merged manifest, and only when
//! the build variant's compile classpath contains `androidx.wear.watchface:watchface`
//! (`findCompileDependency`, transitive dependencies included) and the project is not a Watch Face
//! Format project. On lint's command line there is no build variant and nothing is ever
//! reported; in a Gradle build the answer needs the resolved dependency graph and the merged
//! manifest (libraries' manifests included), which dittomark does not have.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "WearableActionDuplicate",
        "needs the build variant's resolved compile classpath (findCompileDependency(\"androidx.wear.watchface:watchface\"), transitive dependencies included) and the merged manifest; without a build variant (lint's command line) it never reports",
    ),
    (
        "WearableConfigurationAction",
        "needs the build variant's resolved compile classpath (findCompileDependency(\"androidx.wear.watchface:watchface\"), transitive dependencies included) and the merged manifest; without a build variant (lint's command line) it never reports",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
