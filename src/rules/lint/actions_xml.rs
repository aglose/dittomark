//! lint's `ActionsXmlDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ActionsXmlDetector.kt`.
//! Issues:
//! - ValidActionsXml: Invalid Action Descriptor (xml-local, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static VALID_ACTIONS_XML: RuleMeta = RuleMeta {
    id: "ValidActionsXml",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VALID_ACTIONS_XML];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
