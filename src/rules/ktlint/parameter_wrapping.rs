//! `standard:parameter-wrapping` (`ParameterWrappingRule`): a parameter whose line would pass
//! `max_line_length` is wrapped at the first place that keeps it within: after the `:`, before the
//! type, after the `=`, or before a call that is its default value.
//!
//! Each length is the indent of the parameter's line plus the text from the first leaf of the
//! name's line through the part in question (and the comma after it), cut at a line break. For a
//! parameter without a name (of a function type) ktlint measures from the leaf after the parameter,
//! which counts nothing when the part ends the parameter, and up to the line break otherwise.
//! `property-wrapping` is the same for properties, without the comma.

use super::util::*;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// The sum of the lengths of the leaves from byte `from` up to and including the one ending at
/// byte `through`, stopping at white space with a line break.
fn length_until(f: &KtFile, from: u32, through: u32) -> i32 {
    let mut n = 0;
    let mut cur = super::line_util::leaf_at(f, from);
    while let Some(l) = cur {
        // `takeWhile { prevLeaf != stop }`: a stop before the start is never reached, unless it
        // is the leaf right before it.
        if l.is_ws_with_newline(f) || l.start(f) == through {
            break;
        }
        n += super::spacing2_util::u16_len(l.text(f)) as i32;
        cur = next_leaf(f, l);
    }
    n
}

/// `rearrangeValueParameter` / `rearrangeProperty`; `comma`: the part extends to a comma after it.
pub fn rearrange(f: &KtFile, n: u32, comma: bool, max: i32, out: &mut Sink) {
    let tree = f.tree;
    if max == i32::MAX {
        return;
    }
    let start = psi_start(f, n);
    let base = super::context_receiver_wrapping::indent_len(f, start);
    // From the first leaf of the name's line, or of the node.
    let from = match tree.child(n, K::Name).and_then(|nm| first_tok(f, nm)) {
        Some(id) => {
            let mut l = Leaf::Tok(id);
            loop {
                if l.start(f) <= start {
                    break l.start(f).max(start);
                }
                match prev_leaf(f, l) {
                    Some(p) if p.is_ws_with_newline(f) => break l.start(f),
                    Some(p) => l = p,
                    None => break l.start(f),
                }
            }
        }
        // No name: ktlint starts at the leaves after the node.
        None => super::spacing2_util::psi_range(f, n).1,
    };
    // A part's end, or that of the comma after it.
    let end_or_comma = |end_tok: u32| -> u32 {
        if comma && end_tok + 1 < tok_count(f) && f.tok(end_tok + 1).kind == T::Comma {
            f.tok(end_tok + 1).end
        } else {
            f.tok(end_tok).end
        }
    };
    if let Some(colon) = super::tree_util::first_own(f, n, T::Colon) {
        if base + length_until(f, from, f.tok(colon).end) > max {
            out.ktlint(f.tok(colon).start + 1, "Missing newline after \":\"");
            return;
        }
    }
    if let Some(ty) = tree.child(n, K::TypeReference) {
        if base + length_until(f, from, end_or_comma(tree.tok_end[ty as usize] - 1)) > max {
            let (s, e) = f.span(ty);
            out.ktlint(s - 1, format!("Missing newline before \"{}\"", String::from_utf8_lossy(text(f, s, e))));
            return;
        }
    }
    if let Some(eq) = super::tree_util::first_own(f, n, T::Eq) {
        if base + length_until(f, from, end_or_comma(eq)) > max {
            out.ktlint(f.tok(eq).start + 1, "Missing newline after \"=\"");
            return;
        }
    }
    if let Some(call) = tree.child(n, K::Call) {
        if base + length_until(f, from, end_or_comma(tree.tok_end[call as usize] - 1)) > max {
            let (s, e) = f.span(call);
            out.ktlint(s - 1, format!("Missing newline before \"{}\"", String::from_utf8_lossy(text(f, s, e))));
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:parameter-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ValueParameter]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let max = super::spacing2_util::max_line_length(out);
        rearrange(f, n, true, max, out);
    }
}
