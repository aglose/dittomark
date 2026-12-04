//! detekt `LateinitUsage` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/LateinitUsage.kt
//! Default options: {"ignoreOnClassesPattern": ""}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LateinitUsage",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    ignore_on_classes_pattern: Pattern,
}

enum Pattern {
    /// The default, "": it matches no class name.
    Empty,
    Regex(Regex),
    /// A pattern the prelude's `Regex` cannot compile (one Java rejects too, or one it does not
    /// support). detekt compiles the pattern lazily, the first time a lateinit property has a
    /// containing class with a name, so the properties without one are reported all the same;
    /// for the others the rule does not guess and reports nothing (with a pattern Java rejects,
    /// detekt fails the whole run there).
    Unsupported,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_on_classes_pattern: Pattern::Empty };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let pattern = cfg.str("ignoreOnClassesPattern", "");
        self.ignore_on_classes_pattern = if pattern.is_empty() {
            Pattern::Empty
        } else {
            Regex::new(&pattern).map_or(Pattern::Unsupported, Pattern::Regex)
        };
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !f.has_modifier(n, Soft::Lateinit) {
            return;
        }
        let tree = f.tree;
        // detekt's `visitProperty` does not call super: a property declared inside another one
        // (in an object literal or a lambda of its initializer, in its delegate or its accessors)
        // is never visited.
        if tree.ancestor(n, &[K::Property]).is_some() {
            return;
        }
        if !matches!(self.ignore_on_classes_pattern, Pattern::Empty) {
            // `containingClass()?.name?.matches(pattern)`: the nearest enclosing `KtClass` (a
            // class, an interface or an enum entry; objects are passed over), however far up.
            let class_name = tree.ancestor(n, &[K::Class, K::EnumEntry]).and_then(|c| f.name(c));
            if let Some(name) = class_name {
                match &self.ignore_on_classes_pattern {
                    Pattern::Regex(re) if !re.matches(std::str::from_utf8(name).unwrap_or("")) => {}
                    _ => return,
                }
            }
        }
        // `Entity.from(property)`: where the declaration starts, with the comments the parser binds
        // to it (only a doc comment, for a local variable or a script's top-level property).
        out.at(n, psi_start(f, n), "Usages of lateinit should be avoided.");
    }
}
