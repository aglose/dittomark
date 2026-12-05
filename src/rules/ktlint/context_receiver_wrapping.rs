//! `standard:context-receiver-wrapping` (`ContextReceiverWrappingRule`): a `context(…)` list of
//! context receivers is followed by a line break (unless it is the type of a function parameter),
//! and one that does not fit within `max_line_length` puts each receiver, and its `)`, on a line
//! of its own; so does a receiver's type argument list that does not fit.
//!
//! A context receiver here is a `TypeReference` right in the list (PSI's `CONTEXT_RECEIVER`); a
//! list of context parameters is `context-receiver-list-wrapping`'s.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// The settings that make the two context rules differ.
pub struct Kind {
    pub element: K,
    pub after: &'static str,
    pub before_element: &'static str,
    pub before_projection: &'static str,
}

/// `indentWithoutNewlinePrefix`: what follows the last line break of the nearest white space
/// before byte `start` that holds one.
pub fn indent_len(f: &KtFile, start: u32) -> i32 {
    let s = super::enum_wrapping::indent20(f, start);
    super::spacing2_util::u16_len(&s.as_bytes()[1..]) as i32
}

/// `visitContextReceiverList`, with `excluded` telling whether the list is a parameter type ktlint
/// leaves alone.
pub fn visit_list(f: &KtFile, list: u32, kind: &Kind, excluded: bool, max: i32, out: &mut Sink) {
    let tree = f.tree;
    let Some(last) = last_tok(f, list) else { return };
    if !excluded {
        // The next leaf that is code or a line break.
        let mut cur = next_leaf_of_tok(f, last);
        while let Some(l) = cur {
            if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
                break;
            }
            cur = next_leaf(f, l);
        }
        if let Some(l) = cur {
            if !l.is_ws_with_newline(f) {
                out.ktlint(l.start(f), kind.after);
            }
        }
    }
    let (s, e) = f.span(list);
    let t = text(f, s, e);
    if !t.contains(&b'\n') && indent_len(f, s) + super::spacing2_util::u16_len(t) as i32 > max {
        for c in tree.children(list) {
            if tree.k(c) == kind.element {
                out.ktlint(f.span(c).0, kind.before_element);
            }
        }
        if let Some(r) = super::tree_util::last_own(f, list, T::RPar) {
            out.ktlint(f.tok(r).start, "Newline expected before closing parenthesis as max line length is violated");
        }
    }
}

/// `visitContextReceiverTypeArgumentList`.
pub fn visit_type_arguments(f: &KtFile, tal: u32, kind: &Kind, max: i32, out: &mut Sink) {
    let tree = f.tree;
    let Some(p) = tree.parent_of(tal) else { return };
    let (ps, pe) = f.span(p);
    let pt = text(f, ps, pe);
    if pt.contains(&b'\n') || indent_len(f, f.span(tal).0) + super::spacing2_util::u16_len(pt) as i32 <= max {
        return;
    }
    for c in tree.children(tal) {
        if tree.k(c) == K::TypeProjection {
            out.ktlint(f.span(c).0, kind.before_projection);
        }
    }
    if let Some(gt) = super::tree_util::last_own(f, tal, T::Gt) {
        out.ktlint(f.tok(gt).start, "Newline expected before closing angle bracket as max line length is violated");
    }
}

/// The list is the type of a function type that is a parameter's type, in a parameter list whose
/// owner is of one of these kinds (none: any).
pub fn is_parameter_function_type(f: &KtFile, list: u32, owners: &[K]) -> bool {
    let tree = f.tree;
    let up = |n: u32, k: K| tree.parent_of(n).filter(|&p| tree.k(p) == k);
    let Some(vpl) = up(list, K::FunctionType).and_then(|ft| up(ft, K::TypeReference)).and_then(|tr| up(tr, K::ValueParameter)).and_then(|vp| up(vp, K::ValueParameterList)) else {
        return false;
    };
    owners.is_empty() || tree.parent_of(vpl).is_some_and(|o| owners.contains(&tree.k(o)))
}

const KIND: Kind = Kind {
    element: K::TypeReference,
    after: "Expected a newline after the context receiver",
    before_element: "Newline expected before context receiver as max line length is violated",
    before_projection: "Newline expected before context receiver type projection as max line length is violated",
};

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:context-receiver-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ContextReceiverList, K::TypeArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let max = super::spacing2_util::max_line_length(out);
        if tree.k(n) == K::ContextReceiverList {
            if tree.children(n).any(|c| tree.k(c) == K::TypeReference) {
                let excluded = is_parameter_function_type(f, n, &[]);
                visit_list(f, n, &KIND, excluded, max, out);
            }
        } else {
            // Inside a context receiver: a type reference right in a context list.
            let mut x = n;
            while let Some(p) = tree.parent_of(x) {
                if tree.k(p) == K::ContextReceiverList {
                    if tree.k(x) == K::TypeReference {
                        visit_type_arguments(f, n, &KIND, max, out);
                    }
                    return;
                }
                x = p;
            }
        }
    }
}
