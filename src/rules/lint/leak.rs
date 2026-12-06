//! lint's `LeakDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LeakDetector.kt`.
//! Issues:
//! - StaticFieldLeak: Static Field Leaks (kotlin-semantic)
//!
//! Three checks, on the fields a Kotlin declaration compiles to:
//! - A static field (a top-level property, a property of an object or a companion, an object's
//!   `INSTANCE`, an interface's `Companion`) of an Android context class, or of a project class
//!   one of whose fields is one ("one level of indirection", lint's first 20 fields).
//! - A field of a static or anonymous class extending a Loader, an AsyncTask or a ViewModel that
//!   holds a context class.
//! - Such a class that is `inner`, or anonymous outside a static method: "should be static".
//!
//! lint's exemption for a field a constructor sets to `getApplicationContext()` never applies to
//! Kotlin (the assignment resolves to the property, not the field), so it is not ported.
//! Answers that depend on what the resolver cannot tell, or on the order lint lists fields in
//! where that is not certain, report nothing.

use super::types::Typed;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::stub::{flag, DeclId, DeclKind};
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, SigKind};

pub const IMPLEMENTED: bool = true;

pub static STATIC_FIELD_LEAK: RuleMeta = RuleMeta {
    id: "StaticFieldLeak",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STATIC_FIELD_LEAK];

pub static UNPORTED: &[(&str, &str)] = &[];

const SUPER_CLASSES: &[&str] = &[
    "android.content.Loader",
    "android.support.v4.content.Loader",
    "androidx.loader.content.Loader",
    "android.os.AsyncTask",
    "android.arch.lifecycle.ViewModel",
    "androidx.lifecycle.ViewModel",
];

const CONTEXT: &str = "android.content.Context";

const STATIC_MESSAGE: &str = "Do not place Android context classes in static fields; this is a memory leak";

#[derive(Default)]
pub struct Check;

/// Whether a class leaks its context when held (`isLeakCandidate`); `None` when its supertypes
/// are not all known and none of them answers.
fn is_leak_candidate(cx: &mut Typed, fq: &str) -> Option<bool> {
    let lin = cx.sem.lin(fq);
    let has = |n: &str| lin.items.iter().any(|t| ty::is_class(t, n));
    let yes = (has(CONTEXT) && !has("android.app.Application"))
        || has("android.view.View")
        || has("android.app.Fragment")
        || has("androidx.lifecycle.Lifecycle")
        || has("android.arch.lifecycle.Lifecycle");
    if yes {
        // An Application is a Context too: only a complete list can rule it out.
        if has(CONTEXT) && !lin.complete && !has("android.view.View") && !has("android.app.Fragment") {
            return None;
        }
        return Some(true);
    }
    lin.complete.then_some(false)
}

