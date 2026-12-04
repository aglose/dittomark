//! `standard:type-parameter-list-spacing` (`TypeParameterListSpacingRule`): the white space around
//! and inside a type parameter list of a class, type alias or function.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const NO_WS: &str = "No whitespace expected";
const SINGLE: &str = "Expected a single space";

/// `singleSpaceExpected` on a leaf.
fn single_space_expected(f: &KtFile, l: Leaf, out: &mut Sink) {
    if l.text(f) == b" " {
        return;
    }
    if l.is_ws_with_newline(f) {
        out.ktlint(l.start(f), "Expected a single space instead of newline");
    } else {
        out.ktlint(l.start(f), SINGLE);
    }
}

/// The child of `parent` that starts at token `t`, if one does.
fn child_starting_at(f: &KtFile, parent: u32, t: u32) -> Option<u32> {
    f.tree.children(parent).find(|&c| f.tree.tok_start[c as usize] == t && !is_empty(f, c))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:type-parameter-list-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::TypeParameterList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let (Some(lt), Some(gt)) = (first_tok(f, n), last_tok(f, n)) else { return };
        if f.tok(lt).kind != T::Lt || f.tok(gt).kind != T::Gt || lt == gt {
            return;
        }
        let parent = tree.parent_of(n).unwrap_or(0);
        let pk = tree.k(parent);
        // The white space siblings right before and after the list.
        let ws_prev = ws_before(f, lt).filter(|_| lt > tree.tok_start[parent as usize]);
        let ws_next = ws_after(f, gt).filter(|_| gt + 1 < tree.tok_end[parent as usize]);
        // The next code sibling after the white space: the element of the parent at the next token.
        let next_code = || -> Option<u32> {
            let t = gt + 1;
            if t >= tree.tok_end[parent as usize] {
                return None;
            }
            child_starting_at(f, parent, t)
        };
        match pk {
            K::Class => {
                if let Some((s, _)) = ws_prev {
                    out.ktlint(s, NO_WS);
                }
                if let Some((s, e)) = ws_next {
                    match next_code() {
                        Some(pc) if tree.k(pc) == K::PrimaryConstructor => {
                            let has_keyword = tree.child(pc, K::ValueParameterList).and_then(|v| first_tok(f, v)).is_some_and(|v| {
                                v > 0 && f.tok(v - 1).soft() == Soft::Constructor && owner(f, v - 1) == pc
                            });
                            if has_keyword {
                                let t = text(f, s, e);
                                if !t.contains(&b'\n') && t != b" " {
                                    out.ktlint(s, SINGLE);
                                }
                            } else {
                                out.ktlint(s, NO_WS);
                            }
                        }
                        Some(b) if tree.k(b) == K::ClassBody => single_space_expected(f, Leaf::Ws(s, e), out),
                        _ => {}
                    }
                }
            }
            K::TypeAlias => {
                if let Some((s, _)) = ws_prev {
                    out.ktlint(s, NO_WS);
                }
                if let Some((s, e)) = ws_next {
                    if f.tok(gt + 1).kind == T::Eq && owner(f, gt + 1) == parent {
                        single_space_expected(f, Leaf::Ws(s, e), out);
                    }
                }
            }
            K::Fun => {
                match prev_leaf_of_tok(f, lt) {
                    Some(l @ Leaf::Ws(..)) => single_space_expected(f, l, out),
                    Some(_) => single_space_expected(f, Leaf::Tok(lt), out),
                    None => {}
                }
                if let Some(l) = next_leaf_of_tok(f, gt) {
                    single_space_expected(f, l, out);
                }
            }
            _ => {}
        }
        // Inside the brackets.
        let multiline = f.text(n).contains(&b'\n');
        let mut inside = |ws: Option<(u32, u32)>| {
            let Some((s, e)) = ws else { return };
            if !multiline {
                out.ktlint(s, NO_WS);
            } else if !text(f, s, e).contains(&b'\n') {
                out.ktlint(s, "Expected a newline");
            }
        };
        inside(ws_after(f, lt));
        inside(ws_before(f, gt));
    }
}
