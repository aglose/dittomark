//! lint's `CallSuperDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CallSuperDetector.kt`.
//! Issues:
//! - MissingSuperCall: Missing Super Call (kotlin-semantic)
//!
//! Reports when a non-abstract overriding method omits a call to `super.<name>` for a non-abstract
//! overridden super method that:
//! - is annotated (directly or in its override hierarchy) with `@CallSuper`
//!   (`androidx.annotation`, `android.support.annotation`, `android.annotation`), or any
//!   annotation whose qualified name ends with `.OverrideMustInvoke` or
//!   `.OverridingMethodsMustInvokeSuper`, or
//! - is `android.view.View.onDetachedFromWindow` or
//!   `android.support.wearable.watchface.WatchFaceService.Engine.onVisibilityChanged`.
//!
//! Also reports when `super.onCreate` is called more than once on an executable path (using lint's
//! `CutPasteDetector.isReachableFrom` reachability visitor), and honours lint's `AppCompatActivity`
//! `onCreate` exception when any `super` call is present.

use super::cut_paste::reachable;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::flag;
use crate::sem::Sig;
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static MISSING_SUPER_CALL: RuleMeta = RuleMeta {
    id: "MissingSuperCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_SUPER_CALL];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

fn is_call_super_annotation(fq: &str) -> bool {
    matches!(
        fq,
        "androidx.annotation.CallSuper" | "android.support.annotation.CallSuper" | "android.annotation.CallSuper"
    ) || fq.ends_with(".OverrideMustInvoke")
        || fq.ends_with(".OverridingMethodsMustInvokeSuper")
}

/// The enclosing class/object/enum-entry AST node of `node` (for matching `super` expressions).
pub(super) fn containing_class(f: &KtFile, node: u32) -> Option<u32> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration | K::EnumEntry) {
            return Some(p);
        }
        cur = tree.parent_of(p);
    }
    None
}

/// Whether `super_node` (`K::Super`) targets `enclosing_class` (respecting `super@Label` and
/// nested/anonymous classes).
pub(super) fn super_targets_class(f: &KtFile, super_node: u32, enclosing_class: u32) -> bool {
    let tree = f.tree;
    if let Some(label) = tree.child(super_node, K::LabelQualifier) {
        let lbl = f.text_str(label).trim_start_matches('@').trim_matches('`');
        return f.name_node(enclosing_class).map(|n| f.text_str(n).trim_matches('`')) == Some(lbl);
    }
    containing_class(f, super_node) == Some(enclosing_class)
}

fn skip_parens_up(f: &KtFile, mut p: Option<u32>) -> Option<u32> {
    while let Some(x) = p {
        if f.tree.k(x) == K::Parenthesized {
            p = f.tree.parent_of(x);
        } else {
            return Some(x);
        }
    }
    None
}

fn find_required_super(cx: &mut Typed, fun: u32, enclosing_class: u32, name: &str) -> Option<Arc<Sig>> {
    let supers = cx.direct_overridden_of_fun(fun)?;
    for sup in supers {
        if (sup.flags & flag::ABSTRACT) != 0 {
            continue;
        }
        if name == "onDetachedFromWindow" && cx.class_node_is_subclass_of(enclosing_class, "android.view.View") {
            return Some(sup);
        }
        if name == "onVisibilityChanged"
            && cx.class_node_is_subclass_of(enclosing_class, "android.support.wearable.watchface.WatchFaceService.Engine")
        {
            return Some(sup);
        }
        let Some(anns) = cx.inherited_method_anns(&sup) else {
            // Unknown annotations on super method: stay silent rather than over-report.
            return None;
        };
        if anns.iter().any(|a| is_call_super_annotation(&a.fq)) {
            return Some(sup);
        }
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Typed, fun: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        if !is_override(f, fun) || f.has_modifier(fun, Soft::Abstract) || receiver_type(f, fun).is_some() {
            return;
        }
        // Abstract / bodyless functions are skipped.
        let has_body = tree.children(fun).any(|c| matches!(tree.k(c), K::Block) || is_expression(tree.k(c)));
        if !has_body {
            return;
        }
        let Some(body) = tree.parent_of(fun).filter(|&b| tree.k(b) == K::ClassBody) else { return };
        let Some(enclosing_class) = tree.parent_of(body) else { return };
        let Some(name_node) = f.name_node(fun) else { return };
        let name = f.text_str(name_node).trim_matches('`').to_string();

        let Some(target) = find_required_super(cx, fun, enclosing_class, &name) else { return };

        // Walk the method for `super` expressions targeting `enclosing_class`, matching
        // `CallSuperDetector.SuperCallVisitor`.
        let mut any_super_count = 0usize;
        let mut super_calls: Vec<u32> = Vec::new();
        for n in fun + 1..tree.end[fun as usize] {
            if tree.k(n) != K::Super {
                continue;
            }
            if !super_targets_class(f, n, enclosing_class) {
                continue;
            }
            any_super_count += 1;

            // `super` inside `(super).foo()` or `super.foo()`
            let Some(parent) = skip_parens_up(f, tree.parent_of(n)) else { continue };
            if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) {
                continue;
            }
            let Some(sel) = tree.last_child(parent) else { continue };
            if tree.k(sel) != K::Call {
                continue;
            }
            let Some(callee_name) = tree.first_child(sel).filter(|&c| tree.k(c) == K::NameRef).map(|c| f.text_str(c).trim_matches('`')) else {
                super_calls.push(n);
                continue;
            };
            match cx.super_callees(n, sel, enclosing_class) {
                None => {
                    // Unresolved super call: lint treats it as calling super (never over-reports).
                    super_calls.push(n);
                }
                Some(cands) => {
                    if cands.iter().any(|c| &*c.name == &*target.name && &*c.owner == &*target.owner)
                        || (callee_name == &*target.name && cands.is_empty())
                    {
                        super_calls.push(n);
                    }
                }
            }
        }

        if super_calls.is_empty() {
            // Special case from CallSuperDetector: if `onCreate` has any `super` call and the
            // target super method is on `androidx.appcompat.app.AppCompatActivity`, skip.
            if name == "onCreate" && any_super_count > 0 && &*target.owner == "androidx.appcompat.app.AppCompatActivity" {
                return;
            }
            out.report(&MISSING_SUPER_CALL, fun, f.span(name_node).0, format!("Overriding method should call `super.{name}`"));
        } else if super_calls.len() > 1 && name == "onCreate" {
            for i in 0..super_calls.len() {
                for j in (i + 1)..super_calls.len() {
                    if reachable(f, fun, super_calls[i], super_calls[j]) {
                        out.report(
                            &MISSING_SUPER_CALL,
                            fun,
                            f.span(super_calls[j]).0,
                            format!("Calling `super.{name}` more than once can lead to crashes"),
                        );
                        return;
                    }
                }
            }
        }
    }
}
