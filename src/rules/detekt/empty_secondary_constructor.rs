//! detekt `EmptySecondaryConstructor` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptySecondaryConstructor.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptySecondaryConstructor",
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
        &[K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `constructor.bodyExpression`: its block, if it has one.
        let Some(block) = f.tree.child(n, K::Block) else { return };
        if !is_empty_block(f, block) {
            return;
        }
        // detekt's `visitSecondaryConstructor` does not call super, so its visitor never descends
        // into a secondary constructor: one nested in another (in a local class or an object
        // literal, in the body or in the delegation call's arguments) is never looked at.
        if f.tree.ancestor(n, &[K::SecondaryConstructor]).is_some() {
            return;
        }
        out.node(f, block, EMPTY_BLOCK);
    }
}
