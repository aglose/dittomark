//! detekt `UnnecessaryCompanionObjectAccess` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryCompanionObjectAccess.kt
//! Default options: {}

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::Qual;
use crate::sem::stub::DeclKind;
use crate::sem::{Cls, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryCompanionObjectAccess",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// Whether `comp_fq` declares a nested class/object named `name` (not a constructor call: in
/// `Foo.Companion.Nested()` the call's symbol is a `KaConstructorSymbol`, not `KaClassSymbol`,
/// so detekt reports `Foo.Companion.Nested()` while skipping `Foo.Companion.NestedObj` and
/// `Foo.Companion::Nested`).
fn companion_declares_non_ctor_class(cx: &mut Sem, comp_fq: &str, name: &str, is_call: bool) -> Option<bool> {
    if is_call {
        return Some(false);
    }
    match cx.class(comp_fq)? {
        Cls::Proj(id) => {
            let fsd = &cx.w.files[id.0 as usize];
            let found = fsd.decls[id.1 as usize].children.iter().any(|&c| {
                let d = &fsd.decls[c as usize];
                d.kind.is_classifier() && &*d.name == name
            });
            Some(found)
        }
        Cls::Lib(l) => Some(l.nested.iter().any(|n| &**n == name)),
    }
}

fn is_companion_named(cx: &mut Sem, owner_fq: &str, sel_name: &str) -> Option<String> {
    match cx.class(owner_fq)? {
        Cls::Proj(id) => {
            let fsd = &cx.w.files[id.0 as usize];
            for &c in &fsd.decls[id.1 as usize].children {
                let d = &fsd.decls[c as usize];
                if d.kind == DeclKind::Companion && &*d.name == sel_name {
                    return Some(d.fq.to_string());
                }
            }
            None
        }
        Cls::Lib(l) => {
            if l.companion.as_deref() == Some(sel_name) {
                Some(format!("{owner_fq}.{sel_name}"))
            } else {
                None
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if strict_parent(f, n, K::ImportDirective).is_some() || strict_parent(f, n, K::PackageDirective).is_some() {
            return;
        }
        let Some((recv, sel)) = qualified_parts(f, n) else { return };
        if f.tree.k(sel) != K::NameRef {
            return;
        }
        let Some(parent) = f.tree.parent_of(n) else { return };
        let pk = f.tree.k(parent);
        if !matches!(pk, K::DotQualified | K::CallableRef) || f.tree.first_child(parent) != Some(n) {
            return;
        }
        let Qual::Class(owner_fq) = cx.qualifier(recv) else { return };
        // Also ensure `owner_fq` isn't a companion object itself unless it somehow has a companion;
        // check `is_companion_named` on `owner_fq` (or its enclosing class if `recv` resolved to the
        // companion itself, matching `receiverSymbol == containingClass || receiverSymbol == companionObject`).
        let sel_name = crate::sem::name_str(f.text(sel));
        let Some(comp_fq) = is_companion_named(cx, &owner_fq, sel_name) else {
            // Check if `owner_fq` IS a companion object whose name is `sel_name`? Wait: a companion
            // object doesn't contain itself; `receiverSymbol == companionObject` in detekt only happens
            // when `Foo` resolved to `Foo`'s companion, i.e., `owner_fq` would be `Foo.Companion`
            // if someone wrote `Foo.Companion.Companion`, which isn't valid Kotlin. So `is_companion_named`
            // handles all valid cases!
            return;
        };

        // Also check `cls` is not an object without companion; `is_companion_named` already guarantees
        // `comp_fq` is a `CompanionObject` of `owner_fq`.
        let _ = cp::ClassKind::CompanionObject;

        match pk {
            K::DotQualified => {
                let Some((_, outer_sel)) = qualified_parts(f, parent) else { return };
                let (member_name, is_call) = match f.tree.k(outer_sel) {
                    K::NameRef => (crate::sem::name_str(f.text(outer_sel)), false),
                    K::Call => {
                        let Some(callee) = callee_name(f, outer_sel) else { return };
                        (crate::sem::name_str(callee), true)
                    }
                    _ => return,
                };
                if companion_declares_non_ctor_class(cx, &comp_fq, member_name, is_call) != Some(false) {
                    return;
                }
                // Note: exact detekt message omits the closing `)` and `` ` ``!
                out.node(f, n, format!("Omit the explicit companion object qualifier (for example use `{}.<member>`.", f.text_str(recv)));
            }
            K::CallableRef => {
                let Some(outer_sel) = f.tree.last_child(parent).filter(|&c| f.tree.k(c) == K::NameRef && c != n) else { return };
                let member_name = crate::sem::name_str(f.text(outer_sel));
                if companion_declares_non_ctor_class(cx, &comp_fq, member_name, false) != Some(false) {
                    return;
                }
                out.node(f, n, "Omit the explicit companion object qualifier for callable references to companion members.");
            }
            _ => {}
        }
    }
}
