//! `standard:unary-op-spacing` (`SpacingAroundUnaryOperatorRule`): no white space between a
//! prefix or postfix operator and its operand.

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
        crate::ktlint_meta!("standard:unary-op-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Prefix, K::Postfix]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let (Some(first), Some(last)) = (first_tok(f, n), last_tok(f, n)) else { return };
        if first == last {
            return;
        }
        // The one gap between the node's own children: after a prefix operator, before a postfix
        // one.
        let t = if f.tree.k(n) == K::Prefix { first + 1 } else { last };
        let mut gap = Vec::new();
        leaves::gap_leaves(f, t, &mut gap);
        if gap.iter().any(|l| l.is_comment()) {
            return;
        }
        if let Some(ws) = gap.first() {
            let text = String::from_utf8_lossy(text(f, f.tok(first).start, f.tok(last).end)).replace('\n', "\\n");
            out.ktlint(ws.start(f), format!("Unexpected spacing in {text}"));
        }
    }
}
