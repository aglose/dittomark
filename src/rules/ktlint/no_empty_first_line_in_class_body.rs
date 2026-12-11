//! `standard:no-empty-first-line-in-class-body` (`NoEmptyFirstLineInClassBodyRule`, ktlint_official
//! only): a blank line right after the `{` of a class body.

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
        crate::ktlint_meta!("standard:no-empty-first-line-in-class-body")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LBrace]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let o = owner(f, t);
        if f.tree.k(o) != K::ClassBody || first_tok(f, o) != Some(t) {
            return;
        }
        let Some((s, e)) = ws_after(f, t) else { return };
        if text(f, s, e).iter().filter(|&&c| c == b'\n').count() > 1 {
            out.ktlint(s + 1, "Class body should not start with blank line");
            // ktlint emits it while visiting the class body.
            out.sig_visiting(o);
        }
    }
}
