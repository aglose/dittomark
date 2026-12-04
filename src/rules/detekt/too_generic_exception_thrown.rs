//! detekt `TooGenericExceptionThrown` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/TooGenericExceptionThrown.kt
//! Default options: {"exceptionNames": ["Error", "Exception", "RuntimeException", "Throwable"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "TooGenericExceptionThrown",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    exception_names: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { exception_names: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.exception_names = cfg.list("exceptionNames", &["Error", "Exception", "RuntimeException", "Throwable"]);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Throw]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(thrown) = tree.first_child(n) else { return };
        // `referenceExpression()`: a call's callee, else the expression itself, if that is a
        // `KtReferenceExpression`: a name, or (never a match for a name, but text all the same)
        // a call, an array access or a collection literal. `throw java.lang.Exception()` is a
        // qualified expression, and not reported.
        let reference = if tree.k(thrown) == K::Call {
            match tree.first_child(thrown) {
                Some(callee) => callee,
                None => return,
            }
        } else {
            thrown
        };
        if !matches!(tree.k(reference), K::NameRef | K::Call | K::ArrayAccess | K::CollectionLiteral) {
            return;
        }
        let text = f.text(reference);
        if self.exception_names.iter().any(|e| e.as_bytes() == text) {
            out.node(
                f,
                n,
                format!("{} is a too generic Exception. Prefer throwing specific exceptions that indicate a specific error case.", f.text_str(reference)),
            );
        }
    }
}
