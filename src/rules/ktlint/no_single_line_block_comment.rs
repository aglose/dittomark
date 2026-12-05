//! `standard:no-single-line-block-comment` (`NoSingleLineBlockCommentRule`, ktlint_official only):
//! a block comment on one line that ends its line (or the file), which an end-of-line comment can
//! replace.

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
        crate::ktlint_meta!("standard:no-single-line-block-comment")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::Block || f.src[cm.start as usize..cm.end as usize].contains(&b'\n') {
                continue;
            }
            let mut last = Leaf::Comment(c);
            // The white space without a line break after it is skipped over.
            if let Some(l @ Leaf::Ws(..)) = next_leaf(f, last) {
                if !l.is_ws_with_newline(f) {
                    last = l;
                }
            }
            let hit = match next_leaf(f, last) {
                None => true,
                Some(l) => l.is_ws_with_newline(f),
            };
            if hit {
                out.ktlint(cm.start, "Replace the block comment with an EOL comment");
            }
        }
    }
}
