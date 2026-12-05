//! `standard:function-literal` (`FunctionLiteralRule`): the layout of a lambda's parameters, arrow
//! and body.
//!
//! - Parameters that fit on the line of the `{` are kept there: no line break before the first
//!   or after the last ("No newline expected before/after parameter"). Several parameters, or one
//!   that pushes a trailing lambda past `max_line_length`, that are already on several lines or do
//!   not fit go one per line, with the arrow on a line of its own and the `}` on a new line.
//! - An arrow after an empty parameter list is redundant when a body follows, unless the lambda is
//!   a `when` entry's or an `if` branch's body.
//! - A body over several lines, or past `max_line_length`, starts on a new line after the arrow
//!   or `{`, and the `}` goes on a new line.
//!
//! In ktlint's tree a lambda's block holds the comments around its statements, and an empty block
//! sits right before the `}`; a comment before the first parameter is the function literal's own.
//! Nothing runs when `indent_size` is unset.

use super::line_util::{self as line, Line};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

struct Ctx {
    lbrace: u32,
    rbrace: u32,
    arrow: Option<u32>,
    /// The block's extent with its comments: `start == end` when empty (then at the `}`).
    block: (u32, u32),
    max: i32,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:function-literal")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::FunctionLiteral]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if super::props(out).indent_size() <= 0 {
            return;
        }
        let tree = f.tree;
        let Some(lbrace) = super::tree_util::first_own(f, n, T::LBrace) else { return };
        let Some(rbrace) = super::tree_util::last_own(f, n, T::RBrace) else { return };
        let arrow = super::tree_util::first_own(f, n, T::Arrow);
        let after = arrow.unwrap_or(lbrace);
        let block = block_extent(f, after, rbrace);
        let cx = Ctx { lbrace, rbrace, arrow, block, max: super::spacing2_util::max_line_length(out) };
        if let Some(vpl) = tree.child(n, K::ValueParameterList) {
            visit_parameter_list(f, &cx, n, vpl, out);
        }
        if let Some(a) = arrow {
            visit_arrow(f, &cx, n, a, out);
        }
        visit_block(f, &cx, out);
    }
}

/// The block of a lambda in ktlint's tree: from the first comment or token after the `->` (or
/// `{`) to the last before the `}`.
fn block_extent(f: &KtFile, after: u32, rbrace: u32) -> (u32, u32) {
    let mut start = None;
    let mut end = 0;
    let mut cur = next_leaf_of_tok(f, after);
    while let Some(l) = cur {
        if l == Leaf::Tok(rbrace) {
            break;
        }
        if !l.is_ws() {
            if start.is_none() {
                start = Some(l.start(f));
            }
            end = l.end(f);
        }
        cur = next_leaf(f, l);
    }
    match start {
        Some(s) => (s, end),
        None => {
            let r = f.tok(rbrace).start;
            (r, r)
        }
    }
}

fn has_nl(f: &KtFile, s: u32, e: u32) -> bool {
    text(f, s, e).contains(&b'\n')
}

fn ws_without_nl(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_some_and(|l| l.is_ws() && !l.text(f).contains(&b'\n'))
}

fn visit_parameter_list(f: &KtFile, cx: &Ctx, fl: u32, vpl: u32, out: &mut Sink) {
    let tree = f.tree;
    let params: Vec<u32> = tree.children(vpl).filter(|&c| tree.k(c) == K::ValueParameter).collect();
    let (vs, ve) = f.span(vpl);
    let multiline = !is_empty(f, vpl) && has_nl(f, vs, ve);
    if params.len() <= 1 && !wrap_first_parameter(f, cx, fl, vpl, &params) {
        if !multiline {
            single_line(f, cx, vpl, out);
        }
    } else if !multiline && !does_not_fit(f, cx, vpl) {
        single_line(f, cx, vpl, out);
    } else {
        for &p in &params {
            let Some(t) = first_tok(f, p) else { continue };
            if ws_without_nl(f, prev_leaf_of_tok(f, t)) {
                out.ktlint(f.tok(t).start, "Newline expected before parameter");
            }
        }
        if let Some(a) = cx.arrow {
            if ws_without_nl(f, prev_leaf_of_tok(f, a)) {
                out.ktlint(f.tok(a).start, "Newline expected before arrow");
            }
            wrap_after_arrow(f, a, out);
        }
        wrap_before_rbrace(f, cx.rbrace, out);
    }
}

/// `wrapFirstParameterToNewline`: a trailing lambda whose first parameter (with what follows it
/// up to the next code or line break) does not fit on its line.
fn wrap_first_parameter(f: &KtFile, cx: &Ctx, fl: u32, vpl: u32, params: &[u32]) -> bool {
    let tree = f.tree;
    let Some(&first) = params.first() else { return false };
    let Some(lambda) = tree.parent_of(fl) else { return false };
    if tree.k(lambda) != K::Lambda || tree.parent_of(lambda).is_none_or(|p| tree.k(p) != K::LambdaArgument) {
        return false;
    }
    let Some(last) = last_tok(f, first) else { return false };
    // The next leaf that is code or a line break.
    let mut stop = next_leaf_of_tok(f, last);
    while let Some(l) = stop {
        if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
            break;
        }
        stop = next_leaf(f, l);
    }
    let (vs, _) = f.span(vpl);
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, vs, vs));
    if let Some(s) = stop {
        ln = line::take_through(ln, s.end(f));
    }
    line::length(f, ln) > cx.max
}

