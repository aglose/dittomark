//! detekt `OptionalAbstractKeyword` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/OptionalAbstractKeyword.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "OptionalAbstractKeyword",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl Rule {
    /// `dcl.modifierList?.getModifier(ABSTRACT_KEYWORD)`: reported at the keyword itself.
    fn handle_abstract_keyword(&self, f: &KtFile, dcl: u32, out: &mut Sink) {
        let Some(list) = f.tree.child(dcl, K::ModifierList) else { return };
        if let Some(t) = modifier_token(f, list, Soft::Abstract) {
            out.tok(f, dcl, t, "The abstract keyword on this declaration is unnecessary.");
        }
    }
}

/// The first token of a modifier list that is the given modifier keyword (not one inside an
/// annotation's arguments).
fn modifier_token(f: &KtFile, list: u32, m: Soft) -> Option<u32> {
    let tree = f.tree;
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    while t < end {
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        if f.tok(t).soft() == m {
            return Some(t);
        }
        t += 1;
    }
    None
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // `visitClass`. An enum entry is a `KtClass` too, but never an interface.
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_interface(f, n) {
            return;
        }
        self.handle_abstract_keyword(f, n, out);
        // The body's properties first, then its functions: detekt's order, which is the order of
        // its report where two findings share a position (they never do).
        let Some(body) = f.tree.child(n, K::ClassBody) else { return };
        for c in f.tree.children(body) {
            if f.tree.k(c) == K::Property {
                self.handle_abstract_keyword(f, c, out);
            }
        }
        for c in f.tree.children(body) {
            if f.tree.k(c) == K::Fun {
                self.handle_abstract_keyword(f, c, out);
            }
        }
    }
}
