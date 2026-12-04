//! detekt `DataClassContainsFunctions` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DataClassContainsFunctions.kt
//! Default options: {"conversionFunctionPrefix": ["to"], "allowOperators": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DataClassContainsFunctions",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    conversion_function_prefix: Vec<String>,
    allow_operators: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { conversion_function_prefix: Vec::new(), allow_operators: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// A name as Kotlin's string template prints it: `null` when there is none.
fn text(name: Option<&[u8]>) -> std::borrow::Cow<'_, str> {
    name.map_or("null".into(), String::from_utf8_lossy)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.conversion_function_prefix = cfg.list("conversionFunctionPrefix", &["to"]);
        self.allow_operators = cfg.bool("allowOperators", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !f.has_modifier(n, Soft::Data) {
            return;
        }
        // The functions declared directly in the body: not those of a companion or nested class.
        for fun in members(f, n).filter(|&m| tree.k(m) == K::Fun) {
            if is_override(f, fun) {
                continue;
            }
            let name = f.name(fun);
            if name.map_or(false, |name| self.conversion_function_prefix.iter().any(|p| name.starts_with(p.as_bytes()))) {
                continue;
            }
            if self.allow_operators && f.has_modifier(fun, Soft::Operator) {
                continue;
            }
            out.name(
                f,
                fun,
                format!(
                    "The data class {} contains functions which are not registered conversion functions. The offending method is called {}",
                    text(f.name(n)),
                    text(name)
                ),
            );
        }
    }
}
