//! `standard:wrapping` (`WrappingRule`): line breaks around what spans lines.
//!
//! - A block over several lines starts its content on a new line after the `{` and ends it before
//!   the `}`; so does one whose line is too long (`max_line_length`). A lambda with parameters, a
//!   `{` followed by an end-of-line comment, and a block inside a `${…}` are left alone.
//! - Parentheses and brackets whose content spans lines put a line break after the opener and
//!   before the closer, unless their only argument is a lambda or an object literal, or they are
//!   a `for` loop's on one line; an `if`'s or `while`'s `(` right against its condition keeps it.
//! - Super types over several lines go one per line after the `:` (unless only the last is a
//!   call); an argument or parameter that spans lines gets line breaks after the commas around it.
//! - Type argument and parameter lists over several lines put each on a line of its own, and the
//!   `>` too.
//! - An arrow of a lambda or `when` entry over several lines is followed by a line break (unless
//!   the entry's expression opens a bracket on its first line), and the lambda's `}` goes on a new
//!   line.
//! - A raw string over several lines followed directly by `.trimIndent()` or `.trimMargin()` has
//!   its closing quotes on a line of their own.

use super::tree_util::{child_of, own_toks, Elem};
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

pub(super) enum WrapFix {
    After(u32),
    Before(u32),
    /// A line break before the token, indented as the line with the offset (`parentIndentOf`).
    BeforeIndentOf(u32, u32),
    BeforeOffset(u32),
    RawClose(u32, u32),
    /// The end of the fixes of one node (or parenthesis): see `fix::site_break`.
    Site,
}

enum Target<'a> {
    Sink(&'a mut Sink),
    Fixes(&'a mut Vec<WrapFix>),
}

struct WrapCtx<'a> {
    max_line: i32,
    target: Target<'a>,
}

impl WrapCtx<'_> {
    fn emit(&mut self, off: u32, msg: String, fix: WrapFix) {
        match &mut self.target {
            Target::Sink(out) => out.ktlint(off, msg),
            Target::Fixes(fixes) => fixes.push(fix),
        }
    }

    /// The fixes of the next node start here.
    fn site(&mut self) {
        if let Target::Fixes(fixes) = &mut self.target {
            if !matches!(fixes.last(), None | Some(WrapFix::Site)) {
                fixes.push(WrapFix::Site);
            }
        }
    }
}

pub(super) fn collect_fixes(f: &KtFile, max_line: i32) -> Vec<WrapFix> {
    let mut fixes = Vec::new();
    let mut cx = WrapCtx { max_line, target: Target::Fixes(&mut fixes) };
    let tree = f.tree;
    // ktlint's visit, in order: each node before its children (`(` and `[` among them, as leaves
    // of their parent), and a block once more after its children. By token: what comes after a
    // block's children, then the nodes that start there, then the `(` or `[` there.
    enum Ev {
        Node(u32),
        BlockEnd(u32),
        Tok(u32),
    }
    let mut events: Vec<((u32, u8, u32), Ev)> = Vec::new();
    for n in 0..tree.len() {
        match tree.k(n) {
            K::Block => {
                events.push(((tree.tok_start[n as usize], 1, n), Ev::Node(n)));
                events.push(((tree.tok_end[n as usize], 0, u32::MAX - n), Ev::BlockEnd(n)));
            }
            K::SuperTypeList
            | K::ValueParameterList
            | K::ValueArgumentList
            | K::TypeArgumentList
            | K::TypeParameterList
            | K::FunctionLiteral
            | K::WhenEntry
            | K::StringTemplate => events.push(((tree.tok_start[n as usize], 1, n), Ev::Node(n))),
            _ => {}
        }
    }
    for t in 0..tok_count(f) {
        if matches!(f.tok(t).kind, T::LPar | T::LBracket) {
            events.push(((t, 2, 0), Ev::Tok(t)));
        }
    }
    events.sort_by_key(|e| e.0);
    for (_, ev) in events {
        cx.site();
        match ev {
            Ev::Node(n) => match tree.k(n) {
                K::Block => block_before(f, n, &mut cx),
                K::SuperTypeList => super_type_list(f, n, &mut cx),
                K::ValueParameterList | K::ValueArgumentList => value_list(f, n, &mut cx),
                K::TypeArgumentList | K::TypeParameterList => type_argument_list(f, n, &mut cx),
                K::FunctionLiteral | K::WhenEntry => {
                    if let Some(a) = super::tree_util::first_own(f, n, T::Arrow) {
                        arrow(f, n, a, &mut cx);
                    }
                }
                K::StringTemplate => closing_quote(f, n, &mut cx),
                _ => {}
            },
            Ev::BlockEnd(n) => block_after(f, n, &mut cx),
            Ev::Tok(t) => rearrange_group(f, t, &mut cx),
        }
    }
    fixes
}

