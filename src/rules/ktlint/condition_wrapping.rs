//! `standard:condition-wrapping` (`ConditionWrappingRule`): deprecated in ktlint 1.8.0 in favour of
//! `expression-operand-wrapping`; its class only calls its parent's `beforeVisitChildNodes`, so it
//! reports nothing, and neither does this rule.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:condition-wrapping")
    }
}
