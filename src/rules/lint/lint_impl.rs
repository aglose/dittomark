//! lint's `KotlincFE10Detector` and `UastImplementationDetector`.
//!
//! Sources:
//! - lint-checks `com/android/tools/lint/checks/KotlincFE10Detector.kt`
//! - lint-checks `com/android/tools/lint/checks/UastImplementationDetector.kt`
//!
//! Issues (both `Platform.JDK_SET`, category `Lint Implementation Issues`):
//! - `KotlincFE10`: Avoid using old K1 Kotlin compiler APIs (Warning, off by default)
//! - `UastImplementation`: Avoid using UAST implementation (Warning, on by default)
//!
//! Like `lint_detector`, these are `Platform.JDK_SET` issues: under Gradle they run only on a
//! non-Android module applying `com.android.lint` (main sources only).

use super::types::Typed;
use crate::classpath::ClassKind;
use crate::project::ModuleKind;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::DeclKind;
use crate::sem::ty;
use crate::sem::Cls;
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

const CATEGORY: &str = "Lint Implementation Issues";

pub static KOTLINC_FE10: RuleMeta = RuleMeta {
    id: "KotlincFE10",
    origin: Origin::Lint,
    set: CATEGORY,
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UAST_IMPLEMENTATION: RuleMeta = RuleMeta {
    id: "UastImplementation",
    origin: Origin::Lint,
    set: CATEGORY,
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&KOTLINC_FE10, &UAST_IMPLEMENTATION];

/// Issues of these detectors that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `KotlincFE10` candidate finding: `a` = FE10 FQ name (for same-line dedup + message).
const FE10_FINDING: u16 = 1;
/// A `UastImplementation` candidate finding: `a` = full message.
const UAST_FINDING: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::ImportDirective, K::ClassLiteral, K::CallableRef, K::TypeReference, K::NameRef, K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let fe10_on = out.is_enabled(&KOTLINC_FE10);
        let uast_on = out.is_enabled(&UAST_IMPLEMENTATION);
        if !fe10_on && !uast_on {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::ImportDirective => {
                if uast_on {
                    check_uast_import(cx, node, out);
                }
            }
            K::ClassLiteral => {
                let Some(fq) = class_literal_fq(cx, node) else { return };
                if uast_on && is_not_allowed_uast_impl(&fq) {
                    let msg = uast_message(cx, &fq);
                    out.fact(UAST_FINDING, node, f.span(node).0, msg.as_bytes(), b"", b"", 0);
                }
                if fe10_on && is_fe10_specific(&fq) {
                    out.fact(FE10_FINDING, node, f.span(node).0, fq.as_bytes(), b"", b"", 0);
                }
            }
            K::TypeReference => {
                let Some(parent) = tree.parent_of(node) else { return };
                let pkind = tree.k(parent);
                // Kotlin UAST visits `UTypeReferenceExpression` for `is`/`as`/`when is`;
                // `KotlincFE10Detector` additionally visits `UParameter.typeReference`.
                let visited_as_type_ref = matches!(pkind, K::IsExpr | K::BinaryWithType | K::WhenConditionIsPattern);
                let visited_as_param = pkind == K::ValueParameter;
                if !visited_as_type_ref && !(fe10_on && visited_as_param) {
                    return;
                }
                let ty = cx.sem.type_of_ref(node);
                let Some(fq) = ty::fq_of(&ty) else { return };
                if visited_as_type_ref && uast_on && is_not_allowed_uast_impl(fq) {
                    let msg = uast_message(cx, fq);
                    out.fact(UAST_FINDING, node, f.span(node).0, msg.as_bytes(), b"", b"", 0);
                }
                if fe10_on && is_fe10_specific(fq) {
                    out.fact(FE10_FINDING, node, f.span(node).0, fq.as_bytes(), b"", b"", 0);
                }
            }
            K::CallableRef => {
                if fe10_on {
                    check_fe10_callable_ref(cx, node, out);
                }
            }
            K::NameRef => {
                if fe10_on {
                    check_fe10_name_ref(cx, node, out);
                }
            }
            K::Call => {
                if fe10_on {
                    check_fe10_call(cx, node, out);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let lint_module = |file: u32| {
            let m = p.module(file);
            m != u32::MAX && !p.in_test_sources(file) && {
                let info = &p.module_info[m as usize];
                info.kind == ModuleKind::Unknown && info.plugins.iter().any(|x| x == "com.android.lint")
            }
        };
        if out.is_enabled(&KOTLINC_FE10) {
            // `KotlincFE10Detector.reportHistory`: deduplicate by `(file, line, fqName)` in
            // pre-order (`Project::build` sorts facts by `(owner, tag, file, off)`).
            let mut seen: HashSet<(u32, u32, &str)> = HashSet::new();
            for fact in p.own(FE10_FINDING) {
                if !lint_module(fact.file) {
                    continue;
                }
                let fq = p.str(fact.a);
                if seen.insert((fact.file, fact.line, fq)) {
                    let msg = format!("{fq} appears to be part of the old K1 Kotlin compiler. Avoid using it if possible; K1 will be going away soon.");
                    out.report(&KOTLINC_FE10, fact, msg);
                }
            }
        }
        if out.is_enabled(&UAST_IMPLEMENTATION) {
            for fact in p.own(UAST_FINDING) {
                if lint_module(fact.file) {
                    out.report(&UAST_IMPLEMENTATION, fact, p.str(fact.a).to_string());
                }
            }
        }
    }
}

// --- UastImplementation -----------------------------------------------------------------------

fn is_uast_implementation(fq: &str) -> bool {
    fq.starts_with("org.jetbrains.uast.java.") || fq.starts_with("org.jetbrains.uast.kotlin.")
}

fn is_allowed_uast_impl(fq: &str) -> bool {
    matches!(
        fq,
        "org.jetbrains.uast.java.JavaUastLanguagePlugin"
            | "org.jetbrains.uast.kotlin.BaseKotlinUastResolveProviderService"
            | "org.jetbrains.uast.kotlin.KotlinQualifiedExpressionAccessTypes"
            | "org.jetbrains.uast.kotlin.KotlinBinaryOperators"
            | "org.jetbrains.uast.kotlin.KotlinPostfixOperators"
            | "org.jetbrains.uast.kotlin.KotlinBinaryExpressionWithTypeKinds"
            | "org.jetbrains.uast.java.JavaUDeclarationsExpression"
            | "org.jetbrains.uast.kotlin.kinds.KotlinSpecialExpressionKinds"
    )
}

fn is_not_allowed_uast_impl(fq: &str) -> bool {
    is_uast_implementation(fq) && !is_allowed_uast_impl(fq)
}

fn check_uast_import(cx: &mut Typed, node: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(imp) = imports(f).find(|i| i.node == node) else { return };
    if imp.star {
        return;
    }
    let Ok(path) = std::str::from_utf8(imp.path) else { return };
    // Resolve either the imported class itself, or a member's containing class.
    let target_fq = if cx.sem.class(path).is_some() {
        path
    } else if let Some((owner, _member)) = path.rsplit_once('.') {
        if cx.sem.class(owner).is_some() { owner } else { return }
    } else {
        return;
    };
    if is_not_allowed_uast_impl(target_fq) {
        let msg = uast_message(cx, target_fq);
        out.fact(UAST_FINDING, node, f.span(node).0, msg.as_bytes(), b"", b"", 0);
    }
}

/// Format `UastImplementationDetector.reportUastImplementation` message by walking superclasses
/// in `InheritanceUtil.getSuperClasses` order (DFS pre-order, deduplicated).
fn uast_message(cx: &mut Typed, fq: &str) -> String {
    let mut visited: HashSet<String> = HashSet::new();
    let mut supers: Vec<String> = Vec::new();
    collect_super_classes(cx, fq, &mut visited, &mut supers);

    let mut names: Vec<String> = Vec::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    for sup_fq in supers {
        let Some(cls) = cx.sem.class(&sup_fq) else { continue };
        let is_iface = match &cls {
            Cls::Proj(id) => cx.sem.w.decl(*id).kind == DeclKind::Interface,
            Cls::Lib(l) => l.kind == ClassKind::Interface,
        };
        if !is_iface {
            continue;
        }
        if !sup_fq.starts_with("org.jetbrains.uast.") || is_not_allowed_uast_impl(&sup_fq) {
            continue;
        }
        let simple = sup_fq.rsplit('.').next().unwrap_or(&sup_fq);
        if simple == "UElement" || simple == "UMultiResolvable" {
            continue;
        }
        if seen_names.insert(simple.to_string()) {
            names.push(format!("`{simple}`"));
        }
    }
    if names.is_empty() {
        format!("{fq} is UAST implementation. Consider using one of its corresponding UAST interfaces.")
    } else {
        format!("{fq} is UAST implementation. Consider using one of its corresponding UAST interfaces: {}", names.join(", "))
    }
}

fn collect_super_classes(cx: &mut Typed, fq: &str, visited: &mut HashSet<String>, out: &mut Vec<String>) {
    let Some(c) = cx.sem.class(fq) else { return };
    let direct: Vec<String> = match c {
        Cls::Proj(id) => {
            let ctx = cx.sem.decl_ctx(id, false);
            let raw_supers: Vec<Box<str>> = cx.sem.w.decl(id).supers.clone();
            raw_supers
                .into_iter()
                .filter_map(|s| ty::fq_of(&cx.sem.resolve_text(&s, &ctx)).map(str::to_string))
                .collect()
        }
        Cls::Lib(l) => l.supertypes.iter().filter_map(|t| ty::fq_of(t).map(str::to_string)).collect(),
    };
    for s in direct {
        if visited.insert(s.clone()) {
            out.push(s.clone());
            collect_super_classes(cx, &s, visited, out);
        }
    }
}

// --- KotlincFE10 ------------------------------------------------------------------------------

fn is_fe10_allowed(fq: &str) -> bool {
    matches!(
        fq,
        "org.jetbrains.kotlin.descriptors.Modality"
            | "org.jetbrains.kotlin.descriptors.Visibility"
            | "org.jetbrains.kotlin.descriptors.annotations.AnnotationUseSiteTarget"
            | "org.jetbrains.kotlin.resolve.ImportPath"
            | "org.jetbrains.kotlin.resolve.jvm.checkers.DalvikIdentifierUtils"
    ) || fq.starts_with("org.jetbrains.kotlin.descriptors.EffectiveVisibility")
        || fq.starts_with("org.jetbrains.kotlin.descriptors.Visibilities")
}

fn is_fe10_specific(fq: &str) -> bool {
    if is_fe10_allowed(fq) {
        return false;
    }
    fq.starts_with("org.jetbrains.kotlin.descriptors")
        || fq.starts_with("org.jetbrains.kotlin.load.java.descriptors")
        || fq.starts_with("org.jetbrains.kotlin.resolve")
        || fq.starts_with("org.jetbrains.kotlin.types")
}

fn class_literal_fq(cx: &mut Typed, node: u32) -> Option<String> {
    let f = cx.f;
    let recv = f.tree.first_child(node)?;
    if matches!(f.tree.k(recv), K::NameRef | K::DotQualified) {
        if let Qual::Class(fq) = cx.sem.qualifier(recv) {
            return Some(fq.into_string());
        }
    }
    let ty = cx.sem.type_of(recv);
    ty::fq_of(&ty).map(str::to_string)
}

fn check_fe10_callable_ref(cx: &mut Typed, node: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let kids: Vec<u32> = tree.children(node).collect();
    let (recv, member) = match kids[..] {
        [r, m] => (Some(r), m),
        [m] => (None, m),
        _ => return,
    };
    let member_name = f.text_str(member).trim_matches('`');
    if let Some(r) = recv {
        let owner = if matches!(tree.k(r), K::NameRef | K::DotQualified) {
            match cx.sem.qualifier(r) {
                Qual::Class(fq) => Some(fq.into_string()),
                _ => ty::fq_of(&cx.sem.type_of(r)).map(str::to_string),
            }
        } else {
            ty::fq_of(&cx.sem.type_of(r)).map(str::to_string)
        };
        if let Some(owner_fq) = owner {
            if is_fe10_specific(&owner_fq) {
                out.fact(FE10_FINDING, node, f.span(node).0, owner_fq.as_bytes(), b"", b"", 0);
                return;
            }
            // Check return type of the referenced member on `owner_fq`.
            if let Some(ret_fq) = member_return_fq(cx, &owner_fq, member_name) {
                if is_fe10_specific(&ret_fq) {
                    out.fact(FE10_FINDING, node, f.span(node).0, ret_fq.as_bytes(), b"", b"", 0);
                }
            }
        }
    }
}

fn member_return_fq(cx: &mut Typed, owner_fq: &str, member_name: &str) -> Option<String> {
    match cx.sem.class(owner_fq)? {
        Cls::Proj(id) => {
            let fsd = &cx.sem.w.files[id.0 as usize];
            let found = fsd
                .decls
                .iter()
                .enumerate()
                .find(|(_, d)| d.parent == id.1 && &*d.name == member_name)
                .map(|(idx, _)| (id.0, idx as u32));
            let decl_id = found?;
            let sig = cx.sem.proj_sig(decl_id);
            ty::fq_of(&sig.ret).map(str::to_string)
        }
        Cls::Lib(lib) => lib.members.iter().find(|m| &*m.name == member_name).and_then(|m| ty::fq_of(&m.ret).map(str::to_string)),
    }
}

fn check_fe10_name_ref(cx: &mut Typed, node: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if in_non_expr_or_special_position(f, node) {
        return;
    }
    let raw = f.text_str(node).trim_matches('`').as_bytes();
    let parent = tree.parent_of(node);
    let is_qualified_sel = parent.is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node));

    if is_qualified_sel {
        let p = parent.unwrap();
        // Qualified class reference (`org.jetbrains.kotlin.descriptors.ClassDescriptor` or nested class)
        if let Qual::Class(fq) = cx.sem.qualifier(p) {
            if is_fe10_specific(&fq) {
                out.fact(FE10_FINDING, node, f.span(node).0, fq.as_bytes(), b"", b"", 0);
            }
            return;
        }
        // Property/field access on a receiver (`recv.prop`)
        let Some((recv, _)) = qualified_parts(f, p) else { return };
        let owner_fq = if matches!(tree.k(recv), K::NameRef | K::DotQualified) {
            match cx.sem.qualifier(recv) {
                Qual::Class(fq) => Some(fq.into_string()),
                _ => ty::fq_of(&cx.sem.type_of(recv)).map(str::to_string),
            }
        } else {
            ty::fq_of(&cx.sem.type_of(recv)).map(str::to_string)
        };
        if let Some(ofq) = owner_fq {
            if is_fe10_specific(&ofq) {
                out.fact(FE10_FINDING, node, f.span(node).0, ofq.as_bytes(), b"", b"", 0);
                return;
            }
        }
        let ty = cx.sem.type_of(p);
        if let Some(tfq) = ty::fq_of(&ty) {
            if is_fe10_specific(tfq) {
                out.fact(FE10_FINDING, node, f.span(node).0, tfq.as_bytes(), b"", b"", 0);
            }
        }
        return;
    }

    match cx.sem.resolve_value(node, raw) {
        Val::Classifier(fq) | Val::EnumEntry(fq) => {
            if is_fe10_specific(&fq) {
                out.fact(FE10_FINDING, node, f.span(node).0, fq.as_bytes(), b"", b"", 0);
            }
        }
        Val::Local(_) | Val::Member(_) | Val::NodeMember(_) | Val::Top(_) => {
            let ty = cx.sem.type_of(node);
            if let Some(tfq) = ty::fq_of(&ty) {
                if is_fe10_specific(tfq) {
                    out.fact(FE10_FINDING, node, f.span(node).0, tfq.as_bytes(), b"", b"", 0);
                }
            }
        }
        Val::Package(_) | Val::Unknown(_) => {}
    }
}