fn after(f: &KtFile, t: u32, cx: &mut WrapCtx) {
    cx.emit(f.tok(t).start + 1, format!("Missing newline after \"{}\"", tok_str(f, t)), WrapFix::After(t));
}

fn before(f: &KtFile, t: u32, cx: &mut WrapCtx) {
    cx.emit(f.tok(t).start - 1, format!("Missing newline before \"{}\"", tok_str(f, t)), WrapFix::Before(t));
}

fn tok_str<'a>(f: &KtFile<'a>, t: u32) -> &'a str {
    std::str::from_utf8(f.tok_text(t)).unwrap_or("")
}

fn ws_nl(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_some_and(|l| l.is_ws_with_newline(f))
}

fn has_nl(f: &KtFile, s: u32, e: u32) -> bool {
    e > s && text(f, s, e).contains(&b'\n')
}

fn node_has_nl(f: &KtFile, n: u32) -> bool {
    let (s, e) = super::spacing2_util::psi_range(f, n);
    !is_empty(f, n) && has_nl(f, s, e)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[
            K::Block,
            K::SuperTypeList,
            K::ValueParameterList,
            K::ValueArgumentList,
            K::TypeArgumentList,
            K::TypeParameterList,
            K::FunctionLiteral,
            K::WhenEntry,
            K::StringTemplate,
        ]
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LPar, T::LBracket]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let max_line = super::spacing2_util::max_line_length(out);
        let before = out.raw.len();
        let mut cx = WrapCtx { max_line, target: Target::Sink(out) };
        // The leaf ktlint visits for an arrow or a closing quote.
        let mut visited = None;
        match f.tree.k(n) {
            K::Block => block(f, n, &mut cx),
            K::SuperTypeList => super_type_list(f, n, &mut cx),
            K::ValueParameterList | K::ValueArgumentList => value_list(f, n, &mut cx),
            K::TypeArgumentList | K::TypeParameterList => type_argument_list(f, n, &mut cx),
            K::FunctionLiteral | K::WhenEntry => {
                if let Some(a) = super::tree_util::first_own(f, n, T::Arrow) {
                    arrow(f, n, a, &mut cx);
                    visited = Some(a);
                }
            }
            K::StringTemplate => {
                closing_quote(f, n, &mut cx);
                visited = last_tok(f, n);
            }
            _ => {}
        }
        if let Some(t) = visited {
            let tok = f.tok(t);
            for r in &mut out.raw[before..] {
                r.alt = (tok.start, tok.end);
            }
        }
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let max_line = super::spacing2_util::max_line_length(out);
        let mut cx = WrapCtx { max_line, target: Target::Sink(out) };
        rearrange_group(f, t, &mut cx);
    }
}

/// The `{` and `}` of a block: a lambda's are its function literal's.
fn block_braces(f: &KtFile, b: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    let p = tree.parent_of(b)?;
    if tree.k(p) == K::FunctionLiteral {
        let l = super::tree_util::first_own(f, p, T::LBrace)?;
        let r = super::tree_util::last_own(f, p, T::RBrace)?;
        return Some((l, r));
    }
    let (s, e) = (first_tok(f, b)?, last_tok(f, b)?);
    (f.tok(s).kind == T::LBrace && f.tok(e).kind == T::RBrace).then_some((s, e))
}

fn block(f: &KtFile, b: u32, cx: &mut WrapCtx) {
    block_before(f, b, cx);
    block_after(f, b, cx);
}

/// `afterVisitChildNodes` of a block.
fn block_after(f: &KtFile, b: u32, cx: &mut WrapCtx) {
    let Some((lbrace, rbrace)) = block_braces(f, b) else { return };
    if !ws_nl(f, prev_leaf_of_tok(f, rbrace)) && has_nl(f, f.tok(lbrace).start, f.tok(rbrace).end) {
        // `parentIndentOf(block)`: the indent of the line the block's parent starts on.
        let parent = f.tree.parent_of(b).map_or(f.tok(lbrace).start, |p| f.span(p).0);
        cx.emit(f.tok(rbrace).start - 1, format!("Missing newline before \"{}\"", tok_str(f, rbrace)), WrapFix::BeforeIndentOf(rbrace, parent));
    }
}