/// `isAppContext`: an `ApplicationContext` annotation, or a name like `appContext` on a field of
/// type Context.
fn is_app_context(fq: &str, name: &str, annotations: &[Box<str>]) -> bool {
    if annotations.iter().any(|a| a.rsplit('.').next().unwrap_or(a).ends_with("ApplicationContext")) {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    fq == CONTEXT && (lower.contains("appcontext") || lower.contains("application"))
}

/// The annotations written on a declaration node of this file, as written.
fn annotation_names(f: &KtFile, n: u32) -> Vec<Box<str>> {
    let tree = f.tree;
    f.annotations(n).filter_map(|a| tree.child(a, K::TypeReference)).map(|t| f.text_str(t).into()).collect()
}

/// A type's class, unless lint's check stops there: not a class type, a `java.` (or, mapped to
/// one or holding no Android field, `kotlin.`) class, or not resolved (`Err`).
fn class_of(t: &Ty) -> Result<Option<String>, ()> {
    match t {
        Ty::Unknown => Err(()),
        Ty::Class { fq, .. } => {
            if fq.starts_with("java.") || fq.starts_with("kotlin.") {
                Ok(None)
            } else {
                Ok(Some(fq.to_string()))
            }
        }
        _ => Ok(None),
    }
}

/// The class node a declaration node is a member of (its body's owner), or `None` at the top
/// level. `Err` for a local declaration.
fn owner(f: &KtFile, n: u32) -> Result<Option<u32>, ()> {
    let tree = f.tree;
    let p = tree.parent_of(n).ok_or(())?;
    match tree.k(p) {
        K::File => Ok(None),
        K::ClassBody => tree.parent_of(p).map(Some).ok_or(()),
        _ => Err(()),
    }
}

/// Where lint places a declaration: its start in PSI, with the comments bound to it.
fn decl_start(f: &KtFile, n: u32) -> u32 {
    psi::psi_start(f, n)
}

/// Whether a property node of this file has a backing field.
fn has_field(f: &KtFile, prop: u32) -> Option<bool> {
    let tree = f.tree;
    if tree.child(prop, K::PropertyDelegate).is_some() || f.has_modifier(prop, Soft::Abstract) || f.has_modifier(prop, Soft::Expect) {
        return Some(false);
    }
    // An extension property has no field.
    if has_receiver(f, prop) {
        return Some(false);
    }
    let getter = tree.children(prop).any(|a| tree.k(a) == K::PropertyAccessor && crate::sem::stub::is_getter(f, a));
    if !getter || psi::initializer(f, prop).is_some() {
        return Some(true);
    }
    if f.has_modifier(prop, Soft::Lateinit) {
        return Some(true);
    }
    // A getter of its own and no initializer: a field only if an accessor reads `field`.
    None
}

/// Whether a property has a receiver type (`val Foo.x`): a TypeReference before its name.
fn has_receiver(f: &KtFile, prop: u32) -> bool {
    let tree = f.tree;
    for c in tree.children(prop) {
        match tree.k(c) {
            K::Name => return false,
            K::TypeReference => return true,
            _ => {}
        }
    }
    false
}

/// A property or constructor parameter's type.
fn decl_type(cx: &mut Typed, n: u32) -> Ty {
    let f = cx.f;
    let tree = f.tree;
    if let Some(t) = tree.child(n, K::TypeReference) {
        return cx.sem.type_of_ref(t);
    }
    match psi::initializer(f, n) {
        Some(e) => cx.sem.type_of(e),
        None => Ty::Unknown,
    }
}

/// A field of a project class, as lint lists it.
struct Field {
    name: Box<str>,
    ty: Ty,
    id: DeclId,
    /// A companion's property, which the outer class holds.
    from_companion: bool,
}

/// What lint finds for the one level of indirection: the first of a class's fields (its first 20)
/// that is an Android context class. `None`: not known.
fn first_leaking_field(cx: &mut Typed, fq: &str) -> Option<Option<(Box<str>, String)>> {
    let mut fields: Vec<Option<Field>> = Vec::new();
    let mut own_len = None;
    let mut cur = fq.to_string();
    // The class, then its superclasses: all of them project classes, up to Any.
    for _ in 0..16 {
        let Some(Cls::Proj(id)) = cx.sem.class(&cur) else { return None };
        // A value class's field type is what it wraps.
        if cx.written_annotations(id).iter().any(|a| a.rsplit('.').next() == Some("JvmInline")) {
            return None;
        }
        own_fields(cx, id, &mut fields)?;
        if own_len.is_none() {
            own_len = Some(fields.len());
            // The class's own fields come first: a candidate among them decides, whatever its
            // supertypes hold.
            if fields.len() < 20 {
                if let Some(Some(found)) = pick(cx, &fields, fields.len()) {
                    return Some(Some(found));
                }
            }
        }
        let lin = cx.sem.lin(&cur);
        if !lin.complete {
            return None;
        }
        for t in lin.items.iter().skip(1) {
            let Some(s) = ty::fq_of(t) else { return None };
            if s == "kotlin.Any" {
                continue;
            }
            // A library supertype may have fields of its own.
            let Some(Cls::Proj(sid)) = cx.sem.class(s) else { return None };
            let d = cx.sem.w.decl(sid);
            match d.kind {
                DeclKind::Class => {}
                // Kotlin interfaces have no fields, but for a companion's `Companion`.
                DeclKind::Interface if !d.children.iter().any(|&c| cx.sem.w.decl((sid.0, c)).kind == DeclKind::Companion) => {}
                _ => return None,
            }
        }
        let supers = cx.sem.w.decl(id).supers.clone();
        let ctx = cx.sem.decl_ctx(id, false);
        let mut next = None;
        for text in supers.iter() {
            let t = cx.sem.resolve_text(text, &ctx);
            let Some(s) = ty::fq_of(&t) else { return None };
            if let Some(Cls::Proj(sid)) = cx.sem.class(s) {
                if cx.sem.w.decl(sid).kind == DeclKind::Class {
                    next = Some(s.to_string());
                }
            }
        }
        match next {
            Some(n) => cur = n,
            None => {
                if fields.len() >= 20 {
                    return None;
                }
                return pick(cx, &fields, own_len.unwrap_or(0));
            }
        }
    }
    None
}

/// The first candidate among the fields; `None` where that is not certain.
fn pick(cx: &mut Typed, fields: &[Option<Field>], own_len: usize) -> Option<Option<(Box<str>, String)>> {
    let mut found: Option<(&Field, String)> = None;
    let (mut companion, mut plain) = (false, false);
    for (i, fld) in fields.iter().enumerate() {
        let Some(fld) = fld else { continue };
        let c = match class_of(&fld.ty) {
            Err(()) => return None,
            Ok(None) => continue,
            Ok(Some(c)) => c,
        };
        if !c.starts_with("android.") || !is_leak_candidate(cx, &c)? {
            continue;
        }
        let anns = cx.written_annotations(fld.id);
        if is_app_context(&c, &fld.name, &anns) {
            continue;
        }
        if i < own_len {
            if fld.from_companion {
                companion = true;
            } else {
                plain = true;
            }
        }
        if found.is_none() {
            found = Some((fld, c));
        }
    }
    // Where a companion's fields fall among the class's own is not certain.
    if companion && plain {
        return None;
    }
    Some(found.map(|(fld, c)| (fld.name.clone(), c.rsplit('.').next().unwrap_or(&c).to_string())))
}

/// The fields of one project class, in order: `None` for one that cannot be a candidate. `None`
/// when they are not known.
fn own_fields(cx: &mut Typed, id: DeclId, out: &mut Vec<Option<Field>>) -> Option<()> {
    let d = cx.sem.w.decl(id);
    let kind = d.kind;
    let children = d.children.clone();
    match kind {
        DeclKind::Class => {}
        DeclKind::Object => out.push(None), // INSTANCE
        DeclKind::Companion => {
            // A class's companion holds no fields (its properties are the class's); an
            // interface's holds its properties.
            let parent = cx.sem.w.decl(id).parent;
            if parent == crate::sem::stub::NONE || cx.sem.w.decl((id.0, parent)).kind != DeclKind::Interface {
                return None;
            }
        }
        _ => return None,
    }
    for c in children {
        let cid = (id.0, c);
        let cd = cx.sem.w.decl(cid);
        match cd.kind {
            DeclKind::Prop => prop_field(cx, cid, false, out)?,
            DeclKind::Companion if kind != DeclKind::Companion => {
                out.push(None); // the `Companion` field
                let grand = cx.sem.w.decl(cid).children.clone();
                for g in grand {
                    if cx.sem.w.decl((id.0, g)).kind == DeclKind::Prop {
                        prop_field(cx, (id.0, g), true, out)?;
                    }
                }
            }
            _ => {}
        }
    }
    Some(())
}

fn prop_field(cx: &mut Typed, id: DeclId, from_companion: bool, out: &mut Vec<Option<Field>>) -> Option<()> {
    let d = cx.sem.w.decl(id);
    let flags = d.flags;
    let name = d.name.clone();
    if d.receiver.is_some() || flags & (flag::ABSTRACT | flag::EXPECT) != 0 {
        return Some(());
    }
    if flags & flag::DELEGATED != 0 {
        out.push(None); // `name$delegate`
        return Some(());
    }
    let sig = cx.sem.proj_sig(id);
    if sig.kind != SigKind::Prop {
        return None;
    }
    let ty = sig.ret.clone();
    if flags & flag::GETTER != 0 {
        // A field or not: harmless only where its type cannot be a candidate.
        return match class_of(&ty) {
            Ok(None) => Some(()),
            Ok(Some(c)) if !c.starts_with("android.") => Some(()),
            _ => None,
        };
    }
    out.push(Some(Field { name, ty, id, from_companion }));
    Some(())
}

/// The supertype of SUPER_CLASSES a class-like node extends, first in lint's order. `Err`: not
/// known.
fn applicable_super(cx: &mut Typed, class: u32) -> Result<Option<&'static str>, ()> {
    let (supers, complete) = cx.sem.node_supers(class);
    if !complete {
        return Err(());
    }
    let mut all_complete = true;
    let mut lins = Vec::new();
    for s in &supers {
        let Some(fq) = ty::fq_of(s) else { return Err(()) };
        let lin = cx.sem.lin(fq);
        all_complete &= lin.complete;
        lins.push(lin);
    }
    for sc in SUPER_CLASSES {
        if lins.iter().any(|l| l.items.iter().any(|t| ty::is_class(t, sc))) {
            return Ok(Some(sc));
        }
    }
    if all_complete {
        Ok(None)
    } else {
        Err(())
    }
}

