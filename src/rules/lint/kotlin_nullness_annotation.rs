//! lint's `KotlinNullnessAnnotationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/KotlinNullnessAnnotationDetector.kt`.
//! Issues:
//! - KotlinNullnessAnnotation: Kotlin nullability annotation (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static KOTLIN_NULLNESS_ANNOTATION: RuleMeta = RuleMeta {
    id: "KotlinNullnessAnnotation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&KOTLIN_NULLNESS_ANNOTATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
