//! detekt `UndocumentedPublicClass` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/UndocumentedPublicClass.kt
//! Default options: {"searchInNestedClass": true, "searchInInnerClass": true, "searchInInnerObject": true, "searchInInnerInterface": true, "searchInProtectedClass": false, "ignoreDefaultCompanionObject": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "UndocumentedPublicClass",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }
}