/// How lint sees a class-like node extending one of SUPER_CLASSES.
enum Shape {
    /// Static (top level, nested, an object, a local class with no class around it): its fields
    /// are checked.
    Static,
    /// Anonymous: its fields are checked, and it should be static unless in a static method.
    Anonymous,
    /// Inner: it should be static.
    Inner,
}

fn shape(f: &KtFile, class: u32) -> Option<Shape> {
    let tree = f.tree;
    let p = tree.parent_of(class)?;
    if tree.k(p) == K::ObjectLiteral {
        return Some(Shape::Anonymous);
    }
    match owner(f, class) {
        Ok(None) => Some(Shape::Static),
        Ok(Some(o)) => {
            if tree.k(class) == K::ObjectDeclaration && psi::is_companion(f, class) {
                // A companion's fields are its class's.
                return None;
            }
            if tree.k(class) == K::Class && f.has_modifier(class, Soft::Inner) {
                Some(Shape::Inner)
            } else if matches!(tree.k(o), K::Class | K::ObjectDeclaration) {
                Some(Shape::Static)
            } else {
                None
            }
        }
        Err(()) => {
            // A local class: static to lint only with no class around it.
            let around = tree.ancestor(class, &[K::Class, K::ObjectDeclaration]);
            around.is_none().then_some(Shape::Static)
        }
    }
}

