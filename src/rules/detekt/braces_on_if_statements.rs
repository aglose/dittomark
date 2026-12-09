//! detekt `BracesOnIfStatements` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/BracesOnIfStatements.kt
//! Default options: {"singleLine": "never", "multiLine": "always"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "BracesOnIfStatements",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Policy {
    Always,
    Consistent,
    Necessary,
    Never,
}

/// detekt's `BracePolicy.getValue`. detekt refuses to run on any other value; greenlight keeps the
/// option's default instead.
fn policy(value: &str, default: Policy) -> Policy {
    match value {
        "always" => Policy::Always,
        "consistent" => Policy::Consistent,
        "necessary" => Policy::Necessary,
        "never" => Policy::Never,
        _ => default,
    }
}

pub struct Rule {
    single_line: Policy,
    multi_line: Policy,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { single_line: Policy::Never, multi_line: Policy::Always };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `walk`: the branches of an `if`-`else if`-`else` chain, in order. Each is given as
/// the `if` it belongs to, the branch's expression, and whether it is that `if`'s `else`.
///
/// Quirk: an `else` branch that is a qualified expression (`else a.b()`, `else a?.b`) or a binary
/// expression (`else a + b`, `else a ?: b`, `else x = 1`) is not a branch at all. detekt means to
/// skip an `if`-`else` that is "chained with another expression", but such a chain hangs off the
/// whole `if`, never off its `else`; what the test does skip is a brace-less `else` of that shape.
#[inline]
fn walk(f: &KtFile, first: u32, mut each: impl FnMut(u32, u32, bool)) {
    let tree = f.tree;
    let mut cur = first;
    loop {
        let mut els = None;
        for c in tree.children(cur) {
            match tree.k(c) {
                // `if (a) else b` and `if (a) ; else b` have a `then` with nothing in it.
                K::Then => {
                    if let Some(e) = tree.first_child(c) {
                        each(cur, e, false);
                    }
                }
                K::Else => els = tree.first_child(c),
                _ => {}
            }
        }
        let Some(e) = els else { return };
        match tree.k(e) {
            // An `else if` is one unit with its `if`.
            K::If => cur = e,
            K::DotQualified | K::SafeQualified | K::Binary => return,
            _ => {
                each(cur, e, true);
                return;
            }
        }
    }
}

/// At the `if` keyword for a `then` branch, at the `else` keyword for an `else` branch.
fn report(f: &KtFile, out: &mut Sink, iff: u32, is_else: bool, msg: &str) {
    match if is_else { f.own_token(iff, T::Else) } else { f.own_token(iff, T::If) } {
        Some(t) => out.tok(f, iff, t, msg),
        None => out.node(f, iff, msg),
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.single_line = policy(&cfg.str("singleLine", "never"), Policy::Never);
        self.multi_line = policy(&cfg.str("multiLine", "always"), Policy::Always);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // An `else if` is handled with the `if` that starts its chain. An `if` in a condition or
        // in a `then` starts a chain of its own.
        if tree.parent_of(n).map_or(false, |p| tree.k(p) == K::Else) {
            return;
        }
        // The policy is chosen by whether the whole chain's text has a line break in it
        // (comments included): whether it ends on another line than it starts on.
        let (start, end) = f.span(n);
        let multi = f.lexed.line_of(start) != f.lexed.line_of(end);
        let has_braces = |e: u32| tree.k(e) == K::Block;
        match if multi { self.multi_line } else { self.single_line } {
            Policy::Always => walk(f, n, |iff, e, is_else| {
                if !has_braces(e) {
                    report(f, out, iff, is_else, "Missing braces on this branch, add them.");
                }
            }),
            Policy::Necessary => walk(f, n, |iff, e, is_else| {
                // A block of more than one statement needs its braces.
                if has_braces(e) && tree.children(e).nth(1).is_none() {
                    report(f, out, iff, is_else, "Extra braces exist on this branch, remove them (ignore multi-statement).");
                }
            }),
            Policy::Never => walk(f, n, |iff, e, is_else| {
                if has_braces(e) {
                    report(f, out, iff, is_else, "Extra braces exist on this branch, remove them.");
                }
            }),
            Policy::Consistent => {
                let (mut braces, mut no_braces) = (false, false);
                let mut first = None;
                walk(f, n, |iff, e, is_else| {
                    if has_braces(e) {
                        braces = true;
                    } else {
                        no_braces = true;
                    }
                    if first.is_none() {
                        first = Some((iff, is_else));
                    }
                });
                // One finding per chain, at its first branch.
                if let (true, true, Some((iff, is_else))) = (braces, no_braces, first) {
                    report(f, out, iff, is_else, "Inconsistent braces, make sure all branches either have or don't have braces.");
                }
            }
        }
    }
}
