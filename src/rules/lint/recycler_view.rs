//! lint's `RecyclerViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RecyclerViewDetector.kt`.
//! Issues:
//! - NotifyDataSetChanged: Invalidating All RecyclerView Data (kotlin-semantic)
//! - PendingBindings: Missing Pending Bindings (kotlin-semantic)
//! - RecyclerView: RecyclerView Problems (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NOTIFY_DATA_SET_CHANGED: RuleMeta = RuleMeta {
    id: "NotifyDataSetChanged",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PENDING_BINDINGS: RuleMeta = RuleMeta {
    id: "PendingBindings",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static RECYCLER_VIEW: RuleMeta = RuleMeta {
    id: "RecyclerView",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFY_DATA_SET_CHANGED, &PENDING_BINDINGS, &RECYCLER_VIEW];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
