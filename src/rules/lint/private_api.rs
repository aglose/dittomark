//! lint's `PrivateApiDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PrivateApiDetector.kt`.
//! Issues:
//! - PrivateApi: Using internal APIs (kotlin-semantic)
//! - DiscouragedPrivateApi: Using discouraged private API (kotlin-semantic)
//! - SoonBlockedPrivateApi: Using Soon-to-Be Blocked Private API (kotlin-semantic)
//! - BlockedPrivateApi: Using Blocked Private API (kotlin-semantic)
//!
//! Uses `PrivateApiDb` (`private-apis.txt` from the installed Android command-line tools'
//! `tools.lint-checks.jar`) and `ApiDb` (`api-versions.xml`) to check reflective calls to:
//! - `Class.forName`, `ClassLoader.loadClass`, `DexFile.loadClass`, `Class.getDeclaredConstructor`
//! - `Class.getDeclaredMethod`, `Class.getDeclaredField`
//!
//! Honours `targetSdk` (from `.greenlight/model` / manifest / config) and enclosing `SDK_INT`
//! upper-bound version checks (`VersionChecks.getOuterVersionCheckConstraint`). Stays silent
//! when `PrivateApiDb`, `ApiDb`, `targetSdk`, or the reflected class/member name is unknown.

use super::api::{jvm_type_desc, outer_max_at};
use super::types::Typed;
use crate::classpath::{PrivateApiDb, Restriction};
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, SigKind};

pub const IMPLEMENTED: bool = true;

pub static PRIVATE_API: RuleMeta = RuleMeta {
    id: "PrivateApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DISCOURAGED_PRIVATE_API: RuleMeta = RuleMeta {
    id: "DiscouragedPrivateApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SOON_BLOCKED_PRIVATE_API: RuleMeta = RuleMeta {
    id: "SoonBlockedPrivateApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static BLOCKED_PRIVATE_API: RuleMeta = RuleMeta {
    id: "BlockedPrivateApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &PRIVATE_API,
    &DISCOURAGED_PRIVATE_API,
    &SOON_BLOCKED_PRIVATE_API,
    &BLOCKED_PRIVATE_API,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG_PRIVATE_API: &str =
    "Accessing internal APIs via reflection is not supported and may not work on all devices or in the future";

#[derive(Default)]
pub struct Check {
    target_sdk: Option<u32>,
}

fn call_location_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn find_val_initializer(f: &KtFile, ref_node: u32, name: &[u8]) -> Option<u32> {
    let tree = f.tree;
    let mut child = ref_node;
    let mut cur = tree.parent_of(child);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Block => {
                for sib in tree.children(p).collect::<Vec<_>>().into_iter().rev() {
                    if sib >= child {
                        continue;
                    }
                    if tree.k(sib) == K::Property
                        && f.own_token(sib, T::Var).is_none()
                        && f.name(sib) == Some(name)
                    {
                        return initializer(f, sib);
                    }
                }
            }
            K::ClassBody | K::File => {
                for decl in tree.children(p) {
                    if tree.k(decl) == K::Property
                        && f.own_token(decl, T::Var).is_none()
                        && f.name(decl) == Some(name)
                    {
                        return initializer(f, decl);
                    }
                }
            }
            _ => {}
        }
        child = p;
        cur = tree.parent_of(p);
    }
    None
}

fn eval_const_string(f: &KtFile, expr: u32, depth: u32) -> Option<String> {
    if depth > 6 {
        return None;
    }
    let tree = f.tree;
    let e = deparenthesize(f, expr);
    match tree.k(e) {
        K::StringTemplate => plain_string(f, e).map(|b| String::from_utf8_lossy(b).into_owned()),
        K::Binary if f.op_kind(e) == T::Plus => {
            let (Some(lhs), Some(rhs)) = (tree.first_child(e), tree.last_child(e)) else { return None };
            let mut l = eval_const_string(f, lhs, depth + 1)?;
            let r = eval_const_string(f, rhs, depth + 1)?;
            l.push_str(&r);
            Some(l)
        }
        K::NameRef => {
            let init = find_val_initializer(f, e, f.text(e))?;
            eval_const_string(f, init, depth + 1)
        }
        K::Block if tree.children(e).count() == 1 => {
            let inner = tree.first_child(e)?;
            eval_const_string(f, inner, depth + 1)
        }
        _ => None,
    }
}

