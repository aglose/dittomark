//! `standard:value-parameter-comment` (`ValueParameterCommentRule`): a comment that is a direct
//! child of a value parameter, unless it is the doc comment that starts the parameter.

use super::comment_util::comment_parent;
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:value-parameter-comment")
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
            let p = comment_parent(f, c);
            if f.tree.k(p) != K::ValueParameter {
                continue;
            }
            // The doc comment that is the parameter's first child.
            if cm.kind == CommentKind::KDoc && psi_start(f, p) == cm.start {
                continue;
            }
            out.ktlint(
                cm.start,
                "A comment inside or on same line after a 'value_parameter' is not allowed. It may be placed on a separate line above.",
            );
        }
    }
}
