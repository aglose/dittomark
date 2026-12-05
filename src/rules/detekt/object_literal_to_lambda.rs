//! detekt `ObjectLiteralToLambda` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ObjectLiteralToLambda.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every object literal (`object : Sam { … }`) and
//! reports it when
//!
//! - it has exactly one supertype, which is a functional interface: a Kotlin `fun interface`, or a
//!   Java interface with one abstract method;
//! - its body has exactly one declaration, a function with a body that has `override`;
//! - that function's body has no `this` that is the object (a `this` that is a nested class's or
//!   an outer class's is not), and no call or name whose dispatch or extension receiver is the
//!   object: no member of the supertype (nor `equals`, `hashCode`, `toString`) and no extension
//!   function applicable to the object called without a receiver.
//!
//! The finding is the literal. The questions for the resolver are the supertype's kind (read off
//! the class: a project's or a library's) and, for each name the body uses without a receiver,
//! what it is. A name is cleared when it is a local or a parameter, when the supertypes have no
//! member of its name and it is a top-level function or property, a constructor or a
//! local function; anything else (an extension, an unresolved name, a `this` that cannot be
//! placed, `super`, an unqualified callable reference) leaves the literal alone.

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ObjectLiteralToLambda",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Report object literals that can be changed to lambdas.";

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

/// Whether a type is a functional interface: a Kotlin `fun interface`, or a Java interface with
/// a single abstract method; `None` where that cannot be told.
fn functional_interface(cx: &mut Sem, t: &Ty) -> Option<bool> {
    let Ty::Class { fq, null, .. } = t else { return None };
    if *null != cp::Null::NotNull {
        return None;
    }
    match cx.class(fq)? {
        Cls::Proj(id) => {
            let d = cx.w.decl(id);
            Some(d.kind == DeclKind::Interface && d.flags & flag::FUN_INTERFACE != 0)
        }
        Cls::Lib(l) => {
            if l.kind != cp::ClassKind::Interface {
                return Some(false);
            }
            if l.flags & cp::class_flags::FUN_INTERFACE != 0 {
                return Some(true);
            }
            if l.origin != cp::Origin::Java {
                return Some(false);
            }
            let lin = cx.lin(fq);
            if !lin.complete {
                return None;
            }
            let mut found: Vec<(Box<str>, usize)> = Vec::new();
            for item in lin.items.iter() {
                let Some(Cls::Lib(il)) = ty::fq_of(item).and_then(|q| cx.class(q)) else { continue };
                if il.kind != cp::ClassKind::Interface {
                    continue;
                }
                for m in il.members.iter().filter(|m| m.kind == cp::CallableKind::Fun && m.flags & cp::callable_flags::ABSTRACT != 0 && m.flags & cp::callable_flags::STATIC == 0) {
                    if matches!(&*m.name, "equals" | "hashCode" | "toString") {
                        continue;
                    }
                    let key = (m.name.clone(), m.params.len());
                    if !found.contains(&key) {
                        found.push(key);
                    }
                }
            }
            Some(found.len() == 1)
        }
    }
}

/// Whether the supertype (or `Any`) has a member of this name that a use of that kind may mean
/// (a property for a value, anything for a call): `None` where its members are not all known.
fn has_member(cx: &mut Sem, sup: &Ty, name: &str, is_call: bool) -> Option<bool> {
    if is_call && matches!(name, "equals" | "hashCode" | "toString") {
        return Some(true);
    }
    let (mems, complete) = cx.members(sup, name);
    if mems.iter().any(|m| is_call || m.sig.kind == SigKind::Prop) {
        return Some(true);
    }
    if complete {
        Some(false)
    } else {
        None
    }
}