fn primitive_class_literal_desc(fq: &str, force_primitive: bool) -> Option<(String, String)> {
    // Real lint's `getJavaClassType` unboxes `Class<Integer>` / `Class<Boolean>` only for
    // `javaPrimitiveType` (and `.TYPE`); `Int::class.java` stays boxed `Ljava/lang/Integer;`.
    let (prim_dot, prim_desc, box_dot, box_desc) = match fq {
        "kotlin.Boolean" | "java.lang.Boolean" => ("boolean", "Z", "java.lang.Boolean", "Ljava/lang/Boolean;"),
        "kotlin.Byte" | "java.lang.Byte" => ("byte", "B", "java.lang.Byte", "Ljava/lang/Byte;"),
        "kotlin.Char" | "java.lang.Character" => ("char", "C", "java.lang.Character", "Ljava/lang/Character;"),
        "kotlin.Short" | "java.lang.Short" => ("short", "S", "java.lang.Short", "Ljava/lang/Short;"),
        "kotlin.Int" | "java.lang.Integer" => ("int", "I", "java.lang.Integer", "Ljava/lang/Integer;"),
        "kotlin.Long" | "java.lang.Long" => ("long", "J", "java.lang.Long", "Ljava/lang/Long;"),
        "kotlin.Float" | "java.lang.Float" => ("float", "F", "java.lang.Float", "Ljava/lang/Float;"),
        "kotlin.Double" | "java.lang.Double" => ("double", "D", "java.lang.Double", "Ljava/lang/Double;"),
        "kotlin.Unit" | "java.lang.Void" => ("void", "V", "java.lang.Void", "Ljava/lang/Void;"),
        _ => return None,
    };
    if force_primitive {
        Some((prim_dot.to_string(), prim_desc.to_string()))
    } else {
        Some((box_dot.to_string(), box_desc.to_string()))
    }
}

fn dot_to_internal(cx: &mut Typed, db: Option<&PrivateApiDb>, dot_fq: &str) -> String {
    if dot_fq.contains('/') || dot_fq.contains('$') {
        return dot_fq.replace('.', "/");
    }
    if cx.sem.class(dot_fq).is_some() {
        return dot_fq.replace('.', "/");
    }
    let parts: Vec<&str> = dot_fq.split('.').collect();
    if parts.len() <= 1 {
        return dot_fq.to_string();
    }
    // Check if an outer prefix resolves on the classpath or in the API db.
    for split in (1..parts.len()).rev() {
        let outer_dot = parts[..split].join(".");
        let outer_internal = parts[..split].join("/");
        let is_class = cx.sem.class(&outer_dot).is_some()
            || cx.api().is_some_and(|a| a.class(&outer_internal).is_some());
        if is_class {
            let inner = parts[split..].join("$");
            return format!("{outer_internal}${inner}");
        }
    }
    // Probe private-apis.txt for inner class splits (e.g. `android/view/View$AttachInfo`).
    if let Some(db) = db {
        for split in (1..parts.len()).rev() {
            let cand = format!("{}${}", parts[..split].join("/"), parts[split..].join("$"));
            if db.has_class(&cand) {
                return cand;
            }
        }
    }
    dot_fq.replace('.', "/")
}

