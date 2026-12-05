//! `standard:chain-wrapping` (`ChainWrappingRule`): `.`, `?.` and `?:` do not end a line (unless
//! a comment follows `?:` on its line); `*`, `/`, `%`, `&&`, `||`, `+` and `-` do not start one.
//!
//! A `*` after `(`, `,`, `{`, `else`, an operator or a name is taken for a spread and left alone
//! (ktlint's `KtTokens.OPERATIONS` holds `IDENTIFIER`, so `a⏎* b` is not reported); a prefix `+` or
//! `-` is left alone too.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `KtTokens.OPERATIONS`.
fn is_operation(k: T) -> bool {
    matches!(
        k,
        T::As
            | T::AsSafe
            | T::Is
            | T::In
            | T::Dot
            | T::PlusPlus
            | T::MinusMinus
            | T::ExclExcl
            | T::Mul
            | T::Plus
            | T::Minus
            | T::Excl
            | T::Div
            | T::Perc
            | T::Lt
            | T::Gt
            | T::LtEq
            | T::GtEq
            | T::EqEqEq
            | T::ExclEqEq
            | T::EqEq
            | T::ExclEq
            | T::AndAnd
            | T::OrOr
            | T::SafeAccess
            | T::Elvis
            | T::Range
            | T::RangeUntil
            | T::Eq
            | T::MulEq
            | T::DivEq
            | T::PercEq
            | T::PlusEq
            | T::MinusEq
            | T::NotIn
            | T::NotIs
            | T::Ident
    )
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:chain-wrapping")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Dot, T::SafeAccess, T::Elvis, T::Mul, T::Div, T::Perc, T::AndAnd, T::OrOr, T::Plus, T::Minus]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let k = f.tok(t).kind;
        let text = || String::from_utf8_lossy(f.tok_text(t)).into_owned();
        if matches!(k, T::Dot | T::SafeAccess | T::Elvis) {
            if t + 1 >= tok_count(f) {
                return;
            }
            if !prev_leaf_of_tok(f, t + 1).is_some_and(|l| l.is_ws_with_newline(f)) {
                return;
            }
            if k == T::Elvis {
                // Followed by white space on its line or a comment.
                if next_leaf_of_tok(f, t).is_some_and(|l| l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
                    return;
                }
            }
            out.ktlint(f.tok(t).start, format!("Line must not end with \"{}\"", text()));
            return;
        }
        if k == T::Mul && t > 0 {
            let p = f.tok(t - 1).kind;
            if matches!(p, T::LPar | T::Comma | T::LBrace | T::Else) || is_operation(p) {
                return;
            }
        }
        if matches!(k, T::Plus | T::Minus) {
            let o = owner(f, t);
            if f.tree.k(o) == K::OperationRef && f.tree.parent_of(o).is_some_and(|p| f.tree.k(p) == K::Prefix) {
                return;
            }
        }
        if prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
            out.ktlint(f.tok(t).start, format!("Line must not begin with \"{}\"", text()));
        }
    }
}
