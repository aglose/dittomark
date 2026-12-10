//! lint's `RestrictToDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RestrictToDetector.kt`.
//! Issues:
//! - RestrictedApi: Restricted API (kotlin-semantic)
//! - VisibleForTests: Visible Only For Tests (kotlin-semantic)
//!
//! A check of the second pass (`types`): calls and type references to declarations annotated
//! with `@VisibleForTesting` or `@RestrictTo`.
//!
//! - `VisibleForTests`: handles `PRIVATE` (default), `PACKAGE_PRIVATE`, and `PROTECTED`
//!   (and Guava/JetBrains `@VisibleForTesting` as `PRIVATE`), checking enclosing class,
//!   same-file, same-package, and subclass relationships. `otherwise = NONE` is reported as
//!   `RestrictedApi` (tests scope), matching lint.
//! - `RestrictedApi`: handles `RestrictTo.Scope.TESTS` and `RestrictTo.Scope.SUBCLASSES`
//!   (and `@VisibleForTesting(otherwise = NONE)`). Scopes that depend on Maven artifact/group
//!   coordinates (`LIBRARY`, `LIBRARY_GROUP`, `LIBRARY_GROUP_PREFIX`, `GROUP_ID`) stay silent
//!   so greenlight never over-reports.

use super::types::{Callee, Typed};
use crate::classpath::{Ann, AnnValue};
use crate::rules::prelude::*;
use crate::sem::stub::{DeclId, DeclKind, NONE};
use crate::sem::ty;
use crate::sem::{Cls, SigKind};

pub const IMPLEMENTED: bool = true;

pub static RESTRICTED_API: RuleMeta = RuleMeta {
    id: "RestrictedApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static VISIBLE_FOR_TESTS: RuleMeta = RuleMeta {
    id: "VisibleForTests",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RESTRICTED_API, &VISIBLE_FOR_TESTS];

pub static UNPORTED: &[(&str, &str)] = &[];

const RESTRICT_TO: &str = "androidx.annotation.RestrictTo";
const ANDROIDX_VFT: &str = "androidx.annotation.VisibleForTesting";
const GUAVA_VFT: &str = "com.google.common.annotations.VisibleForTesting";
const JETBRAINS_VFT: &str = "org.jetbrains.annotations.VisibleForTesting";

const ANNOTATIONS: &[&str] = &[RESTRICT_TO, ANDROIDX_VFT, GUAVA_VFT, JETBRAINS_VFT];

const VFT_PRIVATE: i64 = 2;
const VFT_PACKAGE_PRIVATE: i64 = 3;
const VFT_PROTECTED: i64 = 4;
const VFT_NONE: i64 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Tests,
    Subclasses,
    UnknownOrLibrary,
}

#[derive(Default)]
pub struct Check;

fn simple_name(fq: &str) -> &str {
    fq.rsplit('.').next().unwrap_or(fq)
}

fn package_of(fq: &str) -> &str {
    fq.rsplit_once('.').map_or("", |(p, _)| p)
}

/// Extract `otherwise` from `@VisibleForTesting`. `None` means unknown (stay silent).
fn vft_otherwise(ann: &Ann) -> Option<i64> {
    if &*ann.fq != ANDROIDX_VFT {
        return Some(VFT_PRIVATE);
    }
    match ann.value("otherwise") {
        None => Some(VFT_PRIVATE),
        Some(AnnValue::Int(v)) if matches!(*v, VFT_PRIVATE..=VFT_NONE) => Some(*v),
        Some(AnnValue::Ref(s) | AnnValue::Expr(s)) => match s.rsplit('.').next().unwrap_or(s) {
            "PRIVATE" => Some(VFT_PRIVATE),
            "PACKAGE_PRIVATE" => Some(VFT_PACKAGE_PRIVATE),
            "PROTECTED" => Some(VFT_PROTECTED),
            "NONE" => Some(VFT_NONE),
            _ => None,
        },
        _ => None,
    }
}

