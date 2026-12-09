//! lint's `ParcelDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ParcelDetector.java`.
//! Issues:
//! - ParcelCreator: Missing Parcelable CREATOR field (kotlin-syntactic)
//!
//! lint visits every class that is a subtype of `android.os.Parcelable` and skips object
//! literals, interfaces, abstract classes (sealed ones too: their light class is abstract),
//! classes implementing `android.text.ParcelableSpan`, classes annotated `@Parcelize`
//! (`kotlinx.parcelize` or `kotlinx.android.parcel`) and classes with a direct supertype that is
//! a `sealed` class or interface of the project annotated `@Parcelize`. It then looks for a field
//! named `CREATOR` in the class's light class and its supertypes, nearest first:
//!
//! - none: "This class implements `Parcelable` but does not provide a `CREATOR` field", at the
//!   class's name (a companion without one: its `object` keyword);
//! - one declared in Kotlin, when the class has no nested class named `CREATOR` (a `companion
//!   object CREATOR` is one) and the field is not annotated `@JvmField`: "Field should be
//!   annotated with `@JvmField`", at the property's name.
//!
//! In Kotlin a field `CREATOR` is a property `CREATOR` with a backing field (an initializer,
//! `lateinit`, or no getter of its own; not a delegated one) declared in the class itself, in its
//! companion object (in an interface only with `@JvmField`), or in the object if the class is
//! one. A companion's properties are fields of the class around it, not of the companion. A nested
//! `object CREATOR` is not a field, so such a class has no `CREATOR` field. Quirks kept: a
//! subclass without a field of its own finds its superclass's and is reported there, once per
//! subclass; the nested-`CREATOR` test is made on the subclass, not on the class of the field.
//!
//! What greenlight decides from source: a supertype is `Parcelable` (or `ParcelableSpan`) by the
//! file's imports or spelled out in full, or it is a class of the project that is one,
//! transitively (resolved in `finish` from facts, as Kotlin resolves supertype names; see
//! `handler::Hierarchy`). Annotations go by name and imports.
//!
//! Not decided (greenlight does not report): a class whose hierarchy includes a class from a library
//! (a supertype with a constructor call, or written without one in a class with secondary
//! constructors, that is not a class of the project): its fields, and whether it is
//! `Parcelable` at all, come from the classpath. That is the usual `View.BaseSavedState`
//! subclass: lint reports a companion `CREATOR` without `@JvmField` there, greenlight does not.
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use super::handler::{class_offset, entry_type, names, supertype_entries, user_type_names, written_name, supertype_import, lexical, Lexical, Hierarchy};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PARCEL_CREATOR: RuleMeta = RuleMeta {
    id: "ParcelCreator",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PARCEL_CREATOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PARCELABLE: &str = "android.os.Parcelable";
const PARCELABLE_SPAN: &str = "android.text.ParcelableSpan";
const PARCELIZE: [&str; 2] = ["kotlinx.android.parcel.Parcelize", "kotlinx.parcelize.Parcelize"];
const JVM_FIELD: &str = "kotlin.jvm.JvmField";

// Facts.
/// A class: a = its name relative to the package, b = the file's package, n = flags.
const CLASS: u16 = 1;
/// A supertype as written (see `Hierarchy`); c = `class` when it may be a class.
const SUPER: u16 = 2;
/// A star import: a = the package or class.
const STAR: u16 = 3;
/// A field `CREATOR` of a class, at the property's name: b = `jvm` if annotated `@JvmField`,
/// n = the class's offset.
const FIELD: u16 = 4;

const F_DIRECT: u64 = 1;
const F_SPAN: u64 = 2;
const F_LOCAL: u64 = 4;
/// Not looked at: an object literal, an interface, abstract or sealed, or `@Parcelize`.
const F_SKIP: u64 = 8;
const F_PARCELIZE_SEALED: u64 = 16;
/// Has a nested class named `CREATOR`.
const F_CREATOR_CLASS: u64 = 32;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            if i.star {
                out.fact(STAR, i.node, f.span(i.node).0, i.path, b"", b"", 0);
            }
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let off = class_offset(f, n);
        let literal = f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral);
        let interface = f.tree.k(n) == K::Class && is_interface(f, n);
        let object = f.tree.k(n) == K::ObjectDeclaration;

        // The fields named CREATOR, and nested classes of that name.
        let mut flags = 0;
        let mut any_field = false;
        // A constructor's `val` / `var` parameter is a property with a field (measured).
        if let Some(params) = f.tree.child(n, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList)) {
            for p in f.tree.children(params).filter(|&p| f.tree.k(p) == K::ValueParameter) {
                if f.name(p) == Some(b"CREATOR") && (f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some()) {
                    let jvm = f.annotations(p).any(|a| annotation_is(f, a, JVM_FIELD));
                    let at = f.name_node(p).map(|x| f.span(x).0).unwrap_or(f.span(p).0);
                    out.fact(FIELD, p, at, b"", if jvm { b"jvm" } else { b"" }, b"", off as u64);
                    any_field = true;
                }
            }
        }
        for m in members(f, n) {
            match f.tree.k(m) {
                K::Property if !interface && !(object && is_companion(f, n)) => any_field |= field(f, m, off, false, out),
                K::ObjectDeclaration if is_companion(f, m) => {
                    if f.name(m) == Some(b"CREATOR") {
                        // `companion object CREATOR`: a nested class, and the field that holds it.
                        flags |= F_CREATOR_CLASS;
                        if !interface {
                            let at = f.name_node(m).map(|x| f.span(x).0).unwrap_or(f.span(m).0);
                            out.fact(FIELD, m, at, b"", b"", b"", off as u64);
                            any_field = true;
                        }
                    }
                    for p in members(f, m).filter(|&p| f.tree.k(p) == K::Property) {
                        any_field |= field(f, p, off, interface, out);
                    }
                }
                K::Class | K::ObjectDeclaration if f.name(m) == Some(b"CREATOR") => flags |= F_CREATOR_CLASS,
                _ => {}
            }
        }
        // A class without supertypes matters only for the fields it passes on to subclasses;
        // otherwise the shared class facts tell that it is the project's.
        if f.tree.child(n, K::SuperTypeList).is_none() && !any_field {
            return;
        }
        if literal || interface || f.has_modifier(n, Soft::Abstract) || f.has_modifier(n, Soft::Sealed) || parcelize(f, n) {
            flags |= F_SKIP;
        }
        if f.has_modifier(n, Soft::Sealed) && parcelize(f, n) {
            flags |= F_PARCELIZE_SEALED;
        }
        let secondary = members(f, n).any(|m| f.tree.k(m) == K::SecondaryConstructor) && f.tree.child(n, K::PrimaryConstructor).is_none();
        for e in supertype_entries(f, n) {
            let Some(ty) = entry_type(f, e) else { continue };
            let Some((written, first)) = written_name(f, ty) else { continue };
            // A class nested in a class around it, or a local one, comes before the imports.
            let lex = lexical(f, n, first);
            let shadowed = !matches!(lex, Lexical::None);
            if !shadowed && names(f, e, PARCELABLE) {
                flags |= F_DIRECT;
                continue;
            }
            if !shadowed && names(f, e, PARCELABLE_SPAN) {
                flags |= F_SPAN;
                continue;
            }
            let import = supertype_import(f, lex, first);
            let may_be_class = f.tree.k(e) == K::SuperTypeCallEntry || (secondary && f.tree.k(e) == K::SuperTypeEntry);
            out.fact(SUPER, n, f.span(e).0, written, &import, if may_be_class { b"class" } else { b"" }, off as u64);
        }

        let mut local = literal;
        let mut outer: Vec<&[u8]> = Vec::new();
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::Class | K::ObjectDeclaration => outer.push(f.name(a).unwrap_or(b"Companion")),
                K::Fun | K::Lambda | K::PropertyAccessor | K::Property | K::ClassInitializer | K::SecondaryConstructor | K::ObjectLiteral => local = true,
                _ => {}
            }
            p = f.tree.parent_of(a);
        }
        if local {
            flags |= F_LOCAL;
        }
        let own = f.name(n).unwrap_or(b"Companion");
        let mut relative = Vec::new();
        for o in outer.iter().rev() {
            relative.extend_from_slice(o);
            relative.push(b'.');
        }
        relative.extend_from_slice(own);
        out.fact(CLASS, n, off, &relative, package_name(f), b"", flags);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let classes = p.own(CLASS);
        if !classes.iter().any(|c| c.n & (F_DIRECT | F_SPAN) != 0) {
            return;
        }
        let known: std::collections::HashSet<&[u8]> = p.core(core::CLASS).iter().map(|c| p.s(c.a)).collect();
        let h = Hierarchy::new(p, classes, p.own(SUPER), p.own(STAR), F_LOCAL, Some(&known));
        let mut fields: std::collections::HashMap<(u32, u32), Vec<&Fact>> = std::collections::HashMap::new();
        for fl in p.own(FIELD) {
            fields.entry((fl.file, fl.n as u32)).or_default().push(fl);
        }
        let mut parcelable = vec![0u8; classes.len()];
        let mut span = vec![0u8; classes.len()];
        for (i, c) in classes.iter().enumerate() {
            if c.n & F_SKIP != 0 || !h.reaches(i, F_DIRECT | F_SPAN, &mut parcelable) || h.reaches(i, F_SPAN, &mut span) {
                continue;
            }
            // A direct supertype that is a sealed `@Parcelize` class of the project.
            if h.parents[i].iter().any(|&q| classes[q].n & F_PARCELIZE_SEALED != 0) {
                continue;
            }
            let chain = h.chain(i);
            // A class from a library in the hierarchy: its fields are not known.
            if chain.iter().any(|&k| h.supers[k].iter().any(|(t, tag)| t.is_none() && *tag == b"class")) {
                continue;
            }
            let found = chain.iter().find_map(|&k| fields.get(&(classes[k].file, classes[k].off)).and_then(|v| v.first().copied()));
            match found {
                None => out.report(&PARCEL_CREATOR, c, "This class implements `Parcelable` but does not provide a `CREATOR` field"),
                Some(fl) => {
                    if c.n & F_CREATOR_CLASS == 0 && p.s(fl.b) != b"jvm" {
                        out.report(&PARCEL_CREATOR, fl, "Field should be annotated with `@JvmField`");
                    }
                }
            }
        }
    }
}

