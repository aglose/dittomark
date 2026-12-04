//! `standard:parameter-list-spacing` (`ParameterListSpacingRule`): the white space in a parameter
//! list: none inside the parentheses on one line, none before a comma or a parameter's colon, one
//! space after them and between modifiers.
//!
//! The white space ktlint visits are the list's children and those of each parameter (and its
//! modifier list). Where a gap between them holds a comment, the parser may have bound it into the
//! next parameter, moving the white space with it; such gaps are left out here (a missed finding
//! at most). So is a type that moves to the next line when a line around it holds a comment or a
//! string with a line break.

use super::spacing2_util::*;
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const UNEXPECTED: &str = "Unexpected whitespace";
const SINGLE: &str = "Expected a single space";

/// The elements of node `o`, as token ranges `[start, end)`: its own tokens and its children.
fn elements(f: &KtFile, o: u32) -> Vec<(u32, u32, Option<u32>)> {
    let tree = f.tree;
    let (start, end) = (tree.tok_start[o as usize], tree.tok_end[o as usize]);
    let mut out = Vec::new();
    let mut kids = tree.children(o).peekable();
    let mut t = start;
    while t < end {
        if let Some(&c) = kids.peek() {
            if tree.tok_start[c as usize] <= t {
                kids.next();
                let ce = tree.tok_end[c as usize];
                if ce > t {
                    out.push((t, ce, Some(c)));
                    t = ce;
                }
                continue;
            }
        }
        out.push((t, t + 1, None));
        t += 1;
    }
    out
}

/// The leaves of the gap before token `t`, and whether it holds a comment.
fn gap(f: &KtFile, t: u32) -> (Vec<Leaf>, bool) {
    let mut v = Vec::new();
    leaves::gap_leaves(f, t, &mut v);
    let c = v.iter().any(|l| l.is_comment());
    (v, c)
}

/// Where a parameter starts and ends in the compiler's tree: with the doc comment before it and
/// the comments after it on its line, which its parser binds to it.
fn psi_range(f: &KtFile, c: u32) -> (u32, u32) {
    let tree = f.tree;
    let start = psi_start(f, c);
    let mut end = f.span(c).1;
    if comment_binder(f, c) != Binds::Nothing {
        let next = tree.tok_end[c as usize].min(f.lexed.toks.len() as u32 - 1);
        end = trailing_end(f, end, f.tok(next).start);
    }
    (start, end)
}

/// The single white space leaf of a gap without comments.
fn only_ws(f: &KtFile, t: u32) -> Option<Leaf> {
    let (v, c) = gap(f, t);
    if c || v.len() != 1 {
        return None;
    }
    v.into_iter().next()
}

/// `lineLength` of the joined text of some leaves: without the leading line breaks, up to the
/// next one, in UTF-16 units.
fn line_length(text: &[u8]) -> u32 {
    let start = text.iter().position(|&b| b != b'\n').unwrap_or(text.len());
    let rest = &text[start..];
    let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
    u16_len(&rest[..end])
}

/// `hasTypeReferenceWhichDoesNotFitOnSameLineAsColon` for the white space `ws` (with a line
/// break) between a parameter's colon and its type `ty` (starting at the leaf after it). `None`
/// when a line around holds what this port does not measure as ktlint does.
fn type_does_not_fit(f: &KtFile, ws: Leaf, max: i32) -> Option<bool> {
    // The colon's line: from the leaf before that holds a line break (not a comment), or the
    // file's first leaf.
    let mut first = None;
    let mut l = prev_leaf(f, ws);
    while let Some(x) = l {
        if x.is_comment() {
            if x.text(f).contains(&b'\n') || matches!(x, Leaf::Comment(c) if f.lexed.comments[c as usize].kind == CommentKind::KDoc) {
                return None;
            }
        } else if x.text(f).contains(&b'\n') {
            if !x.is_ws() {
                return None;
            }
            first = Some(x);
            break;
        }
        first = Some(x);
        l = prev_leaf(f, x);
    }
    let from = first.map_or(0, |x| x.start(f));
    let l1 = line_length(text(f, from, ws.end(f)));
    // The type's line: from `ws` up to the next leaf with a line break, without a trailing end-of-line
    // comment.
    let mut end = ws.end(f);
    let mut l = next_leaf(f, ws);
    while let Some(x) = l {
        if x.text(f).contains(&b'\n') {
            // Its text up to the line break counts.
            if !x.is_ws() {
                return None;
            }
            end = x.end(f);
            break;
        }
        if let Leaf::Comment(c) = x {
            if f.lexed.comments[c as usize].kind != CommentKind::Line {
                return None;
            }
            break;
        }
        if x.is_ws() && matches!(next_leaf(f, x), Some(Leaf::Comment(c)) if f.lexed.comments[c as usize].kind == CommentKind::Line) {
            break;
        }
        end = x.end(f);
        l = next_leaf(f, x);
    }
    let l2 = line_length(text(f, ws.start(f), end));
    let wst = ws.text(f);
    let indent = u16_len(&wst[wst.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1)..]);
    Some(l1 as i64 + 1 - indent as i64 + l2 as i64 > max as i64)
}

