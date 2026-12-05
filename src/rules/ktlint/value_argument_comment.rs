//! `standard:value-argument-comment` (`ValueArgumentCommentRule`): a comment (of any kind, a doc
//! comment included) that is a direct child of a value argument.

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
        crate::ktlint_meta!("standard:value-argument-comment")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind == CommentKind::Shebang {
                continue;
            }
            if f.tree.k(comment_parent(f, c)) == K::ValueArgument {
                out.ktlint(
                    cm.start,
                    "A (block or EOL) comment inside or on same line after a 'value_argument' is not allowed. It may be placed on a separate line above.",
                );
            }
        }
    }
}
