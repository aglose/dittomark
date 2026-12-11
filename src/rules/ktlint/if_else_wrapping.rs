//! `standard:if-else-wrapping` (`IfElseWrappingRule`, `ktlint_official` only): an `if` on one
//! line has no blocks; an `if` over several lines (or one nested in another's branch) starts each
//! branch on a new line; and no comment sits between `)` and the `then` branch, the `then` branch
//! and `else`, or `else` and its branch.
//!
//! "The `if`" is the outermost of a chain of `if`s nested in branches. A branch that is a block is
//! checked at the first element of the block after its `{` (comments, and the white space before a
//! comment on the same line, aside): white space without a line break, a statement or the `}` is
//! reported. `else if` and `else {` are left alone.

use super::tree_util::{child_of, Elem};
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
        crate::ktlint_meta!("standard:if-else-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let mut outer = n;
        let mut p = tree.parent_of(n);
        while let Some(q) = p {
            if !matches!(tree.k(q), K::If | K::Then | K::Else) {
                break;
            }
            outer = q;
            p = tree.parent_of(q);
        }
        let (os, oe) = f.span(outer);
        let multiline = text(f, os, oe).contains(&b'\n');
        let first_child_is_if = |k: K| {
            tree.child(outer, k).and_then(|b| tree.first_child(b).filter(|&c| tree.tok_start[c as usize] == tree.tok_start[b as usize])).is_some_and(|c| tree.k(c) == K::If)
        };
        let nested = first_child_is_if(K::Then) || first_child_is_if(K::Else);
        if let Some(t) = tree.child(n, K::Then) {
            visit_element(f, Elem::Node(t), multiline, nested, out);
        }
        if let Some(e) = super::tree_util::first_own(f, n, T::Else) {
            visit_element(f, Elem::Tok(e), multiline, nested, out);
        }
        if let Some(e) = tree.child(n, K::Else) {
            visit_element(f, Elem::Node(e), multiline, nested, out);
        }
        comments(f, n, out);
    }
}

fn start_of(f: &KtFile, e: Elem) -> u32 {
    match e {
        Elem::Node(n) => f.span(n).0,
        Elem::Tok(t) => f.tok(t).start,
    }
}

fn first_tok_of(f: &KtFile, e: Elem) -> Option<u32> {
    match e {
        Elem::Node(n) => first_tok(f, n),
        Elem::Tok(t) => Some(t),
    }
}

fn visit_element(f: &KtFile, x: Elem, multiline: bool, nested: bool, out: &mut Sink) {
    let tree = f.tree;
    if !multiline {
        if let Elem::Node(n) = x {
            if tree.child(n, K::Block).is_some_and(|b| tree.tok_start[b as usize] == tree.tok_start[n as usize]) {
                let name = if tree.k(n) == K::Then { "THEN" } else { "ELSE" };
                out.ktlint(start_of(f, x), format!("A single line if-statement should be kept simple. The '{name}' may not be wrapped in a block."));
            }
        }
    }
    if multiline || nested {
        visit_branch(f, x, multiline, out);
    }
}

fn visit_branch(f: &KtFile, x: Elem, multiline: bool, out: &mut Sink) {
    let tree = f.tree;
    let Some(first) = first_tok_of(f, x) else { return };
    // The next code leaf: for a node its first, for the `else` keyword the one after it.
    let next_code = match x {
        Elem::Node(_) => Some(first),
        Elem::Tok(t) => Some(t + 1),
    };
    let next_kind = next_code.map(|t| f.tok(t).kind);
    let is_else = matches!(x, Elem::Tok(_)) || matches!(x, Elem::Node(n) if tree.k(n) == K::Else);
    if multiline {
        if is_else && next_kind == Some(T::If) {
            return;
        }
        if matches!(x, Elem::Tok(_)) && next_kind == Some(T::LBrace) {
            return;
        }
    } else if matches!(x, Elem::Node(n) if tree.k(n) == K::Else) && next_kind == Some(T::If) {
        return;
    }
    // The first element of the branch's block to be indented.
    let block = match x {
        Elem::Node(n) => tree.child(n, K::Block).filter(|&b| tree.tok_start[b as usize] == tree.tok_start[n as usize]),
        Elem::Tok(_) => None,
    };
    if let Some(b) = block {
        let lbrace = tree.tok_start[b as usize];
        let mut cur = next_leaf_of_tok(f, lbrace);
        while let Some(l) = cur {
            match l {
                Leaf::Comment(_) => {}
                Leaf::Ws(..) => {
                    let before_comment = !l.text(f).contains(&b'\n') && next_leaf(f, l).is_some_and(|n| n.is_comment());
                    if !before_comment {
                        if !l.text(f).contains(&b'\n') {
                            out.ktlint(l.start(f), "Expected a newline");
                        }
                        return;
                    }
                }
                Leaf::Tok(t) => {
                    let s = match child_of(f, b, t) {
                        Elem::Node(c) => crate::rules::psi::psi_start(f, c),
                        Elem::Tok(t) => f.tok(t).start,
                    };
                    out.ktlint(s, "Expected a newline");
                    return;
                }
            }
            cur = next_leaf(f, l);
        }
        return;
    }
    if !prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f)) {
        out.ktlint(start_of(f, x), "Expected a newline");
    }
}

/// A comment among the `if`'s own children between `)` and the `then` branch, the `then` branch
/// and `else`, or `else` and the `else` branch.
fn comments(f: &KtFile, n: u32, out: &mut Sink) {
    let tree = f.tree;
    let (s, e) = f.span(n);
    for c in leaves::comments_in(f, s, e) {
        if super::comment_util::comment_parent_bound(f, c) != n {
            continue;
        }
        let cm = f.lexed.comments[c as usize];
        let next = f.lexed.toks.partition_point(|t| t.start < cm.end) as u32;
        if next == 0 || next >= tok_count(f) {
            continue;
        }
        let prev = next - 1;
        let pe = child_of(f, n, prev);
        let ne = child_of(f, n, next);
        let is_tok = |e: Elem, k: T| matches!(e, Elem::Tok(t) if f.tok(t).kind == k);
        let is_node = |e: Elem, k: K| matches!(e, Elem::Node(x) if tree.k(x) == k);
        if (is_tok(pe, T::RPar) && is_node(ne, K::Then)) || (is_node(pe, K::Then) && is_tok(ne, T::Else)) || (is_tok(pe, T::Else) && is_node(ne, K::Else)) {
            out.ktlint(cm.start, "No comment expected at this location");
            // ktlint emits it while visiting the comment.
            out.visiting_leaf(cm.start, cm.end);
        }
    }
}
