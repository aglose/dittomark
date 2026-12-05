//! detekt `UseAnyOrNoneInsteadOfFind` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseAnyOrNoneInsteadOfFind.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression and takes
//!
//! - `qualifiedOrThis`: the nearest qualified expression above it, at any distance (through a
//!   lambda, an argument list, anything), or the call itself when there is none;
//! - `binary`: the nearest binary expression above `qualifiedOrThis`, at any distance, kept only
//!   when `qualifiedOrThis` is its left or its right operand.
//!
//! It reports the call when `binary` is, as written, `!=` (message `any`) or `==` (message `none`)
//! with a side whose text is `null`, and the call resolves to `find`, `firstOrNull` or
//! `lastOrNull` of kotlin.collections, kotlin.sequences or kotlin.text (with or without a
//! predicate; the name the call is written with does not matter, and is the one in the message).
//! The finding is the call expression, which starts at its callee.
//!
//! The syntax is looked at first, so that only the calls under such a comparison are asked about.
//! The question for the resolver is which functions the call may mean; the rule reports when every
//! one of them is one of those, and is silent when the call is unresolved or may also mean
//! another function.

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseAnyOrNoneInsteadOfFind",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `getStrictParentOfType`: the nearest ancestor of one of the kinds.
fn ancestor_of(f: &KtFile, n: u32, kinds: &[K]) -> Option<u32> {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        if kinds.contains(&f.tree.k(a)) {
            return Some(a);
        }
        p = f.tree.parent_of(a);
    }
    None
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(callee) = f.tree.first_child(n) else { return };
        let qualified_or_this = ancestor_of(f, n, &[K::DotQualified, K::SafeQualified]).unwrap_or(n);
        let Some(binary) = ancestor_of(f, qualified_or_this, &[K::Binary]) else { return };
        let mut kids = f.tree.children(binary).filter(|&c| f.tree.k(c) != K::OperationRef);
        let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return };
        if l != qualified_or_this && r != qualified_or_this {
            return;
        }
        let replacement = match f.op_kind(binary) {
            T::ExclEq => "any",
            T::EqEq => "none",
            _ => return,
        };
        if f.text(l) != b"null" && f.text(r) != b"null" {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        let ok = |c: &crate::sem::infer::Cand| {
            c.sig.kind == SigKind::Fun
                && !c.sig.member
                && matches!(&*c.sig.owner, "kotlin.collections" | "kotlin.sequences" | "kotlin.text")
                && matches!(&*c.sig.name, "find" | "firstOrNull" | "lastOrNull")
        };
        if cands.is_empty() || !cands.iter().all(ok) {
            return;
        }
        out.node(f, n, format!("Use '{replacement}' instead of '{}'", f.text_str(callee)));
    }
}
