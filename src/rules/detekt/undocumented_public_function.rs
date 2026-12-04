//! detekt `UndocumentedPublicFunction` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/UndocumentedPublicFunction.kt
//! Default options: {"searchProtectedFunction": false}

use super::outdated_documentation::kdoc;
use super::undocumented_public_class::{is_local, modifiers, report_at_name, safe_name, M_INTERNAL, M_OVERRIDE, M_PRIVATE, M_PROTECTED};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UndocumentedPublicFunction",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    search_protected_function: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { search_protected_function: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.search_protected_function = cfg.bool("searchProtectedFunction", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `isPublicNotOverridden(searchProtectedFunction)`, the part the modifiers decide.
        let m = modifiers(f, n);
        if m & (M_PRIVATE | M_INTERNAL | M_OVERRIDE) != 0 || (m & M_PROTECTED != 0 && !self.search_protected_function) {
            return;
        }
        if kdoc::doc_comment(f, n).is_some() {
            return;
        }
        // Every class or object around it is public (or protected, if those are searched).
        // `isPublic` is false for a local one, and so for an object expression.
        let tree = f.tree;
        let mut cur = tree.parent_of(n);
        while let Some(c) = cur {
            match tree.k(c) {
                K::Class | K::ObjectDeclaration | K::EnumEntry => {
                    let cm = modifiers(f, c);
                    let protected = self.search_protected_function && cm & M_PROTECTED != 0;
                    if !protected && (cm & (M_PRIVATE | M_INTERNAL | M_PROTECTED) != 0 || is_local(f, c)) {
                        return;
                    }
                }
                // detekt's `visitNamedFunction` does not call `super`: nothing inside a
                // function is visited.
                K::Fun => return,
                _ => {}
            }
            cur = tree.parent_of(c);
        }
        // `isPublic || isProtected()`: only `isPublic` asks whether the function is local.
        if m & M_PROTECTED == 0 && is_local(f, n) {
            return;
        }
        report_at_name(f, n, out, format!("The function {} is missing documentation.", safe_name(f, n)));
    }
}
