//! `standard:modifier-order` (`ModifierOrderRule`): annotations, context receivers and modifier
//! keywords out of the order the Kotlin coding conventions give.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `ORDERED_MODIFIERS` after the annotation entry and the context receiver list (ranks 0 and 1).
const ORDER: &[Soft] = &[
    Soft::Public,
    Soft::Protected,
    Soft::Private,
    Soft::Internal,
    Soft::Expect,
    Soft::Actual,
    Soft::Final,
    Soft::Open,
    Soft::Abstract,
    Soft::Sealed,
    Soft::Const,
    Soft::External,
    Soft::Override,
    Soft::Lateinit,
    Soft::Tailrec,
    Soft::Vararg,
    Soft::Suspend,
    Soft::Inner,
    Soft::Enum,
    Soft::Annotation,
    Soft::Companion,
    Soft::Inline,
    Soft::Infix,
    Soft::Operator,
    Soft::Data,
];

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:modifier-order")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ModifierList]
    }

    fn node(&self, f: &KtFile, list: u32, out: &mut Sink) {
        let tree = f.tree;
        // (rank, is annotation entry, text) of the list's children in the token set, in order.
        let mut items: Vec<(usize, bool, &[u8])> = Vec::new();
        let mut t = tree.tok_start[list as usize];
        let end = tree.tok_end[list as usize];
        let mut kids = tree.children(list);
        let mut next_kid = kids.next();
        while t < end {
            if let Some(kid) = next_kid {
                if t >= tree.tok_start[kid as usize] {
                    match tree.k(kid) {
                        K::AnnotationEntry => items.push((0, true, f.text(kid))),
                        K::ContextReceiverList => items.push((1, false, f.text(kid))),
                        K::Annotation => {}
                        // Anything else (an error) is not what ktlint would see.
                        _ => return,
                    }
                    t = tree.tok_end[kid as usize].max(t + 1);
                    next_kid = kids.next();
                    continue;
                }
            }
            let tok = f.tok(t);
            if let Some(i) = ORDER.iter().position(|&m| m == tok.soft()) {
                items.push((i + 2, false, f.tok_text(t)));
            }
            t += 1;
        }
        if items.windows(2).all(|w| w[0].0 <= w[1].0) {
            return;
        }
        let mut sorted = items.clone();
        sorted.sort_by_key(|i| i.0);
        let mut words: Vec<String> = Vec::new();
        if sorted.iter().any(|i| i.1) {
            words.push("@Annotation...".to_string());
        }
        words.extend(sorted.iter().filter(|i| !i.1).map(|i| String::from_utf8_lossy(i.2).into_owned()));
        out.ktlint(f.span(list).0, &format!("Incorrect modifier order (should be \"{}\")", words.join(" ")));
    }
}
