//! detekt `RethrowCaughtException` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/RethrowCaughtException.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RethrowCaughtException",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Do not rethrow a caught exception of the same type.";

/// `KtCatchClause.catchParameter`: the parameter, if there is exactly one.
fn catch_parameter(f: &KtFile, catch: u32) -> Option<u32> {
    let list = f.tree.child(catch, K::ValueParameterList)?;
    let mut params = f.tree.children(list).filter(|&p| f.tree.k(p) == K::ValueParameter);
    match (params.next(), params.next()) {
        (Some(p), None) => Some(p),
        _ => None,
    }
}

/// The `throw` a catch clause starts with, if what it throws is the caught exception.
fn violating_throw(f: &KtFile, catch: u32) -> Option<u32> {
    let tree = f.tree;
    let body = tree.child(catch, K::Block)?;
    let throw = tree.first_child(body).filter(|&s| tree.k(s) == K::Throw)?;
    // Quirk: `catchBody.children.firstOrNull()` is the first element that is not a leaf, and a
    // doc comment is one (plain comments are leaves): after `{ /** … */`, the `throw` is not the
    // first child and nothing is reported.
    let (from, to) = (f.span(body).0, f.span(throw).0);
    let comments = &f.lexed.comments;
    let first = comments.partition_point(|c| c.start < from);
    if comments[first..].iter().take_while(|c| c.start < to).any(|c| c.kind == CommentKind::KDoc) {
        return None;
    }
    // The parameter's name is compared without backticks, the thrown expression as written.
    let name = catch_parameter(f, catch).and_then(|p| f.name(p));
    let thrown = tree.first_child(throw).map(|t| f.text(t));
    if thrown == name {
        Some(throw)
    } else {
        None
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Try]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `takeLastWhile { it != null }`: only the catch clauses after the last one that does
        // something else are reported, because an earlier rethrow keeps a later clause from
        // catching a subtype.
        let mut last_other = None;
        let mut any = false;
        for c in tree.children(n) {
            if tree.k(c) == K::Catch {
                if violating_throw(f, c).is_none() {
                    last_other = Some(c);
                } else {
                    any = true;
                }
            }
        }
        if !any {
            return;
        }
        for c in tree.children(n) {
            if tree.k(c) == K::Catch && last_other.map_or(true, |o| c > o) {
                if let Some(throw) = violating_throw(f, c) {
                    out.node(f, throw, MSG);
                }
            }
        }
    }
}
