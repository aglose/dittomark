//! detekt `OutdatedDocumentation` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/OutdatedDocumentation.kt
//! Default options: {"matchTypeParameters": true, "matchDeclarationsOrder": true, "allowParamOnConstructorProperties": false, "exhaustive": true}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "OutdatedDocumentation",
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
