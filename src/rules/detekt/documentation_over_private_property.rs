//! detekt `DocumentationOverPrivateProperty` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/DocumentationOverPrivateProperty.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "DocumentationOverPrivateProperty",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["CommentOverPrivateProperty"],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }
}
