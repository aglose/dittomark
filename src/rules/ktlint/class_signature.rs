//! `standard:class-signature` (`ClassSignatureRule`): the layout of a class header: its primary
//! constructor's parameters on one line or one per line, its super types, and the space before
//! its body.
//!
//! The parameters go one per line (with the `(` and `)` on lines of their own) when there are
//! `ktlint_class_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than` of them
//! (1 for `ktlint_official`, no limit otherwise), when one spans lines, when one is annotated
//! (`ktlint_official`), when an end-of-line comment sits in the list, or when the header up to the
//! `:` (or `{`) is longer than `max_line_length` once the list is put on one line, or, with no
//! line limit, when it already spans lines. Otherwise they go on one line. An empty `()` is
//! redundant unless written with `constructor`, in an `expect` class, or needed by the first
//! secondary constructor's `this(…)`/`super(…)`. A single super type follows the `:` on the same
//! line unless the header is too long or the list spans lines; several go one per line, the
//! first on the `)` line of a wrapped constructor. A super type call comes first, and has no space
//! before its arguments.
//!
//! The lengths are ktlint's: the header's text from its first modifier keyword (or `class`) with
//! the indent of its line, corrected for what putting the parameters on one line would change.

use super::line_util;
use super::util::*;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

struct Cls {
    class: u32,
    vpl: Option<u32>,
    params: Vec<u32>,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:class-signature")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let ec = super::props(out);
        let official = ec.code_style() == super::CodeStyle::KtlintOfficial;
        let key = "ktlint_class_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than";
        let default_force = if official { 1 } else { usize::MAX };
        let force = match ec.props.raw(key) {
            None => default_force,
            Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
            Some(v) => match v.parse::<i64>() {
                Ok(x) if x > 0 => x as usize,
                _ => default_force,
            },
        };
        let max = super::spacing2_util::max_line_length(out);
        let max_set = max != i32::MAX;
        let vpl = tree.child(n, K::PrimaryConstructor).and_then(|pc| tree.child(pc, K::ValueParameterList));
        let params: Vec<u32> = vpl.map(|v| tree.children(v).filter(|&c| tree.k(c) == K::ValueParameter).collect()).unwrap_or_default();
        let c = Cls { class: n, vpl, params };
        let wrap = c.params.len() >= force
            || c.params.iter().any(|&p| {
                let (s, e) = super::spacing2_util::psi_range(f, p);
                text(f, s, e).contains(&b'\n')
            })
            || (official && c.params.iter().any(|&p| annotated(f, p)))
            || (max_set && signature_length(f, &c, true) > max)
            || (!max_set && signature_multiline(f, &c))
            || contains_eol_comment(f, &c);
        fix_parameter_list(f, &c, wrap, out);
        fix_super_types(f, &c, wrap, max, out);
        if let Some(body) = tree.child(n, K::ClassBody) {
            if let Some(b) = first_tok(f, body) {
                if prev_leaf_of_tok(f, b).is_none_or(|l| l.text(f) != b" ") {
                    out.ktlint(f.tok(b).start, "Expected a single space before class body");
                }
            }
        }
    }
}

fn node_has_nl(f: &KtFile, n: u32) -> bool {
    let (s, e) = f.span(n);
    !is_empty(f, n) && text(f, s, e).contains(&b'\n')
}

/// A parameter whose modifier list holds an annotation entry (not one inside `@[…]`).
fn annotated(f: &KtFile, p: u32) -> bool {
    let tree = f.tree;
    tree.child(p, K::ModifierList).is_some_and(|m| tree.children(m).any(|c| tree.k(c) == K::AnnotationEntry))
}

fn contains_eol_comment(f: &KtFile, c: &Cls) -> bool {
    let Some(vpl) = c.vpl else { return false };
    let (s, e) = f.span(vpl);
    leaves::comments_in(f, s, e).any(|i| {
        f.lexed.comments[i as usize].kind == crate::kotlin::token::CommentKind::Line && super::comment_util::comment_parent_bound(f, i) == vpl
    })
}