/// Whether the method an anonymous class is written in is static (`None`: in no method, or not
/// known; lint reports then, and so does this, except where not known).
fn in_static_method(f: &KtFile, literal: u32) -> Option<bool> {
    let tree = f.tree;
    let mut cur = tree.parent_of(literal)?;
    loop {
        match tree.k(cur) {
            K::Fun => {
                match owner(f, cur) {
                    // A local function is no method: look further out.
                    Err(()) => {}
                    Ok(None) => return Some(true),
                    Ok(Some(o)) => {
                        let jvm_static = annotation_names(f, cur).iter().any(|a| a.rsplit('.').next() == Some("JvmStatic"));
                        return Some(jvm_static && tree.k(o) == K::ObjectDeclaration);
                    }
                }
            }
            K::PropertyAccessor => {
                let prop = tree.parent_of(cur)?;
                if annotation_names(f, prop).iter().any(|a| a.rsplit('.').next() == Some("JvmStatic")) {
                    return None;
                }
                return match owner(f, prop) {
                    Ok(None) => Some(true),
                    Ok(Some(_)) => Some(false),
                    Err(()) => None,
                };
            }
            K::SecondaryConstructor | K::ClassInitializer => return Some(false),
            K::Class | K::ObjectDeclaration | K::ObjectLiteral | K::File => return Some(false),
            _ => {}
        }
        cur = tree.parent_of(cur)?;
    }
}

