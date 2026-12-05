//! `standard:blank-line-before-declaration` (`BlankLineBeforeDeclarationRule`, ktlint_official
//! only): a blank line before a class, object, function, property or initializer, unless it is
//! the first thing in its class body, block or lambda, a property right after another (or a local
//! one), a `when` subject, an anonymous function after `=`, `return` or as an argument, or an
//! object literal's object. The white space before it (its comments included) must start with two
//! line breaks.

use super::tree_util::{prev_code_sibling, Elem};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn property_related(k: K) -> bool {
    matches!(k, K::Property | K::PropertyAccessor)
}

/// Whether `n` is the first code child of its parent block or class body, right after its `{`
/// (`isFirstCodeSiblingInClassBody`, `isFirstCodeSiblingInBlock`), or the first of a lambda's
/// body.
fn first_in_body(f: &KtFile, n: u32, parent: u32) -> bool {
    let tree = f.tree;
    let ps = tree.tok_start[parent as usize];
    match tree.k(parent) {
        K::ClassBody | K::Block if f.tok(ps).kind == T::LBrace && super::tree_util::own_toks(f, parent).next() == Some(ps) => tree.tok_start[n as usize] == ps + 1,
        K::Block => tree.parent_of(parent).is_some_and(|g| tree.k(g) == K::FunctionLiteral) && tree.tok_start[n as usize] == ps,
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:blank-line-before-declaration")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ClassInitializer, K::Fun, K::ObjectDeclaration, K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let k = tree.k(n);
        let Some(parent) = tree.parent_of(n) else { return };
        let pk = tree.k(parent);
        if first_in_body(f, n, parent) {
            return;
        }
        let prev = prev_code_sibling(f, n);
        if k == K::Property {
            let consecutive = match prev {
                Some(Elem::Node(p)) => property_related(tree.k(p)) || property_related(pk),
                Some(Elem::Tok(_)) => property_related(pk),
                None => false,
            };
            if consecutive || pk == K::Block || pk == K::When {
                return;
            }
        }
        if k == K::Fun {
            if let Some(Elem::Tok(t)) = prev {
                if matches!(f.tok(t).kind, T::Eq | T::Return) {
                    return;
                }
            }
            if pk == K::ValueArgument {
                return;
            }
        }
        if k == K::ObjectDeclaration && pk == K::ObjectLiteral {
            return;
        }
        // The leaf before the declaration, its comments included (`prevLeaf`).
        let start = psi_start(f, n);
        let first = tree.tok_start[n as usize];
        let gap_start = match first.checked_sub(1) {
            Some(p) => f.tok(p).end,
            None => 0,
        };
        let mut before = None;
        each_gap_leaf(f, gap_start, start, |l| before = Some(l));
        // The file's text for ktlint has no byte-order mark.
        let ws_text = before.filter(|l| l.is_ws()).map(|l| {
            let t = l.text(f);
            if l.start(f) == 0 {
                t.strip_prefix(b"\xEF\xBB\xBF".as_slice()).unwrap_or(t)
            } else {
                t
            }
        });
        // Nothing before it at all: `isBlankLine(null)` holds.
        let nothing = first == 0 && (before.is_none() || ws_text.is_some_and(|t| t.is_empty()));
        if nothing || ws_text.is_some_and(|t| t.starts_with(b"\n\n")) {
            return;
        }
        out.ktlint(start, "Expected a blank line for this declaration");
    }
}