fn resolve_java_class(cx: &mut Typed, db: Option<&PrivateApiDb>, expr: u32, depth: u32) -> Option<(String, String)> {
    if depth > 6 {
        return None;
    }
    let f = cx.f;
    let tree = f.tree;
    let e = deparenthesize(f, expr);
    match tree.k(e) {
        K::DotQualified | K::SafeQualified => {
            let (Some(recv), Some(sel)) = (tree.first_child(e), tree.last_child(e)) else { return None };
            match tree.k(sel) {
                K::NameRef => {
                    let sel_name = f.text_str(sel).trim_matches('`');
                    let r_inner = deparenthesize(f, recv);
                    if tree.k(r_inner) == K::ClassLiteral
                        && matches!(sel_name, "java" | "javaPrimitiveType" | "javaObjectType")
                    {
                        let ty_ref = tree.child(r_inner, K::TypeReference).or_else(|| tree.first_child(r_inner))?;
                        let kt_ty = cx.sem.type_of_ref(ty_ref);
                        if let Some(fq) = ty::fq_of(&kt_ty) {
                            if let Some((dot, desc)) = primitive_class_literal_desc(fq, sel_name == "javaPrimitiveType") {
                                return Some((dot, desc));
                            }
                            let dot = fq.to_string();
                            let desc = match fq {
                                "kotlin.Array" => {
                                    if let Ty::Class { args, .. } = &kt_ty {
                                        let inner_fq = args.first().and_then(|a| ty::fq_of(&a.ty))?;
                                        let internal = dot_to_internal(cx, db, inner_fq);
                                        format!("[{}", inner_desc_from_fq(&kt_ty, &internal)?)
                                    } else {
                                        return None;
                                    }
                                }
                                "kotlin.IntArray" | "kotlin.LongArray" | "kotlin.ByteArray" | "kotlin.CharArray"
                                | "kotlin.ShortArray" | "kotlin.FloatArray" | "kotlin.DoubleArray"
                                | "kotlin.BooleanArray" | "kotlin.String" | "kotlin.Any" | "kotlin.CharSequence"
                                | "kotlin.collections.List" | "kotlin.collections.MutableList"
                                | "kotlin.collections.Set" | "kotlin.collections.MutableSet"
                                | "kotlin.collections.Map" | "kotlin.collections.MutableMap"
                                | "kotlin.collections.Collection" | "kotlin.collections.MutableCollection"
                                | "kotlin.collections.Iterable" | "kotlin.collections.MutableIterable" => {
                                    jvm_type_desc(&kt_ty)?
                                }
                                _ => format!("L{};", dot_to_internal(cx, db, fq)),
                            };
                            return Some((dot, desc));
                        }
                    }
                    // `Integer.TYPE`, `java.lang.Boolean.TYPE`, etc.
                    if sel_name == "TYPE" {
                        let rt = f.text_str(r_inner).trim();
                        let mapped = match rt {
                            "Boolean" | "java.lang.Boolean" => Some(("boolean", "Z")),
                            "Byte" | "java.lang.Byte" => Some(("byte", "B")),
                            "Character" | "java.lang.Character" => Some(("char", "C")),
                            "Short" | "java.lang.Short" => Some(("short", "S")),
                            "Integer" | "java.lang.Integer" => Some(("int", "I")),
                            "Long" | "java.lang.Long" => Some(("long", "J")),
                            "Float" | "java.lang.Float" => Some(("float", "F")),
                            "Double" | "java.lang.Double" => Some(("double", "D")),
                            "Void" | "java.lang.Void" => Some(("void", "V")),
                            _ => None,
                        };
                        if let Some((d, j)) = mapped {
                            return Some((d.to_string(), j.to_string()));
                        }
                    }
                    // `obj.javaClass`
                    if sel_name == "javaClass" {
                        let t = cx.sem.type_of(r_inner);
                        let fq = ty::fq_of(&t)?;
                        let desc = jvm_type_desc(&t)?;
                        return Some((fq.to_string(), desc));
                    }
                    // `expr` itself has type `Class<T>` or unknown
                    None
                }
                K::Call => {
                    let callee = tree.first_child(sel).filter(|&c| tree.k(c) == K::NameRef)?;
                    match f.text_str(callee).trim_matches('`') {
                        "forName" | "loadClass" => {
                            let arg0 = value_args(f, sel).next().and_then(|a| arg_expression(f, a))?;
                            let cls_name = eval_const_string(f, arg0, 0)?;
                            let internal = cls_name.replace('.', "/");
                            Some((cls_name, format!("L{internal};")))
                        }
                        "getClass" if value_args(f, sel).next().is_none() => {
                            let t = cx.sem.type_of(recv);
                            let fq = ty::fq_of(&t)?;
                            let desc = jvm_type_desc(&t)?;
                            Some((fq.to_string(), desc))
                        }
                        _ => None,
                    }
                }
                _ => None,
            }
        }
        K::Call => {
            let callee = tree.first_child(e).filter(|&c| tree.k(c) == K::NameRef)?;
            if matches!(f.text_str(callee).trim_matches('`'), "forName" | "loadClass") {
                let arg0 = value_args(f, e).next().and_then(|a| arg_expression(f, a))?;
                let cls_name = eval_const_string(f, arg0, 0)?;
                let internal = cls_name.replace('.', "/");
                return Some((cls_name, format!("L{internal};")));
            }
            None
        }
        K::NameRef => {
            if let Some(init) = find_val_initializer(f, e, f.text(e)) {
                if let Some(res) = resolve_java_class(cx, db, init, depth + 1) {
                    return Some(res);
                }
            }
            // Also check `Class<T>` type argument if typed explicitly.
            let t = cx.sem.type_of(e);
            if let Ty::Class { fq, args, .. } = &t {
                if &**fq == "java.lang.Class" && args.len() == 1 {
                    if let Some(arg_fq) = ty::fq_of(&args[0].ty) {
                        let desc = format!("L{};", dot_to_internal(cx, db, arg_fq));
                        return Some((arg_fq.to_string(), desc));
                    }
                }
            }
            None
        }
        _ => {
            // Unpack `expr` type `Class<T>` (e.g. `Class.forName(...)` typed expression).
            let t = cx.sem.type_of(e);
            if let Ty::Class { fq, args, .. } = &t {
                if &**fq == "java.lang.Class" && args.len() == 1 {
                    if let Some(arg_fq) = ty::fq_of(&args[0].ty) {
                        let desc = format!("L{};", dot_to_internal(cx, db, arg_fq));
                        return Some((arg_fq.to_string(), desc));
                    }
                }
            }
            None
        }
    }
}