impl Check {
    /// A field of a static or anonymous class extending one of SUPER_CLASSES
    /// (`checkInstanceField`).
    fn instance_field(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = f.name(n) else { return };
        let name = String::from_utf8_lossy(name).trim_matches('`').to_string();
        let Ok(Some(c)) = class_of(&decl_type(cx, n)) else { return };
        if is_leak_candidate(cx, &c) != Some(true) {
            return;
        }
        if is_app_context(&c, &name, &annotation_names(f, n)) {
            return;
        }
        out.report(&STATIC_FIELD_LEAK, n, decl_start(f, n), "This field leaks a context object");
    }

    /// A static field of an Android context class, or of a project class holding one.
    fn static_field(&self, cx: &mut Typed, n: u32, start: u32, name: &str, t: &Ty, anns: &[Box<str>], out: &mut Sink) {
        let Ok(Some(c)) = class_of(t) else { return };
        // A value class is its one property's type to the JVM.
        if let Some(Cls::Proj(id)) = cx.sem.class(&c) {
            if cx.written_annotations(id).iter().any(|a| a.rsplit('.').next() == Some("JvmInline")) {
                let children = cx.sem.w.decl(id).children.clone();
                let props: Vec<DeclId> = children.iter().map(|&c| (id.0, c)).filter(|&cid| {
                    let d = cx.sem.w.decl(cid);
                    d.kind == DeclKind::Prop && d.flags & flag::CTOR_PROP != 0
                }).collect();
                if let [p] = props.as_slice() {
                    let inner = cx.sem.proj_sig(*p).ret.clone();
                    if !matches!(cx.sem.class(ty::fq_of(&inner).unwrap_or("")), Some(Cls::Proj(_))) {
                        self.static_field(cx, n, start, name, &inner, anns, out);
                    }
                }
                return;
            }
        }
        if c.starts_with("android.") {
            if is_leak_candidate(cx, &c) == Some(true) && !is_app_context(&c, name, anns) {
                out.report(&STATIC_FIELD_LEAK, n, start, STATIC_MESSAGE);
            }
            return;
        }
        if !matches!(cx.sem.class(&c), Some(Cls::Proj(_))) {
            return;
        }
        let Some(Some((field, inner))) = first_leaking_field(cx, &c) else { return };
        let simple = c.rsplit('.').next().unwrap_or(&c);
        out.report(
            &STATIC_FIELD_LEAK,
            n,
            start,
            format!("Do not place Android context classes in static fields (static reference to `{simple}` which has field `{field}` pointing to `{inner}`); this is a memory leak"),
        );
    }

    fn property(&self, cx: &mut Typed, prop: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Ok(container) = owner(f, prop) else { return };
        if has_field(f, prop) != Some(true) {
            return;
        }
        let in_object = container.is_some_and(|o| tree.k(o) == K::ObjectDeclaration && tree.parent_of(o).is_some_and(|p| tree.k(p) != K::ObjectLiteral));
        if container.is_none() || in_object {
            let Some(name) = f.name(prop) else { return };
            let name = String::from_utf8_lossy(name).trim_matches('`').to_string();
            let t = decl_type(cx, prop);
            let anns = annotation_names(f, prop);
            self.static_field(cx, prop, decl_start(f, prop), &name, &t, &anns, out);
        }
        // A companion's property is a field of the class around it.
        let class = match container {
            Some(o) if tree.k(o) == K::ObjectDeclaration && psi::is_companion(f, o) => owner(f, o).ok().flatten(),
            c => c,
        };
        if let Some(c) = class {
            if matches!(tree.k(c), K::Class | K::ObjectDeclaration) && self.checks_fields(cx, c) {
                self.instance_field(cx, prop, out);
            }
        }
    }