/// `beforeVisitBlock`.
fn block_before(f: &KtFile, b: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let Some((lbrace, rbrace)) = block_braces(f, b) else { return };
    let in_lambda = tree.parent_of(b).is_some_and(|p| tree.k(p) == K::FunctionLiteral);
    // `beforeVisitBlock`.
    let followed_by_newline = ws_nl(f, next_leaf_of_tok(f, lbrace));
    let followed_by_eol_comment = {
        let mut cur = next_leaf_of_tok(f, lbrace);
        let mut found = false;
        while let Some(l) = cur {
            match l {
                Leaf::Ws(..) if !l.text(f).contains(&b'\n') => {}
                Leaf::Comment(c) if f.lexed.comments[c as usize].kind == CommentKind::Line => {
                    found = true;
                    break;
                }
                _ => break,
            }
            cur = next_leaf(f, l);
        }
        found
    };
    let followed_by_params = in_lambda && tree.child(tree.parent_of(b).unwrap(), K::ValueParameterList).is_some();
    let in_template = tree.ancestor(owner(f, lbrace), &[K::LongTemplateEntry]).is_some() || owner_kind(f, lbrace) == K::LongTemplateEntry;
    if !followed_by_newline && !followed_by_eol_comment && !followed_by_params && !in_template {
        // The block's first leaf (a lambda's block may start with a comment).
        let first_is_eol_comment = if in_lambda {
            let mut cur = next_leaf_of_tok(f, lbrace);
            while let Some(l) = cur {
                if !l.is_ws() {
                    break;
                }
                cur = next_leaf(f, l);
            }
            matches!(cur, Some(Leaf::Comment(c)) if f.lexed.comments[c as usize].kind == CommentKind::Line)
        } else {
            false
        };
        if !first_is_eol_comment && has_nl(f, f.tok(lbrace).start, f.tok(rbrace).end) {
            after(f, lbrace, cx);
        }
        let max = cx.max_line;
        if max != i32::MAX {
            // The block's start: its first leaf (a lambda's block starts after the `{` and the
            // white space after it; an empty one sits right before the `}`).
            let start = if in_lambda {
                let mut cur = next_leaf_of_tok(f, lbrace);
                while let Some(l) = cur {
                    if !l.is_ws() || l == Leaf::Tok(rbrace) {
                        break;
                    }
                    cur = next_leaf(f, l);
                }
                cur.map_or(f.tok(rbrace).start, |l| l.start(f))
            } else {
                f.tok(lbrace).start
            };
            let len = length_back(f, start) + length_forward(f, start);
            if len > max {
                after(f, lbrace, cx);
            }
        }
    }
}

fn u16(l: Leaf, f: &KtFile) -> i32 {
    super::spacing2_util::u16_len(l.text(f)) as i32
}

/// The length of the leaves before byte `start` back to white space with a line break.
fn length_back(f: &KtFile, start: u32) -> i32 {
    let mut n = 0;
    let mut cur = super::line_util::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            break;
        }
        n += u16(l, f);
        cur = prev_leaf(f, l);
    }
    n
}

/// The length of the leaves from byte `start` on, up to white space with a line break.
fn length_forward(f: &KtFile, start: u32) -> i32 {
    let mut n = 0;
    let mut cur = super::line_util::leaf_at(f, start);
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            break;
        }
        n += u16(l, f);
        cur = next_leaf(f, l);
    }
    n
}

