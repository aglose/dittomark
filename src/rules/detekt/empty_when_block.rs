//! detekt `EmptyWhenBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyWhenBlock.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyWhenBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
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

    fn kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `expression.entries.isEmpty()`; the subject, if any, is the only other child.
        if f.tree.child(n, K::WhenEntry).is_some() {
            return;
        }
        // Kotlin's parser opens an entry for whatever stands between the braces, a stray `;`
        // included (`when { ; }` is not valid, and has one entry, made of errors): the `when` has
        // no entries only if its `{` is directly followed by its `}`. Comments are not entries.
        if let Some(open) = f.own_token(n, T::LBrace) {
            if f.tok(open + 1).kind != T::RBrace {
                return;
            }
        }
        out.node(f, n, "This when block is empty.");
    }
}
