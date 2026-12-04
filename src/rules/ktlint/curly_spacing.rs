//! `standard:curly-spacing` (`SpacingAroundCurlyRule`): white space around `{` and `}`, except
//! where something sticks to them (`({`, `label@{`, `}.`, `})`, …), and no line break before the
//! `{` of a class body or a block.
//!
//! ktlint skips the rule when `indent_size` is `unset` (its indent config is then disabled); the
//! `.editorconfig` reader drops an `unset` property, so that case is not seen here.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn tok_kind(l: Option<Leaf>, f: &KtFile) -> Option<T> {
    match l {
        Some(Leaf::Tok(t)) => Some(f.tok(t).kind),
        _ => None,
    }
}

fn should_not_be_separated(f: &KtFile, l: Option<Leaf>) -> bool {
    matches!(
        tok_kind(l, f),
        Some(
            T::Dot
                | T::Comma
                | T::RBracket
                | T::RPar
                | T::Semi
                | T::SafeAccess
                | T::ExclExcl
                | T::LBracket
                | T::LPar
                | T::ColonColon
                | T::Range
                | T::RangeUntil
        )
    )
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:curly-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LBrace, T::RBrace]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if inside(f, t, &[K::StringTemplate]) {
            return;
        }
        let tk = f.tok(t);
        let prev = prev_leaf_of_tok(f, t);
        let next = next_leaf_of_tok(f, t);
        let is_ws = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws());
        let ws_same_line = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws() && !l.is_ws_with_newline(f));
        let (before, after);
        if tk.kind == T::LBrace {
            let o = owner(f, t);
            let in_lambda = f.tree.k(o) == K::FunctionLiteral && f.tree.parent_of(o).is_some_and(|p| f.tree.k(p) == K::Lambda);
            let pk = tok_kind(prev, f);
            before = is_ws(prev) || pk == Some(T::At) || (matches!(pk, Some(T::LPar | T::LBracket)) && in_lambda);
            after = is_ws(next) || tok_kind(next, f) == Some(T::RBrace);
            if ws_same_line(prev) && matches!(tok_kind(prev_leaf(f, prev.unwrap()), f), Some(T::LPar | T::At)) {
                out.ktlint(tk.start, "Unexpected space before \"{\"");
            }
            if prev.is_some_and(|l| l.is_ws_with_newline(f)) && matches!(f.tree.k(o), K::ClassBody | K::Block) {
                out.ktlint(tk.start, "Unexpected newline before \"{\"");
            }
        } else {
            before = is_ws(prev) || tok_kind(prev, f) == Some(T::LBrace);
            after = next.is_none() || is_ws(next) || should_not_be_separated(f, next);
            if ws_same_line(next) && should_not_be_separated(f, next_leaf(f, next.unwrap())) {
                out.ktlint(tk.start, "Unexpected space after \"}\"");
            }
        }
        let c = if tk.kind == T::LBrace { '{' } else { '}' };
        if !before && !after {
            out.ktlint(tk.start, format!("Missing spacing around \"{c}\""));
        } else if !before {
            out.ktlint(tk.start, format!("Missing spacing before \"{c}\""));
        } else if !after {
            out.ktlint(tk.start + 1, format!("Missing spacing after \"{c}\""));
        }
    }
}
