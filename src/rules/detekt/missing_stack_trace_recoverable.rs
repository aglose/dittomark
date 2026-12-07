//! detekt `MissingStackTraceRecoverable` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/MissingStackTraceRecoverable.kt
//! Default options: {}

use crate::classpath::{callable_flags as cf, CallableKind};
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::stub::DeclId;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Cls, Sem};
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MissingStackTraceRecoverable",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const STACK_TRACE_RECOVERABLE: &str = "kotlin.coroutines.debug.StackTraceRecoverable";

fn is_throwable_fq(fq: &str) -> bool {
    matches!(fq, "java.lang.Throwable" | "kotlin.Throwable")
}

fn is_string_fq(fq: &str) -> bool {
    matches!(fq, "java.lang.String" | "kotlin.String")
}

fn accessor_uses_field(f: &KtFile, acc: u32) -> bool {
    for d in f.tree.descendants(acc) {
        if f.tree.k(d) == K::NameRef && f.text(d) == b"field" {
            // Avoid counting `a.field` as backing field reference.
            let is_sel = f.tree.parent_of(d).is_some_and(|p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(d));
            if !is_sel {
                return true;
            }
        }
    }
    false
}

fn property_has_backing_field(f: &KtFile, prop: u32) -> bool {
    if f.has_modifier(prop, Soft::Abstract) || f.has_modifier(prop, Soft::Const) {
        return false;
    }
    if f.tree.child(prop, K::PropertyDelegate).is_some() {
        return true;
    }
    if f.has_modifier(prop, Soft::Lateinit) || initializer(f, prop).is_some() {
        return true;
    }
    let is_var = f.own_token(prop, T::Var).is_some();
    let mut has_getter = false;
    let mut has_setter = false;
    for c in f.tree.children(prop) {
        if f.tree.k(c) != K::PropertyAccessor {
            continue;
        }
        if f.own_token(c, T::Ident).is_some_and(|t| f.tok(t).soft() == Soft::Get) {
            has_getter = true;
            if accessor_uses_field(f, c) {
                return true;
            }
        } else {
            has_setter = true;
            if accessor_uses_field(f, c) {
                return true;
            }
        }
    }
    if is_var && has_getter && !has_setter {
        return true;
    }
    !has_getter && !has_setter && f.own_token(prop, T::Val).is_none()
}

fn class_has_own_instance_fields(f: &KtFile, class_node: u32) -> bool {
    if let Some(pc) = f.tree.child(class_node, K::PrimaryConstructor) {
        for p in value_params(f, pc) {
            if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                return true;
            }
        }
    }
    if let Some(body) = f.tree.child(class_node, K::ClassBody) {
        for c in f.tree.children(body) {
            if f.tree.k(c) == K::Property && property_has_backing_field(f, c) {
                return true;
            }
        }
    }
    false
}

fn proj_has_instance_fields_and_supers(cx: &mut Sem, id: DeclId) -> Option<(bool, Vec<String>)> {
    let fsd = &cx.w.files[id.0 as usize];
    let node = fsd.decls[id.1 as usize].node;
    let has_own = if fsd.file == cx.fs.file {
        if fsd.decls[id.1 as usize].kind == crate::sem::stub::DeclKind::Interface {
            false
        } else {
            class_has_own_instance_fields(cx.f, node)
        }
    } else if fsd.src.is_empty() {
        return None;
    } else {
        let mut ws = KtWorkspace::default();
        ws.parse(&fsd.src);
        let other_f = KtFile::new("", &fsd.src, &ws.lexed, &ws.tree);
        if node >= ws.tree.len() || ws.tree.k(node) != K::Class {
            return None;
        }
        if is_interface(&other_f, node) {
            false
        } else {
            class_has_own_instance_fields(&other_f, node)
        }
    };
    if has_own {
        return Some((true, Vec::new()));
    }
    let d = cx.w.decl(id);
    let ctx = cx.decl_ctx(id, false);
    let mut supers = Vec::new();
    for s in &d.supers {
        match cx.resolve_text(s, &ctx) {
            Ty::Class { fq, .. } => supers.push(fq.to_string()),
            _ => return None,
        }
    }
    Some((false, supers))
}

fn fq_has_instance_fields_in_hierarchy(cx: &mut Sem, fq: &str, seen: &mut HashSet<String>) -> Option<bool> {
    if is_throwable_fq(fq) || fq == "kotlin.Any" || fq == "java.lang.Object" {
        return Some(false);
    }
    if !seen.insert(fq.to_string()) {
        return Some(false);
    }
    match cx.class(fq)? {
        Cls::Proj(id) => {
            let (own, supers) = proj_has_instance_fields_and_supers(cx, id)?;
            if own {
                return Some(true);
            }
            let mut any_unknown = false;
            for sfq in supers {
                match fq_has_instance_fields_in_hierarchy(cx, &sfq, seen) {
                    Some(true) => return Some(true),
                    Some(false) => {}
                    None => any_unknown = true,
                }
            }
            if any_unknown { None } else { Some(false) }
        }
        Cls::Lib(lib) => {
            for m in &lib.members {
                match m.kind {
                    CallableKind::JavaField if m.flags & cf::STATIC == 0 => return Some(true),
                    CallableKind::Prop if m.flags & (cf::CONST | cf::ABSTRACT) == 0 => return None,
                    _ => {}
                }
            }
            let mut any_unknown = false;
            for s in &lib.supertypes {
                let Ty::Class { fq: sfq, .. } = s else {
                    any_unknown = true;
                    continue;
                };
                match fq_has_instance_fields_in_hierarchy(cx, sfq, seen) {
                    Some(true) => return Some(true),
                    Some(false) => {}
                    None => any_unknown = true,
                }
            }
            if any_unknown { None } else { Some(false) }
        }
    }
}

