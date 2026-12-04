//! `standard:function-return-type-spacing` (`FunctionReturnTypeSpacingRule`): no white space
//! before the colon of a function's return type, one space after it (when the line would fit).

use super::spacing2_util::*;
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
        crate::ktlint_meta!("standard:function-return-type-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(colon) = f.own_token(n, T::Colon) else { return };
        if let Some((s, _)) = ws_before(f, colon) {
            out.ktlint(s, "Unexpected whitespace");
        }
        let after = ws_after(f, colon);
        if after.is_some_and(|(s, e)| text(f, s, e) == b" ") {
            return;
        }
        let max = max_line_length(out);
        let back = length_until_newline(f, Leaf::Tok(colon), false);
        let fwd = after.map_or(0, |(s, e)| length_until_newline(f, Leaf::Ws(s, e), true));
        let len = back as i64 + 1 + 1 + fwd as i64;
        if len <= max as i64 {
            out.ktlint(f.tok(colon).start, "Single space expected between colon and return type");
        }
    }
}
