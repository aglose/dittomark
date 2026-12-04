//! lint's `StateListDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StateListDetector.java`.
//! Issues:
//! - StateListReachable: Unreachable state in a <selector> (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static STATE_LIST_REACHABLE: RuleMeta = RuleMeta {
    id: "StateListReachable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STATE_LIST_REACHABLE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
