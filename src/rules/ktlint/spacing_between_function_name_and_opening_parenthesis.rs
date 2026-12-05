//! `standard:spacing-between-function-name-and-opening-parenthesis`
//! (`SpacingBetweenFunctionNameAndOpeningParenthesisRule`): white space after a function's name.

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
        crate::ktlint_meta!("standard:spacing-between-function-name-and-opening-parenthesis")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = f.tree.child(n, K::Name) else { return };
        let Some(t) = first_tok(f, name) else { return };
        // The white space is the name's next sibling only when something of the function follows.
        if t + 1 >= f.tree.tok_end[n as usize] {
            return;
        }
        if let Some((s, _)) = ws_after(f, t) {
            out.ktlint(s, "Unexpected whitespace");
        }
    }
}