    fn checks_fields(&self, cx: &mut Typed, class: u32) -> bool {
        let f = cx.f;
        if f.tree.k(class) == K::Class && (psi::is_interface(f, class) || psi::is_enum(f, class)) {
            return false;
        }
        matches!(shape(f, class), Some(Shape::Static | Shape::Anonymous)) && matches!(applicable_super(cx, class), Ok(Some(_)))
    }

    fn class(&self, cx: &mut Typed, class: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let is_object = tree.k(class) == K::ObjectDeclaration;
        let anonymous = tree.parent_of(class).is_some_and(|p| tree.k(p) == K::ObjectLiteral);
        // An object's INSTANCE, and an interface companion's `Companion`, are static fields.
        if is_object && !anonymous {
            let companion = psi::is_companion(f, class);
            let static_holder = match owner(f, class) {
                Ok(None) => !companion,
                Ok(Some(o)) => !companion || (tree.k(o) == K::Class && psi::is_interface(f, o)),
                Err(()) => false,
            };
            if static_holder {
                if let Some(fq) = cx.sem.class_fq_of_node(class) {
                    let t = ty::cls(&fq);
                    let name = if companion { "Companion".to_string() } else { "INSTANCE".to_string() };
                    self.static_field(cx, class, decl_start(f, class), &name, &t, &[], out);
                }
            }
        }
        if tree.k(class) == K::Class && (psi::is_interface(f, class) || psi::is_enum(f, class)) {
            return;
        }
        let Some(shape) = shape(f, class) else { return };
        let Ok(Some(sup)) = applicable_super(cx, class) else { return };
        let simple_sup = sup.rsplit('.').next().unwrap_or(sup);
        if matches!(shape, Shape::Static | Shape::Anonymous) {
            // The primary constructor's `val`/`var` parameters are fields too.
            if let Some(pc) = tree.child(class, K::PrimaryConstructor) {
                for p in psi::value_params(f, pc).collect::<Vec<_>>() {
                    if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                        self.instance_field(cx, p, out);
                    }
                }
            }
        }
        match shape {
            Shape::Static => {}
            Shape::Inner => {
                let Some(name) = tree.child(class, K::Name) else { return };
                let Some(fq) = cx.sem.class_fq_of_node(class) else { return };
                out.report(&STATIC_FIELD_LEAK, class, f.span(name).0, format!("This `{simple_sup}` class should be static or leaks might occur ({fq})"));
            }
            Shape::Anonymous => {
                let literal = tree.parent_of(class).unwrap_or(class);
                if in_static_method(f, literal) != Some(false) {
                    return;
                }
                let Some(list) = tree.child(class, K::SuperTypeList) else { return };
                let entries: Vec<u32> = tree.children(list).collect();
                let [entry] = entries.as_slice() else { return };
                let Some(tr) = tree.child(*entry, K::TypeReference) else { return };
                let t = cx.sem.type_of_ref(tr);
                let Some(base) = ty::fq_of(&t) else { return };
                out.report(
                    &STATIC_FIELD_LEAK,
                    class,
                    f.span(literal).0,
                    format!("This `{simple_sup}` class should be static or leaks might occur (anonymous {base})"),
                );
            }
        }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property, K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        match cx.f.tree.k(n) {
            K::Property => self.property(cx, n, out),
            _ => self.class(cx, n, out),
        }
    }
}