/// Where the header ktlint measures starts: the first modifier keyword (or comment) that is not
/// an annotation or an end-of-line comment, else the `class` keyword.
fn signature_start(f: &KtFile, class: u32) -> u32 {
    let tree = f.tree;
    if let Some(m) = tree.child(class, K::ModifierList) {
        let (ms, me) = f.span(m);
        let mut cur = line_util::leaf_at(f, ms);
        while let Some(l) = cur {
            if l.start(f) >= me {
                break;
            }
            match l {
                Leaf::Ws(..) => {}
                Leaf::Comment(i) if f.lexed.comments[i as usize].kind == crate::kotlin::token::CommentKind::Line => {}
                Leaf::Tok(t) => {
                    // Inside an annotation, or one of the list's own keywords.
                    if is_own(f, m, t) {
                        return f.tok(t).start;
                    }
                    // Skip the whole annotation.
                    let end = match super::tree_util::child_of(f, m, t) {
                        super::tree_util::Elem::Node(a) => tree.tok_end[a as usize] - 1,
                        super::tree_util::Elem::Tok(t) => t,
                    };
                    cur = next_leaf_of_tok(f, end);
                    continue;
                }
                Leaf::Comment(_) => return l.start(f),
            }
            cur = next_leaf(f, l);
        }
        let last = tree.tok_end[m as usize];
        return f.tok(last).start;
    }
    f.tok(tree.tok_start[class as usize]).start
}

/// Where it ends: through the `:` (or, with the super types, the `{` of the body), else the end
/// of the class with the comments it binds.
fn signature_end(f: &KtFile, class: u32, exclude_super_types: bool) -> u32 {
    let tree = f.tree;
    if exclude_super_types {
        if let Some(colon) = super::tree_util::first_own(f, class, T::Colon) {
            return f.tok(colon).end;
        }
    }
    if let Some(b) = tree.child(class, K::ClassBody).and_then(|b| first_tok(f, b)) {
        return f.tok(b).end;
    }
    super::spacing2_util::psi_range(f, class).1
}

/// `indentWithoutNewlinePrefix`: what follows the last line break of the nearest white space
/// before the node that holds one.
fn indent_len(f: &KtFile, start: u32) -> i32 {
    let mut cur = line_util::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        if l.is_ws() {
            let t = l.text(f);
            if let Some(i) = t.iter().rposition(|&b| b == b'\n') {
                return (t.len() - i - 1) as i32;
            }
        }
        cur = prev_leaf(f, l);
    }
    0
}

fn signature_length(f: &KtFile, c: &Cls, exclude_super_types: bool) -> i32 {
    let s = signature_start(f, c.class);
    let e = signature_end(f, c.class, exclude_super_types);
    let len = super::spacing2_util::u16_len(text(f, s, e.max(s))) as i32;
    indent_len(f, psi_start(f, c.class)) + len + dry_run_correction(f, c)
}

fn signature_multiline(f: &KtFile, c: &Cls) -> bool {
    let s = signature_start(f, c.class);
    let e = signature_end(f, c.class, true);
    let mut cur = line_util::leaf_at(f, s);
    while let Some(l) = cur {
        if l.start(f) >= e {
            break;
        }
        let nl = l.text(f).contains(&b'\n');
        if nl && (l.is_ws() || matches!(l, Leaf::Comment(i) if f.lexed.comments[i as usize].kind == crate::kotlin::token::CommentKind::KDoc)) {
            return true;
        }
        cur = next_leaf(f, l);
    }
    false
}

/// The white space before a parameter (before its doc comment, if it has one).
fn ws_before_param(f: &KtFile, p: u32) -> Option<Leaf> {
    let s = psi_start(f, p);
    line_util::leaf_at(f, s).and_then(|l| prev_leaf(f, l)).filter(|l| l.is_ws())
}

