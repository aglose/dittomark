//! lint's `RemoteViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RemoteViewDetector.kt`.
//! Issues:
//! - RemoteViewLayout: Unsupported View in RemoteView (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static REMOTE_VIEW_LAYOUT: RuleMeta = RuleMeta {
    id: "RemoteViewLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REMOTE_VIEW_LAYOUT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
