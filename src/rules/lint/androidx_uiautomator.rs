//! Androidx test uiautomator lint (UiAutomatorIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `test/uiautomator/uiautomator-lint` (`AccessibilityNodeInfoGetTextDetector`),
//! as shipped in uiautomator 2.4.1's `lint.jar`.
//! Issues: none ported. DontUseAccessibilityNodeInfoGetText is in `UNPORTED`.
//!
//! The detector looks inside the trailing lambda of every `onView`, `onViews` or `onViewOrNull`
//! call for a `text` property read whose receiver, explicit or the lambda's implicit `this`, has
//! the type `AccessibilityNodeInfo`. Both depend on resolved types (the receiver type a library
//! function gives its lambda, the type of any expression), which dittomark does not have.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "DontUseAccessibilityNodeInfoGetText",
    "needs the type of the onView/onViews/onViewOrNull lambda's implicit receiver and of arbitrary expressions (AccessibilityNodeInfo)",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
