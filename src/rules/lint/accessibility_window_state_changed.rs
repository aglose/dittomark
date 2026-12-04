//! lint's `AccessibilityWindowStateChangedDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AccessibilityWindowStateChangedDetector.kt`.
//! Issues:
//! - AccessibilityWindowStateChangedEvent: Use of accessibility window state change events (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT: RuleMeta = RuleMeta {
    id: "AccessibilityWindowStateChangedEvent",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
