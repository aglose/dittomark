//! `standard:property-wrapping` (`PropertyWrappingRule`): a property whose line would pass
//! `max_line_length` is wrapped at the first place that keeps it within: after the `:`, before the
//! (first) type, after the `=`, or before a call that is its initializer. See `parameter-wrapping`.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:property-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let max = super::spacing2_util::max_line_length(out);
        super::parameter_wrapping::rearrange(f, n, false, max, out);
    }
}
