//! `standard:no-blank-lines-in-chained-method-calls` (`NoBlankLinesInChainedMethodCallsRule`):
//! white space holding `\n\n` between the parts of a `a.b` expression (before or after its `.`).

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
        crate::ktlint_meta!("standard:no-blank-lines-in-chained-method-calls")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Dot]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if owner_kind(f, t) != K::DotQualified || t == 0 {
            return;
        }
        for (from, to) in [(f.tok(t - 1).end, f.tok(t).start), (f.tok(t).end, f.tok(t + 1).start)] {
            each_gap_leaf(f, from, to, |l| {
                if let Leaf::Ws(s, _) = l {
                    if l.text(f).windows(2).any(|w| w == b"\n\n") {
                        out.ktlint(s + 1, "Needless blank line(s)");
                    }
                }
            });
        }
    }
}
