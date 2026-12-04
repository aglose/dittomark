//! detekt `FunctionNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/FunctionNaming.kt
//! Default options: {"aliases": ["FunctionName"], "functionPattern": "[a-z][a-zA-Z0-9]*", "excludeClassPattern": "$^"}

use super::class_naming::{class_or_object_name, exclude_pattern, NamePattern};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "FunctionNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["FunctionName"],
};

pub struct Rule {
    function_pattern: NamePattern,
    exclude_class_pattern: Option<NamePattern>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { function_pattern: NamePattern::default(), exclude_class_pattern: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// `(typeReference?.typeElement as? KtUserType)?.referencedName`: the simple name of the
    /// declared return type when it is a plain class type (`Foo`, `a.b.Foo<T>`, `(Foo)`,
    /// `@Ann Foo`), without backticks; nothing for `Foo?` or a function type.
    fn return_type_name<'a>(f: &KtFile<'a>, fun: u32) -> Option<&'a [u8]> {
        let ty = return_type(f, fun)?;
        let element = f.tree.children(ty).find(|&c| f.tree.k(c) != K::ModifierList)?;
        if f.tree.k(element) != K::UserType {
            return None;
        }
        // The type's own name comes after its qualifier (a nested `UserType`).
        let name = f.tree.children(element).find(|&c| f.tree.k(c) == K::NameRef)?;
        let t = f.text(name);
        Some(if t.len() >= 2 && t[0] == b'`' { &t[1..t.len() - 1] } else { t })
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.function_pattern = NamePattern::option(cfg, "functionPattern", "[a-z][a-zA-Z0-9]*");
        self.exclude_class_pattern = exclude_pattern(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        if self.function_pattern.supported() && self.exclude_class_pattern.as_ref().map_or(true, |p| p.supported()) {
            &[K::Fun]
        } else {
            &[]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // An anonymous function has no name identifier.
        let Some(name_node) = f.name_node(n) else { return };
        // Quirk: the pattern is matched against `nameIdentifier.text`, the name as written, so
        // a name in backticks never matches the default pattern, whatever is between them.
        let written = f.text(name_node);
        if self.function_pattern.matches(written) {
            return;
        }
        if is_override(f, n) {
            return;
        }
        // A factory function named after the type it returns. The written name is compared with
        // the type's name without backticks.
        if Self::return_type_name(f, n) == Some(written) {
            return;
        }
        // `containingClassOrObject`: the class, object or enum entry the function is a member of.
        // A member of a companion block (`companion { … }`) belongs to the class around the block:
        // the compiler's `KtClassBody.containingClassOrObject` passes over a `KtCompanionBlock`.
        if let Some(exclude) = &self.exclude_class_pattern {
            let mut container = None;
            let mut at = n;
            while let Some(body) = f.tree.parent_of(at).filter(|&p| f.tree.k(p) == K::ClassBody) {
                match f.tree.parent_of(body) {
                    Some(block) if f.tree.k(block) == K::CompanionBlock => at = block,
                    owner => {
                        container = owner;
                        break;
                    }
                }
            }
            if container.and_then(|c| class_or_object_name(f, c)).map_or(false, |name| exclude.matches(name)) {
                return;
            }
        }
        out.name(f, n, format!("Function names should match the pattern: {}", self.function_pattern.text()));
    }
}
