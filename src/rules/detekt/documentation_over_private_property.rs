//! detekt `DocumentationOverPrivateProperty` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/DocumentationOverPrivateProperty.kt
//! Default options: {}

use super::outdated_documentation::kdoc;
use super::undocumented_public_class::{modifiers, report_at_name, M_PRIVATE};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DocumentationOverPrivateProperty",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt 2 reads aliases from the configuration, and its default configuration gives this
    // rule none: `@Suppress("CommentOverPrivateProperty")` does not suppress it.
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if modifiers(f, n) & M_PRIVATE == 0 || kdoc::doc_comment(f, n).is_none() {
            return;
        }
        // detekt's `visitProperty` does not call `super`, so nothing inside a property is
        // visited: a private property of an object expression in a property's initializer,
        // accessor or delegate is never reported.
        if f.tree.ancestor(n, &[K::Property]).is_some() {
            return;
        }
        // The message is the rule's description, double space included.
        report_at_name(f, n, out, "Private properties should be named in a self-explanatory manner without the need for a  comment.".to_string());
    }
}