/// `rearrangeBlock` for a `(` or `[`.
fn rearrange_group(f: &KtFile, open: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let p = owner(f, open);
    let close_kind = if f.tok(open).kind == T::LPar { T::RPar } else { T::RBracket };
    // The closing sibling: the parent's own token of that kind after the opener.
    let Some(close) = own_toks(f, p).find(|&t| t > open && f.tok(t).kind == close_kind) else { return };
    let mut newline = false;
    let mut args = 0;
    let mut first_arg = None;
    // The siblings between: gaps (white space, comments), own tokens and children.
    let mut t = open;
    while t < close {
        let (gs, ge) = (f.tok(t).end, f.tok(t + 1).start);
        if has_nl(f, gs, ge) {
            newline = true;
        }
        let next = t + 1;
        if next >= close {
            break;
        }
        match child_of(f, p, next) {
            Elem::Node(c) => {
                if tree.k(c) == K::ValueArgument {
                    args += 1;
                    if first_arg.is_none() {
                        first_arg = Some(c);
                    }
                    if arg_has_line_break(f, c) {
                        newline = true;
                    }
                } else if node_text_nl(f, c) {
                    newline = true;
                }
                t = tree.tok_end[c as usize] - 1;
            }
            Elem::Tok(x) => t = x,
        }
    }
    if !newline {
        return;
    }
    if args == 1 {
        let a = first_arg.unwrap();
        if tree.first_child(a).is_some_and(|c| tree.tok_start[c as usize] == tree.tok_start[a as usize] && matches!(tree.k(c), K::ObjectLiteral | K::Lambda)) {
            return;
        }
    }
    if tree.k(p) == K::For && f.tok(open).kind == T::LPar && for_loop_on_one_line(f, p, open, close) {
        return;
    }
    // A line break between the opener and the next code leaf (comments aside).
    let mut prev = prev_leaf_of_tok(f, open + 1);
    while let Some(l) = prev {
        if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
            break;
        }
        prev = prev_leaf(f, l);
    }
    if !ws_nl(f, prev) {
        // An `if`'s or loop's `(` right against its condition.
        let condition_next = matches!(child_of(f, p, open + 1), Elem::Node(c) if tree.k(c) == K::Condition) && f.tok(open).end == f.tok(open + 1).start;
        if !condition_next {
            after(f, open, cx);
        }
    }
    if !ws_nl(f, prev_leaf_of_tok(f, close)) {
        before(f, close, cx);
    }
}

fn node_text_nl(f: &KtFile, c: u32) -> bool {
    let (s, e) = super::spacing2_util::psi_range(f, c);
    has_nl(f, s, e)
}

/// `hasLineBreak(LAMBDA_EXPRESSION, FUN)` of a value argument: one of its children (white space
/// and comments included) holds a line break, lambdas and anonymous functions aside.
fn arg_has_line_break(f: &KtFile, a: u32) -> bool {
    let tree = f.tree;
    let (s, e) = (tree.tok_start[a as usize], tree.tok_end[a as usize]);
    if e <= s {
        return false;
    }
    let mut t = s;
    loop {
        let end = match child_of(f, a, t) {
            Elem::Node(c) => {
                if !matches!(tree.k(c), K::Lambda | K::Fun) && node_text_nl(f, c) {
                    return true;
                }
                tree.tok_end[c as usize] - 1
            }
            Elem::Tok(x) => x,
        };
        if end + 1 >= e {
            return false;
        }
        if has_nl(f, f.tok(end).end, f.tok(end + 1).start) {
            return true;
        }
        t = end + 1;
    }
}

/// `isPartOfForLoopConditionWithMultilineExpression`: no white space with a line break among the
/// `for`'s own children between its parentheses.
fn for_loop_on_one_line(f: &KtFile, p: u32, open: u32, close: u32) -> bool {
    let tree = f.tree;
    let mut t = open;
    while t < close {
        if gap_ws_newline(f, t, t + 1) {
            return false;
        }
        let next = t + 1;
        if next >= close {
            break;
        }
        t = match child_of(f, p, next) {
            Elem::Node(c) => tree.tok_end[c as usize] - 1,
            Elem::Tok(x) => x,
        };
    }
    true
}

/// White space with a line break in the gap between tokens `a` and `b`, comments aside.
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

fn super_type_list(f: &KtFile, n: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let entries: Vec<u32> = tree.children(n).collect();
    if entries.len() <= 1 || !node_has_nl(f, n) {
        return;
    }
    let all_but_last_plain = entries[..entries.len() - 1].iter().all(|&e| tree.k(e) == K::SuperTypeEntry);
    if all_but_last_plain && tree.k(*entries.last().unwrap()) == K::SuperTypeCallEntry {
        return;
    }
    let first = tree.tok_start[n as usize];
    if !ws_nl(f, prev_leaf_of_tok(f, first)) && first > 0 {
        let colon = first - 1;
        if !ws_nl(f, prev_leaf_of_tok(f, colon)) {
            let before_colon = colon.checked_sub(1);
            let rpar_on_own_line = before_colon.is_some_and(|b| f.tok(b).kind == T::RPar && ws_nl(f, prev_leaf_of_tok(f, b)));
            if !rpar_on_own_line {
                after(f, colon, cx);
            }
        }
    }
    for c in own_toks(f, n) {
        if f.tok(c).kind != T::Comma {
            continue;
        }
        if ws_nl(f, next_leaf_of_tok(f, c)) {
            continue;
        }
        // Followed by a comment on the same line.
        let mut nx = next_leaf_of_tok(f, c);
        while let Some(l) = nx {
            if !(l.is_ws() && !l.text(f).contains(&b'\n')) {
                break;
            }
            nx = next_leaf(f, l);
        }
        if nx.is_some_and(|l| l.is_comment()) {
            continue;
        }
        after(f, c, cx);
    }
}

