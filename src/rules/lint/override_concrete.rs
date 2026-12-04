//! lint's `OverrideConcreteDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/OverrideConcreteDetector.java`.
//! Issues:
//! - OverrideAbstract: Not overriding abstract methods on older platforms (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static OVERRIDE_ABSTRACT: RuleMeta = RuleMeta {
    id: "OverrideAbstract",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&OVERRIDE_ABSTRACT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
