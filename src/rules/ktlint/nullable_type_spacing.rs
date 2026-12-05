//! `standard:nullable-type-spacing` (`NullableTypeSpacingRule`): white space before the `?` of a
//! nullable type.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:nullable-type-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Quest]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if let Some((s, _)) = ws_before(f, t) {
            out.ktlint(s, "Unexpected whitespace");
        }
    }
}