fn parse_scope_val(v: &AnnValue) -> Scope {
    let name = match v {
        AnnValue::Enum(_, n) => &**n,
        AnnValue::Ref(s) | AnnValue::Expr(s) => s.rsplit('.').next().unwrap_or(s),
        _ => return Scope::UnknownOrLibrary,
    };
    match name {
        "TESTS" => Scope::Tests,
        "SUBCLASSES" => Scope::Subclasses,
        _ => Scope::UnknownOrLibrary,
    }
}

fn restrict_scopes(ann: &Ann) -> Option<Vec<Scope>> {
    let mut out = Vec::new();
    for (k, v) in &ann.values {
        if &**k != "value" && !k.starts_with('#') {
            continue;
        }
        match v {
            AnnValue::Array(items) => {
                for it in items {
                    out.push(parse_scope_val(it));
                }
            }
            AnnValue::Expr(s) => {
                let trimmed = s.trim();
                let inner = trimmed
                    .strip_prefix('[')
                    .and_then(|t| t.strip_suffix(']'))
                    .or_else(|| trimmed.strip_prefix("arrayOf(").and_then(|t| t.strip_suffix(')')));
                if let Some(list) = inner {
                    for part in list.split(',') {
                        let p = part.trim();
                        if !p.is_empty() {
                            out.push(parse_scope_val(&AnnValue::Expr(p.into())));
                        }
                    }
                } else {
                    out.push(parse_scope_val(v));
                }
            }
            other => out.push(parse_scope_val(other)),
        }
    }
    if out.is_empty() {
        return None;
    }
    Some(out)
}

/// Collect the fully-qualified names of all enclosing classes/objects at `node` in `cx.f`.
fn enclosing_classes(cx: &Typed, node: u32) -> Vec<String> {
    let f = cx.f;
    let tree = f.tree;
    let mut decl_nodes = Vec::new();
    let mut curr = tree.parent_of(node);
    while let Some(p) = curr {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration) {
            decl_nodes.push(p);
        }
        curr = tree.parent_of(p);
    }
    let mut fqs = Vec::new();
    for dn in decl_nodes {
        if let Some(d) = cx.sem.fs.decls.iter().find(|d| d.node == dn && !d.fq.is_empty()) {
            fqs.push(d.fq.to_string());
        }
    }
    fqs
}

/// Check if any enclosing class at `node` is `target_owner` or a subclass of it.
/// Returns `None` if a supertype linearization is incomplete (unknown -> stay silent).
fn is_in_class_or_subclass(cx: &mut Typed, node: u32, target_owner: &str) -> Option<bool> {
    let enclosing = enclosing_classes(cx, node);
    for cls_fq in enclosing {
        if cls_fq == target_owner {
            return Some(true);
        }
        let lin = cx.sem.lin(&cls_fq);
        if lin.items.iter().any(|t| ty::fq_of(t) == Some(target_owner)) {
            return Some(true);
        }
        if !lin.complete {
            return None;
        }
    }
    Some(false)
}

fn callee_package(cx: &Typed, callee: &Callee) -> String {
    if let Some(id) = callee.sig.decl {
        return cx.sem.w.files[id.0 as usize].package.to_string();
    }
    if callee.sig.member {
        package_of(&callee.sig.owner).to_string()
    } else {
        callee.sig.owner.to_string()
    }
}

fn same_file(cx: &Typed, decl: Option<DeclId>) -> bool {
    decl.is_some_and(|id| cx.sem.w.files[id.0 as usize].file == cx.sem.fs.file)
}

#[derive(Clone, PartialEq, Eq)]
struct Finding {
    restricted: bool,
    message: String,
}

