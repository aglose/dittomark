//! detekt `AbsentOrWrongFileLicense` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/AbsentOrWrongFileLicense.kt
//! Default options: {"licenseTemplateIsRegex": false, "licenseTemplate": ""}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "AbsentOrWrongFileLicense",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }
}
