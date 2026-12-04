//! lint's `BinderGetCallingInMainThreadDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BinderGetCallingInMainThreadDetector.kt`.
//! Issues:
//! - BinderGetCallingInMainThread: Incorrect usage of getCallingUid() or getCallingPid() (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BINDER_GET_CALLING_IN_MAIN_THREAD: RuleMeta = RuleMeta {
    id: "BinderGetCallingInMainThread",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BINDER_GET_CALLING_IN_MAIN_THREAD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
