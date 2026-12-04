//! lint's `PurposeDeclarationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PurposeDeclarationDetector.kt`.
//! Issues:
//! - InvalidPurposeString: Invalid purpose string for permission (xml-cross)
//! - MissingPurpose: Missing purpose for permission (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_PURPOSE_STRING: RuleMeta = RuleMeta {
    id: "InvalidPurposeString",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_PURPOSE: RuleMeta = RuleMeta {
    id: "MissingPurpose",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_PURPOSE_STRING, &MISSING_PURPOSE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