/// `visitWhiteSpaceAfterModifier`: a single space, or a line break after an annotation.
fn after_modifier(f: &KtFile, ws: Leaf, after_annotation: bool, out: &mut Sink) {
    if ws.is_ws_with_newline(f) && after_annotation {
        return;
    }
    if ws.text(f) != b" " {
        out.ktlint(ws.start(f), SINGLE);
    }
}

fn visit_parameter(f: &KtFile, p: u32, max: i32, out: &mut Sink) {
    let tree = f.tree;
    if let Some(list) = tree.child(p, K::ModifierList) {
        let els = elements(f, list);
        for i in 1..els.len() {
            let prev_annotation = els[i - 1].2.is_some_and(|c| tree.k(c) == K::AnnotationEntry);
            if let Some(ws) = only_ws(f, els[i].0) {
                after_modifier(f, ws, prev_annotation, out);
            }
        }
        let end = tree.tok_end[list as usize];
        if end > tree.tok_start[list as usize] && end < tree.tok_end[p as usize] {
            let last_annotation = els.last().and_then(|e| e.2).is_some_and(|c| tree.k(c) == K::AnnotationEntry);
            if let Some(ws) = only_ws(f, end) {
                after_modifier(f, ws, last_annotation, out);
            }
        }
    }
    let Some(colon) = f.own_token(p, T::Colon) else { return };
    if let Some((s, _)) = ws_before(f, colon) {
        out.ktlint(s, UNEXPECTED);
    }
    match next_leaf_of_tok(f, colon) {
        Some(ws @ Leaf::Ws(..)) => {
            if ws.text(f) == b" " {
                return;
            }
            let ty = tree.child(p, K::TypeReference);
            let nl = ws.is_ws_with_newline(f);
            if nl && ty.is_some_and(|t| tree.child(t, K::ModifierList).is_some()) {
                return;
            }
            if nl {
                // Measured only when the type follows the white space directly.
                let Some(t) = ty else { return };
                if next_leaf(f, ws) != first_tok(f, t).map(Leaf::Tok) {
                    return;
                }
                match type_does_not_fit(f, ws, max) {
                    Some(false) => {}
                    _ => return,
                }
            }
            out.ktlint(ws.start(f), SINGLE);
        }
        Some(_) => out.ktlint(f.tok(colon).start, "Whitespace after ':' is missing"),
        None => {}
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:parameter-list-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ValueParameterList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let max = max_line_length(out);
        let els = elements(f, n);
        let is_param = |e: &(u32, u32, Option<u32>)| e.2.is_some_and(|c| tree.k(c) == K::ValueParameter);
        let count = els.iter().filter(|e| is_param(e)).count();
        // The parameters' extents in the compiler's tree, with the comments its parser binds to
        // them: what lies in a gap outside them is the list's own.
        let ranges: Vec<(u32, u32)> = els.iter().filter_map(|e| e.2).filter(|&c| tree.k(c) == K::ValueParameter).map(|c| psi_range(f, c)).collect();
        let own = |l: &Leaf| !ranges.iter().any(|&(s, e)| l.start(f) >= s && l.end(f) <= e);
        let gaps: Vec<Vec<Leaf>> = els
            .iter()
            .enumerate()
            .map(|(i, e)| if i == 0 { Vec::new() } else { gap(f, e.0).0.into_iter().filter(|l| own(l)).collect() })
            .collect();
        let no_comments = gaps.iter().all(|g| !g.iter().any(|l| l.is_comment()));
        let mut seen = 0;
        for (i, e) in els.iter().enumerate() {
            // The white space in the gap before this element.
            for &ws in gaps[i].iter().filter(|l| l.is_ws()) {
                let indent = ws.is_ws_with_newline(f);
                if count == 0 {
                    if no_comments {
                        out.ktlint(ws.start(f), UNEXPECTED);
                    }
                } else if seen == 0 && !indent {
                    if no_comments {
                        out.ktlint(ws.start(f), UNEXPECTED);
                    }
                } else if seen == count && !indent {
                    if no_comments {
                        out.ktlint(ws.start(f), UNEXPECTED);
                    }
                } else if e.2.is_none() && f.tok(e.0).kind == T::Comma {
                    out.ktlint(ws.start(f), UNEXPECTED);
                } else if !indent && ws.text(f) != b" " {
                    let prev = els[i - 1];
                    if prev.2.is_none() && f.tok(prev.0).kind == T::Comma {
                        out.ktlint(ws.start(f), SINGLE);
                    }
                }
            }
            match e.2 {
                None if f.tok(e.0).kind == T::Comma => {
                    let ok = matches!(next_leaf_of_tok(f, e.0), None | Some(Leaf::Ws(..)))
                        || matches!(next_leaf_of_tok(f, e.0), Some(Leaf::Tok(r)) if f.tok(r).kind == T::RPar);
                    if !ok {
                        out.ktlint(f.tok(e.0).start, "Whitespace after ',' is missing");
                    }
                }
                Some(c) if tree.k(c) == K::ValueParameter => {
                    seen += 1;
                    visit_parameter(f, c, max, out);
                }
                _ => {}
            }
        }
    }
}
