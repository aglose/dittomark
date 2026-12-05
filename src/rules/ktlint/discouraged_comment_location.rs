//! `standard:discouraged-comment-location` (`DiscouragedCommentLocationRule`): in ktlint 1.8.0 the
//! rule's class only calls its parent's `beforeVisitChildNodes`; its checks moved to
//! `type-argument-comment`, `type-parameter-comment`, `value-argument-comment` and
//! `value-parameter-comment`. It reports nothing, so this rule does too.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:discouraged-comment-location")
    }
}
