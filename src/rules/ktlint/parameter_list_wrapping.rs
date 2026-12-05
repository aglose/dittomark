//! `standard:parameter-list-wrapping` (`ParameterListWrappingRule`): the parameters of a list
//! that spans lines (or whose line is longer than `max_line_length`) go one per line, with the
//! `)` on a line of its own and no line break before the `(`; and a nullable function type that
//! does not fit on its line is wrapped inside its parentheses.
//!
//! A lambda's parameters are left alone outside `ktlint_official`; in it, an annotated parameter
//! forces the wrapping, and a trailing lambda starting on the line of its call's `)` is left
//! alone. A list preceded by two comments (or a doc comment) is reported as such. ktlint measures
//! the line of a list from the line break before it to the one after its first line break, so a
//! list after a blank line never counts as too long. Nothing runs when `indent_size` is unset.

use super::line_util as line;
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:parameter-list-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::NullableType, K::ValueParameterList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let ec = super::props(out);
        if ec.indent_size() <= 0 {
            return;
        }
        let max = super::spacing2_util::max_line_length(out);
        let official = ec.code_style() == super::CodeStyle::KtlintOfficial;
        if f.tree.k(n) == K::NullableType {
            nullable_type(f, n, max, out);
        } else {
            parameter_list(f, n, max, official, out);
        }
    }
}

/// The length of the leaves before byte `start` back to white space with a line break (what
/// follows its last line break included): `column - 1`.
fn column0(f: &KtFile, start: u32) -> i32 {
    let mut n = 0;
    let mut cur = line::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        let t = l.text(f);
        if l.is_ws_with_newline(f) {
            let i = t.iter().rposition(|&b| b == b'\n').unwrap_or(0);
            n += (t.len() - 1 - i) as i32;
            break;
        }
        n += super::spacing2_util::u16_len(t) as i32;
        cur = prev_leaf(f, l);
    }
    n
}

fn nullable_type(f: &KtFile, n: u32, max: i32, out: &mut Sink) {
    let tree = f.tree;
    let (s, e) = f.span(n);
    if column0(f, s) + super::spacing2_util::u16_len(text(f, s, e)) as i32 <= max {
        return;
    }
    let Some(ft) = tree.child(n, K::FunctionType) else { return };
    let Some(vpl) = tree.child(ft, K::ValueParameterList) else { return };
    if tree.child(vpl, K::ValueParameter).is_none() {
        return;
    }
    if let Some(lpar) = super::tree_util::first_own(f, n, T::LPar) {
        if !next_leaf_of_tok(f, lpar).is_some_and(|l| l.is_ws_with_newline(f)) {
            out.ktlint(f.tok(lpar).start + 1, "Expected new line before function type as it does not fit on a single line");
        }
    }
    if let Some(rpar) = super::tree_util::first_own(f, n, T::RPar) {
        if !prev_leaf_of_tok(f, rpar).is_some_and(|l| l.is_ws_with_newline(f)) {
            out.ktlint(f.tok(rpar).start, "Expected new line after function type as it does not fit on a single line");
        }
    }
}

/// The start of the list in ktlint's tree: an empty list sits right before the `->`.
fn list_start(f: &KtFile, vpl: u32) -> u32 {
    if is_empty(f, vpl) {
        let p = f.tree.parent_of(vpl).unwrap_or(0);
        return super::tree_util::first_own(f, p, T::Arrow).map_or(0, |a| f.tok(a).start);
    }
    f.span(vpl).0
}

