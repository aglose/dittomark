//! `standard:expression-operand-wrapping` (`ExpressionOperandWrappingRule`, experimental): in a
//! multiline binary expression with `&&`, `||`, `+`, `-`, `*` or `/`, the right operand starts on
//! a new line after the operator (an end-of-line comment after the operator excepted).
//!
//! "Multiline" is ktlint's: an operand holds white space with a line break, or one of the
//! enclosing binary expressions with such operators (not this one) has a line break among its own
//! white space.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn wrappable(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    tree.k(n) == K::Binary
        && tree.child(n, K::OperationRef).and_then(|o| first_tok(f, o)).is_some_and(|t| matches!(f.tok(t).kind, T::AndAnd | T::OrOr | T::Plus | T::Minus | T::Mul | T::Div))
}

/// White space with a line break between tokens `a` and `b` (comments aside; a doc comment's line
/// breaks are white space in ktlint's tree).
fn gap_ws_newline(f: &KtFile, a: u32, b: u32) -> bool {
    let (gs, ge) = (f.tok(a).end, f.tok(b).start);
    let mut at = gs;
    for c in leaves::comments_in(f, gs, ge) {
        let cm = f.lexed.comments[c as usize];
        if text(f, at, cm.start).contains(&b'\n') || (cm.kind == CommentKind::KDoc && text(f, cm.start, cm.end).contains(&b'\n')) {
            return true;
        }
        at = cm.end;
    }
    text(f, at, ge).contains(&b'\n')
}

/// White space with a line break between the node's first and last leaf.
fn multiline_operand(f: &KtFile, n: u32) -> bool {
    let (Some(s), Some(e)) = (first_tok(f, n), last_tok(f, n)) else { return false };
    (s..e).any(|t| gap_ws_newline(f, t, t + 1))
}

/// White space with a line break among a binary expression's own children.
fn own_ws_newline(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let kids: Vec<u32> = tree.children(n).collect();
    kids.windows(2).any(|w| gap_ws_newline(f, tree.tok_end[w[0] as usize] - 1, tree.tok_start[w[1] as usize]))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:expression-operand-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !wrappable(f, n) {
            return;
        }
        let left = tree.first_child(n);
        let right = tree.children(n).last();
        let mut multiline = left.is_some_and(|l| multiline_operand(f, l)) || right.is_some_and(|r| multiline_operand(f, r));
        if !multiline {
            let mut p = tree.parent_of(n);
            while let Some(q) = p {
                if !wrappable(f, q) {
                    break;
                }
                if own_ws_newline(f, q) {
                    multiline = true;
                    break;
                }
                p = tree.parent_of(q);
            }
        }
        if !multiline {
            return;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { return };
        let op_last = tree.tok_end[op as usize] - 1;
        let next = next_leaf_of_tok(f, op_last);
        if next.is_some_and(|l| l.is_ws_with_newline(f)) {
            return;
        }
        if let Some(l @ Leaf::Ws(..)) = next {
            if matches!(next_leaf(f, l), Some(Leaf::Comment(c)) if f.lexed.comments[c as usize].kind == CommentKind::Line) {
                return;
            }
        }
        let ws_len = match next {
            Some(l @ Leaf::Ws(..)) => l.end(f) - l.start(f),
            _ => 0,
        };
        out.ktlint(f.tok(op_last).end + ws_len, "Newline expected before operand in multiline expression");
    }
}
