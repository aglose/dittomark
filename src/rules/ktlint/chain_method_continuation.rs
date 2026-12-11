//! `standard:chain-method-continuation` (`ChainMethodContinuationRule`, `ktlint_official` only):
//! the `.` and `?.` of a chain of calls go at the start of a line when the chain is wrapped,
//! never at the end of one.
//!
//! A chain is the qualified expressions (and the calls, array accesses, prefix and postfix
//! expressions around them) under one outermost node; ktlint builds it from its first operator.
//! Each operator gets a line break before it when the chain already has one between its first and
//! last operator, when it has `ktlint_chain_method_rule_force_multiline_when_chain_operator_count_greater_or_equal_than`
//! operators (4) and no line break before the first or after the last, when the chain's line is
//! longer than `max_line_length` (up to the `{` of a trailing lambda), or when a comment sits in the
//! operator's expression; but an operator right after a `)`, `]`, `}` or closing quote that starts
//! a line (or ends a multiline string) stays on that line. Package-like names (`a.b.c`) and
//! `Foo::class.java` are left alone. A comment right after an operator, and a line break after
//! one, are reported too.
//!
//! Nothing runs when `indent_size` is unset.

use super::line_util as line;
use super::tree_util::{own_toks, Elem};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

struct Chain {
    root: u32,
    ops: Vec<u32>,
    before_first: bool,
    between: bool,
    after: bool,
}

fn chainable(k: K) -> bool {
    matches!(k, K::ArrayAccess | K::Call | K::DotQualified | K::Postfix | K::Prefix | K::SafeQualified)
}

fn op_of(f: &KtFile, n: u32) -> Option<u32> {
    own_toks(f, n).find(|&t| matches!(f.tok(t).kind, T::Dot | T::SafeAccess))
}

fn node_text_has_nl(f: &KtFile, n: u32) -> bool {
    let (s, e) = f.span(n);
    !is_empty(f, n) && text(f, s, e).contains(&b'\n')
}

/// White space with a line break in the gap between tokens `a` and `b` (comments aside).
fn gap_ws_newline(f: &KtFile, a: u32, b: u32) -> bool {
    let (gs, ge) = (f.tok(a).end, f.tok(b).start);
    let mut at = gs;
    for c in leaves::comments_in(f, gs, ge) {
        let cm = f.lexed.comments[c as usize];
        if text(f, at, cm.start).contains(&b'\n') {
            return true;
        }
        at = cm.end;
    }
    text(f, at, ge).contains(&b'\n')
}

