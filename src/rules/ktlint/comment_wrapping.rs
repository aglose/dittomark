//! `standard:comment-wrapping` (`CommentWrappingRule`): a block comment may not share its line
//! with other elements on both sides, may not start after code and run over several lines, and
//! may not be followed by code on its last line.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `isWhitespaceWithNewlineOrNull`.
fn nl_or_none(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_none_or(|l| l.is_ws_with_newline(f))
}

fn ws_no_newline(f: &KtFile, l: Option<Leaf>) -> Option<Leaf> {
    l.filter(|l| l.is_ws() && !l.is_ws_with_newline(f))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:comment-wrapping")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::Block {
                continue;
            }
            let me = Leaf::Comment(c);
            // ktlint emits while visiting the comment.
            let emitted = out.raw.len();
            let before = ws_no_newline(f, prev_leaf(f, me)).unwrap_or(me);
            let after = ws_no_newline(f, next_leaf(f, me)).unwrap_or(me);
            let before_prev = prev_leaf(f, before);
            let after_next = next_leaf(f, after);
            let multiline = f.src[cm.start as usize..cm.end as usize].contains(&b'\n');
            let a = !nl_or_none(f, before_prev);
            let b = !nl_or_none(f, after_next);
            if a && b {
                if multiline {
                    out.ktlint(
                        cm.start,
                        "A block comment starting on same line as another element and ending on another line before another element is disallowed",
                    );
                } else if before_prev.and_then(Leaf::tok).is_some_and(|t| f.tok(t).kind == T::LBrace)
                    && after_next.and_then(Leaf::tok).is_some_and(|t| f.tok(t).kind == T::RBrace)
                {
                    // `{ /* comment */ }`
                } else {
                    out.ktlint(cm.start, "A block comment in between other elements on the same line is disallowed");
                }
                visiting(out, emitted, cm.start, cm.end);
                continue;
            }
            if a && multiline {
                out.ktlint(cm.start, "A block comment after any other element on the same line must be separated by a new line");
            }
            if b {
                out.ktlint(after_next.unwrap().start(f), "A block comment may not be followed by any other element on that same line");
            }
            visiting(out, emitted, cm.start, cm.end);
        }
    }
}

/// The findings from `from` on were emitted while ktlint was visiting the leaf at these bytes.
fn visiting(out: &mut Sink, from: usize, start: u32, end: u32) {
    for r in &mut out.raw[from..] {
        r.alt = (start, end);
    }
}