fn parameter_list(f: &KtFile, vpl: u32, max: i32, official: bool, out: &mut Sink) {
    let tree = f.tree;
    let start = list_start(f, vpl);
    // Preceded by a comment: the first leaf before that is not white space is a doc comment, or a
    // comment right after another comment.
    let mut prev = line::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = prev {
        if !l.is_ws() {
            break;
        }
        prev = prev_leaf(f, l);
    }
    if let Some(Leaf::Comment(c)) = prev {
        let kdoc = f.lexed.comments[c as usize].kind == CommentKind::KDoc;
        if kdoc || prev_leaf(f, Leaf::Comment(c)).is_some_and(|l| l.is_comment()) {
            out.ktlint(start, "Parameter list should not be preceded by a comment");
            return;
        }
    }
    if !need_to_wrap(f, vpl, max, official) {
        return;
    }
    let parent = tree.parent_of(vpl);
    for t in super::tree_util::own_toks(f, vpl) {
        match f.tok(t).kind {
            T::LPar => {
                let in_function_type = parent.is_some_and(|p| tree.k(p) == K::FunctionType);
                if !in_function_type && prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
                    out.ktlint(f.tok(t).start, "Unnecessary newline before \"(\"");
                }
            }
            T::RPar => {
                if !prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
                    out.ktlint(f.tok(t).start, "Missing newline before \")\"");
                }
            }
            _ => {}
        }
    }
    for p in tree.children(vpl) {
        if tree.k(p) != K::ValueParameter {
            continue;
        }
        let ps = psi_start(f, p);
        let before = line::leaf_at(f, ps).and_then(|l| prev_leaf(f, l));
        if !before.is_some_and(|l| l.is_ws_with_newline(f)) {
            out.ktlint(ps, "Parameter should start on a newline");
        }
    }
}

fn need_to_wrap(f: &KtFile, vpl: u32, max: i32, official: bool) -> bool {
    let tree = f.tree;
    // `()` with nothing between.
    if let (Some(s), Some(e)) = (first_tok(f, vpl), last_tok(f, vpl)) {
        if f.tok(s).kind == T::LPar && e == s + 1 && f.tok(e).kind == T::RPar && f.tok(s).end == f.tok(e).start {
            return false;
        }
    }
    let in_lambda = tree.parent_of(vpl).is_some_and(|p| tree.k(p) == K::FunctionLiteral);
    if !official && in_lambda {
        return false;
    }
    if official && tree.children(vpl).any(|p| tree.k(p) == K::ValueParameter && annotated(f, p)) {
        return true;
    }
    if official && in_lambda && lambda_on_line_of_call_rpar(f, vpl) {
        return false;
    }
    let (s, e) = f.span(vpl);
    if !is_empty(f, vpl) && text(f, s, e).contains(&b'\n') {
        return true;
    }
    on_line_exceeding_max(f, vpl, max)
}

fn annotated(f: &KtFile, p: u32) -> bool {
    let tree = f.tree;
    tree.child(p, K::ModifierList).is_some_and(|m| tree.children(m).any(|c| tree.k(c) == K::AnnotationEntry))
}

/// A trailing lambda whose parameters start on the line of the `)` of its call's arguments.
fn lambda_on_line_of_call_rpar(f: &KtFile, vpl: u32) -> bool {
    let tree = f.tree;
    let Some(fl) = tree.parent_of(vpl) else { return false };
    let first = tree.tok_start[fl as usize];
    if first == 0 {
        return false;
    }
    let rpar = first - 1;
    let o = owner(f, rpar);
    if tree.k(o) != K::ValueArgumentList || tree.parent_of(o).is_none_or(|c| tree.k(c) != K::Call) {
        return false;
    }
    let to = list_start(f, vpl);
    !has_ws_newline_between(f, f.tok(rpar).end, to)
}

/// White space with a line break between two offsets (comments aside).
fn has_ws_newline_between(f: &KtFile, from: u32, to: u32) -> bool {
    let mut cur = line::leaf_at(f, from);
    while let Some(l) = cur {
        if l.start(f) >= to {
            break;
        }
        if l.is_ws_with_newline(f) {
            return true;
        }
        cur = next_leaf(f, l);
    }
    false
}

fn on_line_exceeding_max(f: &KtFile, vpl: u32, max: i32) -> bool {
    let start = list_start(f, vpl);
    // The leaf after the first white space with a line break from the list on.
    let mut cur = line::leaf_at(f, start);
    let mut stop_end = None;
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            stop_end = next_leaf(f, l).map(|x| x.end(f));
            break;
        }
        cur = next_leaf(f, l);
    }
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, start, start));
    if let Some(e) = stop_end {
        ln = line::take_through(ln, e);
    }
    let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let s0 = (ln.start as usize).max(bom).min(ln.end as usize);
    let joined = &f.src[s0..ln.end as usize];
    let after = match joined.iter().position(|&b| b == b'\n') {
        Some(i) => &joined[i + 1..],
        None => joined,
    };
    let content = match after.iter().position(|&b| b == b'\n') {
        Some(i) => &after[..i],
        None => after,
    };
    super::spacing2_util::u16_len(content) as i32 > max
}