fn to_chained(f: &KtFile, n: u32) -> Option<Chain> {
    let tree = f.tree;
    match tree.k(n) {
        K::DotQualified | K::SafeQualified => {
            let op = op_of(f, n)?;
            let receiver = tree.first_child(n).filter(|&c| tree.tok_end[c as usize] <= op);
            let selector = tree.children(n).find(|&c| tree.tok_start[c as usize] > op);
            let before = receiver.and_then(|r| to_chained(f, r));
            let after = selector.and_then(|s| to_chained(f, s));
            let after_nl = after.as_ref().is_some_and(|c| c.before_first || c.between || c.after)
                || selector.is_some_and(|s| node_text_has_nl(f, s))
                || selector.and_then(|s| first_tok(f, s)).is_some_and(|t| gap_ws_newline(f, op, t));
            let preceded_by_nl = op > 0 && receiver.is_some() && gap_ws_newline(f, op - 1, op);
            let mut ops = Vec::new();
            if let Some(b) = &before {
                ops.extend_from_slice(&b.ops);
            }
            ops.push(op);
            if let Some(a) = &after {
                ops.extend_from_slice(&a.ops);
            }
            let between = before.as_ref().is_some_and(|b| b.between || b.after) || preceded_by_nl;
            let mut c = Chain { root: n, ops, before_first: before.as_ref().is_some_and(|b| b.before_first), between, after: after_nl };
            match c.ops.len() {
                1 => {
                    c.before_first = receiver.is_some_and(|r| node_text_has_nl(f, r)) || preceded_by_nl;
                    c.between = false;
                }
                2 => {
                    if !c.between {
                        let first = c.ops[0];
                        c.between = first > 0 && gap_ws_newline(f, first - 1, first);
                    }
                }
                _ => {}
            }
            Some(c)
        }
        K::Call | K::ArrayAccess | K::Prefix | K::Postfix => {
            let mut found = None;
            for c in tree.children(n) {
                if let Some(ch) = to_chained(f, c) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(ch);
                }
            }
            found
        }
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:chain-method-continuation")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ArrayAccess, K::Call, K::DotQualified, K::Postfix, K::Prefix, K::SafeQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if tree.parent_of(n).is_some_and(|p| chainable(tree.k(p))) {
            return;
        }
        let ec = super::props(out);
        if ec.indent_size() <= 0 {
            return;
        }
        let Some(ce) = to_chained(f, n) else { return };
        if tree.parent_of(ce.root).is_some_and(|p| tree.k(p) == K::LongTemplateEntry) {
            return;
        }
        let key = "ktlint_chain_method_rule_force_multiline_when_chain_operator_count_greater_or_equal_than";
        let force = match ec.props.raw(key) {
            None => 4,
            Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
            Some(v) => match v.parse::<i64>() {
                Ok(x) if x > 0 => x as usize,
                _ => 4,
            },
        };
        let max = super::spacing2_util::max_line_length(out);
        // `fixWhitespaceBeforeChainOperators`.
        let on_string = prev_code_sibling_of_tok(f, ce.ops[0]).is_some_and(|e| matches!(e, Elem::Node(p) if tree.k(p) == K::StringTemplate));
        let wrap_before = if ce.between {
            true
        } else if on_string && !ce.after {
            false
        } else if !ce.before_first && !ce.after {
            ce.ops.len() >= force
        } else {
            false
        };
        let exceeds = exceeds_max_line_length(f, &ce, max);
        let before = out.raw.len();
        for &op in &ce.ops {
            if is_java_class_reference(f, op) || is_reference_expression(f, op) {
                continue;
            }
            if should_stay_after_closing_element(f, op) {
                if prev_leaf_of_tok(f, op).is_some_and(|l| l.is_ws_with_newline(f)) {
                    out.ktlint(f.tok(op).start, format!("Unexpected newline before '{}'", tok_str(f, op)));
                }
            } else if wrap_before || exceeds || preceded_by_comment(f, op) {
                let prev = prev_leaf_of_tok(f, op);
                let report = match prev {
                    Some(Leaf::Comment(_)) => true,
                    Some(Leaf::Ws(..)) => !prev.is_some_and(|l| l.is_ws_with_newline(f)),
                    _ => true,
                };
                if report {
                    out.ktlint(f.tok(op).start, format!("Expected newline before '{}'", tok_str(f, op)));
                }
            }
        }
        for &op in &ce.ops {
            // `disallowCommentBetweenDotAndCallExpression`: the first sibling after the operator
            // that is not white space is a comment.
            let mut next = next_leaf_of_tok(f, op);
            while let Some(l) = next {
                if !l.is_ws() {
                    break;
                }
                next = next_leaf(f, l);
            }
            if let Some(Leaf::Comment(c)) = next {
                out.ktlint(f.lexed.comments[c as usize].start, "No comment expected at this location in method chain");
            }
            // `fixWhiteSpaceAfterChainOperators`.
            if let Some(l) = next_leaf_of_tok(f, op) {
                if l.is_ws_with_newline(f) {
                    out.ktlint(l.start(f) - 1, format!("Unexpected newline after '{}'", tok_str(f, op)));
                }
            }
        }
        // ktlint emits them all while visiting the chain's first operator.
        let first = f.tok(ce.ops[0]);
        for r in &mut out.raw[before..] {
            r.alt = (first.start, first.end);
        }
    }
}

fn tok_str<'a>(f: &KtFile<'a>, t: u32) -> &'a str {
    std::str::from_utf8(f.tok_text(t)).unwrap_or("")
}

fn prev_code_sibling_of_tok(f: &KtFile, op: u32) -> Option<Elem> {
    let tree = f.tree;
    let p = owner(f, op);
    // The child of `p` ending right before the operator, or the token before it if it is `p`'s.
    let c = tree.children(p).filter(|&c| tree.tok_end[c as usize] <= op).last();
    match c {
        Some(c) if tree.tok_end[c as usize] == op => Some(Elem::Node(c)),
        _ => (op > tree.tok_start[p as usize]).then(|| Elem::Tok(op - 1)),
    }
}