fn value_list(f: &KtFile, n: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let last_param = tree.children(n).filter(|&c| tree.k(c) == K::ValueParameter).last();
    for c in tree.children(n) {
        let k = tree.k(c);
        let line_break = match k {
            K::ValueArgument => arg_has_line_break(f, c),
            K::ValueParameter | K::Annotation => node_text_nl(f, c),
            _ => false,
        };
        if !line_break {
            continue;
        }
        let (cs, _) = super::spacing2_util::psi_range(f, c);
        // The sibling before, white space aside: a comma not followed by a line break.
        if let Some(prev) = prev_non_ws_sibling(f, cs) {
            if let Leaf::Tok(t) = prev {
                if f.tok(t).kind == T::Comma && !ws_nl(f, next_leaf_of_tok(f, t)) {
                    after(f, t, cx);
                }
            }
        }
        let last_destructuring = Some(c) == last_param && tree.first_child(c).is_some_and(|d| tree.k(d) == K::DestructuringDeclaration && tree.tok_start[d as usize] == tree.tok_start[c as usize]);
        let (_, ce) = super::spacing2_util::psi_range(f, c);
        if let Some(Leaf::Tok(t)) = next_non_ws_sibling(f, ce) {
            if f.tok(t).kind == T::Comma && !last_destructuring && !ws_nl(f, next_leaf_of_tok(f, t)) {
                // The sibling after the white space after the comma is a comment.
                let nn = next_leaf_of_tok(f, t).and_then(|l| next_leaf(f, l));
                if !nn.is_some_and(|l| l.is_comment()) {
                    after(f, t, cx);
                }
            }
        }
    }
}

fn prev_non_ws_sibling(f: &KtFile, start: u32) -> Option<Leaf> {
    let mut cur = super::line_util::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        if !l.is_ws() {
            return Some(l);
        }
        cur = prev_leaf(f, l);
    }
    None
}

fn next_non_ws_sibling(f: &KtFile, end: u32) -> Option<Leaf> {
    let mut cur = super::line_util::leaf_at(f, end);
    while let Some(l) = cur {
        if !l.is_ws() {
            return Some(l);
        }
        cur = next_leaf(f, l);
    }
    None
}

fn type_argument_list(f: &KtFile, n: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let (s, e) = f.span(n);
    if !has_nl(f, s, e) {
        return;
    }
    // The sibling before, comments aside: `<`, or white space without a line break.
    let reports = |start: u32| -> bool {
        let mut cur = super::line_util::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
        while let Some(l) = cur {
            if !l.is_comment() {
                break;
            }
            cur = prev_leaf(f, l);
        }
        match cur {
            Some(Leaf::Tok(t)) => f.tok(t).kind == T::Lt,
            Some(l @ Leaf::Ws(..)) => !l.text(f).contains(&b'\n'),
            _ => false,
        }
    };
    for c in tree.children(n) {
        if !matches!(tree.k(c), K::TypeProjection | K::TypeParameter) {
            continue;
        }
        let (cs, ce) = super::spacing2_util::psi_range(f, c);
        if reports(cs) {
            let t = String::from_utf8_lossy(text(f, cs, ce));
            cx.emit(cs, format!("A newline was expected before '{t}'"), WrapFix::BeforeOffset(cs));
        }
    }
    if let Some(gt) = super::tree_util::last_own(f, n, T::Gt) {
        let mut cur = prev_leaf_of_tok(f, gt);
        while let Some(l) = cur {
            if !l.is_comment() {
                break;
            }
            cur = prev_leaf(f, l);
        }
        if !ws_nl(f, cur) {
            cx.emit(f.tok(gt).start, "A newline was expected before '>'".to_string(), WrapFix::BeforeOffset(f.tok(gt).start));
        }
    }
}

