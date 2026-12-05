//! `standard:type-argument-comment` (`TypeArgumentCommentRule`): a block or end-of-line comment
//! inside a type projection, or in a type argument list but not on a line of its own.

use super::comment_util::comment_parent;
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
        crate::ktlint_meta!("standard:type-argument-comment")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if !matches!(cm.kind, CommentKind::Line | CommentKind::Block) {
                continue;
            }
            match f.tree.k(comment_parent(f, c)) {
                K::TypeProjection => out.ktlint(
                    cm.start,
                    "A (block or EOL) comment inside or on same line after a 'type_projection' is not allowed. It may be placed on a separate line above.",
                ),
                K::TypeArgumentList => {
                    if !prev_leaf(f, Leaf::Comment(c)).is_some_and(|l| l.is_ws_with_newline(f)) {
                        out.ktlint(cm.start, "A comment in a 'type_argument_list' is only allowed when placed on a separate line");
                    }
                }
                _ => {}
            }
        }
    }
}
