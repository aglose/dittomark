//! detekt `EqualsOnSignatureLine` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/EqualsOnSignatureLine.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EqualsOnSignatureLine",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MESSAGE: &str = "Equals signs for expression style functions should be on the same line as the signature.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `KtNamedFunction.equalsToken`: the `=` that is the function's own, not a default value's.
        let Some(eq) = f.own_token(n, T::Eq) else { return };
        // detekt walks back from the `=` over whitespace and comments and asks whether any of the
        // whitespace has a line break. A line break inside a block comment is not whitespace, so
        // `fun f() /* a
        // b */ = 1` is fine; that is exactly what the lexer's newline flag records.
        if !f.tok(eq).nl_before() {
            return;
        }
        // detekt's `visitNamedFunction` does not call `super`, so its walk never goes inside a
        // function: a local function, an anonymous one or a member of a local class, anywhere
        // within another function (its default values included), is not looked at.
        if f.tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        out.tok(f, n, eq, MESSAGE);
    }
}
