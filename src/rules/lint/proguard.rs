//! lint's `ProguardDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardDetector.java`.
//! Issues:
//! - ProguardSplit: Proguard.cfg file contains generic Android rules (gradle)
//! - Proguard: Using obsolete ProGuard configuration (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROGUARD_SPLIT: RuleMeta = RuleMeta {
    id: "ProguardSplit",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PROGUARD: RuleMeta = RuleMeta {
    id: "Proguard",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROGUARD_SPLIT, &PROGUARD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