fn ws_before_rpar(f: &KtFile, vpl: u32) -> Option<(u32, Leaf)> {
    let rpar = super::tree_util::last_own(f, vpl, T::RPar)?;
    Some((rpar, prev_leaf_of_tok(f, rpar).filter(|l| l.is_ws())?))
}

/// The empty `()` that ktlint calls redundant.
fn redundant_parens(f: &KtFile, c: &Cls) -> Option<u32> {
    let tree = f.tree;
    let vpl = c.vpl?;
    if has_modifier(f, c.class, b"expect") {
        return None;
    }
    let (s, e) = f.span(vpl);
    if leaves::comments_in(f, s, e).next().is_some() {
        return None;
    }
    let first = tree.tok_start[vpl as usize];
    if first > 0 && f.tok(first - 1).kind == T::Ident && f.tok_text(first - 1) == b"constructor" {
        return None;
    }
    // A secondary constructor always has a delegation call in ktlint's tree (an empty one is an
    // implicit call of the primary constructor), so then the `()` stays.
    let delegates = tree.child(c.class, K::ClassBody).and_then(|b| tree.child(b, K::SecondaryConstructor)).is_some();
    if delegates {
        return None;
    }
    Some(vpl)
}

fn has_modifier(f: &KtFile, n: u32, word: &[u8]) -> bool {
    let tree = f.tree;
    tree.child(n, K::ModifierList).is_some_and(|m| super::tree_util::own_toks(f, m).any(|t| f.tok_text(t) == word))
}

fn dry_run_correction(f: &KtFile, c: &Cls) -> i32 {
    let mut corr = 0i32;
    let Some(vpl) = c.vpl else { return 0 };
    if c.params.is_empty() {
        if let Some(v) = redundant_parens(f, c) {
            let (s, e) = f.span(v);
            corr -= super::spacing2_util::u16_len(text(f, s, e)) as i32;
        }
        return corr;
    }
    if let Some(ws) = ws_before_param(f, c.params[0]) {
        corr -= ws.text(f).len() as i32;
    }
    for &p in &c.params[1..] {
        let ws = ws_before_param(f, p);
        if ws.is_none_or(|w| w.text(f) != b" ") {
            corr += 1 - ws.map_or(0, |w| w.text(f).len() as i32);
        }
    }
    if let Some((_, ws)) = ws_before_rpar(f, vpl) {
        corr -= ws.text(f).len() as i32;
    }
    corr
}

fn ws_without_nl_or_none(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_none_or(|l| l.is_ws() && !l.text(f).contains(&b'\n'))
}

fn fix_parameter_list(f: &KtFile, c: &Cls, wrap: bool, out: &mut Sink) {
    let Some(vpl) = c.vpl else { return };
    if c.params.is_empty() {
        if let Some(v) = redundant_parens(f, c) {
            out.ktlint(f.span(v).0, "No parenthesis expected");
        }
        return;
    }
    let first = c.params[0];
    let ws = ws_before_param(f, first);
    if wrap {
        if ws_without_nl_or_none(f, ws) {
            out.ktlint(psi_start(f, first), "Newline expected after opening parenthesis");
        }
    } else if ws.is_some() {
        out.ktlint(psi_start(f, first), "No whitespace expected between opening parenthesis and first parameter name");
    }
    for &p in &c.params[1..] {
        let ws = ws_before_param(f, p);
        if wrap {
            if ws_without_nl_or_none(f, ws) {
                out.ktlint(psi_start(f, p), "Parameter should start on a newline");
            }
        } else if ws.is_none_or(|w| w.text(f) != b" ") {
            out.ktlint(psi_start(f, p), "Single whitespace expected before parameter");
        }
    }
    let rpar = super::tree_util::last_own(f, vpl, T::RPar);
    let ws = rpar.and_then(|r| prev_leaf_of_tok(f, r)).filter(|l| l.is_ws());
    if wrap {
        if let Some(r) = rpar {
            if ws_without_nl_or_none(f, ws) {
                out.ktlint(f.tok(r).start, "Newline expected before closing parenthesis");
            }
        }
    } else if let Some(w) = ws {
        out.ktlint(w.start(f), "No whitespace expected between last parameter and closing parenthesis");
    }
}

