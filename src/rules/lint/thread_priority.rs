//! lint's `ThreadPriorityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ThreadPriorityDetector.kt`.
//! Issues:
//! - ThreadPriorityConfusion: Thread Priority Integer Confusion (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static THREAD_PRIORITY_CONFUSION: RuleMeta = RuleMeta {
    id: "ThreadPriorityConfusion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&THREAD_PRIORITY_CONFUSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
