//! `standard:paren-spacing` (`SpacingAroundParensRule`): no white space after `(`, before `)`, or
//! between a name and its argument or parameter list; a line break after `(` or before `)` only
//! when the rest of the list is not on one line.
//!
//! ktlint walks the parenthesis's siblings in the AST; here they are the elements of the node that
//! owns the parenthesis token (its own tokens and its children), and the gaps between them.

use super::spacing2_util::*;
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// The elements of node `o`, as token ranges `[start, end)`: its own tokens and its children.
fn elements(f: &KtFile, o: u32) -> Vec<(u32, u32)> {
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
                    out.push((t, ce));
                    t = ce;
                }
                continue;
            }
        }
        out.push((t, t + 1));
        t += 1;
    }
    out
}

/// Whether element `e` is an own `(` (or `)`) of its node.
fn is_own(f: &KtFile, e: (u32, u32), kind: T) -> bool {
    e.1 == e.0 + 1 && f.tok(e.0).kind == kind
}

/// `hasNoNewlineAfterLpar`: the white space before `p` (a sibling) holds a line break, does not
/// follow a `(` directly, and nothing between it and the `(` of the same node before it (or the
/// node's start) holds one.
fn has_no_newline_after_lpar(f: &KtFile, o: u32, p: u32, ws: (u32, u32)) -> bool {
    if p == f.tree.tok_start[o as usize] || !text(f, ws.0, ws.1).contains(&b'\n') {
        return false;
    }
    if let Some(Leaf::Tok(q)) = prev_leaf(f, Leaf::Ws(ws.0, ws.1)) {
        if f.tok(q).kind == T::LPar && owner(f, q) == o {
            return false;
        }
    }
    let els = elements(f, o);
    let mut from = f.tok(f.tree.tok_start[o as usize]).start;
    for &e in &els {
        if e.0 >= p {
            break;
        }
        if is_own(f, e, T::LPar) {
            from = f.tok(e.0).end;
        }
    }
    from >= ws.0 || !text(f, from, ws.0).contains(&b'\n')
}

/// `hasNoOtherNewlineBeforeRpar`: after the white space following `(` (which holds a line break),
/// no sibling up to the node's `)` is white space holding a line break.
fn has_no_other_newline_before_rpar(f: &KtFile, o: u32, p: u32, ws: (u32, u32)) -> bool {
    // White space the parser binds into a child (with a doc comment before a parameter) is not a
    // sibling.
    let bound = bound_children(f, o);
    // The rest of the gap after `(`.
    let mut l = next_leaf(f, Leaf::Ws(ws.0, ws.1));
    while let Some(x) = l {
        if x.tok().is_some() {
            break;
        }
        if x.is_ws_with_newline(f) && !inside_any(f, x, &bound) {
            return false;
        }
        l = next_leaf(f, x);
    }
    let els = elements(f, o);
    let mut seen_first = false;
    for &e in &els {
        if e.0 <= p {
            continue;
        }
        if !seen_first {
            // The element right after `(`: its gap was checked above.
            seen_first = true;
            if is_own(f, e, T::RPar) {
                return true;
            }
            continue;
        }
        let mut found = Vec::new();
        leaves::gap_leaves(f, e.0, &mut found);
        if found.iter().any(|&x| x.is_ws_with_newline(f) && !inside_any(f, x, &bound)) {
            return false;
        }
        if is_own(f, e, T::RPar) {
            return true;
        }
    }
    true
}

fn before(f: &KtFile, p: u32, o: u32) -> bool {
    let kind = f.tok(p).kind;
    let Some(prev) = prev_leaf_of_tok(f, p) else { return false };
    let Leaf::Ws(s, e) = prev else { return false };
    if prev.is_ws_with_newline(f) {
        return has_no_newline_after_lpar(f, o, p, (s, e));
    }
    let tree = f.tree;
    let before_ws = prev_leaf(f, prev);
    if kind == T::LPar {
        if !matches!(tree.k(o), K::ValueParameterList | K::ValueArgumentList) {
            return false;
        }
        let q = match before_ws {
            Some(Leaf::Tok(q)) => q,
            // A comment after `constructor` lies in the primary constructor.
            Some(c @ Leaf::Comment(_)) => {
                return tree.parent_of(o).is_some_and(|pc| tree.k(pc) == K::PrimaryConstructor && c.start(f) > f.span(pc).0);
            }
            _ => return false,
        };
        let qk = f.tok(q).kind;
        let qo = owner(f, q);
        let ident = qk == T::Ident
            && matches!(tree.k(qo), K::Name | K::NameRef)
            && tree.parent_of(o).map_or(true, |pp| tree.k(pp) != K::FunctionType);
        let sup = qk == T::Super;
        let ctor = tree.k(qo) == K::PrimaryConstructor;
        let super_call = tree.parent_of(o).is_some_and(|pp| tree.k(pp) == K::SuperTypeCallEntry);
        ident || sup || ctor || super_call
    } else {
        !matches!(before_ws, Some(Leaf::Tok(q)) if f.tok(q).kind == T::LPar && owner(f, q) == o)
    }
}

fn after(f: &KtFile, p: u32, o: u32) -> bool {
    if f.tok(p).kind != T::LPar {
        return false;
    }
    let Some(n) = next_leaf_of_tok(f, p) else { return false };
    if let Leaf::Ws(s, e) = n {
        if n.is_ws_with_newline(f) && has_no_other_newline_before_rpar(f, o, p, (s, e)) {
            return true;
        }
    }
    if next_leaf(f, n).is_some_and(|x| x.is_comment()) {
        return false;
    }
    match n {
        Leaf::Ws(..) if !n.is_ws_with_newline(f) => true,
        Leaf::Ws(..) => matches!(next_leaf(f, n), Some(Leaf::Tok(r)) if f.tok(r).kind == T::RPar),
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:paren-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LPar, T::RPar]
    }

    fn token(&self, f: &KtFile, p: u32, out: &mut Sink) {
        let o = owner(f, p);
        let b = before(f, p, o);
        let a = after(f, p, o);
        let paren = if f.tok(p).kind == T::LPar { "(" } else { ")" };
        if b && a {
            out.ktlint(f.tok(p).start, &format!("Unexpected spacing around \"{paren}\""));
        } else if b {
            let s = prev_leaf_of_tok(f, p).map_or(f.tok(p).start, |l| l.start(f));
            out.ktlint(s, &format!("Unexpected spacing before \"{paren}\""));
        } else if a {
            out.ktlint(f.tok(p).start + 1, &format!("Unexpected spacing after \"{paren}\""));
        }
    }
}
