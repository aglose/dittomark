//! androidx Compose runtime lint's `AutoboxingStateValuePropertyDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/AutoboxingStateValuePropertyDetector.kt
//! Issues:
//! - AutoboxingStateValueProperty: State access causes value to be autoboxed (kotlin-semantic)
//!
//! lint visits each `FIELD_REFERENCE` to a declaration annotated
//! `androidx.compose.runtime.snapshots.AutoboxingStateValueProperty`: a property accessor
//! (`@get:`/`@set:`; the runtime puts it on the `value` of `IntState`, `LongState`, `FloatState`,
//! `DoubleState` and the four `Mutable…` ones), its own or one it overrides (a project class that
//! overrides `value` still counts). The reference's `readWriteAccess` picks the accessor:
//!
//! - the target of `=`, or the operand of `++`/`--` (parentheses, labels and annotations
//!   around it skipped, as Kotlin's `readWriteAccess` does): the setter, "Assigning";
//! - a compound assignment (`+=`, `-=`, …): lint reports nothing (the reference resolves to no
//!   accessor there);
//! - anything else: the getter, "Reading".
//!
//! The finding is at the name, and names the annotation's `preferredPropertyName`.
//!
//! What is read here: the getter's annotations of the library properties the reference's
//! property is or overrides, nearest first. A setter's own annotations are not read (the
//! library cache keeps a property's getter only): an assignment is reported when the property
//! it overrides is a `var` of `androidx.compose.runtime` whose getter carries the annotation,
//! as every such `var` of runtime 1.13.0 carries it on its setter too. A `var` that overrides
//! only an annotated `val` (`IntState.value`) is not reported for an assignment, as in lint.
//! Not ported (silent): an annotation on a project declaration itself (it is `internal` to the
//! runtime); a receiver whose type the resolver does not know (`super.value`, some smart casts).
//! A reference through a project class that delegates a super type (`: MutableIntState by s`,
//! or a subclass of one) is not reported by lint; this stays silent for any delegating class in
//! the receiver's hierarchy (lint does report when the delegated interface is unrelated).

use super::types::Typed;
use crate::classpath::{AnnValue, ClassKind};
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::{Cls, Level, Sig, SigKind};
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

/// `Category.PERFORMANCE`, `Severity.WARNING`, scope `JAVA_FILE` and `TEST_SOURCES`.
pub static AUTOBOXING_STATE_VALUE_PROPERTY: RuleMeta = RuleMeta {
    id: "AutoboxingStateValueProperty",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&AUTOBOXING_STATE_VALUE_PROPERTY];

pub static UNPORTED: &[(&str, &str)] = &[];

const NAMES: &[&str] = &["androidx.compose.runtime.snapshots.AutoboxingStateValueProperty"];

#[derive(Default)]
pub struct Check;

#[derive(Clone, Copy, PartialEq)]
enum Access {
    Read,
    Write,
}

/// Kotlin's `readWriteAccess` of a reference `n`: `None` for a compound assignment.
fn access(f: &KtFile, n: u32) -> Option<Access> {
    let tree = f.tree;
    let mut e = n;
    if let Some(q) = tree.parent_of(n).filter(|&q| matches!(tree.k(q), K::DotQualified | K::SafeQualified) && tree.last_child(q) == Some(n)) {
        e = q;
    }
    while let Some(p) = tree.parent_of(e).filter(|&p| matches!(tree.k(p), K::Parenthesized | K::Labeled | K::Annotated)) {
        e = p;
    }
    let Some(p) = tree.parent_of(e) else { return Some(Access::Read) };
    match tree.k(p) {
        K::Binary if tree.first_child(p) == Some(e) => match f.op_kind(p) {
            T::Eq => Some(Access::Write),
            T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq => None,
            _ => Some(Access::Read),
        },
        K::Prefix | K::Postfix if matches!(f.op_kind(p), T::PlusPlus | T::MinusMinus) => Some(Access::Write),
        _ => Some(Access::Read),
    }
}

/// Whether a project class among `t` and its supertypes delegates a super type (`: I by x`):
/// lint reports no member reached through such a class (its delegated `value` carries no
/// annotation), so this stays silent.
fn delegates(cx: &mut Typed, t: &Ty) -> bool {
    let Ty::Class { fq, .. } = t else { return false };
    let lin = cx.sem.lin(fq);
    lin.items.iter().any(|i| match i {
        Ty::Class { fq, .. } => matches!(cx.sem.class(fq), Some(Cls::Proj(id)) if cx.sem.w.decl(id).flags & flag::DELEGATES != 0),
        _ => false,
    })
}

/// Whether the implicit receiver the unqualified property `n` is a member of delegates a super
/// type (see `delegates`), or is not known.
fn implicit_delegates(cx: &mut Typed, n: u32, name: &[u8]) -> bool {
    let mut cur = cx.sem.cursor(n);
    while let Some(l) = cx.sem.next_level(&mut cur, name) {
        let r = match l {
            Level::Recv(r) => r,
            Level::Locals(_) => continue,
            Level::Unknown(_) | Level::File => return true,
        };
        let (mems, _, _) = cx.sem.recv_members(&r, name);
        if !mems.iter().any(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()) {
            continue;
        }
        let tree = cx.f.tree;
        if let Some(node) = r.node {
            if tree.child(node, K::SuperTypeList).is_some_and(|l| tree.children(l).any(|e| tree.k(e) == K::DelegatedSuperTypeEntry)) {
                return true;
            }
        }
        return match &r.ty {
            Ty::Class { .. } => delegates(cx, &r.ty),
            _ => match r.node {
                Some(node) => {
                    let (supers, _) = cx.sem.node_supers(node);
                    supers.iter().any(|t| delegates(cx, t))
                }
                None => true,
            },
        };
    }
    true
}

