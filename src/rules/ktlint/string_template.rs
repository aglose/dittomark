//! `standard:string-template` (`StringTemplateRule`): in `${…}`, a redundant `.toString()` call, and
//! redundant curly braces around a plain name or `this` that is not followed by something that
//! would continue the name.
//!
//! ktlint reports the curly braces at two characters after the start of the entry's previous
//! sibling (the opening quote or the entry before it), not at the braces.

use super::util::*;
use crate::java;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `isPartOfIdentifier`: `_`, or only letters and digits, as Java's `Character.isLetterOrDigit`
/// sees each UTF-16 unit (a character outside the basic plane is two surrogates, neither one).
pub(super) fn is_part_of_identifier(s: &str) -> bool {
    s == "_" || s.chars().all(|c| (c as u32) <= 0xFFFF && java::is_letter_or_digit(c))
}

/// The byte offset `units` UTF-16 units after `off`.
fn advance_units(f: &KtFile, off: u32, units: u32) -> u32 {
    let mut at = off as usize;
    let mut left = units;
    while left > 0 && at < f.src.len() {
        let b = f.src[at];
        let (len, u) = match b {
            0..=0x7F => (1, 1),
            0xC0..=0xDF => (2, 1),
            0xE0..=0xEF => (3, 1),
            _ => (4, 2),
        };
        at += len;
        left = left.saturating_sub(u);
    }
    at as u32
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:string-template")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::LongTemplateEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `.toString()` on the expression.
        if let Some(dq) = tree.child(n, K::DotQualified) {
            let mut kids = tree.children(dq);
            if let (Some(recv), Some(sel), None) = (kids.next(), kids.next(), kids.next()) {
                let dot = tree.tok_start[sel as usize].wrapping_sub(1);
                if tree.k(recv) != K::Super && tree.k(sel) == K::Call && f.text(sel) == b"toString()" && dot < tok_count(f) && f.tok(dot).kind == T::Dot {
                    out.ktlint(f.tok(dot).start, "Redundant \".toString()\" call in string template");
                }
            }
        }
        // Redundant curly braces.
        let text = f.text_str(n);
        let Some(inner) = text.strip_prefix("${").and_then(|t| t.get(..t.len().saturating_sub(1))) else { return };
        if !is_part_of_identifier(inner) {
            return;
        }
        let Some(expr) = tree.first_child(n) else { return };
        if !matches!(tree.k(expr), K::NameRef | K::This) {
            return;
        }
        let Some(parent) = tree.parent_of(n) else { return };
        let next = tree.end[n as usize];
        let closes = if next < tree.end[parent as usize] {
            // The next entry: a literal that cannot continue the name.
            if tree.k(next) != K::LiteralStringEntry {
                return;
            }
            let t = f.text_str(next);
            let Some(c) = t.chars().next() else { return };
            (c as u32) > 0xFFFF || !is_part_of_identifier(&t[..c.len_utf8()])
        } else {
            true
        };
        if !closes {
            return;
        }
        // Two characters after the start of the previous sibling.
        let mut prev_start = None;
        for c in tree.children(parent) {
            if c == n {
                break;
            }
            prev_start = Some(f.span(c).0);
        }
        let start = prev_start.unwrap_or_else(|| f.tok(tree.tok_start[parent as usize]).start);
        out.ktlint(advance_units(f, start, 2), "Redundant curly braces");
    }
}
