//! lint's `AnnotationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AnnotationDetector.kt`.
//! Issues:
//! - SupportAnnotationUsage: Incorrect support annotation usage (kotlin-syntactic)
//! - ShiftFlags: Dangerous Flag Constant Declaration (kotlin-syntactic)
//! - LocalSuppress: @SuppressLint on invalid element (kotlin-syntactic)
//! - SwitchIntDef: Missing @IntDef in Switch (kotlin-semantic)
//! - UniqueConstants: Overlapping Enumeration Constants (kotlin-syntactic)
//! - UseRequiresApi: Use @RequiresApi instead of @TargetApi (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SUPPORT_ANNOTATION_USAGE: RuleMeta = RuleMeta {
    id: "SupportAnnotationUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SHIFT_FLAGS: RuleMeta = RuleMeta {
    id: "ShiftFlags",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCAL_SUPPRESS: RuleMeta = RuleMeta {
    id: "LocalSuppress",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SWITCH_INT_DEF: RuleMeta = RuleMeta {
    id: "SwitchIntDef",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNIQUE_CONSTANTS: RuleMeta = RuleMeta {
    id: "UniqueConstants",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_REQUIRES_API: RuleMeta = RuleMeta {
    id: "UseRequiresApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SUPPORT_ANNOTATION_USAGE, &SHIFT_FLAGS, &LOCAL_SUPPRESS, &SWITCH_INT_DEF, &UNIQUE_CONSTANTS, &USE_REQUIRES_API];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
