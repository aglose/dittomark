//! lint's `UnsafeNativeCodeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeNativeCodeDetector.java`.
//! Issues:
//! - UnsafeDynamicallyLoadedCode: load used to dynamically load code (kotlin-syntactic)
//! - UnsafeNativeCodeLocation: Native code outside library directory (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNSAFE_DYNAMICALLY_LOADED_CODE: RuleMeta = RuleMeta {
    id: "UnsafeDynamicallyLoadedCode",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSAFE_NATIVE_CODE_LOCATION: RuleMeta = RuleMeta {
    id: "UnsafeNativeCodeLocation",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_DYNAMICALLY_LOADED_CODE, &UNSAFE_NATIVE_CODE_LOCATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
