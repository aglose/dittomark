//! detekt `ExpressionBodySyntax` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ExpressionBodySyntax.kt
//! Default options: {"includeLineWrapping": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExpressionBodySyntax",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MESSAGE: &str = "Functions with exact one statement, the return statement, can be rewritten with ExpressionBodySyntax.";

pub struct Rule {
    include_line_wrapping: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { include_line_wrapping: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.include_line_wrapping = cfg.bool("includeLineWrapping", false);
    }

    fn kinds(&self) -> &'static [K] {
        // Named and anonymous functions, and a property's getter and setter.
        &[K::Fun, K::PropertyAccessor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // A block body whose only statement is a `return`.
        let Some(block) = body_block(f, n) else { return };
        let mut statements = tree.children(block);
        let Some(stmt) = statements.next() else { return };
        if tree.k(stmt) != K::Return || statements.next().is_some() {
            return;
        }
        // Not if a `return` inside it is the body of a `when` entry or an operand of `?:`: those
        // cannot be lifted out of the block. (detekt's search starts at the statement itself, but
        // the statement's parent is the block, so it never matches.)
        for d in tree.descendants(stmt) {
            if tree.k(d) != K::Return {
                continue;
            }
            match tree.parent_of(d) {
                Some(p) if tree.k(p) == K::WhenEntry => return,
                Some(p) if tree.k(p) == K::Binary && f.op_kind(p) == T::Elvis => return,
                _ => {}
            }
        }
        if !self.include_line_wrapping && is_line_wrapped(f, stmt) {
            return;
        }
        out.node(f, stmt, MESSAGE);
    }
}

/// detekt's `expression.children.any { it.text.contains('\n') }` for a `return`: a line break
/// inside the returned expression (or the label), not one between `return` and it.
///
/// The children are those of the compiler's tree, where a doc comment is an element rather than a
/// leaf: one lying between `return` and the expression is a child too, and wraps the line if it
/// spans two. A plain comment there counts only when it is part of the expression, which it is
/// when the expression is an anonymous function the parser binds it to.
fn is_line_wrapped(f: &KtFile, ret: u32) -> bool {
    let tree = f.tree;
    let comments = &f.lexed.comments;
    let mut prev_end = f.first_tok(ret).end;
    for child in tree.children(ret) {
        let (start, end) = f.span(child);
        if f.src[start as usize..end as usize].contains(&b'\n') {
            return true;
        }
        let lo = comments.partition_point(|c| c.start < prev_end);
        if lo < comments.len() && comments[lo].start < start {
            let bound = super::forbidden_comment::bound_start(f, child);
            for c in comments[lo..].iter().take_while(|c| c.start < start) {
                if (c.kind == CommentKind::KDoc || c.start >= bound) && f.src[c.start as usize..c.end as usize].contains(&b'\n') {
                    return true;
                }
            }
        }
        prev_end = end;
    }
    false
}
