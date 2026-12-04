//! lint's `WatchFaceForAndroidXDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceForAndroidXDetector.kt`.
//! Issues: none ported. WatchFaceForAndroidX is in `UNPORTED`.
//!
//! The detector reports a `<meta-data>` named `…wearableConfigurationAction` whose value is not
//! `WATCH_FACE_EDITOR` only when the build variant's compile classpath contains
//! `androidx.wear.watchface:watchface` (`findCompileDependency`, transitive dependencies included),
//! and the project is not a Watch Face Format project. On lint's command line there is no build
//! variant and nothing is ever reported; in a Gradle build the answer needs the resolved
//! dependency graph, which dittomark does not have (a module may get the artifact through another,
//! e.g. `watchface-editor`).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "WatchFaceForAndroidX",
    "needs the build variant's resolved compile classpath (findCompileDependency(\"androidx.wear.watchface:watchface\"), transitive dependencies included); without a build variant (lint's command line) it never reports",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
