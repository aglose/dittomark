//! `standard:modifier-list-spacing` (`ModifierListSpacingRule`): one space after each modifier,
//! one space or line break after an annotation, a line break after a context receiver list.
//!
//! ktlint looks, after each child of a modifier list and after the list itself, for the next
//! sibling that is white space not followed by a comment. Only the white space in the gap right
//! after the element is considered here: when that gap holds none, ktlint goes on to later
//! siblings (white space after the next token), which this port leaves out.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    Annotation,
    ContextReceivers,
    Other,
}

/// The first white space of the gap starting at `l` that is not followed by a comment.
fn select(f: &KtFile, mut l: Option<Leaf>) -> Option<(u32, u32)> {
    while let Some(x) = l {
        match x {
            Leaf::Tok(_) => return None,
            Leaf::Ws(s, e) => {
                if !next_leaf(f, x).is_some_and(|y| y.is_comment()) {
                    return Some((s, e));
                }
            }
            Leaf::Comment(_) => {}
        }
        l = next_leaf(f, x);
    }
    None
}

fn check(f: &KtFile, first: Option<Leaf>, what: What, out: &mut Sink) {
    let Some((s, e)) = select(f, first) else { return };
    let ws = text(f, s, e);
    let nl = ws.contains(&b'\n');
    if nl && prev_leaf(f, Leaf::Ws(s, e)).is_some_and(|p| p.is_comment()) {
        return;
    }
    match what {
        What::Annotation => {
            if ws.windows(2).any(|w| w == b"\n\n") {
                out.ktlint(s, "Single newline expected after annotation");
            } else if !nl && ws != b" " {
                out.ktlint(s, "Single whitespace or newline expected after annotation");
            }
        }
        What::ContextReceivers => {
            if !nl {
                out.ktlint(s, "Single newline expected after context receiver list");
            }
        }
        What::Other => {
            if ws != b" " {
                out.ktlint(s, "Single whitespace expected after modifier");
            }
        }
    }
}

fn what(k: K) -> What {
    match k {
        K::AnnotationEntry | K::Annotation => What::Annotation,
        K::ContextReceiverList => What::ContextReceivers,
        _ => What::Other,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:modifier-list-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ModifierList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let (start, end) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
        if end <= start {
            return;
        }
        // The list's elements: (last token, kind).
        let mut elems: Vec<(u32, What)> = Vec::new();
        let mut kids = tree.children(n).peekable();
        let mut t = start;
        while t < end {
            if let Some(&c) = kids.peek() {
                if tree.tok_start[c as usize] <= t {
                    kids.next();
                    let ce = tree.tok_end[c as usize];
                    if ce > t {
                        elems.push((ce - 1, what(tree.k(c))));
                        t = ce;
                    }
                    continue;
                }
            }
            elems.push((t, What::Other));
            t += 1;
        }
        let last_what = elems.last().map(|e| e.1).unwrap_or(What::Other);
        for (i, &(last, w)) in elems.iter().enumerate() {
            if i + 1 == elems.len() {
                break;
            }
            check(f, next_leaf_of_tok(f, last), w, out);
            // Comments between this element and the next are children too.
            let next = last + 1;
            let (from, to) = leaves::gap_before(f, next);
            for c in leaves::comments_in(f, from, to) {
                check(f, next_leaf(f, Leaf::Comment(c)), What::Other, out);
            }
        }
        // The list itself, when something of its parent follows.
        let Some(p) = tree.parent_of(n) else { return };
        if end < tree.tok_end[p as usize] {
            check(f, next_leaf_of_tok(f, end - 1), last_what, out);
        }
    }
}
