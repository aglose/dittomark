//! lint's `ApiDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ApiDetector.kt`.
//! Issues:
//! - InlinedApi: Using inlined constants on older versions (kotlin-semantic)
//! - ObsoleteSdkInt: Obsolete SDK_INT Version Check (kotlin-syntactic)
//! - NioDesugaring: Unsupported java.nio operations (kotlin-semantic)
//! - NewApi: Calling new methods on older versions (kotlin-semantic)
//! - UnusedAttribute: Attribute unused on older versions (xml-local)
//! - WrongSdkInt: Mismatched SDK_INT or SDK_INT_FULL (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INLINED_API: RuleMeta = RuleMeta {
    id: "InlinedApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static OBSOLETE_SDK_INT: RuleMeta = RuleMeta {
    id: "ObsoleteSdkInt",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NIO_DESUGARING: RuleMeta = RuleMeta {
    id: "NioDesugaring",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static NEW_API: RuleMeta = RuleMeta {
    id: "NewApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "UnusedAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WRONG_SDK_INT: RuleMeta = RuleMeta {
    id: "WrongSdkInt",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INLINED_API, &OBSOLETE_SDK_INT, &NIO_DESUGARING, &NEW_API, &UNUSED_ATTRIBUTE, &WRONG_SDK_INT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
