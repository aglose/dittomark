//! `standard:no-semi` (`NoSemicolonsRule`): a semicolon that ends nothing, and a missing space
//! after one that does.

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
        crate::ktlint_meta!("standard:no-semi")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Semi]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let next = next_leaf_of_tok(f, t);
        if does_not_require_pre_semi(f, next) && no_semicolon_required_after(f, t) {
            out.ktlint(f.tok(t).start, "Unnecessary semicolon");
        } else if !next.is_some_and(|l| l.is_ws()) {
            if prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
                return;
            }
            out.ktlint(f.tok(t).start + 1, "Missing spacing after \";\"");
        }
    }
}

/// The leaf after the semicolon is nothing, or white space after which comes nothing, or a line
/// break and then something other than `{` (skipping comments and what is inside an annotation).
fn does_not_require_pre_semi(f: &KtFile, next: Option<Leaf>) -> bool {
    match next {
        None => true,
        Some(Leaf::Ws(s, e)) => {
            // The first token after the white space that is not inside an annotation entry.
            let mut n = f.lexed.toks.partition_point(|k| k.start < e) as u32;
            let count = tok_count(f);
            while n < count && inside(f, n, &[K::AnnotationEntry]) {
                n += 1;
            }
            n >= count || (text(f, s, e).contains(&b'\n') && f.tok(n).kind != T::LBrace)
        }
        Some(_) => false,
    }
}

fn no_semicolon_required_after(f: &KtFile, semi: u32) -> bool {
    let tree = f.tree;
    if let Some(p) = prev_code(semi) {
        if f.tok(p).kind == T::Object {
            return false;
        }
        let parent = owner(f, p);
        match tree.k(parent) {
            K::While | K::For => {
                if tree.child(parent, K::Body).map_or(true, |b| is_empty(f, b)) {
                    return false;
                }
            }
            K::If => {
                if tree.child(parent, K::Then).map_or(true, |b| is_empty(f, b)) {
                    return false;
                }
            }
            _ => {}
        }
    }
    if owner_kind(f, semi) == K::EnumEntry {
        last_code_before_class_body_end(f, semi) == Some(semi)
    } else {
        !is_enum_class_without_values(f, semi)
    }
}

/// The token before the `}` that closes the class body around `t` (the body's last leaf's
/// previous code leaf).
fn last_code_before_class_body_end(f: &KtFile, t: u32) -> Option<u32> {
    let o = owner(f, t);
    let body = if f.tree.k(o) == K::ClassBody { o } else { f.tree.ancestor(o, &[K::ClassBody])? };
    let last = last_tok(f, body)?;
    prev_code(last)
}

fn is_enum_class_without_values(f: &KtFile, semi: u32) -> bool {
    if last_code_before_class_body_end(f, semi) == Some(semi) {
        return false;
    }
    let o = owner(f, semi);
    let body = if f.tree.k(o) == K::ClassBody { o } else {
        match f.tree.ancestor(o, &[K::ClassBody]) {
            Some(b) => b,
            None => return false,
        }
    };
    // The semicolon is the body's first code child after `{`.
    if first_tok(f, body).map(|b| b + 1) != Some(semi) || owner(f, semi) != body {
        return false;
    }
    match f.tree.ancestor(body, &[K::Class]) {
        Some(c) => f.has_modifier(c, Soft::Enum),
        None => false,
    }
}
