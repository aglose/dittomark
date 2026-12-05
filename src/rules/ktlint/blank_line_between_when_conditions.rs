//! `standard:blank-line-between-when-conditions` (`BlankLineBetweenWhenConditions`): when an entry
//! of a `when` spans lines or follows a comment (and `ij_kotlin_line_break_after_multiline_when_entry`
//! is not `false`), a blank line between every two entries; otherwise none. Reported one
//! character into the first white space after the code before an entry.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// The first white space leaf after token `t` (`nextLeaf { it.isWhiteSpace() }`), up to token `end`.
fn first_ws_after(f: &KtFile, t: u32, end: u32) -> Option<Leaf> {
    let mut j = t;
    while j < end {
        let from = f.tok(j).end;
        let to = f.tok(j + 1).start;
        let mut found = None;
        each_gap_leaf(f, from, to, |l| {
            if found.is_none() && l.is_ws() {
                found = Some(l);
            }
        });
        if found.is_some() {
            return found;
        }
        j += 1;
    }
    None
}

fn newlines(f: &KtFile, l: Leaf) -> usize {
    l.text(f).iter().filter(|&&c| c == b'\n').count()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:blank-line-between-when-conditions")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let entries: Vec<u32> = tree.children(n).filter(|&c| tree.k(c) == K::WhenEntry && !is_empty(f, c)).collect();
        let multiline = entries.iter().any(|&e| {
            let (s, en) = f.span(e);
            if text(f, s, en).contains(&b'\n') {
                return true;
            }
            // Preceded by a comment: the sibling before it, white space aside.
            let mut l = prev_leaf_of_tok(f, tree.tok_start[e as usize]);
            while let Some(x) = l {
                if !x.is_ws() {
                    break;
                }
                l = prev_leaf(f, x);
            }
            l.is_some_and(|x| x.is_comment())
        });
        let add = multiline && super::props(out).bool("ij_kotlin_line_break_after_multiline_when_entry", true);
        let end = tree.tok_end[n as usize];
        for &e in entries.iter().skip(1) {
            let Some(t) = tree.tok_start[e as usize].checked_sub(1) else { continue };
            let Some(ws) = first_ws_after(f, t, end) else { continue };
            let blank = newlines(f, ws) > 1;
            if add && !blank {
                out.ktlint(ws.start(f) + 1, "Add a blank line between all when-conditions in case at least one multiline when-condition is found in the statement");
            } else if !add && blank {
                out.ktlint(ws.start(f) + 1, "Unexpected blank lines between when-condition if all when-conditions are single lines");
            }
        }
    }
}