fn check_fe10_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(fe10_fq) = cx.for_all_callees(call, |_, callee| {
        let sig = &callee.sig;
        if is_fe10_specific(&sig.owner) {
            return Some(Some(sig.owner.to_string()));
        }
        if let Some(ret_fq) = ty::fq_of(&sig.ret) {
            if is_fe10_specific(ret_fq) {
                return Some(Some(ret_fq.to_string()));
            }
        }
        Some(None)
    }) else {
        return;
    };
    if let Some(fq) = fe10_fq {
        out.fact(FE10_FINDING, call, f.span(call).0, fq.as_bytes(), b"", b"", 0);
    }
}

fn in_non_expr_or_special_position(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(node) {
        match tree.k(p) {
            K::ValueArgumentName | K::PackageDirective | K::ClassLiteral | K::CallableRef => return true,
            K::Call if tree.first_child(p) == Some(node) => return true,
            _ => {}
        }
    }
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::DotQualified => {
                if let Some(gp) = tree.parent_of(p) {
                    if matches!(tree.k(gp), K::ClassLiteral | K::CallableRef) {
                        return true;
                    }
                }
            }
            K::ImportDirective | K::ImportList | K::PackageDirective | K::UserType => return true,
            K::Block | K::Fun | K::Class | K::File => break,
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::engine::Engine;

    #[test]
    fn kotlinc_fe10_is_opt_in_by_default() {
        assert!(!KOTLINC_FE10.default_active);
        assert!(UAST_IMPLEMENTATION.default_active);
        let cfg = Config::new(std::path::PathBuf::from("."));
        let engine = Engine::new(cfg);
        let fe10_active = engine
            .metas
            .iter()
            .zip(&engine.states)
            .any(|(m, st)| m.id == "KotlincFE10" && st.active);
        assert!(!fe10_active, "KotlincFE10 must be disabled by default");
    }
}