fn inner_desc_from_fq(outer_ty: &Ty, internal_elem: &str) -> Option<String> {
    let Ty::Class { args, .. } = outer_ty else { return None };
    let first = &args.first()?.ty;
    if ty::fq_of(first).is_some_and(|fq| fq.starts_with("kotlin.")) {
        jvm_type_desc(first)
    } else {
        Some(format!("L{internal_elem};"))
    }
}

fn effective_target_sdk(cx: &Typed, fallback: Option<u32>) -> Option<u32> {
    cx.manifest_info().and_then(|m| m.target_sdk).or(fallback)
}

fn is_allowed(f: &KtFile, call: u32, target_sdk: u32, max_sdk: u32) -> bool {
    if target_sdk <= max_sdk {
        return true;
    }
    outer_max_at(f, call).is_some_and(|m| m <= max_sdk)
}

fn report_issue(
    f: &KtFile,
    call: u32,
    loc_off: u32,
    restriction: Restriction,
    member_name: &str,
    target_sdk: u32,
    out: &mut Sink,
) {
    match restriction {
        Restriction::Deny => {
            out.report(
                &BLOCKED_PRIVATE_API,
                call,
                loc_off,
                format!("Reflective access to {member_name} is forbidden when targeting API {target_sdk} and above"),
            );
        }
        Restriction::MaybeMaxO => report_max(f, call, loc_off, member_name, target_sdk, 26, out),
        Restriction::MaybeMaxP => report_max(f, call, loc_off, member_name, target_sdk, 28, out),
        Restriction::MaybeMaxQ => report_max(f, call, loc_off, member_name, target_sdk, 29, out),
        Restriction::MaybeMaxR => report_max(f, call, loc_off, member_name, target_sdk, 30, out),
        Restriction::Maybe => {
            out.report(
                &DISCOURAGED_PRIVATE_API,
                call,
                loc_off,
                format!(
                    "Reflective access to {member_name}, which is not part of the public SDK and therefore likely to change in future Android releases"
                ),
            );
        }
        Restriction::Unknown => {}
    }
}

fn report_max(f: &KtFile, call: u32, loc_off: u32, member_name: &str, target_sdk: u32, max_sdk: u32, out: &mut Sink) {
    if is_allowed(f, call, target_sdk, max_sdk) {
        out.report(
            &DISCOURAGED_PRIVATE_API,
            call,
            loc_off,
            format!(
                "Reflective access to {member_name}, which is not part of the public SDK and therefore likely to change in future Android releases"
            ),
        );
    } else {
        out.report(
            &SOON_BLOCKED_PRIVATE_API,
            call,
            loc_off,
            format!("Reflective access to {member_name} will throw an exception when targeting API {target_sdk} and above"),
        );
    }
}

fn check_load_class(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(arg0) = value_args(f, call).next().and_then(|a| arg_expression(f, a)) else { return };
    let Some(cls_name) = eval_const_string(f, arg0, 0) else { return };
    let loc_off = call_location_offset(f, call);

    if cls_name.starts_with("com.android.internal.") {
        out.report(&PRIVATE_API, call, loc_off, MSG_PRIVATE_API);
        return;
    }
    if cls_name.starts_with("com.android.")
        || (cls_name.starts_with("android.") && !cls_name.starts_with("android.support."))
    {
        if cx.sem.class(&cls_name).is_some() {
            return;
        }
        let Some(api) = cx.api() else { return };
        let internal = cls_name.replace('.', "/");
        if api.class(&internal).is_none() {
            out.report(&PRIVATE_API, call, loc_off, MSG_PRIVATE_API);
        }
    }
}

