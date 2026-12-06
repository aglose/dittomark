//! lint's `AppCompatCallDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatCallDetector.java`.
//! Issues:
//! - AppCompatMethod: Using Wrong AppCompat Method (kotlin-semantic, opt-in)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{SigKind, Why};

pub const IMPLEMENTED: bool = true;

pub static APP_COMPAT_METHOD: RuleMeta = RuleMeta {
    id: "AppCompatMethod",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_COMPAT_METHOD];

pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

fn replacement(name: &str) -> Option<&'static str> {
    match name {
        "getActionBar" => Some("getSupportActionBar"),
        "startActionMode" => Some("startSupportActionMode"),
        "setProgressBarVisibility" => Some("setSupportProgressBarVisibility"),
        "setProgressBarIndeterminateVisibility" => Some("setSupportProgressBarIndeterminateVisibility"),
        "setProgressBarIndeterminate" => Some("setSupportProgressBarIndeterminate"),
        "requestWindowFeature" => Some("supportRequestWindowFeature"),
        _ => None,
    }
}

fn depends_on_appcompat(cx: &Typed) -> bool {
    if let Some(model) = cx.model() {
        if let Some(m) = model.module_for_file(cx.f.path) {
            if model.depends_on(&m.dir, "androidx.appcompat:appcompat") == Some(false)
                && model.depends_on(&m.dir, "com.android.support:appcompat-v7") == Some(false)
            {
                return false;
            }
        }
    }
    cx.sem.w.cp.class("androidx.appcompat.app.AppCompatActivity").is_some()
        || cx.sem.w.cp.class("android.support.v7.app.AppCompatActivity").is_some()
}

/// Nearest enclosing `UClass` (matches `UastUtils.getParentOfType(node, UClass::class.java, true)`).
fn enclosing_class(f: &KtFile, mut n: u32) -> Option<u32> {
    let tree = f.tree;
    while let Some(p) = tree.parent_of(n) {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration | K::ObjectLiteral) {
            return Some(p);
        }
        n = p;
    }
    None
}

fn in_appcompat_activity(cx: &mut Typed, node: u32) -> bool {
    let Some(cls) = enclosing_class(cx.f, node) else {
        return false;
    };
    cx.class_node_is_subclass_of(cls, "androidx.appcompat.app.AppCompatActivity")
        || cx.class_node_is_subclass_of(cls, "android.support.v7.app.AppCompatActivity")
}

/// UAST `context.getLocation(call)` includes the receiver when the call is the selector of a
/// qualified expression (`this.getActionBar()`, `other.getActionBar()`, `super.getActionBar()`).
fn uast_call_offset(f: &KtFile, node: u32) -> u32 {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(node) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node) {
            return f.span(p).0;
        }
    }
    f.span(node).0
}

fn is_value_name_ref(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    let Some(p) = tree.parent_of(node) else {
        return false;
    };
    match tree.k(p) {
        // Callee of a call expression is handled in the `K::Call` branch.
        K::Call if tree.first_child(p) == Some(node) => false,
        // Named argument label `actionBar = ...`
        K::ValueArgumentName => false,
        // Non-expression positions
        K::ImportDirective
        | K::PackageDirective
        | K::UserType
        | K::LabelQualifier
        | K::Labeled
        | K::Class
        | K::ObjectDeclaration
        | K::TypeParameter
        | K::TypeAlias => false,
        // LHS of assignment `actionBar = ...`
        K::Binary if tree.first_child(p) == Some(node) && crate::sem::solve::is_assignment(f.op_kind(p)) => false,
        _ => true,
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else {
                    return;
                };
                let written = f.text_str(callee_node).trim_matches('`');
                let Some(repl) = replacement(written) else {
                    return;
                };
                let Some(cls) = enclosing_class(f, node) else {
                    return;
                };
                if !depends_on_appcompat(cx)
                    || (!cx.class_node_is_subclass_of(cls, "androidx.appcompat.app.AppCompatActivity")
                        && !cx.class_node_is_subclass_of(cls, "android.support.v7.app.AppCompatActivity"))
                {
                    return;
                }
                let super_recv = tree
                    .parent_of(node)
                    .filter(|&p| tree.k(p) == K::DotQualified && tree.last_child(p) == Some(node))
                    .and_then(|p| tree.first_child(p))
                    .filter(|&r| tree.k(r) == K::Super);
                let ok = if let Some(super_node) = super_recv {
                    cx.super_callees(super_node, node, cls).map(|sigs| {
                        !sigs.is_empty()
                            && sigs.iter().all(|s| {
                                s.kind == SigKind::Fun
                                    && s.name.as_ref() == written
                                    && !s.owner.is_empty()
                                    && cx.is_subclass_of(&s.owner, "android.app.Activity")
                            })
                    })
                } else {
                    cx.for_all_callees(node, |cx, callee| {
                        if callee.sig.kind != SigKind::Fun || callee.sig.name.as_ref() != written {
                            return Some(false);
                        }
                        if callee.sig.owner.is_empty() {
                            return Some(false);
                        }
                        Some(cx.is_subclass_of(&callee.sig.owner, "android.app.Activity"))
                    })
                };
                if ok == Some(true) {
                    let off = uast_call_offset(f, node);
                    out.report(
                        &APP_COMPAT_METHOD,
                        node,
                        off,
                        format!("Should use `{repl}` instead of `{written}` name"),
                    );
                }
            }
            K::NameRef => {
                let written = f.text_str(node).trim_matches('`');
                if written != "actionBar" || !is_value_name_ref(f, node) {
                    return;
                }
                if !depends_on_appcompat(cx) || !in_appcompat_activity(cx, node) {
                    return;
                }
                let is_qualified = tree
                    .parent_of(node)
                    .is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node));
                let is_activity_getter = if is_qualified {
                    cx.getter(node).is_some_and(|c| {
                        c.sig.name.as_ref() == "getActionBar"
                            && !c.sig.owner.is_empty()
                            && cx.is_subclass_of(&c.sig.owner, "android.app.Activity")
                    })
                } else {
                    match cx.sem.resolve_value(node, b"actionBar") {
                        Val::Member(m) => {
                            (m.sig.name.as_ref() == "getActionBar" || m.sig.name.as_ref() == "actionBar")
                                && !m.sig.owner.is_empty()
                                && cx.is_subclass_of(&m.sig.owner, "android.app.Activity")
                        }
                        Val::Unknown(Why::Unresolved | Why::Supertype) => {
                            // `resolve_value` checks locals and explicit Kotlin `actionBar` properties
                            // before hitting `Unresolved`/`Supertype`; inside an `AppCompatActivity`,
                            // an unshadowed unqualified `actionBar` resolves to `Activity.getActionBar()`.
                            true
                        }
                        _ => false,
                    }
                };
                if is_activity_getter {
                    let off = uast_call_offset(f, node);
                    out.report(
                        &APP_COMPAT_METHOD,
                        node,
                        off,
                        "Should use `getSupportActionBar` instead of `getActionBar` name",
                    );
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::APP_COMPAT_METHOD;
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::PathBuf;

    #[test]
    fn appcompat_method_is_opt_in_by_default() {
        assert!(!APP_COMPAT_METHOD.default_active);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lint-types/appcompat_method/basic");
        let cfg = Config::new(root);
        let engine = Engine::new(cfg);
        let active = engine
            .metas
            .iter()
            .zip(&engine.states)
            .any(|(m, st)| m.id == "AppCompatMethod" && st.active);
        assert!(!active, "AppCompatMethod must be disabled by default");
    }
}
