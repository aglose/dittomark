//! lint's `JavaPerformanceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/JavaPerformanceDetector.java`.
//! Issues:
//! - DrawAllocation: Memory allocations within drawing code (kotlin-syntactic)
//! - UseSparseArrays: HashMap can be replaced with SparseArray (kotlin-syntactic)
//! - UseValueOf: Should use valueOf instead of new (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DRAW_ALLOCATION: RuleMeta = RuleMeta {
    id: "DrawAllocation",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_SPARSE_ARRAYS: RuleMeta = RuleMeta {
    id: "UseSparseArrays",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_VALUE_OF: RuleMeta = RuleMeta {
    id: "UseValueOf",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DRAW_ALLOCATION, &USE_SPARSE_ARRAYS, &USE_VALUE_OF];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
