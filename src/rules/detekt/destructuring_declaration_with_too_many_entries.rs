//! detekt `DestructuringDeclarationWithTooManyEntries` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DestructuringDeclarationWithTooManyEntries.kt
//! Default options: {"maxDestructuringEntries": 5}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DestructuringDeclarationWithTooManyEntries",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max_destructuring_entries: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max_destructuring_entries: 5 };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_destructuring_entries = cfg.int("maxDestructuringEntries", 5);
    }

    fn kinds(&self) -> &'static [K] {
        // Also the `(a, b)` of a lambda parameter and of a `for` loop, as in the compiler's tree.
        &[K::DestructuringDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Quirk: a destructuring declaration that is not local (a member of a class, or at the
        // top level of a file that is not a script) is a syntax error, and the Kotlin parser
        // puts its entries inside the error element, as greenlight's does. detekt then sees a
        // declaration with no entries and never reports it.
        let entries = tree.children(n).filter(|&c| tree.k(c) == K::DestructuringEntry).count() as i64;
        if entries <= self.max_destructuring_entries {
            return;
        }
        let msg = format!("The destructuring declaration contains {} but only {} are allowed.", entries, self.max_destructuring_entries);
        // `Entity.from`: a local declaration starts at its doc comment, not at plain comments;
        // the `(a, b)` of a lambda's or a `for`'s parameter at its parenthesis.
        out.at(n, psi_start(f, n), msg);
    }
}
