//! detekt `FunctionParameterNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/FunctionParameterNaming.kt
//! Default options: {"parameterPattern": "[a-z][A-Za-z0-9]*", "excludeClassPattern": "$^"}

use super::class_naming::{exclude_pattern, parameter_start, NamePattern};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "FunctionParameterNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    parameter_pattern: NamePattern,
    exclude_class_pattern: Option<NamePattern>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { parameter_pattern: NamePattern::default(), exclude_class_pattern: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.parameter_pattern = NamePattern::new(cfg.str("parameterPattern", "[a-z][A-Za-z0-9]*"));
        self.exclude_class_pattern = exclude_pattern(cfg.str("excludeClassPattern", "$^"));
    }

    fn kinds(&self) -> &'static [K] {
        if self.parameter_pattern.supported() && self.exclude_class_pattern.as_ref().map_or(true, |p| p.supported()) {
            &[K::ValueParameter]
        } else {
            &[]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `ownerFunction is KtNamedFunction`: a parameter of a `fun`, named or anonymous; not of
        // a constructor, lambda, setter, function type, `catch` or `for`.
        let Some(owner) = tree.parent_of(n).filter(|&l| tree.k(l) == K::ValueParameterList).and_then(|l| tree.parent_of(l)) else { return };
        if tree.k(owner) != K::Fun {
            return;
        }
        let Some(name) = f.name(n) else { return };
        if self.parameter_pattern.matches(name) {
            return;
        }
        if is_override(f, owner) {
            return;
        }
        // `containingClass()`: the nearest enclosing `KtClass` (a class, interface or enum entry;
        // objects are passed over), however deep the function is in it.
        if let Some(exclude) = &self.exclude_class_pattern {
            let class = tree.ancestor(n, &[K::Class, K::EnumEntry]);
            if class.and_then(|c| f.name(c)).map_or(false, |name| exclude.matches(name)) {
                return;
            }
        }
        // Quirk: the rule overrides `visitParameter` without calling super, so the visitor does
        // not descend into a parameter: a function inside a default value (`= fun(X: Int) {}`,
        // or one declared in a lambda there) does not have its parameters checked.
        if tree.ancestor(n, &[K::ValueParameter]).is_some() {
            return;
        }
        // `Entity.from(parameter)`: the parameter's start (its modifiers and annotations, and the
        // doc comment bound to it).
        out.at(n, parameter_start(f, n), format!("Function parameter names should match the pattern: {}", self.parameter_pattern.text()));
    }
}
