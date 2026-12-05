//! `standard:function-expression-body` (`FunctionExpressionBodyRule`): a function's block body
//! that holds nothing but one `return` with a value, or one `throw`, should be an expression body.
//! Reported at the block's `{`.
//!
//! "Nothing but" is PSI's children of the block: braces and white space aside, a single child.
//! A comment or a `;` in the block (outside the statement) is a child too, so either keeps the
//! block. A `return` block is kept when the block holds more than one `return` keyword anywhere
//! inside it (nested lambdas and functions included), or when the `return` has no value. Nothing
//! runs when `indent_size` is unset (ktlint stops the traversal when its indent config is
//! disabled).

use super::tree_util::own_toks;
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:function-expression-body")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Block]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if tree.parent_of(n).is_none_or(|p| tree.k(p) != K::Fun) {
            return;
        }
        if super::props(out).indent_size() <= 0 {
            return;
        }
        // The block's own tokens: only its braces.
        if own_toks(f, n).any(|t| !matches!(f.tok(t).kind, T::LBrace | T::RBrace)) {
            return;
        }
        let mut kids = tree.children(n);
        let Some(stmt) = kids.next() else { return };
        if kids.next().is_some() {
            return;
        }
        let kind = tree.k(stmt);
        if kind != K::Return && kind != K::Throw {
            return;
        }
        // No comment in the block outside the statement.
        let (ss, se) = f.span(stmt);
        let ts = f.tok(tree.tok_start[n as usize]).end;
        let te = f.tok(tree.tok_end[n as usize] - 1).start;
        if leaves::comments_in(f, ts, te).any(|c| {
            let c = f.lexed.comments[c as usize];
            c.end <= ss || c.start >= se
        }) {
            return;
        }
        if kind == K::Return {
            let (s, e) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
            if (s..e).filter(|&t| f.tok(t).kind == T::Return).count() > 1 {
                return;
            }
            // `return` with nothing after it (a label counts as something).
            if tree.tok_end[stmt as usize] <= tree.tok_start[stmt as usize] + 1 {
                return;
            }
        }
        out.ktlint(f.tok(tree.tok_start[n as usize]).start, "Function body should be replaced with body expression");
    }
}
