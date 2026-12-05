//! `standard:trailing-comma-on-declaration-site` (`TrailingCommaOnDeclarationSiteRule`): a trailing
//! comma in a multiline parameter list, type parameter list, destructuring declaration, lambda
//! parameter list, `when` entry (of a `when` with a subject) and enum entry list, as
//! `ij_kotlin_allow_trailing_comma` wants it (on by default, off for `android_studio`), and none
//! in one on one line.
//!
//! Multiline is: for a lambda, a line break from its parameters to its arrow; for a `when` entry,
//! from its start to its arrow; for a destructuring declaration, between its parentheses; for an
//! enum class, anywhere in the class (its comments included); else anywhere in the list. An
//! entry with a guard is never reported.

use super::trailing_comma::*;
use super::util::*;
use super::CodeStyle;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// The text range of a declaration in the compiler's tree: with the comments its binders give it.
fn decl_span(f: &KtFile, n: u32) -> (u32, u32) {
    let start = psi_start(f, n);
    let mut end = f.span(n).1;
    if comment_binder(f, n) != Binds::Nothing {
        let limit = f.tok(f.tree.tok_end[n as usize].min(f.lexed.toks.len() as u32 - 1)).start;
        end = trailing_end(f, end, limit);
    }
    (start, end)
}

/// The arrow of a lambda: right after its parameter list.
fn lambda_arrow(f: &KtFile, lit: u32) -> Option<(u32, u32)> {
    let params = f.tree.child(lit, K::ValueParameterList)?;
    let a = f.tree.tok_end[params as usize];
    (a < f.tree.tok_end[lit as usize] && f.tok(a).kind == T::Arrow).then_some((params, a))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:trailing-comma-on-declaration-site")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::DestructuringDeclaration, K::FunctionLiteral, K::TypeParameterList, K::ValueParameterList, K::WhenEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let p = super::props(out);
        let allow = p.bool("ij_kotlin_allow_trailing_comma", p.code_style() != CodeStyle::AndroidStudio);
        match tree.k(n) {
            K::Class => {
                let enum_kw = tree.child(n, K::ModifierList).is_some_and(|m| own_toks(f, m).any(|t| f.tok(t).soft() == Soft::Enum));
                if !enum_kw {
                    return;
                }
                let Some(body) = tree.child(n, K::ClassBody) else { return };
                let entries: Vec<u32> = tree.children(body).filter(|&c| tree.k(c) == K::EnumEntry).collect();
                let Some(&last) = entries.last() else { return };
                let close = match first_own(f, last, T::Semi) {
                    Some(s) => s,
                    None => match last_tok(f, body) {
                        Some(t) => t,
                        None => return,
                    },
                };
                let (s, e) = decl_span(f, n);
                let multiline = has_newline(f, s, e);
                if !allow && f.tok(close).kind == T::RBrace {
                    report(f, n, close, multiline, false, out);
                } else {
                    let same_line = entries.len() >= 2 && {
                        let a = entries[entries.len() - 2];
                        let (s, _) = decl_span(f, a);
                        let (_, e) = decl_span(f, last);
                        !has_newline(f, s, e)
                    };
                    if !same_line {
                        report(f, n, close, multiline, allow, out);
                    }
                }
            }
            K::DestructuringDeclaration => {
                let Some(close) = last_own(f, n, T::RPar) else { return };
                let Some(open) = first_own(f, n, T::LPar) else { return };
                report(f, n, close, newline_between(f, open, close), allow, out);
            }
            K::FunctionLiteral => {
                let Some((params, arrow)) = lambda_arrow(f, n) else { return };
                let Some(first) = first_tok(f, params) else {
                    // `{ -> … }`: an empty parameter list; where the compiler puts it is not
                    // modelled, so only a lambda without a line break before its arrow is decided.
                    let open = tree.tok_start[n as usize];
                    if newline_between(f, open, arrow) {
                        return;
                    }
                    report(f, n, arrow, false, allow, out);
                    return;
                };
                report(f, n, arrow, newline_between(f, first, arrow), allow, out);
            }
            K::TypeParameterList => {
                let Some(close) = first_own(f, n, T::Gt) else { return };
                report(f, n, close, node_multiline(f, n), allow, out);
            }
            K::ValueParameterList => {
                if tree.parent_of(n).is_some_and(|p| tree.k(p) == K::FunctionLiteral) {
                    return;
                }
                let Some(close) = last_own(f, n, T::RPar) else { return };
                let multiline = tree.child(n, K::ValueParameter).is_some() && node_multiline(f, n);
                report(f, n, close, multiline, allow, out);
            }
            K::WhenEntry => {
                let Some(arrow) = first_own(f, n, T::Arrow) else { return };
                let Some(first) = first_tok(f, n) else { return };
                if f.tok(first).kind == T::Else {
                    return;
                }
                let Some(when) = tree.parent_of(n) else { return };
                if first_own(f, when, T::LPar).is_none() {
                    return;
                }
                if tree.child(n, K::WhenGuard).is_some() {
                    return;
                }
                report(f, n, arrow, newline_between(f, first, arrow), allow, out);
            }
            _ => {}
        }
    }
}

/// `reportAndCorrectTrailingCommaNodeBefore` for the closing token `close` of node `n`.
fn report(f: &KtFile, n: u32, close: u32, multiline: bool, allowed: bool, out: &mut Sink) {
    let comma = trailing_comma(f, close);
    let arrow_owner = matches!(f.tree.k(n), K::WhenEntry | K::FunctionLiteral);
    match state(multiline, comma) {
        State::Exists => {
            if !allowed {
                unnecessary(f, comma.unwrap(), close, out);
            } else if f.tree.k(n) == K::WhenEntry && !matches!(prev_leaf_of_tok(f, close), Some(l) if l.is_ws_with_newline(f)) {
                out.ktlint(f.tok(comma.unwrap()).start, format!("Expected a newline between the trailing comma and  \"{}\"", close_text(f, close)));
            }
        }
        State::Missing if allowed => {
            let Some(at) = missing_at(f, close) else { return };
            let add_newline = arrow_owner && !matches!(prev_leaf_of_tok(f, close), Some(l) if l.is_ws_with_newline(f));
            if add_newline {
                out.ktlint(at, format!("Missing trailing comma and newline before \"{}\"", close_text(f, close)));
            } else {
                out.ktlint(at, format!("Missing trailing comma before \"{}\"", close_text(f, close)));
            }
        }
        State::Redundant => unnecessary(f, comma.unwrap(), close, out),
        _ => {}
    }
}
