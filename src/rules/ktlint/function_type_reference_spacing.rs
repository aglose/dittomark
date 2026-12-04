//! `standard:function-type-reference-spacing` (`FunctionTypeReferenceSpacingRule`): no white space
//! in an extension function's receiver (`String ?.foo`) or between it and the parameter list
//! (`String . foo ()`).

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
        crate::ktlint_meta!("standard:function-type-reference-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The receiver: the first type reference before the parameter list.
        let mut receiver = None;
        let mut params = None;
        for c in tree.children(n) {
            match tree.k(c) {
                K::ValueParameterList => {
                    params = Some(c);
                    break;
                }
                K::TypeReference if receiver.is_none() => receiver = Some(c),
                _ => {}
            }
        }
        let (Some(r), Some(p)) = (receiver, params) else { return };
        let mut found = Vec::new();
        // White space among the nullable type's own children, when the receiver starts with it.
        if let Some(nt) = tree.first_child(r).filter(|&c| tree.k(c) == K::NullableType) {
            if first_tok(f, nt).is_some() && first_tok(f, nt) == first_tok(f, r) {
                let (s, e) = (tree.tok_start[nt as usize], tree.tok_end[nt as usize]);
                let kids: Vec<(u32, u32)> = tree.children(nt).map(|c| (tree.tok_start[c as usize], tree.tok_end[c as usize])).collect();
                for t in s + 1..e {
                    // The gap before `t` lies in a child when the child holds `t - 1` and `t`.
                    if kids.iter().any(|&(a, b)| a < t && t < b) {
                        continue;
                    }
                    leaves::gap_leaves(f, t, &mut found);
                }
            }
        }
        // White space between the receiver and the parameter list.
        let (Some(last), Some(first)) = (last_tok(f, r), first_tok(f, p)) else { return };
        for t in last + 1..=first {
            leaves::gap_leaves(f, t, &mut found);
        }
        for l in found {
            if let Leaf::Ws(s, _) = l {
                out.ktlint(s, "Unexpected whitespace");
            }
        }
    }
}
