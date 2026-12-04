//! lint's `BidirectionalTextDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BidirectionalTextDetector.kt`.
//! Issues:
//! - BidiSpoofing: Bidirectional text spoofing (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BIDI_SPOOFING: RuleMeta = RuleMeta {
    id: "BidiSpoofing",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BIDI_SPOOFING];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