fn check_call_callee(cx: &mut Typed, call: u32, callee: &Callee) -> Option<Vec<Finding>> {
    match callee.sig.kind {
        SigKind::Fun | SigKind::Ctor => {}
        SigKind::Prop => return None,
    }
    let infos = match cx.context(callee) {
        Some(context) => {
            if context.is_empty() {
                return Some(Vec::new());
            }
            cx.relevant(&context, ANNOTATIONS)?
        }
        None if callee.sig.kind == SigKind::Ctor && callee.sig.decl.is_none() => {
            // Project class with an implicit primary constructor: `Typed::context` has no
            // member entry for it, so read the class's own annotations directly.
            let Some(Cls::Proj(cid)) = cx.sem.class(&callee.sig.owner) else {
                return None;
            };
            proj_class_infos(cx, cid)?
        }
        None => return None,
    };
    if infos.is_empty() {
        return Some(Vec::new());
    }

    let caller_pkg = cx.sem.fs.package.to_string();
    let target_pkg = callee_package(cx, callee);
    let in_same_pkg = caller_pkg == target_pkg;
    let in_same_file = same_file(cx, callee.sig.decl);
    let owner = &*callee.sig.owner;

    let target_label = if callee.sig.kind == SigKind::Ctor {
        simple_name(owner).to_string()
    } else if callee.sig.member && !owner.is_empty() {
        format!("{}.{}", simple_name(owner), callee.sig.name)
    } else {
        callee.sig.name.to_string()
    };

    let mut out = Vec::new();
    for info in infos {
        let fq = info.fq();
        if fq == RESTRICT_TO {
            let scopes = restrict_scopes(&info.ann)?;
            // If any scope is library/group/unknown, stay silent (may be allowed by that scope).
            if scopes.contains(&Scope::UnknownOrLibrary) {
                continue;
            }
            if scopes.contains(&Scope::Subclasses) && !scopes.contains(&Scope::Tests) {
                if !owner.is_empty() && !is_in_class_or_subclass(cx, call, owner)? {
                    out.push(Finding {
                        restricted: true,
                        message: format!("{target_label} can only be called from subclasses"),
                    });
                }
            } else if scopes.contains(&Scope::Tests) && !scopes.contains(&Scope::Subclasses) {
                out.push(Finding {
                    restricted: true,
                    message: format!("{target_label} can only be called from tests"),
                });
            } else if scopes.contains(&Scope::Tests) && scopes.contains(&Scope::Subclasses) {
                if !owner.is_empty() && !is_in_class_or_subclass(cx, call, owner)? {
                    out.push(Finding {
                        restricted: true,
                        message: format!("{target_label} can only be called from tests or subclasses"),
                    });
                }
            }
        } else if matches!(fq, ANDROIDX_VFT | GUAVA_VFT | JETBRAINS_VFT) {
            let otherwise = vft_otherwise(&info.ann)?;
            if otherwise == VFT_NONE {
                // lint reports `otherwise = NONE` as `RestrictedApi` (tests scope).
                out.push(Finding {
                    restricted: true,
                    message: format!("{target_label} can only be called from tests"),
                });
                continue;
            }
            // Same file or enclosing class is allowed for VisibleForTests.
            if in_same_file {
                continue;
            }
            if !owner.is_empty() && enclosing_classes(cx, call).iter().any(|c| c == owner) {
                continue;
            }
            let allowed = match otherwise {
                VFT_PRIVATE => false,
                VFT_PACKAGE_PRIVATE => in_same_pkg,
                VFT_PROTECTED => {
                    in_same_pkg || (!owner.is_empty() && is_in_class_or_subclass(cx, call, owner)?)
                }
                _ => return None,
            };
            if !allowed {
                let scope_str = match otherwise {
                    VFT_PRIVATE => "private",
                    VFT_PACKAGE_PRIVATE => "package private",
                    VFT_PROTECTED => "protected",
                    _ => unreachable!(),
                };
                out.push(Finding {
                    restricted: false,
                    message: format!("This method should only be accessed from tests or within {scope_str} scope"),
                });
            }
        }
    }
    Some(out)
}

