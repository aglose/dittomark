//! `standard:no-empty-first-line-in-method-block` (`NoEmptyFirstLineInMethodBlockRule`): a blank
//! line right after a `{` inside a function, other than a class body's.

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
        crate::ktlint_meta!("standard:no-empty-first-line-in-method-block")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LBrace]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let Some((s, e)) = ws_after(f, t) else { return };
        if text(f, s, e).iter().filter(|&&c| c == b'\n').count() < 2 {
            return;
        }
        let o = owner(f, t);
        if f.tree.k(o) == K::ClassBody || !inside(f, t, &[K::Fun]) {
            return;
        }
        out.ktlint(s + 1, "First line in a method block should not be empty");
    }
}
