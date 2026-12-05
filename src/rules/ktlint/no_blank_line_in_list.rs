//! `standard:no-blank-line-in-list` (`NoBlankLineInListRule`, ktlint_official only): a blank line
//! in white space that lies in a list (super types, type arguments, type constraints, type
//! parameters, value arguments, value parameters) or right before or after one. Each of the three
//! is its own finding, one character into the white space.

use super::tree_util::{child_of, common_parent, Elem};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn list_name(k: K) -> Option<&'static str> {
    Some(match k {
        K::SuperTypeList => "super type list",
        K::TypeArgumentList => "type argument list",
        K::TypeConstraintList => "type constraint list",
        K::TypeParameterList => "type parameter list",
        K::ValueArgumentList => "value argument list",
        K::ValueParameterList => "value parameter list",
        _ => return None,
    })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-blank-line-in-list")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, t: u32, from: u32, to: u32, out: &mut Sink) {
        // Only a gap with two line breaks can hold a blank line.
        let bytes = text(f, from, to);
        if bytes.iter().filter(|&&c| c == b'\n').count() < 2 || t == 0 || f.tok(t).kind == T::Eof {
            return;
        }
        let mut blanks: Vec<Leaf> = Vec::new();
        let (mut first, mut last) = (None, None);
        each_gap_leaf(f, from, to, |l| {
            if first.is_none() {
                first = Some(l);
            }
            last = Some(l);
            if l.is_ws() && l.text(f).iter().filter(|&&c| c == b'\n').count() >= 2 {
                blanks.push(l);
            }
        });
        if blanks.is_empty() {
            return;
        }
        let tree = f.tree;
        let (a, b) = (t - 1, t);
        let parent = common_parent(f, a, b);
        let prev = child_of(f, parent, a);
        let next = child_of(f, parent, b);
        // Where the white space at the parent's level lies: not in the comments the elements on
        // either side take.
        let lo = match prev {
            Elem::Node(p) if comment_binder(f, p) != Binds::Nothing => {
                let limit = f.tok(b).start;
                trailing_end(f, f.span(p).1, limit)
            }
            _ => from,
        };
        let hi = match next {
            Elem::Node(nx) => psi_start(f, nx).max(from),
            Elem::Tok(_) => to,
        };
        for ws in blanks {
            let (s, e) = (ws.start(f), ws.end(f));
            if s < lo || e > hi {
                continue;
            }
            let at = s + 1;
            if let Some(name) = list_name(tree.k(parent)) {
                out.ktlint(at, format!("Unexpected blank line(s) in {name}"));
            }
            if Some(ws) == last {
                if let Elem::Node(nx) = next {
                    if let Some(name) = list_name(tree.k(nx)) {
                        out.ktlint(at, format!("Unexpected blank line(s) in {name}"));
                    }
                }
            }
            if Some(ws) == first {
                if let Elem::Node(p) = prev {
                    if let Some(name) = list_name(tree.k(p)) {
                        out.ktlint(at, format!("Unexpected blank line(s) in {name}"));
                    }
                }
            }
        }
    }
}