/// Check a `K::UserType` reference for `@RestrictTo(Scope.TESTS)` on the referenced class.
fn check_user_type(cx: &mut Typed, ut: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    // Only check direct type references (parameters, properties, return types, casts),
    // not imports, package directives, or supertype entries.
    let Some(parent) = tree.parent_of(ut) else { return };
    if tree.k(parent) != K::TypeReference {
        return;
    }
    let Some(last_name) = tree.children(ut).filter(|&c| tree.k(c) == K::NameRef).last() else {
        return;
    };
    let written = f.text_str(last_name).trim_matches('`');
    if !cx.may_be_annotated(written, &[RESTRICT_TO]) {
        return;
    }
    let ty = cx.sem.type_of_ref(parent);
    let Some(fq) = ty::fq_of(&ty) else { return };
    // Look up whether the class itself has `@RestrictTo(TESTS)`.
    let is_tests_only = match cx.sem.class(fq) {
        Some(Cls::Proj(id)) => {
            let decl = cx.sem.w.decl(id);
            if decl.kind == DeclKind::AnnotationClass || decl.node == NONE {
                return;
            }
            // Synthesize a dummy constructor-less check by reading class annotations via a
            // synthetic Sig if needed, or checking the project file's annotations directly.
            class_has_tests_restrict_proj(cx, id)
        }
        Some(Cls::Lib(_)) => {
            cx.sem.w.cp.class_anns(fq).and_then(|ca| {
                ca.anns.iter().find(|a| &*a.fq == RESTRICT_TO).and_then(|a| {
                    let scopes = restrict_scopes(a)?;
                    Some(scopes.len() == 1 && scopes[0] == Scope::Tests)
                })
            })
        }
        None => return,
    };
    if is_tests_only == Some(true) {
        let name = simple_name(fq);
        out.report(&RESTRICTED_API, ut, f.span(ut).0, format!("{name} can only be accessed from tests"));
    }
}

/// Read `ANNOTATIONS` on a project class (Origin::Class and above) via one of its members.
fn proj_class_infos(cx: &mut Typed, id: DeclId) -> Option<Vec<super::types::Info>> {
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    let &child_idx = decl
        .children
        .iter()
        .find(|&&ci| matches!(fs.decls[ci as usize].kind, DeclKind::Ctor | DeclKind::Fun))?;
    let sig = cx.sem.proj_sig((id.0, child_idx));
    let callee = Callee { sig, env: Default::default() };
    let ctx = cx.context(&callee)?;
    let infos = cx.relevant(&ctx, ANNOTATIONS)?;
    Some(
        infos
            .into_iter()
            .filter(|i| i.origin != super::types::Origin::Method && i.origin != super::types::Origin::Parameter)
            .collect(),
    )
}

/// Check if a project class declaration has `@RestrictTo(Scope.TESTS)` (and no other scopes).
fn class_has_tests_restrict_proj(cx: &mut Typed, id: DeclId) -> Option<bool> {
    let infos = proj_class_infos(cx, id)?;
    for info in infos {
        if info.origin == super::types::Origin::Class && info.fq() == RESTRICT_TO {
            let scopes = restrict_scopes(&info.ann)?;
            if scopes.len() == 1 && scopes[0] == Scope::Tests {
                return Some(true);
            }
        }
    }
    Some(false)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::UserType]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[&[RESTRICT_TO], ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        if tree.k(node) == K::UserType {
            if out.is_enabled(&RESTRICTED_API) {
                check_user_type(cx, node, out);
            }
            return;
        }
        // K::Call
        let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let written = f.text_str(callee_node).trim_matches('`');
        if !cx.may_be_annotated(written, ANNOTATIONS) {
            return;
        }
        let Some(findings) = cx.for_all_callees(node, |cx, callee| check_call_callee(cx, node, callee)) else {
            return;
        };
        for finding in findings {
            let issue = if finding.restricted { &RESTRICTED_API } else { &VISIBLE_FOR_TESTS };
            out.report(issue, node, f.span(node).0, finding.message);
        }
    }
}
