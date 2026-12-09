//! detekt `BracesOnWhenStatements` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/BracesOnWhenStatements.kt
//! Default options: {"singleLine": "necessary", "multiLine": "consistent"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "BracesOnWhenStatements",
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
        let mut r = Rule { single_line: Policy::Necessary, multi_line: Policy::Consistent };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `KtWhenEntry.expression`: what follows the arrow.
#[inline]
fn body(f: &KtFile, entry: u32) -> Option<u32> {
    f.tree.last_child(entry).filter(|&c| !matches!(f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard))
}

/// detekt's `hasNoBraces`.
#[inline]
fn has_no_braces(f: &KtFile, entry: u32) -> bool {
    body(f, entry).map_or(true, |b| f.tree.k(b) != K::Block)
}

/// detekt's `hasUnnecessaryBraces`: a block, unless it is empty, or its only statement is a
/// lambda without an arrow (`-> { { x } }`, where the outer braces are what makes the inner
/// ones a lambda).
fn has_unnecessary_braces(f: &KtFile, entry: u32) -> bool {
    let tree = f.tree;
    let Some(b) = body(f, entry).filter(|&b| tree.k(b) == K::Block) else { return false };
    let mut statements = tree.children(b);
    let Some(first) = statements.next() else { return false };
    if statements.next().is_some() || tree.k(first) != K::Lambda {
        return true;
    }
    tree.child(first, K::FunctionLiteral).map_or(false, |l| f.own_token(l, T::Arrow).is_some())
}

/// detekt's `isMultiStatement`.
#[inline]
fn is_multi_statement(f: &KtFile, entry: u32) -> bool {
    body(f, entry).map_or(false, |b| f.tree.k(b) == K::Block && f.tree.children(b).nth(1).is_some())
}

fn at_arrow(f: &KtFile, out: &mut Sink, entry: u32, msg: &str) {
    if let Some(arrow) = f.own_token(entry, T::Arrow) {
        out.tok(f, entry, arrow, msg);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.single_line = policy(&cfg.str("singleLine", "necessary"), Policy::Necessary);
        self.multi_line = policy(&cfg.str("multiLine", "consistent"), Policy::Consistent);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let entries = || tree.children(n).filter(|&c| tree.k(c) == K::WhenEntry);
        // A `when` is multi-line if any branch has a line break after its arrow: between the
        // arrow and the body (a comment there counts) or inside the body. The body is the
        // entry's last element in the compiler's tree; a `;` after it is not part of the entry.
        let multi = entries().any(|entry| {
            let Some(arrow) = f.own_token(entry, T::Arrow) else { return false };
            let end = body(f, entry).unwrap_or(entry);
            f.lexed.line_of(f.tok(arrow).end) != f.lexed.line_of(f.span(end).1)
        });
        match if multi { self.multi_line } else { self.single_line } {
            Policy::Always => {
                for entry in entries().filter(|&e| has_no_braces(f, e)) {
                    at_arrow(f, out, entry, "Missing braces on this branch, add them.");
                }
            }
            Policy::Necessary => {
                for entry in entries().filter(|&e| !is_multi_statement(f, e) && has_unnecessary_braces(f, e)) {
                    at_arrow(f, out, entry, "Extra braces exist on this branch, remove them.");
                }
            }
            Policy::Never => {
                for entry in entries().filter(|&e| has_unnecessary_braces(f, e)) {
                    at_arrow(f, out, entry, "Extra braces exist on this branch, remove them.");
                }
            }
            Policy::Consistent => {
                // Quirk: the two counts are not complements. A branch whose braces are needed
                // (an empty block, or a block holding one arrow-less lambda) is in neither, so
                // it is consistent with anything.
                let (mut braces, mut no_braces) = (false, false);
                for entry in entries() {
                    braces |= has_unnecessary_braces(f, entry);
                    no_braces |= has_no_braces(f, entry);
                }
                // One finding per `when`, at its keyword.
                if braces && no_braces {
                    out.node(f, n, "Inconsistent braces, make sure all branches either have or don't have braces.");
                    // `Entity.from(whenKeyword)`.
                    let k = f.first_tok(n);
                    out.sig_span(k.start, k.end);
                }
            }
        }
    }
}