fn has_class_member(cx: &mut Typed, dot_owner: &str, member_name: &str, want_method: bool) -> Option<bool> {
    let Cls::Lib(_) = cx.sem.class(dot_owner)? else {
        // Project class: we have full source, not an internal Android class.
        return Some(true);
    };
    let me = cx.sem.self_type(dot_owner);
    let (mems, complete) = cx.sem.members(&me, member_name);
    let hit = mems.iter().any(|m| {
        if want_method {
            m.sig.kind == SigKind::Fun
        } else {
            m.sig.kind == SigKind::Prop
        }
    });
    if hit {
        Some(true)
    } else if complete {
        Some(false)
    } else {
        None
    }
}

fn method_param_desc(cx: &mut Typed, db: Option<&PrivateApiDb>, args: &[u32]) -> Option<String> {
    let f = cx.f;
    let mut param_desc = String::from("(");
    for &arg in &args[1..] {
        // Skip variadic Array<Class> / spread calls we cannot determine statically.
        if f.text_str(arg).trim_start().starts_with('*') {
            return None;
        }
        let expr = arg_expression(f, arg)?;
        let (_, desc) = resolve_java_class(cx, db, expr, 0)?;
        param_desc.push_str(&desc);
    }
    param_desc.push(')');
    Some(param_desc)
}

fn check_member_lookup(cx: &mut Typed, call: u32, want_method: bool, fallback_target_sdk: Option<u32>, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(parent) = tree.parent_of(call).filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call)) else {
        return;
    };
    let Some(recv) = tree.first_child(parent) else { return };
    let db = cx.private_api();

    let Some((dot_owner, _)) = resolve_java_class(cx, db, recv, 0) else { return };
    let args: Vec<u32> = value_args(f, call).collect();
    if args.is_empty() {
        return;
    }
    let Some(arg0) = arg_expression(f, args[0]) else { return };
    let Some(member_name) = eval_const_string(f, arg0, 0) else { return };

    let loc_off = call_location_offset(f, call);
    let internal_owner = dot_to_internal(cx, db, &dot_owner);

    let known_on_classpath = has_class_member(cx, &dot_owner, &member_name, want_method);
    if known_on_classpath == Some(true) {
        let Some(target_sdk) = effective_target_sdk(cx, fallback_target_sdk) else { return };
        let Some(db) = db else { return };
        let restriction = if want_method {
            let Some(param_desc) = method_param_desc(cx, Some(db), &args) else { return };
            db.method_restriction(&internal_owner, &member_name, &param_desc)
        } else {
            db.field_restriction(&internal_owner, &member_name)
        };
        report_issue(f, call, loc_off, restriction, &member_name, target_sdk, out);
        return;
    }

    let Some(target_sdk) = effective_target_sdk(cx, fallback_target_sdk) else { return };
    if target_sdk < 26 {
        // If supertype chain was incomplete on classpath, stay silent rather than over-report.
        if known_on_classpath.is_none() && cx.sem.class(&dot_owner).is_some() {
            return;
        }
        if dot_owner.starts_with("com.android.") || dot_owner.starts_with("android.") {
            out.report(&PRIVATE_API, call, loc_off, MSG_PRIVATE_API);
        }
        return;
    }

    let Some(db) = db else { return };
    let restriction = if want_method {
        let Some(param_desc) = method_param_desc(cx, Some(db), &args) else { return };
        db.method_restriction(&internal_owner, &member_name, &param_desc)
    } else {
        db.field_restriction(&internal_owner, &member_name)
    };
    report_issue(f, call, loc_off, restriction, &member_name, target_sdk, out);
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.target_sdk = cfg.target_sdk();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(callee) = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
        let name = f.text_str(callee).trim_matches('`');
        if !matches!(
            name,
            "forName" | "loadClass" | "getDeclaredConstructor" | "getDeclaredMethod" | "getDeclaredField"
        ) {
            return;
        }
        let owner = cx.for_all_callees(call, |_, c| Some(c.sig.owner.to_string()));
        let Some(owner) = owner else { return };
        match (name, owner.as_str()) {
            ("loadClass", "java.lang.ClassLoader" | "dalvik.system.DexFile") => {
                check_load_class(cx, call, out);
            }
            ("forName" | "getDeclaredConstructor", "java.lang.Class") => {
                check_load_class(cx, call, out);
            }
            ("getDeclaredMethod", "java.lang.Class") => {
                check_member_lookup(cx, call, true, self.target_sdk, out);
            }
            ("getDeclaredField", "java.lang.Class") => {
                check_member_lookup(cx, call, false, self.target_sdk, out);
            }
            _ => {}
        }
    }
}
