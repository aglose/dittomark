//! detekt `ExceptionRaisedInUnexpectedLocation` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ExceptionRaisedInUnexpectedLocation.kt
//! Default options: {"methodNames": ["equals", "finalize", "hashCode", "toString"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExceptionRaisedInUnexpectedLocation",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    method_names: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { method_names: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "This method is not expected to throw exceptions. This can cause weird behavior.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.method_names = cfg.list("methodNames", &["equals", "finalize", "hashCode", "toString"]);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = f.name(n) else { return };
        if !self.method_names.iter().any(|m| m.as_bytes() == name) {
            return;
        }
        // `anyDescendantOfType` starts at the element itself: `fun toString() = throw …` counts.
        let Some(body) = body_expression(f, n) else { return };
        let tree = f.tree;
        if tree.k(body) != K::Throw && !tree.descendants(body).any(|d| tree.k(d) == K::Throw) {
            return;
        }
        // Quirk: detekt's `visitNamedFunction` does not call `super`, so its visitor never
        // descends into a function, and a function declared anywhere inside another one (a local
        // function, a member of a local class or of an object literal) is never looked at.
        if strict_parent(f, n, K::Fun).is_some() {
            return;
        }
        out.name(f, n, MSG);
    }
}
