//! detekt `UndocumentedPublicProperty` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/UndocumentedPublicProperty.kt
//! Default options: {"searchProtectedProperty": false, "ignoreEnumEntries": false}

use super::outdated_documentation::kdoc;
use super::undocumented_public_class::{containing_class_or_object, is_local, is_public, is_public_inherited, modifiers, report_at_name, safe_name, M_INTERNAL, M_OVERRIDE, M_PRIVATE, M_PROTECTED};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UndocumentedPublicProperty",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    search_protected_property: bool,
    ignore_enum_entries: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { search_protected_property: false, ignore_enum_entries: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `isNotReferenced`, negated: the class's doc comment has `[name]`, `@property name`
/// or `@param name` somewhere in its text. Plain substring tests, so `@property names` also
/// documents `name`.
fn referenced(comment: &[u8], name: &[u8]) -> bool {
    if name.is_empty() || comment.len() < name.len() {
        return false;
    }
    let first = name[0];
    let last = comment.len() - name.len();
    let mut i = 0;
    while i <= last {
        match comment[i..=last].iter().position(|&b| b == first) {
            None => return false,
            Some(p) => i += p,
        }
        if &comment[i..i + name.len()] == name {
            let before = &comment[..i];
            if before.ends_with(b"@property ") || before.ends_with(b"@param ") || (before.ends_with(b"[") && comment.get(i + name.len()) == Some(&b']')) {
                return true;
            }
        }
        i += 1;
    }
    false
}

impl Rule {
    /// `isUndocumented(containingClassOrObject?.docComment?.text)`.
    fn undocumented(&self, f: &KtFile, class: Option<u32>, decl: u32) -> bool {
        let Some(ci) = class.and_then(|c| kdoc::doc_comment(f, c)) else { return true };
        !referenced(kdoc::text(f, ci), safe_name(f, decl).as_bytes())
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.search_protected_property = cfg.bool("searchProtectedProperty", false);
        self.ignore_enum_entries = cfg.bool("ignoreEnumEntries", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property, K::PrimaryConstructor, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        match tree.k(n) {
            K::PrimaryConstructor => {
                // The `val`/`var` parameters of a constructor whose class, and every class
                // around it, is public. The constructor's own visibility does not matter, and
                // neither does `searchProtectedProperty`.
                let Some(list) = tree.child(n, K::ValueParameterList) else { return };
                let mut class_checked = false;
                for p in tree.children(list) {
                    if tree.k(p) != K::ValueParameter || (f.own_token(p, T::Val).is_none() && f.own_token(p, T::Var).is_none()) {
                        continue;
                    }
                    if modifiers(f, p) & (M_PRIVATE | M_INTERNAL | M_PROTECTED | M_OVERRIDE) != 0 {
                        continue;
                    }
                    if !class_checked {
                        // (A public class is not local, so its parameters are not either.)
                        if !is_public_inherited(f, n, false) {
                            return;
                        }
                        class_checked = true;
                    }
                    if kdoc::doc_comment(f, p).is_none() && self.undocumented(f, tree.parent_of(n), p) {
                        report_at_name(f, p, out, format!("The property {} is missing documentation.", safe_name(f, p)));
                    }
                }
            }
            K::EnumEntry => {
                if !self.ignore_enum_entries && kdoc::doc_comment(f, n).is_none() && is_public_inherited(f, n, self.search_protected_property) {
                    report_at_name(f, n, out, format!("The property {} is missing documentation.", safe_name(f, n)));
                }
            }
            _ => {
                // `!property.isLocal`: a member or top-level property.
                let top = match tree.parent_of(n).map(|p| tree.k(p)) {
                    Some(K::File) => true,
                    Some(K::ClassBody) => false,
                    _ => return,
                };
                let m = modifiers(f, n);
                if m & (M_PRIVATE | M_INTERNAL | M_OVERRIDE) != 0 || (m & M_PROTECTED != 0 && !self.search_protected_property) {
                    return;
                }
                if kdoc::doc_comment(f, n).is_some() {
                    return;
                }
                let class = containing_class_or_object(f, n);
                // `isTopLevelOrInPublicClass`: the class itself must be public, protected does
                // not do, whatever `searchProtectedProperty` says.
                if !top && !class.map_or(false, |c| is_public(f, c)) {
                    return;
                }
                if !is_public_inherited(f, n, self.search_protected_property) {
                    return;
                }
                // `isPublic || isProtected()`: only `isPublic` asks whether it is local.
                if m & M_PROTECTED == 0 && is_local(f, n) {
                    return;
                }
                if self.undocumented(f, class, n) {
                    report_at_name(f, n, out, format!("The property {} is missing documentation.", safe_name(f, n)));
                }
            }
        }
    }
}