/// The property the reference `n` (named `name`) means; `None`: not a property, or not known.
fn property(cx: &mut Typed, n: u32, name: &[u8]) -> Option<Arc<Sig>> {
    let tree = cx.f.tree;
    let parent = tree.parent_of(n)?;
    let sig = match tree.k(parent) {
        K::DotQualified | K::SafeQualified if tree.last_child(parent) == Some(n) => {
            let recv = tree.first_child(parent).filter(|&r| r != n)?;
            let t = match cx.sem.qualifier(recv) {
                Qual::Value => cx.sem.type_of(recv),
                // An object's name is the object; a class's, an interface's or an enum's, its
                // companion. (Not a project enum one of whose entries has the name, nor a library
                // enum, nor a Java class's statics; and not when `C.value` names a nested
                // classifier.)
                Qual::Class(c) => {
                    let plain = match cx.sem.class(&c)? {
                        Cls::Proj(id) => {
                            let fsd = &cx.sem.w.files[id.0 as usize];
                            let d = &fsd.decls[id.1 as usize];
                            match d.kind {
                                DeclKind::Object | DeclKind::Companion | DeclKind::Class | DeclKind::Interface => true,
                                DeclKind::EnumClass => !d.children.iter().any(|&k| fsd.decls[k as usize].kind == DeclKind::EnumEntry && fsd.decls[k as usize].name.as_bytes() == name),
                                _ => false,
                            }
                        }
                        Cls::Lib(l) => l.origin == crate::classpath::Origin::Kotlin && matches!(l.kind, ClassKind::Object | ClassKind::CompanionObject | ClassKind::Class | ClassKind::Interface),
                    };
                    if !plain || !matches!(cx.sem.qualifier(parent), Qual::Value) {
                        return None;
                    }
                    cx.sem.object_type(&c)
                }
                _ => return None,
            };
            if !matches!(t, Ty::Class { .. }) || delegates(cx, &t) {
                return None;
            }
            let (mems, complete) = cx.sem.members(&t, std::str::from_utf8(name).ok()?);
            if !complete {
                return None;
            }
            mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && m.sig.flags & flag::STATIC == 0)?.sig
        }
        K::DotQualified | K::SafeQualified | K::Call | K::CallableRef | K::ValueArgumentName => return None,
        _ => match cx.sem.resolve_value(n, name) {
            Val::Member(m) if m.sig.kind == SigKind::Prop && !implicit_delegates(cx, n, name) => m.sig,
            _ => return None,
        },
    };
    if !sig.member || sig.recv.is_some() || sig.flags & flag::STATIC != 0 {
        return None;
    }
    Some(sig)
}

/// The `preferredPropertyName` of the annotation on the accessor `access` picks of `sig`, or of
/// one it overrides, nearest first. `None`: none carries it, or not known.
fn preferred(cx: &mut Typed, sig: &Sig, access: Access) -> Option<Box<str>> {
    let me = cx.sem.self_type(&sig.owner);
    let (mems, complete) = cx.sem.members(&me, &sig.name);
    if !complete {
        return None;
    }
    let chain: Vec<Arc<Sig>> = mems.into_iter().map(|m| m.sig).filter(|s| s.kind == SigKind::Prop && s.recv.is_none() && s.flags & flag::STATIC == 0).collect();
    for s in &chain {
        if s.decl.is_some() {
            // A project declaration: what it overrides decides.
            continue;
        }
        let anns = cx.lib_getter_anns(s)?;
        let Some(ann) = anns.iter().find(|a| NAMES.contains(&&*a.fq)) else { continue };
        if access == Access::Write && (s.flags & flag::VAR == 0 || !s.owner.starts_with("androidx.compose.runtime.")) {
            // Its setter's annotations are not read (see the module's notes).
            if s.flags & flag::VAR != 0 {
                return None;
            }
            continue;
        }
        return match ann.value("preferredPropertyName") {
            Some(AnnValue::Str(v)) => Some(v.clone()),
            _ => None,
        };
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[NAMES]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        let f = cx.f;
        let name = f.text(n);
        let Ok(name_str) = std::str::from_utf8(name) else { return };
        if !cx.may_be_annotated(name_str, NAMES) {
            return;
        }
        let Some(access) = access(f, n) else { return };
        let Some(sig) = property(cx, n, name) else { return };
        let Some(preferred) = preferred(cx, &sig, access) else { return };
        let verb = match access {
            Access::Read => "Reading",
            Access::Write => "Assigning",
        };
        out.report(
            &AUTOBOXING_STATE_VALUE_PROPERTY,
            n,
            f.span(n).0,
            format!("{verb} `{name_str}` will cause an autoboxing operation. Use `{preferred}` to avoid unnecessary allocations."),
        );
    }
}
