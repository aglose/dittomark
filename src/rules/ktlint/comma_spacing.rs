//! `standard:comma-spacing` (`SpacingAroundCommaRule`): no white space before a `,`, and some
//! after it unless a `)`, `]` or `>` follows.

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
        crate::ktlint_meta!("standard:comma-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Comma]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if inside(f, t, &[K::StringTemplate]) {
            return;
        }
        if let Some(Leaf::Ws(s, _)) = prev_leaf_of_tok(f, t) {
            out.ktlint(s, "Unexpected spacing before \",\"");
        }
        match next_leaf_of_tok(f, t) {
            None | Some(Leaf::Ws(..)) => {}
            Some(Leaf::Tok(n)) if matches!(f.tok(n).kind, T::RPar | T::RBracket | T::Gt) => {}
            Some(_) => out.ktlint(f.tok(t).start + 1, "Missing spacing after \",\""),
        }
    }
}
