//! `standard:kdoc-wrapping` (`KdocWrappingRule`): a doc comment starts its line and ends its line.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:kdoc-wrapping")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::KDoc {
                continue;
            }
            let me = Leaf::Comment(c);
            // ktlint emits while visiting the KDoc.
            let emitted = out.raw.len();
            // (The byte-order mark is not part of ktlint's text: nothing precedes the first leaf.)
            let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
            if cm.start > bom && prev_leaf(f, me).is_some_and(|l| !l.is_ws_with_newline(f)) {
                out.ktlint(cm.start, "A KDoc comment after any other element on the same line must be separated by a new line");
            }
            if let Some(n) = next_leaf(f, me).filter(|l| !l.is_ws_with_newline(f)) {
                out.ktlint(n.start(f), "A KDoc comment may not be followed by any other element on that same line");
            }
            for r in &mut out.raw[emitted..] {
                r.alt = (cm.start, cm.end);
            }
        }
    }
}
