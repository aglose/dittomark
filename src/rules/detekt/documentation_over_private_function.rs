//! detekt `DocumentationOverPrivateFunction` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/DocumentationOverPrivateFunction.kt
//! Default options: {}

use super::outdated_documentation::kdoc;
use super::undocumented_public_class::{modifiers, report_at_name, safe_name, M_PRIVATE};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DocumentationOverPrivateFunction",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt 2 reads aliases from the configuration, and its default configuration gives this
    // rule none: `@Suppress("CommentOverPrivateFunction")` does not suppress it.
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if modifiers(f, n) & M_PRIVATE == 0 || kdoc::doc_comment(f, n).is_none() {
            return;
        }
        // detekt's `visitNamedFunction` does not call `super`, so nothing inside a function is
        // visited: a private function of a local class or object expression in a function's
        // body is never reported.
        if f.tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        report_at_name(
            f,
            n,
            out,
            format!("The function {} has a comment. Prefer renaming the function giving it a more self-explanatory name.", safe_name(f, n)),
        );
    }
}
