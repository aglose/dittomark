//! detekt `ForbiddenSuppress` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenSuppress.kt
//! Default options: {"rules": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenSuppress",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    rules: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { rules: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.rules = cfg.list("rules", &[]);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::AnnotationEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if self.rules.is_empty() {
            return;
        }
        let tree = f.tree;
        // `KtAnnotationEntry.shortName`: the annotation type's own last name, without backticks.
        let Some(name) = tree.child(n, K::TypeReference).and_then(|t| tree.child(t, K::UserType)).and_then(|u| tree.child(u, K::NameRef)) else {
            return;
        };
        let name = f.text(name);
        let name = if name.len() >= 2 && name[0] == b'`' { &name[1..name.len() - 1] } else { name };
        if name != b"Suppress" && name != b"SuppressWarnings" {
            return;
        }
        let Some(args) = tree.child(n, K::ValueArgumentList) else { return };
        // Each argument is judged by the first literal piece of string anywhere inside it, so of
        // `@Suppress(names = ["A", "B"])` only `A` is seen. Suppressing this rule itself is never
        // reported.
        let mut forbidden: Vec<&str> = Vec::new();
        for arg in tree.children(args) {
            if tree.k(arg) != K::ValueArgument {
                continue;
            }
            let Some(literal) = tree.descendants(arg).find(|&d| tree.k(d) == K::LiteralStringEntry) else { continue };
            let text = f.text_str(literal);
            if text != "ForbiddenSuppress" && self.rules.iter().any(|r| r == text) {
                forbidden.push(text);
            }
        }
        if forbidden.is_empty() {
            return;
        }
        // `visitAnnotationEntry` does not call `super`: an annotation inside another annotation's
        // arguments is never visited.
        if tree.ancestor(n, &[K::AnnotationEntry]).is_some() {
            return;
        }
        let mut msg = String::from(if forbidden.len() > 1 { "Cannot @Suppress rules " } else { "Cannot @Suppress rule " });
        for (i, rule) in forbidden.iter().enumerate() {
            if i > 0 {
                msg.push_str(", ");
            }
            msg.push('"');
            msg.push_str(rule);
            msg.push('"');
        }
        msg.push_str(" due to the current configuration.");
        // detekt never lets this rule be suppressed, by its own id, its rule set's or `all`
        // (`isSuppressedBy` returns false for it). The engine knows no such exception, so the
        // finding is reported without a node: nothing around it is then searched for `@Suppress`.
        out.at(u32::MAX, f.span(n).0, msg);
    }
}