/// Note a property named `CREATOR` that has a backing field; whether it did.
fn field(f: &KtFile, prop: u32, class_off: u32, jvm_only: bool, out: &mut Sink) -> bool {
    if f.name(prop) != Some(b"CREATOR") || receiver_type(f, prop).is_some() || f.has_modifier(prop, Soft::Abstract) || f.tree.child(prop, K::PropertyDelegate).is_some() {
        return false;
    }
    let initialized = f.tree.children(prop).any(|c| is_expression(f.tree.k(c)));
    let getter = f.tree.children(prop).any(|a| f.tree.k(a) == K::PropertyAccessor && is_getter(f, a) && (f.tree.child(a, K::Block).is_some() || body_expression(f, a).is_some()));
    if !initialized && !f.has_modifier(prop, Soft::Lateinit) && getter {
        return false;
    }
    let jvm = f.annotations(prop).any(|a| annotation_is(f, a, JVM_FIELD));
    if jvm_only && !jvm {
        return false;
    }
    let at = f.name_node(prop).map(|n| f.span(n).0).unwrap_or(f.span(prop).0);
    out.fact(FIELD, prop, at, b"", if jvm { b"jvm" } else { b"" }, b"", class_off as u64);
    true
}

fn parcelize(f: &KtFile, decl: u32) -> bool {
    f.annotations(decl).any(|a| PARCELIZE.iter().any(|fq| annotation_is(f, a, fq)))
}

/// Whether an annotation entry names the class `fq` (a class of `kotlin.jvm` is imported by
/// default).
fn annotation_is(f: &KtFile, entry: u32, fq: &str) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return false };
    if fq.starts_with("kotlin.jvm.") && f.tree.child(ty, K::UserType).is_none() {
        let Some(n) = f.tree.child(ty, K::NameRef) else { return false };
        let simple = &fq["kotlin.jvm.".len()..];
        return match imported(f, f.text(n)) {
            Some(path) => path == fq.as_bytes(),
            None => f.text(n) == simple.as_bytes() && !imports(f).any(|i| !i.star && i.alias.is_some() && i.path == fq.as_bytes()),
        };
    }
    user_type_names(f, ty, fq)
}

/// Whether a property accessor is the getter (its keyword, after any modifiers, is `get`).
fn is_getter(f: &KtFile, accessor: u32) -> bool {
    let start = match f.tree.child(accessor, K::ModifierList) {
        Some(list) => f.tree.tok_end[list as usize],
        None => f.tree.tok_start[accessor as usize],
    };
    f.tok(start).soft() == Soft::Get
}