fn node_has_instance_fields_in_hierarchy(cx: &mut Sem, class_node: u32, direct_supers: &[Ty]) -> Option<bool> {
    if class_has_own_instance_fields(cx.f, class_node) {
        return Some(true);
    }
    let mut seen = HashSet::new();
    let mut any_unknown = false;
    for s in direct_supers {
        let Ty::Class { fq, .. } = s else {
            any_unknown = true;
            continue;
        };
        match fq_has_instance_fields_in_hierarchy(cx, fq, &mut seen) {
            Some(true) => return Some(true),
            Some(false) => {}
            None => any_unknown = true,
        }
    }
    if any_unknown { None } else { Some(false) }
}

fn has_private_or_protected(f: &KtFile, decl: u32) -> bool {
    f.has_modifier(decl, Soft::Private) || f.has_modifier(decl, Soft::Protected)
}

fn matches_standard_shape(params: &[Option<&str>]) -> Option<bool> {
    match params.len() {
        0 => Some(true),
        1 => match params[0] {
            Some(fq) => Some(is_string_fq(fq) || is_throwable_fq(fq)),
            None => None,
        },
        2 => match (params[0], params[1]) {
            (Some(a), Some(b)) => Some(is_string_fq(a) && is_throwable_fq(b)),
            (Some(a), None) if !is_string_fq(a) => Some(false),
            (None, Some(b)) if !is_throwable_fq(b) => Some(false),
            _ => None,
        },
        _ => Some(false),
    }
}

fn has_recoverable_public_constructor(cx: &mut Sem, class_node: u32) -> Option<bool> {
    let f = cx.f;
    if f.has_modifier(class_node, Soft::Inner) || has_private_or_protected(f, class_node) {
        return Some(false);
    }
    let mut ctors = Vec::new();
    if let Some(pc) = f.tree.child(class_node, K::PrimaryConstructor) {
        ctors.push(pc);
    }
    if let Some(body) = f.tree.child(class_node, K::ClassBody) {
        for c in f.tree.children(body) {
            if f.tree.k(c) == K::SecondaryConstructor {
                ctors.push(c);
            }
        }
    }
    if ctors.is_empty() {
        return Some(true);
    }
    let mut any_unknown = false;
    for ctor in ctors {
        if has_private_or_protected(f, ctor) {
            continue;
        }
        let has_jvm_overloads = f.has_annotation(ctor, &[b"JvmOverloads"]);
        let mut params: Vec<(Option<String>, bool)> = Vec::new();
        for p in value_params(f, ctor) {
            let has_default = f.own_token(p, T::Eq).is_some();
            let fq = declared_type(f, p).and_then(|tr| match cx.type_of_ref(tr) {
                Ty::Class { fq, .. } => Some(fq.to_string()),
                _ => None,
            });
            params.push((fq, has_default));
        }
        if has_jvm_overloads {
            let mut end = params.len();
            while end > 0 && params[end - 1].1 {
                end -= 1;
            }
            let refs: Vec<Option<&str>> = params[..end].iter().map(|(fq, _)| fq.as_deref()).collect();
            match matches_standard_shape(&refs) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => any_unknown = true,
            }
        } else {
            let all_default = !params.is_empty() && params.iter().all(|(_, d)| *d);
            if all_default {
                return Some(true);
            }
            let refs: Vec<Option<&str>> = params.iter().map(|(fq, _)| fq.as_deref()).collect();
            match matches_standard_shape(&refs) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => any_unknown = true,
            }
        }
    }
    if any_unknown { None } else { Some(false) }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if is_interface(f, n) {
            return;
        }
        let Some(name) = f.name(n) else { return };
        let (direct_supers, complete) = cx.node_supers(n);
        if !complete {
            return;
        }
        let mut is_throwable = false;
        let mut is_recoverable = false;
        for s in &direct_supers {
            let nn = ty::with_null(s.clone(), Null::NotNull);
            match cx.as_super(&nn, "java.lang.Throwable") {
                Ok(Some(_)) => is_throwable = true,
                Ok(None) => return,
                Err(()) => match cx.as_super(&nn, "kotlin.Throwable") {
                    Ok(Some(_)) => is_throwable = true,
                    Ok(None) => return,
                    Err(()) => {}
                },
            }
            match cx.as_super(&nn, STACK_TRACE_RECOVERABLE) {
                Ok(Some(_)) => is_recoverable = true,
                Ok(None) => return,
                Err(()) => {}
            }
        }
        if !is_throwable || is_recoverable {
            return;
        }
        let name_str = String::from_utf8_lossy(name);
        match node_has_instance_fields_in_hierarchy(cx, n, &direct_supers) {
            Some(true) => {
                out.name(
                    f,
                    n,
                    format!("The exception `{name_str}` declares instance fields which prevent the coroutine stack trace recovery from copying it. Implement `kotlin.coroutines.debug.StackTraceRecoverable` and override `copyForStackTraceRecovery()`."),
                );
            }
            Some(false) => {
                if has_recoverable_public_constructor(cx, n) == Some(false) {
                    out.name(
                        f,
                        n,
                        format!("The exception `{name_str}` has no public constructor taking no arguments, only a message, only a cause, or a message and a cause, which prevents the coroutine stack trace recovery from copying it. Add such a constructor or implement `kotlin.coroutines.debug.StackTraceRecoverable`."),
                    );
                }
            }
            None => {}
        }
    }
}
