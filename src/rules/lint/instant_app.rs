//! lint's `InstantAppDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InstantAppDetector.kt`.
//! Issues:
//! - InstantAppCall: Instant App call (removed from lint 8.9.0; kept in `UNPORTED`)
//!
//! Not ported. Earlier lint versions checked calls of
//! `com.google.android.gms.instantapps.InstantApps.showInstallPrompt` unless the method was
//! `@Deprecated` in `play-services-instantapps` on the classpath. In Android lint 8.9.0
//! (`tools.lint-checks.jar`), `InstantAppCall` is absent (`lint --show InstantAppCall` fails
//! as an unknown issue; `InstantAppDetector` only defines `InstantApps`) and `play-services-instantapps`
//! is not in the SDK/CI classpath.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "InstantAppCall",
    "absent from Android lint 8.9.0 (removed from tools.lint-checks.jar; lint --show InstantAppCall fails as an unknown issue) and requires play-services-instantapps on classpath",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
