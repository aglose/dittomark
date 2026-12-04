//! detekt `SafeCast` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/SafeCast.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SafeCast",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// detekt's `singleExpression()`: a branch itself, or the only child of a block branch. PSI's
/// `children` counts a doc comment lying loose in the block as a child (plain comments are
/// leaves and do not count), so `{ /** … */ x }` has two children and no single expression.
fn single_expression(f: &KtFile, branch: u32) -> Option<u32> {
    let tree = f.tree;
    if tree.k(branch) != K::Block {
        return Some(branch);
    }
    let mut kids = tree.children(branch);
    let only = kids.next()?;
    if kids.next().is_some() {
        return None;
    }
    let (block_start, block_end) = f.span(branch);
    let (start, end) = f.span(only);
    let comments = &f.lexed.comments;
    let from = comments.partition_point(|c| c.start < block_start);
    let loose_doc = comments[from..]
        .iter()
        .take_while(|c| c.start < block_end)
        .any(|c| c.kind == CommentKind::KDoc && (c.start < start || c.start >= end));
    if loose_doc {
        None
    } else {
        Some(only)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The condition is `name is Type` or `name !is Type`, not parenthesized.
        let Some(condition) = tree.child(n, K::Condition).and_then(|c| tree.first_child(c)) else { return };
        if tree.k(condition) != K::IsExpr {
            return;
        }
        let Some(lhs) = tree.first_child(condition).filter(|&l| tree.k(l) == K::NameRef) else { return };
        let then = tree.child(n, K::Then).and_then(|c| tree.first_child(c));
        let els = tree.child(n, K::Else).and_then(|c| tree.first_child(c));
        // `if (x is T) x else null`, or negated with the branches the other way round.
        let (same, null) = if f.op_kind(condition) == T::NotIs { (els, then) } else { (then, els) };
        let (Some(same), Some(null)) = (same, null) else { return };
        let is_null = single_expression(f, null).map_or(false, |e| tree.k(e) == K::Null);
        if !is_null || single_expression(f, same).map_or(true, |e| f.text(e) != f.text(lhs)) {
            return;
        }
        // detekt's `visitIfExpression` does not call `super`, so the visitor never descends into
        // an `if`: one nested anywhere inside another `if` (an `else if`, a branch, a lambda in a
        // branch) is never looked at.
        if tree.ancestor(n, &[K::If]).is_some() {
            return;
        }
        out.node(f, n, "This cast should be replaced with a safe cast: as?");
    }
}