fn exceeds_max_line_length(f: &KtFile, ce: &Chain, max: i32) -> bool {
    let tree = f.tree;
    if tree.parent_of(ce.root).is_some_and(|p| tree.k(p) == K::Binary) {
        return false;
    }
    let last = *ce.ops.last().unwrap();
    // The `{` of a trailing lambda of the call after the last operator.
    let lbrace = tree
        .children(owner(f, last))
        .find(|&c| tree.tok_start[c as usize] > last)
        .filter(|&c| tree.k(c) == K::Call)
        .and_then(|c| tree.child(c, K::LambdaArgument))
        .and_then(|a| tree.child(a, K::Lambda))
        .and_then(|l| tree.child(l, K::FunctionLiteral))
        .and_then(|fl| super::tree_util::first_own(f, fl, T::LBrace));
    let (rs, re) = f.span(ce.root);
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, rs, re));
    let stop = match lbrace {
        Some(b) => f.tok(b).start,
        None => re,
    };
    ln = line::take_before(ln, stop);
    line::length(f, ln) > max
}

/// `Foo::class.java`.
fn is_java_class_reference(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    if tree.k(p) != K::DotQualified {
        return false;
    }
    let recv = tree.first_child(p);
    let sel = tree.children(p).find(|&c| tree.tok_start[c as usize] > op);
    recv.is_some_and(|r| tree.k(r) == K::ClassLiteral && tree.tok_end[r as usize] == op)
        && sel.is_some_and(|s| tree.k(s) == K::NameRef && f.text(s) == b"java")
}

/// The operator of a qualified name: `a.b`, `a.b.c` (references only).
fn is_reference_expression(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    if tree.k(p) != K::DotQualified {
        return false;
    }
    // In ktlint's tree a plain `this` or `super` ends in a reference expression of its own.
    let rhs_ref = |n: u32| match tree.k(n) {
        K::This | K::Super => tree.first_child(n).is_none(),
        _ => tree.children(n).last().is_some_and(|c| tree.k(c) == K::NameRef),
    };
    let Some(first) = tree.first_child(p) else { return false };
    (tree.k(first) == K::NameRef || rhs_ref(first)) && rhs_ref(p)
}

fn should_stay_after_closing_element(f: &KtFile, op: u32) -> bool {
    // The leaf before, white space aside (a comment counts).
    let mut prev = prev_leaf_of_tok(f, op);
    while let Some(l) = prev {
        if !l.is_ws() {
            break;
        }
        prev = prev_leaf(f, l);
    }
    let Some(Leaf::Tok(t)) = prev else { return false };
    let k = f.tok(t).kind;
    if !matches!(k, T::CloseQuote | T::RBrace | T::RBracket | T::RPar) {
        return false;
    }
    if prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
        return true;
    }
    // A closing quote of a string with a line break of its own.
    k == T::CloseQuote && {
        let s = owner(f, t);
        f.tree.k(s) == K::StringTemplate && own_and_children_have_newline_entry(f, s)
    }
}

/// Whether a string template has a child whose text is a line break alone.
fn own_and_children_have_newline_entry(f: &KtFile, s: u32) -> bool {
    let tree = f.tree;
    tree.children(s).any(|c| f.text(c) == b"\n")
}

/// A comment among the operator's expression's own children.
fn preceded_by_comment(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    // The gaps between the expression's children and own tokens.
    let (s, e) = (tree.tok_start[p as usize], tree.tok_end[p as usize]);
    let mut t = s;
    while t + 1 < e {
        // Skip the insides of children.
        let c = tree.children(p).find(|&c| tree.tok_start[c as usize] <= t && t < tree.tok_end[c as usize]);
        let next = match c {
            Some(c) => tree.tok_end[c as usize] - 1,
            None => t,
        };
        if next + 1 >= e {
            break;
        }
        if leaves::comments_in(f, f.tok(next).end, f.tok(next + 1).start).next().is_some() {
            return true;
        }
        t = next + 1;
    }
    false
}
