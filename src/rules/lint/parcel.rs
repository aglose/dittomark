//! lint's `ParcelDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ParcelDetector.java`.
//! Issues:
//! - ParcelCreator: Missing Parcelable CREATOR field (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PARCEL_CREATOR: RuleMeta = RuleMeta {
    id: "ParcelCreator",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PARCEL_CREATOR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
