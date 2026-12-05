//! `standard:type-argument-list-spacing` (`TypeArgumentListSpacingRule`): no white space around a
//! type argument list (`foo <Int> ()`) or inside its brackets on one line (`List< Int >`); on
//! several lines, a line break after `<` and before `>`.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const NO_WS: &str = "No whitespace expected at this position";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:type-argument-list-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::TypeArgumentList, K::Super]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let (lt, gt) = if tree.k(n) == K::TypeArgumentList {
            let (Some(open), Some(close)) = (first_tok(f, n), last_tok(f, n)) else { return };
            if f.tok(open).kind != T::Lt || f.tok(close).kind != T::Gt || open == close {
                return;
            }
            // Around the list.
            if let Some((s, _)) = ws_before(f, open) {
                out.ktlint(s, NO_WS);
            }
            let in_type = tree.ancestor(n, &[K::TypeReference]).is_some();
            let lambda = tree.ancestor(n, &[K::Call]).is_some_and(|c| tree.child(c, K::LambdaArgument).is_some());
            if !in_type && !lambda {
                if let Some((s, _)) = ws_after(f, close) {
                    out.ktlint(s, NO_WS);
                }
            }
            (Some(open), Some(close))
        } else {
            (f.own_token(n, T::Lt), f.own_token(n, T::Gt))
        };
        // Inside the brackets.
        let multiline = f.text(n).contains(&b'\n');
        let check = |ws: Option<(u32, u32)>, out: &mut Sink| {
            let Some((s, e)) = ws else { return };
            let nl = text(f, s, e).contains(&b'\n');
            if multiline {
                if !nl {
                    out.ktlint(s, "Expected newline");
                }
            } else {
                out.ktlint(s, NO_WS);
            }
        };
        if let Some(lt) = lt {
            check(ws_after(f, lt), out);
        }
        if let Some(gt) = gt {
            check(ws_before(f, gt), out);
        }
    }
}
