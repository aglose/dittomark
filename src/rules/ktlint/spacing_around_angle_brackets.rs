//! `standard:spacing-around-angle-brackets` (`SpacingAroundAngleBracketsRule`): no white space
//! around the `<` and before the `>` of type parameter and type argument lists, except one line
//! break.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// More than the last line of white space: more than one line break.
fn more_than_last_line(text: &[u8]) -> bool {
    text.iter().filter(|&&b| b == b'\n').count() > 1
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:spacing-around-angle-brackets")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::TypeParameterList, K::TypeArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let (Some(open), Some(close)) = (first_tok(f, n), last_tok(f, n)) else { return };
        if f.tok(open).kind != T::Lt || f.tok(close).kind != T::Gt || open == close {
            return;
        }
        if let Some(ws @ Leaf::Ws(s, _)) = prev_leaf_of_tok(f, open) {
            let allowed = matches!(prev_leaf(f, ws), Some(Leaf::Tok(p)) if matches!(f.tok(p).kind, T::Val | T::Var | T::Fun));
            if !allowed {
                out.ktlint(s, "Unexpected spacing before \"<\"");
            }
        }
        if let Some(ws @ Leaf::Ws(s, _)) = next_leaf_of_tok(f, open) {
            let t = ws.text(f);
            if !t.contains(&b'\n') {
                out.ktlint(s, "Unexpected spacing after \"<\"");
            } else if more_than_last_line(t) {
                out.ktlint(s, "Single newline expected after \"<\"");
            }
        }
        if let Some(ws @ Leaf::Ws(s, _)) = prev_leaf_of_tok(f, close) {
            let t = ws.text(f);
            if !t.contains(&b'\n') {
                out.ktlint(s, "Unexpected spacing before \">\"");
            } else if more_than_last_line(t) {
                out.ktlint(s, "Single newline expected before \">\"");
            }
        }
    }
}
