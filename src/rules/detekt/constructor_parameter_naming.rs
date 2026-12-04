//! detekt `ConstructorParameterNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/ConstructorParameterNaming.kt
//! Default options: {"parameterPattern": "[a-z][A-Za-z0-9]*", "privateParameterPattern": "[a-z][A-Za-z0-9]*", "excludeClassPattern": "$^"}

use super::class_naming::{class_or_object_name, exclude_pattern, parameter_start, NamePattern};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ConstructorParameterNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    parameter_pattern: NamePattern,
    private_parameter_pattern: NamePattern,
    exclude_class_pattern: Option<NamePattern>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { parameter_pattern: NamePattern::default(), private_parameter_pattern: NamePattern::default(), exclude_class_pattern: None };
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
        self.private_parameter_pattern = NamePattern::new(cfg.str("privateParameterPattern", "[a-z][A-Za-z0-9]*"));
        self.exclude_class_pattern = exclude_pattern(cfg.str("excludeClassPattern", "$^"));
    }

    fn kinds(&self) -> &'static [K] {
        if self.parameter_pattern.supported() && self.private_parameter_pattern.supported() && self.exclude_class_pattern.as_ref().map_or(true, |p| p.supported()) {
            &[K::ValueParameter]
        } else {
            &[]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `ownerFunction is KtConstructor`: a parameter of a primary or secondary constructor.
        let Some(owner) = tree.parent_of(n).filter(|&l| tree.k(l) == K::ValueParameterList).and_then(|l| tree.parent_of(l)) else { return };
        let primary = match tree.k(owner) {
            K::PrimaryConstructor => true,
            K::SecondaryConstructor => false,
            _ => return,
        };
        // `identifier?.matches(pattern) == false`: nothing to say about a parameter with no name.
        let Some(name) = f.name(n) else { return };
        let private = f.has_modifier(n, Soft::Private);
        let pattern = if private { &self.private_parameter_pattern } else { &self.parameter_pattern };
        if pattern.matches(name) {
            return;
        }
        if is_override(f, n) {
            return;
        }
        // Quirk: `containingClassOrObject` of a parameter is its class only through a primary
        // constructor; for a secondary constructor's parameter it is null, so `excludeClassPattern`
        // never spares those.
        if let (true, Some(exclude)) = (primary, &self.exclude_class_pattern) {
            if tree.parent_of(owner).and_then(|c| class_or_object_name(f, c)).map_or(false, |name| exclude.matches(name)) {
                return;
            }
        }
        // Quirk: the rule overrides `visitParameter` without calling super, so the visitor does
        // not descend into a parameter: a class declared inside a default value does not have its
        // constructor parameters checked.
        if tree.ancestor(n, &[K::ValueParameter]).is_some() {
            return;
        }
        // `Entity.from(parameter)`: the parameter's start (its modifiers and annotations, and
        // the doc comment bound to it).
        let what = if private { "Constructor private parameter names" } else { "Constructor parameter names" };
        out.at(n, parameter_start(f, n), format!("{what} should match the pattern: {}", pattern.text()));
    }
}
