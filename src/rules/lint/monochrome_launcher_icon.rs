//! lint's `MonochromeLauncherIconDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MonochromeLauncherIconDetector.kt`.
//! Issues:
//! - MonochromeLauncherIcon: Monochrome icon is not defined (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MONOCHROME_LAUNCHER_ICON: RuleMeta = RuleMeta {
    id: "MonochromeLauncherIcon",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MONOCHROME_LAUNCHER_ICON];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
