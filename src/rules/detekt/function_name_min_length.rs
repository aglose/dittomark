//! detekt `FunctionNameMinLength` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/FunctionNameMinLength.kt
//! Default options: {"aliases": ["FunctionMinNameLength"], "minimumFunctionNameLength": 3}

use super::function_name_max_length::kotlin_length;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "FunctionNameMinLength",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["FunctionMinNameLength"],
};

pub struct Rule {
    minimum_function_name_length: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { minimum_function_name_length: 0 };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.minimum_function_name_length = cfg.int("minimumFunctionNameLength", 3);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The name without its backticks. An anonymous function has none.
        let Some(name) = f.name(n) else { return };
        if kotlin_length(name) >= self.minimum_function_name_length {
            return;
        }
        if is_override(f, n) || f.has_modifier(n, Soft::Operator) {
            return;
        }
        // Quirk: the rule overrides `visitNamedFunction` without calling super, so the visitor
        // does not descend into a function: one declared inside another (a local function, a
        // member of a local class or of an object literal in the body) is not checked.
        if f.tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        out.name(f, n, format!("Function names should be at least {} characters long.", self.minimum_function_name_length));
    }
}
