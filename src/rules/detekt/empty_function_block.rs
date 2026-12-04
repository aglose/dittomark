//! detekt `EmptyFunctionBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyFunctionBlock.kt
//! Default options: {"ignoreOverridden": false}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyFunctionBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_overridden: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_overridden: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_overridden = cfg.bool("ignoreOverridden", false);
    }

    fn kinds(&self) -> &'static [K] {
        // `KtNamedFunction`: named functions and anonymous `fun () {}` expressions alike.
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `bodyExpression` when it is a block; `fun f() = {}` has a lambda for a body, not a block.
        let Some(block) = body_block(f, n) else { return };
        // detekt checks an overriding function with `checkBlockExpr(skipIfCommented = true)` and
        // any other with `false`; the two come to the same thing, so the only thing `override`
        // changes is whether `ignoreOverridden` applies.
        if !is_empty_block(f, block) {
            return;
        }
        if f.has_modifier(n, Soft::Open) || (self.ignore_overridden && is_override(f, n)) {
            return;
        }
        // `isDefaultFunction`: `getParentOfType<KtClass>(strict = true)?.isInterface()`. The
        // nearest enclosing `KtClass` is a class, an interface or an enum entry, at any distance
        // and never an object: a function of a companion object, of an object literal or of a
        // local function inside an interface counts as that interface's default function.
        if tree.ancestor(n, &[K::Class, K::EnumEntry]).map_or(false, |c| tree.k(c) == K::Class && is_interface(f, c)) {
            return;
        }
        out.node(f, block, EMPTY_BLOCK);
    }
}
