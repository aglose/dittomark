//! `standard:trailing-comma-on-call-site` (`TrailingCommaOnCallSiteRule`): a trailing comma in a
//! multiline argument list, type argument list, indices or collection literal, as
//! `ij_kotlin_allow_trailing_comma_on_call_site` wants it (on by default, off for
//! `android_studio`), and none in a list on one line.
//!
//! An argument list is multiline when white space with a line break follows its first argument
//! among the list's own children (a line break inside an argument does not count); the others when
//! their text holds one anywhere.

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

/// Whether the gap before token `t` holds white space with a line break (comments aside).
pub fn gap_ws_newline(f: &KtFile, t: u32) -> bool {
    let (s, e) = leaves::gap_before(f, t);
    let mut found = false;
    each_gap_leaf(f, s, e, |l| {
        if l.is_ws_with_newline(f) {
            found = true;
        }
    });
    found
}

/// `isMultiline` of a value argument list: an argument, and after the first one a line break in
/// the list's own white space.
fn args_multiline(f: &KtFile, list: u32) -> bool {
    let tree = f.tree;
    let Some(first) = tree.child(list, K::ValueArgument) else { return false };
    let from = tree.tok_end[first as usize];
    // The boundaries between the list's children after the first argument: its own tokens and
    // the first token of each later child.
    own_toks(f, list).filter(|&t| t >= from).any(|t| gap_ws_newline(f, t))
        || tree.children(list).filter(|&c| tree.tok_start[c as usize] >= from && !is_empty(f, c)).any(|c| gap_ws_newline(f, tree.tok_start[c as usize]))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:trailing-comma-on-call-site")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ValueArgumentList, K::CollectionLiteral, K::Indices, K::TypeArgumentList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let (close, multiline) = match tree.k(n) {
            K::CollectionLiteral | K::Indices => {
                let Some(c) = last_own(f, n, T::RBracket) else { return };
                (c, node_multiline(f, n))
            }
            K::TypeArgumentList => {
                let Some(c) = first_own(f, n, T::Gt) else { return };
                (c, node_multiline(f, n))
            }
            _ => {
                if tree.parent_of(n).is_some_and(|p| tree.k(p) == K::FunctionLiteral) {
                    return;
                }
                let Some(c) = last_own(f, n, T::RPar) else { return };
                (c, args_multiline(f, n))
            }
        };
        let p = super::props(out);
        let allowed = p.bool("ij_kotlin_allow_trailing_comma_on_call_site", p.code_style() != CodeStyle::AndroidStudio);
        let comma = trailing_comma(f, close);
        match state(multiline, comma) {
            State::Exists if !allowed => unnecessary(f, comma.unwrap(), close, out),
            State::Missing if allowed => {
                if let Some(at) = missing_at(f, close) {
                    out.ktlint(at, format!("Missing trailing comma before \"{}\"", close_text(f, close)));
                }
            }
            State::Redundant => unnecessary(f, comma.unwrap(), close, out),
            _ => {}
        }
    }
}
