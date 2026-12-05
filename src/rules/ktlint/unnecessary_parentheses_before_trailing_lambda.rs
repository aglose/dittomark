//! `standard:unnecessary-parentheses-before-trailing-lambda`
//! (`UnnecessaryParenthesesBeforeTrailingLambdaRule`): `()` and nothing else (no white space, no
//! comment) as the argument list of a call that a lambda follows, unless the call itself follows a
//! call.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:unnecessary-parentheses-before-trailing-lambda")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ValueArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if f.text(n) != b"()" {
            return;
        }
        let Some(parent) = tree.parent_of(n) else { return };
        // The next sibling is the lambda argument; the previous one is not a call.
        let next = tree.end[n as usize];
        if next >= tree.end[parent as usize] || tree.k(next) != K::LambdaArgument {
            return;
        }
        let prev = tree.children(parent).take_while(|&c| c != n).last();
        if prev.is_some_and(|p| tree.k(p) == K::Call) {
            return;
        }
        if tree.ancestor(n, &[K::Call]).is_none() {
            return;
        }
        out.ktlint(f.span(n).0, "Empty parentheses in function call followed by lambda are unnecessary");
    }
}
