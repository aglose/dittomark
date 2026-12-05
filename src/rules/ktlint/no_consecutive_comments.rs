//! `standard:no-consecutive-comments` (`NoConsecutiveCommentsRule`, ktlint_official only): a
//! comment whose previous leaf, white space apart, is a comment too. Two end-of-line comments in a
//! row are fine; two block comments, or a doc comment and another comment, are not; comments of
//! different kinds need a blank line between them.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn kind_text(k: CommentKind) -> &'static str {
    match k {
        CommentKind::Line => "an EOL comment",
        CommentKind::Block => "a block comment",
        _ => "a KDoc",
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-consecutive-comments")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        let range = leaves::comments_in(f, from, to);
        let mut prev: Option<u32> = None;
        for c in range {
            let cm = f.lexed.comments[c as usize];
            if cm.kind == CommentKind::Shebang {
                prev = None;
                continue;
            }
            let Some(p) = prev.replace(c) else { continue };
            let pm = f.lexed.comments[p as usize];
            if pm.kind == CommentKind::Shebang {
                continue;
            }
            let (pk, nk) = (pm.kind, cm.kind);
            let msg = if pk == CommentKind::KDoc {
                if nk == CommentKind::KDoc {
                    "a KDoc may not be preceded by a KDoc".to_string()
                } else {
                    format!("{} may not be preceded by a KDoc. Reversed order is allowed though when separated by a newline.", kind_text(nk))
                }
            } else if pk == CommentKind::Block && nk == CommentKind::Block {
                "a block comment may not be preceded by a block comment".to_string()
            } else if pk == CommentKind::Line && nk == CommentKind::Line {
                continue;
            } else {
                // Different kinds: a blank line between them is what is asked for.
                let between = &f.src[pm.end as usize..cm.start as usize];
                if between.iter().filter(|&&b| b == b'\n').count() > 1 {
                    continue;
                }
                format!("{} may not be preceded by {} unless separated by a blank line", kind_text(nk), kind_text(pk))
            };
            out.ktlint(cm.start, msg);
        }
    }
}
