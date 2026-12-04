//! `standard:no-blank-line-before-rbrace` (`NoBlankLineBeforeRbraceRule`): a blank line right
//! before a `}`.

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
        crate::ktlint_meta!("standard:no-blank-line-before-rbrace")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::RBrace]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let Some((s, e)) = ws_before(f, t) else { return };
        let b = text(f, s, e);
        // At the end of the first blank line's text.
        let mut breaks = b.iter().enumerate().filter(|(_, &c)| c == b'\n').map(|(i, _)| i);
        if let (Some(_), Some(second)) = (breaks.next(), breaks.next()) {
            out.ktlint(s + second as u32, "Unexpected blank line(s) before \"}\"");
        }
    }
}
