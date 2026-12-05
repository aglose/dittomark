//! `standard:binary-expression-wrapping` (`BinaryExpressionWrappingRule`): a binary expression on
//! a line longer than `max_line_length` is wrapped: after the `=` of the property or function it
//! is the value of, before it as a value argument, after its operator (before a `?:`), and inside
//! the trailing lambda of a call that is its left operand.
//!
//! "Longer" is measured as ktlint does: the line up to the end of the part in question (its
//! `lineLength`, so a line after one ending in white space measures that white space). An
//! expression inside a `${…}` keeps its operator's line.

use super::line_util as line;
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
        crate::ktlint_meta!("standard:binary-expression-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let max = super::spacing2_util::max_line_length(out);
        if max == i32::MAX {
            return;
        }
        let Some(first) = first_tok(f, n) else { return };
        let (ns, ne) = f.span(n);
        let parent = tree.parent_of(n);
        // After the `=` of a property or function.
        if parent.is_some_and(|p| matches!(tree.k(p), K::Property | K::Fun)) {
            let eq = (tree.tok_start[parent.unwrap() as usize]..first).rev().find(|&t| f.tok(t).kind == T::Eq && is_own(f, parent.unwrap(), t));
            if let Some(eq) = eq {
                if !text(f, f.tok(eq).start, f.tok(first).end).contains(&b'\n') {
                    let ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, ns, ne));
                    if line::length(f, ln) > max {
                        out.ktlint(ns, "Line is exceeding max line length. Break line between assignment and expression");
                    }
                }
            }
        }
        // Before it, as a value argument.
        if parent.is_some_and(|p| tree.k(p) == K::ValueArgument) && !prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f)) && causes_max(f, n, max) {
            out.ktlint(ns, "Line is exceeding max line length. Break line before expression");
        }
        // Inside the trailing lambda of a call that is the left operand.
        if let Some(left) = tree.first_child(n) {
            if tree.k(left) == K::Call && causes_max(f, left, max) {
                if let Some(fl) = tree.child(left, K::LambdaArgument).and_then(|a| tree.child(a, K::Lambda)).and_then(|l| tree.child(l, K::FunctionLiteral)) {
                    if let Some(lb) = super::tree_util::first_own(f, fl, T::LBrace) {
                        out.ktlint(f.tok(lb).start + 1, "Newline expected after '{'");
                    }
                    if let Some(rb) = super::tree_util::last_own(f, fl, T::RBrace) {
                        out.ktlint(f.tok(rb).start, "Newline expected before '}'");
                    }
                }
            }
        }
        // After the operator.
        let Some(right) = tree.children(n).last() else { return };
        if !(causes_max(f, right, max) || part_of_condition_exceeding(f, n, max)) {
            return;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { return };
        let (os, oe) = f.span(op);
        let op_last = tree.tok_end[op as usize] - 1;
        if next_leaf_of_tok(f, op_last).is_some_and(|l| l.is_ws_with_newline(f)) {
            return;
        }
        if tree.ancestor(n, &[K::LongTemplateEntry]).is_some() {
            return;
        }
        let op_first = tree.tok_start[op as usize];
        if f.tok(op_first).kind == T::Elvis {
            // The nearest white space before it.
            let mut cur = prev_leaf_of_tok(f, op_first);
            while let Some(l) = cur {
                if l.is_ws() {
                    break;
                }
                cur = prev_leaf(f, l);
            }
            if !cur.is_some_and(|l| l.is_ws_with_newline(f)) {
                out.ktlint(os, "Line is exceeding max line length. Break line before '?:'");
            }
        } else if let Some(next) = next_leaf_of_tok(f, op_last) {
            out.ktlint(next.start(f), format!("Line is exceeding max line length. Break line after '{}' in binary expression", String::from_utf8_lossy(text(f, os, oe))));
        }
    }
}

/// `causesMaxLineLengthToBeExceeded`: the line up to the node's last leaf is too long.
fn causes_max(f: &KtFile, n: u32, max: i32) -> bool {
    let (s, e) = f.span(n);
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_node(f, s, e)), e);
    line::length(f, ln) > max
}

/// The binary expression is a condition whose line, up to the leaf before the next line break,
/// is too long.
fn part_of_condition_exceeding(f: &KtFile, n: u32, max: i32) -> bool {
    let tree = f.tree;
    let Some(c) = tree.parent_of(n).filter(|&p| tree.k(p) == K::Condition) else { return false };
    let Some(last) = last_tok(f, c) else { return false };
    let mut cur = next_leaf_of_tok(f, last);
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            break;
        }
        cur = next_leaf(f, l);
    }
    let Some(nl) = cur else { return false };
    let Some(before) = prev_leaf(f, nl) else { return false };
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_leaf(f, before)), before.end(f));
    line::length(f, ln) > max
}
