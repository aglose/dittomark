//! `standard:no-unit-return` (`NoUnitReturnRule`): a function with a block body that declares
//! `Unit` as its return type.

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
        crate::ktlint_meta!("standard:no-unit-return")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::TypeReference]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if f.text(n) != b"Unit" || tree.parent_of(n).map(|p| tree.k(p)) != Some(K::Fun) {
            return;
        }
        // The next code sibling is the body block (its first child is `{`).
        let Some(last) = last_tok(f, n) else { return };
        let Some(next) = next_code(f, last) else { return };
        let o = owner(f, next);
        if f.tok(next).kind == T::LBrace && tree.k(o) == K::Block && tree.parent_of(o) == tree.parent_of(n) {
            out.ktlint(f.span(n).0, "Unnecessary \"Unit\" return type");
        }
    }
}
