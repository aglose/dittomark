//! lint's `StringAuthLeakDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StringAuthLeakDetector.java`.
//! Issues:
//! - AuthLeak: Code might contain an auth leak (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static AUTH_LEAK: RuleMeta = RuleMeta {
    id: "AuthLeak",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&AUTH_LEAK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
