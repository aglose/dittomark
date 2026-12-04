//! detekt `UseIfInsteadOfWhen` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UseIfInsteadOfWhen.kt
//! Default options: {"ignoreWhenContainingVariableDeclaration": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseIfInsteadOfWhen",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_when_containing_variable_declaration: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_when_containing_variable_declaration: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_when_containing_variable_declaration = cfg.bool("ignoreWhenContainingVariableDeclaration", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Exactly two entries, none with more than one condition, one of them an `else` that
        // has a body (`elseExpression != null`).
        let mut entries = 0;
        let mut has_else = false;
        let mut else_seen = false;
        let mut subject = None;
        for c in tree.children(n) {
            if tree.k(c) != K::WhenEntry {
                if entries == 0 && subject.is_none() {
                    subject = Some(c);
                }
                continue;
            }
            entries += 1;
            if entries > 2 {
                return;
            }
            let mut conditions = 0;
            let mut body = false;
            let mut guard = false;
            for e in tree.children(c) {
                match tree.k(e) {
                    K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern => conditions += 1,
                    K::WhenGuard => guard = true,
                    _ => body = true,
                }
            }
            if conditions > 1 {
                return;
            }
            // `getElseExpression` is the body of the first entry that `isElse`: one with an
            // `else` keyword and no guard (`else if …` is not an else entry).
            if !else_seen && !guard && f.own_token(c, T::Else).is_some() {
                else_seen = true;
                has_else = body;
            }
        }
        if entries != 2 || !has_else {
            return;
        }
        // `when (val x = …)`: the subject is a property.
        if self.ignore_when_containing_variable_declaration && subject.map(|s| tree.k(s)) == Some(K::Property) {
            return;
        }
        out.node(f, n, "Prefer using 'if' for binary conditions instead of 'when'.");
    }
}
