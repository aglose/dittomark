//! lint's `PurposeDeclarationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PurposeDeclarationDetector.kt`.
//! Issues: none ported. InvalidPurposeString and MissingPurpose are in `UNPORTED`.
//!
//! Both issues start from the compile SDK platform's `data/permission-versions.xml`
//! (`IAndroidTarget.PERMISSION_VERSIONS`): which permissions require a `<purpose>` or a
//! `purposeString`, from which target API level, and which purposes are valid at which levels.
//! Without that file the detector's permission table is empty and it reports nothing (as lint
//! 9.6 does with every platform installed here, up to android-37.2, none of which ships it); with
//! it, what it reports is decided by that table, which is SDK data, not the project's source.
//! It also runs only when the main project targets API 38 or later.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "InvalidPurposeString",
        "needs the compile SDK platform's data/permission-versions.xml (which permissions require a purpose string, from which target level), SDK data greenlight does not read",
    ),
    (
        "MissingPurpose",
        "needs the compile SDK platform's data/permission-versions.xml (which permissions require purposes, the valid purposes and their API ranges), SDK data greenlight does not read",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
