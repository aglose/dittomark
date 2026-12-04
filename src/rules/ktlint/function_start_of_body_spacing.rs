//! `standard:function-start-of-body-spacing` (`FunctionStartOfBodySpacingRule`): one space around
//! the `=` of an expression body, one space before a block body's `{`.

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
        crate::ktlint_meta!("standard:function-start-of-body-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if let Some(eq) = f.own_token(n, T::Eq) {
            match prev_leaf_of_tok(f, eq) {
                Some(l @ Leaf::Ws(s, _)) => {
                    if l.text(f) != b" " {
                        out.ktlint(s, "Unexpected whitespace");
                    }
                }
                _ => out.ktlint(f.tok(eq).start, "Expected a single white space before assignment of expression body"),
            }
            let ok = matches!(next_leaf_of_tok(f, eq), Some(l @ Leaf::Ws(..)) if l.text(f) == b" " || l.text(f).contains(&b'\n'));
            if !ok {
                out.ktlint(f.tok(eq).start, "Expected a single white space between assignment and expression body on same line");
            }
        }
        if let Some(block) = f.tree.child(n, K::Block) {
            let Some(first) = first_tok(f, block) else { return };
            let ok = matches!(prev_leaf_of_tok(f, first), Some(l @ Leaf::Ws(..)) if l.text(f) == b" ");
            if !ok {
                out.ktlint(f.tok(first).start, "Expected a single white space before start of function body");
            }
        }
    }
}