fn does_not_fit(f: &KtFile, cx: &Ctx, vpl: u32) -> bool {
    let lb = Leaf::Tok(cx.lbrace);
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_leaf(f, lb)), f.tok(cx.lbrace).end);
    let lbrace_len = line::length(f, ln);
    // The parameter list on one line: white space as one space.
    let mut single = 0i32;
    if let (Some(s), Some(e)) = (first_tok(f, vpl), last_tok(f, vpl)) {
        let mut cur = Some(Leaf::Tok(s));
        while let Some(l) = cur {
            single += if l.is_ws() { 1 } else { super::spacing2_util::u16_len(l.text(f)) as i32 };
            if l == Leaf::Tok(e) {
                break;
            }
            cur = next_leaf(f, l);
        }
    }
    lbrace_len + 1 + single + 3 > cx.max
}

/// `rewriteToSingleLineFunctionLiteral`.
fn single_line(f: &KtFile, cx: &Ctx, vpl: u32, out: &mut Sink) {
    let lb_end = f.tok(cx.lbrace).end;
    let (vs, ve) = if is_empty(f, vpl) {
        // An empty list sits right before the `->`.
        let a = f.tok(cx.arrow.unwrap_or(cx.lbrace)).start;
        (a, a)
    } else {
        f.span(vpl)
    };
    let preceded_by_comment = leaves::comments_in(f, lb_end, vs).next().is_some();
    if !preceded_by_comment && has_nl(f, lb_end, vs) {
        out.ktlint(vs, "No newline expected before parameter");
    }
    // The first white space among the function literal's children after the list (the block's
    // own leaves aside).
    let mut cur = line::leaf_at(f, ve);
    while let Some(l) = cur {
        if l == Leaf::Tok(cx.rbrace) {
            break;
        }
        let s = l.start(f);
        let inside_block = cx.block.0 < cx.block.1 && s >= cx.block.0 && s < cx.block.1;
        if l.is_ws() && !inside_block {
            if l.text(f).contains(&b'\n') {
                out.ktlint(ve, "No newline expected after parameter");
            }
            break;
        }
        cur = next_leaf(f, l);
    }
}

fn visit_arrow(f: &KtFile, cx: &Ctx, fl: u32, arrow: u32, out: &mut Sink) {
    let tree = f.tree;
    let Some(vpl) = tree.child(fl, K::ValueParameterList) else { return };
    if tree.children(vpl).any(|c| tree.k(c) == K::ValueParameter) {
        return;
    }
    // A lambda that is the body of a `when` entry or an `if` branch keeps its arrow.
    if let Some(lambda) = tree.ancestor(fl, &[K::Lambda]) {
        if tree.parent_of(lambda).is_some_and(|p| matches!(tree.k(p), K::WhenEntry | K::Then | K::Else)) {
            return;
        }
    }
    if cx.block.0 == cx.block.1 {
        return;
    }
    out.ktlint(f.tok(arrow).start, "Arrow is redundant when parameter list is empty");
}

fn visit_block(f: &KtFile, cx: &Ctx, out: &mut Sink) {
    let (bs, be) = cx.block;
    let exceeds = || {
        let ln: Line = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, bs, be));
        cx.max < line::length(f, ln)
    };
    if !(has_nl(f, bs, be) || exceeds()) {
        return;
    }
    match cx.arrow {
        Some(a) => wrap_after_arrow(f, a, out),
        None => {
            // `wrapAfterLbrace`: no white space after the `{`, or white space without a break.
            let next = next_leaf_of_tok(f, cx.lbrace);
            let ws = next.filter(|l| l.is_ws());
            if ws.is_none_or(|l| !l.text(f).contains(&b'\n')) {
                out.ktlint(f.tok(cx.lbrace).start, "Newline expected after opening brace");
            }
        }
    }
    wrap_before_rbrace(f, cx.rbrace, out);
}

fn wrap_after_arrow(f: &KtFile, arrow: u32, out: &mut Sink) {
    let next = next_leaf_of_tok(f, arrow);
    if next.is_none() || ws_without_nl(f, next) {
        out.ktlint(f.tok(arrow).end - 1, "Newline expected after arrow");
    }
}

fn wrap_before_rbrace(f: &KtFile, rbrace: u32, out: &mut Sink) {
    let prev = prev_leaf_of_tok(f, rbrace);
    if prev.is_none() || ws_without_nl(f, prev) {
        out.ktlint(f.tok(rbrace).start, "Newline expected before closing brace");
    }
}