/// What an unlabeled `this` in the function means: `Some(true)` the object, `Some(false)` another
/// receiver (a nested class's, an extension's, a lambda's), `None` where that cannot be told.
fn this_is_object(cx: &mut Sem, this: u32, body: u32) -> Option<bool> {
    let f = cx.f;
    let mut a = f.tree.parent_of(this);
    while let Some(x) = a {
        if x < body {
            break;
        }
        match f.tree.k(x) {
            K::ObjectDeclaration | K::Class => return Some(false),
            K::Fun if receiver_type(f, x).is_some() => return Some(false),
            K::Lambda => {
                let sig = cx.lambda_sig(x);
                if !sig.known {
                    return None;
                }
                if sig.recv.is_some() {
                    return Some(false);
                }
            }
            _ => {}
        }
        a = f.tree.parent_of(x);
    }
    Some(true)
}

/// The names in a body that may mean the object: whether anything in it may be a `this` of the
/// object or a call or name through the object as receiver.
fn may_use_object(cx: &mut Sem, body: u32, sup: &Ty, fun: u32) -> bool {
    let f = cx.f;
    let nested_class = |n: u32| f.tree.ancestor(n, &[K::ObjectDeclaration, K::Class]).is_some_and(|a| a > body);
    for n in body + 1..f.tree.end[body as usize] {
        match f.tree.k(n) {
            K::This => {
                if nested_class(n) {
                    continue;
                }
                // `this@Outer` names a class around; the object has no label.
                match f.tree.child(n, K::LabelQualifier) {
                    Some(l) => {
                        let t = f.text(l);
                        let label = t.strip_prefix(b"@").unwrap_or(t);
                        let mut a = f.tree.parent_of(body);
                        let mut is_class = false;
                        while let Some(x) = a {
                            if matches!(f.tree.k(x), K::Class | K::ObjectDeclaration) && f.name(x).map(unquote) == Some(label) {
                                is_class = true;
                                break;
                            }
                            a = f.tree.parent_of(x);
                        }
                        if !is_class {
                            return true;
                        }
                    }
                    None => {
                        if this_is_object(cx, n, body) != Some(false) {
                            return true;
                        }
                    }
                }
            }
            // `super.f()` is a call whose receiver is the supertype, not the object.
            K::Super => {}
            K::CallableRef => {
                // `::name` has no left side: it may be a member of the object.
                if f.tree.children(n).count() == 1 && !nested_class(n) {
                    return true;
                }
            }
            K::Call => {
                let Some(callee) = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { continue };
                if is_selector(f, n) {
                    continue;
                }
                if name_may_use_object(cx, n, callee, sup, true, fun) {
                    return true;
                }
            }
            K::NameRef => {
                if !is_unqualified_value(f, n) {
                    continue;
                }
                if name_may_use_object(cx, n, n, sup, false, fun) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn is_selector(f: &KtFile, n: u32) -> bool {
    f.tree.parent_of(n).is_some_and(|p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(n))
}

/// Whether a `NameRef` is a value use of an unqualified name (not a type, a label, an argument
/// name, a callee, a selector, a reference's own name).
fn is_unqualified_value(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return false };
    match f.tree.k(p) {
        K::UserType | K::ValueArgumentName | K::CallableRef | K::ClassLiteral | K::LabelQualifier | K::ImportDirective | K::PackageDirective | K::Name => false,
        K::Call => false,
        K::DotQualified | K::SafeQualified => f.tree.first_child(p) == Some(n),
        _ => true,
    }
}

/// Whether this unqualified name (a call's callee or a value) may be a member or an extension
/// through the object as receiver.
fn name_may_use_object(cx: &mut Sem, at: u32, name_node: u32, sup: &Ty, is_call: bool, fun: u32) -> bool {
    let f = cx.f;
    let raw = f.text(name_node);
    let name = String::from_utf8_lossy(unquote(raw)).to_string();
    let val = cx.resolve_value(name_node, raw);
    // A local, a parameter or a local function of the function itself is no member (one of an
    // outer function is shadowed by the object's members).
    if let Val::Local(Local::Var(d) | Local::Fun(d) | Local::Class(d) | Local::It(d)) = val {
        if d >= fun && d < f.tree.end[fun as usize] {
            return false;
        }
    }
    // A member of the supertype (or `Any`) of that name is found before anything outside.
    if !matches!(has_member(cx, sup, &name, is_call), Some(false)) {
        return true;
    }
    // Nothing the object has is of this name: it is something outside, unless an extension on the
    // object applies.
    let outside = match &val {
        Val::Local(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => true,
        Val::Top(sigs) => sigs.iter().all(|s| s.recv.is_none()),
        Val::Member(m) => m.sig.recv.is_none(),
        _ => false,
    };
    if !is_call {
        return !outside;
    }
    // A value of a function type that is called, found outside.
    if outside && !matches!(val, Val::Classifier(_)) {
        return false;
    }
    let Ok(cands) = cx.call_cands(at) else { return true };
    if cands.is_empty() {
        return true;
    }
    for c in &cands {
        match c.sig.kind {
            SigKind::Ctor => {
                // An inner class's constructor takes an instance of the class around it, which is
                // the object only if the object is one.
                let inner = match cx.class(&c.sig.owner) {
                    Some(Cls::Proj(id)) => cx.w.decl(id).flags & flag::INNER != 0,
                    Some(Cls::Lib(l)) => l.flags & cp::class_flags::INNER != 0,
                    None => return true,
                };
                if inner {
                    let Some((outer, _)) = c.sig.owner.rsplit_once('.') else { return true };
                    if !matches!(cx.as_super(sup, outer), Err(())) {
                        return true;
                    }
                }
            }
            SigKind::Fun => {
                // An extension may be applied to the object; a member found here is one of a class
                // around, since the supertypes have none of the name.
                if c.sig.recv.is_some() {
                    return true;
                }
            }
            SigKind::Prop => return true,
        }
    }
    false
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::ObjectLiteral]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(decl) = f.tree.child(n, K::ObjectDeclaration) else { return };
        // One supertype, written as a type (not a constructor call or a delegation).
        let Some(list) = f.tree.child(decl, K::SuperTypeList) else { return };
        let entries: Vec<u32> = f.tree.children(list).collect();
        let [entry] = entries.as_slice() else { return };
        if f.tree.k(*entry) != K::SuperTypeEntry {
            return;
        }
        // One declaration: a function with a body that overrides.
        let Some(body) = f.tree.child(decl, K::ClassBody) else { return };
        let decls: Vec<u32> = f.tree.children(body).collect();
        let [fun] = decls.as_slice() else { return };
        if f.tree.k(*fun) != K::Fun || f.name(*fun).is_none() || !is_override(f, *fun) {
            return;
        }
        let Some(fbody) = body_expression(f, *fun) else { return };
        let (supers, complete) = cx.node_supers(decl);
        let [sup] = supers.as_slice() else { return };
        if !complete || functional_interface(cx, sup) != Some(true) {
            return;
        }
        // `this` in the function body that is the object, or a name that resolves through it.
        if f.tree.k(fbody) == K::Block {
            if may_use_object(cx, fbody, sup, *fun) {
                return;
            }
        } else if may_use_object_expr(cx, fbody, sup, *fun) {
            // An expression body: it is itself among what is looked at.
            return;
        }
        out.node(f, n, MESSAGE);
    }
}

/// `may_use_object` for a body that is one expression, which is checked too.
fn may_use_object_expr(cx: &mut Sem, expr: u32, sup: &Ty, fun: u32) -> bool {
    let f = cx.f;
    // The expression itself, when it is a bare name, a `this`, a call.
    match f.tree.k(expr) {
        K::This => return true,
        K::NameRef => return is_unqualified_value(f, expr) && name_may_use_object(cx, expr, expr, sup, false, fun),
        K::Call => {
            if let Some(callee) = f.tree.first_child(expr).filter(|&c| f.tree.k(c) == K::NameRef) {
                if name_may_use_object(cx, expr, callee, sup, true, fun) {
                    return true;
                }
            }
        }
        _ => {}
    }
    may_use_object(cx, expr, sup, fun)
}
