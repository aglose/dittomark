//! lint's `ByteOrderMarkDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ByteOrderMarkDetector.kt`.
//! Issues:
//! - ByteOrderMark: Byte order mark inside files (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BYTE_ORDER_MARK: RuleMeta = RuleMeta {
    id: "ByteOrderMark",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BYTE_ORDER_MARK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
