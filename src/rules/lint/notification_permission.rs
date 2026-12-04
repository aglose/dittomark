//! lint's `NotificationPermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NotificationPermissionDetector.kt`.
//! Issues: none ported. NotificationPermission is in `UNPORTED`.
//!
//! The detector reports a `notify(…)` call only when it resolves to a member of
//! `android.app.NotificationManager` or `androidx.core.app.NotificationManagerCompat` (the
//! receiver's type, usually a property or a `getSystemService` result), is not guarded by an
//! `areNotificationsEnabled()` check (resolved, also through fields' initializers), and the main
//! project targets 33 or more, is not a library and its merged manifest (library manifests
//! included) lacks `POST_NOTIFICATIONS`. It also reports, at the manifest, `notify` calls it finds
//! in the bytecode of library dependencies (a `ClassScanner` over `JAVA_LIBRARIES`). None of the
//! three can be decided from the project's sources.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "NotificationPermission",
    "needs the resolved owner of `notify` (NotificationManager or NotificationManagerCompat) and of `areNotificationsEnabled`, the merged manifest with library manifests (POST_NOTIFICATIONS), and library bytecode (calls from dependencies are reported too)",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