fn arrow(f: &KtFile, parent: u32, a: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    if !node_text_nl(f, parent) {
        return;
    }
    let when = tree.k(parent) == K::WhenEntry;
    if when && (must_be_followed_by_newline(f, parent, a) || ws_nl(f, prev_leaf_of_tok(f, a))) {
        return;
    }
    if a + 1 < tok_count(f) && !ws_nl(f, prev_leaf_of_tok(f, a + 1)) {
        after(f, a, cx);
    }
    if !when {
        if let Some(r) = super::tree_util::last_own(f, parent, T::RBrace) {
            if r > a && !ws_nl(f, prev_leaf_of_tok(f, r)) {
                before(f, r, cx);
            }
        }
    }
}

fn is_ltoken(k: T) -> bool {
    matches!(k, T::LPar | T::LBrace | T::LBracket | T::Lt)
}

fn matching(k: T) -> T {
    match k {
        T::LPar => T::RPar,
        T::LBrace => T::RBrace,
        T::LBracket => T::RBracket,
        _ => T::Gt,
    }
}

/// `mustBeFollowedByNewline` of a `when` entry's arrow: the entry's expression opens a bracket on
/// its first line that closes among the same node's children.
fn must_be_followed_by_newline(f: &KtFile, entry: u32, a: u32) -> bool {
    let tree = f.tree;
    let Some(expr) = tree.children(entry).find(|&c| tree.tok_start[c as usize] > a) else { return false };
    let Some(first) = first_tok(f, expr) else { return false };
    // The first white space with a line break from the expression's first leaf on.
    let mut cur = Some(Leaf::Tok(first));
    let mut nl = None;
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            nl = Some(l);
            break;
        }
        cur = next_leaf(f, l);
    }
    // The code leaf before it.
    let mut ltok = nl.and_then(|l| {
        let mut p = prev_leaf(f, l);
        while let Some(x) = p {
            if let Leaf::Tok(t) = x {
                return Some(t);
            }
            p = prev_leaf(f, x);
        }
        None
    });
    if let Some(t) = ltok {
        if !is_ltoken(f.tok(t).kind) {
            // Back to the nearest opener, or the arrow.
            let mut x = t;
            ltok = None;
            while x > 0 {
                x -= 1;
                if is_ltoken(f.tok(x).kind) || x == a {
                    ltok = Some(x);
                    break;
                }
            }
        }
    }
    match ltok {
        Some(l) if is_ltoken(f.tok(l).kind) => {
            let p = owner(f, l);
            let want = matching(f.tok(l).kind);
            // The first sibling after the opener of the matching kind, and whether it is the
            // opener's sibling.
            own_toks(f, p).any(|r| r > l && f.tok(r).kind == want)
        }
        _ => !node_text_nl(f, expr),
    }
}

fn closing_quote(f: &KtFile, s: u32, cx: &mut WrapCtx) {
    let tree = f.tree;
    let Some(close) = last_tok(f, s) else { return };
    if f.tok(close).kind != T::CloseQuote {
        return;
    }
    // A literal entry that is a line break alone.
    if !tree.children(s).any(|c| tree.k(c) == K::LiteralStringEntry && f.text(c) == b"\n") {
        return;
    }
    // Followed directly by `.trimIndent()` or `.trimMargin()`.
    let Some(p) = tree.parent_of(s) else { return };
    if tree.k(p) != K::DotQualified || tree.first_child(p) != Some(s) {
        return;
    }
    let dot = close + 1;
    if f.tok(dot).kind != T::Dot || f.tok(close).end != f.tok(dot).start {
        return;
    }
    let Some(sel) = tree.children(p).find(|&c| tree.tok_start[c as usize] > dot) else { return };
    if tree.tok_start[sel as usize] != dot + 1 || f.tok(dot).end != f.tok(dot + 1).start {
        return;
    }
    if tree.k(sel) != K::Call || !(f.text(sel) == b"trimIndent()" || f.text(sel) == b"trimMargin()") {
        return;
    }
    // The entry before the closing quotes is not blank.
    let Some(last) = tree.children(s).last() else { return };
    let t = f.text(last);
    if std::str::from_utf8(t).is_ok_and(|x| x.chars().all(kt_whitespace)) {
        return;
    }
    cx.emit(f.tok(close).start, "Missing newline before \"\"\"".to_string(), WrapFix::RawClose(close, s));
}