fn is_eol_comment(f: &KtFile, l: Option<Leaf>) -> bool {
    matches!(l, Some(Leaf::Comment(i)) if f.lexed.comments[i as usize].kind == crate::kotlin::token::CommentKind::Line)
}

fn fix_super_types(f: &KtFile, c: &Cls, wrapped: bool, max: i32, out: &mut Sink) {
    let tree = f.tree;
    let Some(list) = tree.child(c.class, K::SuperTypeList) else { return };
    let types: Vec<u32> = tree.children(list).collect();
    let Some(&first) = types.first() else { return };
    if tree.k(first) != K::SuperTypeCallEntry {
        if let Some(&call) = types.iter().find(|&&t| tree.k(t) == K::SuperTypeCallEntry) {
            out.ktlint(f.span(call).0, "Super type call must be first super type");
        }
    }
    let ws_before = |t: u32| -> Option<Leaf> { prev_leaf_of_tok(f, tree.tok_start[t as usize]).filter(|l| l.is_ws()) };
    if types.len() == 1 {
        let start = f.span(first).0;
        if wrapped {
            if let Some(w) = ws_before(first) {
                if w.text(f).contains(&b'\n') && !is_eol_comment(f, prev_leaf(f, w)) && w.text(f) != b" " {
                    out.ktlint(start, "Expected single space before the super type");
                }
            }
        } else {
            let ws = ws_before(first);
            if !node_has_nl(f, list) && !(signature_length(f, c, false) > max) {
                if ws.is_none_or(|w| w.text(f) != b" ") {
                    out.ktlint(start, "Expected single space before the super type");
                }
            } else if ws_without_nl_or_none(f, ws) {
                out.ktlint(start, "Super type should start on a newline");
            }
        }
    } else {
        let multiline_constructor = c.vpl.and_then(|v| super::tree_util::last_own(f, v, T::RPar)).is_some_and(|r| {
            let mut p = prev_leaf_of_tok(f, r);
            while let Some(l) = p {
                if !l.is_comment() {
                    break;
                }
                p = prev_leaf(f, l);
            }
            p.is_some_and(|l| l.is_ws_with_newline(f))
        });
        for (i, &t) in types.iter().enumerate() {
            let ws = ws_before(t);
            let start = f.span(t).0;
            if i == 0 && multiline_constructor {
                let after_eol = ws.is_some_and(|w| is_eol_comment(f, prev_leaf(f, w)));
                if !after_eol && ws.is_none_or(|w| w.text(f) != b" ") {
                    out.ktlint(start, "Expected single space before the first super type");
                }
            } else if ws_without_nl_or_none(f, ws) {
                out.ktlint(start, "Super type should start on a newline");
            }
        }
    }
    for &t in &types {
        if tree.k(t) != K::SuperTypeCallEntry {
            continue;
        }
        // White space between the callee and its arguments.
        let Some(args) = tree.child(t, K::ValueArgumentList) else { continue };
        let a = tree.tok_start[args as usize];
        if a == 0 {
            continue;
        }
        let (gs, ge) = (f.tok(a - 1).end, f.tok(a).start);
        let mut cur = line_util::leaf_at(f, gs);
        while let Some(l) = cur {
            if l.start(f) >= ge {
                break;
            }
            if l.is_ws() {
                out.ktlint(l.start(f), "No whitespace expected");
                break;
            }
            cur = next_leaf(f, l);
        }
    }
}
