//! `standard:op-spacing` (`SpacingAroundOperatorsRule`): white space around binary operators,
//! assignments, `->`, `?:` and infix function names (not around unary operators, a spread `*`,
//! type brackets or a star projection, nor in imports).

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const OPERATORS: &[T] = &[
    T::AndAnd,
    T::Arrow,
    T::Div,
    T::DivEq,
    T::Elvis,
    T::Eq,
    T::EqEq,
    T::EqEqEq,
    T::ExclEq,
    T::ExclEqEq,
    T::Gt,
    T::GtEq,
    T::Lt,
    T::LtEq,
    T::Minus,
    T::MinusEq,
    T::Mul,
    T::MulEq,
    T::OrOr,
    T::Perc,
    T::PercEq,
    T::Plus,
    T::PlusEq,
];

fn check(f: &KtFile, t: u32, out: &mut Sink) {
    let before = prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws());
    let after = next_leaf_of_tok(f, t).is_some_and(|l| l.is_ws());
    let tk = f.tok(t);
    let text = String::from_utf8_lossy(tk.text(f.src));
    if !before && !after {
        out.ktlint(tk.start, format!("Missing spacing around \"{text}\""));
    } else if !before {
        out.ktlint(tk.start, format!("Missing spacing before \"{text}\""));
    } else if !after {
        out.ktlint(tk.end, format!("Missing spacing after \"{text}\""));
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:op-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        OPERATORS
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let o = owner(f, t);
        if f.tree.k(o) == K::OperationRef {
            if f.tree.parent_of(o).is_some_and(|p| f.tree.k(p) == K::Prefix) {
                return;
            }
        } else {
            if matches!(f.tok(t).kind, T::Lt | T::Gt | T::Mul) {
                return;
            }
            if inside(f, t, &[K::ImportDirective]) {
                return;
            }
        }
        check(f, t, out);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::OperationRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // An infix function's name.
        let Some(t) = first_tok(f, n) else { return };
        if f.tok(t).kind != T::Ident || f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Prefix) {
            return;
        }
        check(f, t, out);
    }
}
