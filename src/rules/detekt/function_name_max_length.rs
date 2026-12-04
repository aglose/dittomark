//! detekt `FunctionNameMaxLength` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/FunctionNameMaxLength.kt
//! Default options: {"aliases": ["FunctionMaxNameLength"], "maximumFunctionNameLength": 30}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "FunctionNameMaxLength",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["FunctionMaxNameLength"],
};

pub struct Rule {
    maximum_function_name_length: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { maximum_function_name_length: 0 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `String.length`: UTF-16 code units.
pub(super) fn kotlin_length(name: &[u8]) -> i64 {
    if name.is_ascii() {
        name.len() as i64
    } else {
        String::from_utf8_lossy(name).encode_utf16().count() as i64
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.maximum_function_name_length = cfg.int("maximumFunctionNameLength", 30);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The name without its backticks. An anonymous function has none.
        let Some(name) = f.name(n) else { return };
        // A name is never longer in UTF-16 units than in bytes.
        if name.len() as i64 <= self.maximum_function_name_length || kotlin_length(name) <= self.maximum_function_name_length {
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
        out.name(f, n, format!("Function names should be at most {} characters long.", self.maximum_function_name_length));
    }
}
