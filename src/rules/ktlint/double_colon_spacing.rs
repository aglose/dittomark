//! `standard:double-colon-spacing` (`SpacingAroundDoubleColonRule`): no white space around `::`
//! (before it, only on the same line, and before a reference without a receiver only if more than
//! one character).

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
        crate::ktlint_meta!("standard:double-colon-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::ColonColon]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let prev = prev_leaf_of_tok(f, t).filter(|l| l.is_ws());
        let next = next_leaf_of_tok(f, t).filter(|l| l.is_ws());
        let same_line = |l: Leaf| !l.is_ws_with_newline(f);
        let before = match prev {
            None => false,
            Some(p) => {
                if inside(f, t, &[K::ClassLiteral]) {
                    true
                } else if inside(f, t, &[K::CallableRef]) {
                    let o = owner(f, t);
                    let first = f.tree.k(o) == K::CallableRef && first_tok(f, o) == Some(t);
                    if first {
                        same_line(p) && p.end(f) - p.start(f) > 1
                    } else {
                        same_line(p)
                    }
                } else {
                    false
                }
            }
        };
        let tk = f.tok(t);
        if before && next.is_some() {
            out.ktlint(tk.start, "Unexpected spacing around \"::\"");
        } else if before {
            out.ktlint(prev.unwrap().start(f), "Unexpected spacing before \"::\"");
        } else if let Some(n) = next {
            out.ktlint(n.start(f), "Unexpected spacing after \"::\"");
        }
    }
}
