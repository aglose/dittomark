//! detekt `DeprecatedBlockTag` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/DeprecatedBlockTag.kt
//! Default options: {}

use super::end_of_sentence_format::DECLARATIONS;
use super::forbidden_comment::bound_start;
use super::outdated_documentation::kdoc;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DeprecatedBlockTag",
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

    // `visitDeclaration`: every declaration, parameters and accessors included.
    fn kinds(&self) -> &'static [K] {
        DECLARATIONS
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(doc) = kdoc::doc_comment(f, n) else { return };
        // One finding per `@deprecated` tag, in whichever section.
        let tags = kdoc::count_tags_named(f, doc, b"deprecated");
        if tags == 0 {
            return;
        }
        // `Entity.from(dcl)`: where the declaration starts in the compiler's tree, at the comments
        // its parser binds to it (only a doc comment, for a parameter or a local variable).
        let at = bound_start(f, n);
        for _ in 0..tags {
            out.at(n, at, "@deprecated tag block does not properly report deprecation in Kotlin, use @Deprecated annotation instead");
        }
    }
}
