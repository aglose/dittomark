//! lint's `ReadParcelableDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ReadParcelableDetector.java`.
//! Issues:
//! - ParcelClassLoader: Default Parcel Class Loader (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PARCEL_CLASS_LOADER: RuleMeta = RuleMeta {
    id: "ParcelClassLoader",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PARCEL_CLASS_LOADER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
