//! detekt `AbstractClassCanBeConcreteClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/AbstractClassCanBeConcreteClass.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every named `abstract` class (not an interface) and
//! looks at its members: the callable declarations of its body (functions, properties and
//! secondary constructors) and the primary constructor's `val` and `var` parameters.
//!
//! - With no member, it reports when the primary constructor has a parameter (`abstract class
//!   A(i: Int)`), whatever the class inherits, and says nothing otherwise.
//! - With members, it reports when none of them is `abstract` and the class inherits no abstract
//!   member: for a class that names no supertype that is no question; for one that does, the
//!   compiler's member scope of the class holds an abstract callable or does not.
//!
//! The finding is at the class's name.
//!
//! The compiler's scope is worked out here. Every supertype has to be known, and for every
//! abstract member a supertype declares there has to be a non-abstract member of the same kind
//! and name (with the same parameter types, for a function) in a class that is a subtype of the
//! one declaring it: otherwise the class may still have an abstract member and the rule says
//! nothing. `equals`, `hashCode` and `toString` of a Java interface are implemented by `Any`; a Kotlin
//! interface that declares one abstract needs an override. A member of a
//! project's interface is abstract when it has no body, which only the interfaces of the file
//! being checked can tell; for another file's interface nothing is said. A class that delegates a
//! supertype (`: I by x`) has that supertype's members taken as implemented.

use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Mem, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AbstractClassCanBeConcreteClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "An abstract class without an abstract member can be refactored to a concrete class.";

/// Whether two types are the same class with the same arguments (nullability and variance
/// aside); anything not known is not the same.
/// The type parameters of the two functions are told apart by their place, not their name.
fn same(a: &Ty, b: &Ty, atp: &[Box<str>], btp: &[Box<str>]) -> bool {
    match (a, b) {
        (Ty::Class { fq: x, args: xa, .. }, Ty::Class { fq: y, args: ya, .. }) => x == y && xa.len() == ya.len() && xa.iter().zip(ya).all(|(p, q)| same(&p.ty, &q.ty, atp, btp)),
        (Ty::Param { name: x, .. }, Ty::Param { name: y, .. }) => match (atp.iter().position(|t| **t == **x), btp.iter().position(|t| **t == **y)) {
            (Some(i), Some(j)) => i == j,
            (None, None) => x == y,
            _ => false,
        },
        _ => false,
    }
}

/// Whether a member is abstract: yes, no, or unknown (`None`).
fn is_abstract(cx: &Sem, m: &Mem) -> Option<bool> {
    let s = &m.sig;
    if s.flags & flag::ABSTRACT != 0 {
        return Some(true);
    }
    let Some(id) = s.decl else { return Some(false) };
    let fsd = &cx.w.files[id.0 as usize];
    let d = &fsd.decls[id.1 as usize];
    if d.parent == crate::sem::stub::NONE || fsd.decls[d.parent as usize].kind != DeclKind::Interface {
        return Some(false);
    }
    // A member of an interface has a body or not: only the file at hand can say.
    let node = cx.node_of_sig(s)?;
    let f = cx.f;
    Some(match s.kind {
        SigKind::Fun => body_block(f, node).is_none() && body_expression(f, node).is_none(),
        _ => !f.tree.children(node).any(|a| f.tree.k(a) == K::PropertyAccessor && (f.tree.child(a, K::Block).is_some() || f.own_token(a, T::Eq).is_some())),
    })
}

/// The names of the members of the supertypes that may be abstract.
fn candidate_names(cx: &mut Sem, fq: &str) -> Option<Vec<Box<str>>> {
    let lin = cx.lin(fq);
    if !lin.complete {
        return None;
    }
    let mut names: Vec<Box<str>> = Vec::new();
    for item in lin.items.iter().skip(1) {
        let ifq = ty::fq_of(item)?;
        match cx.class(ifq)? {
            Cls::Proj(id) => {
                let fsd = &cx.w.files[id.0 as usize];
                let owner = &fsd.decls[id.1 as usize];
                for &c in &owner.children {
                    let d = &fsd.decls[c as usize];
                    if matches!(d.kind, DeclKind::Fun | DeclKind::Prop) && (d.flags & flag::ABSTRACT != 0 || owner.kind == DeclKind::Interface) {
                        names.push(d.name.clone());
                    }
                }
            }
            Cls::Lib(l) => {
                for m in &l.members {
                    if matches!(m.kind, crate::classpath::CallableKind::Fun | crate::classpath::CallableKind::Prop) && m.flags & crate::classpath::callable_flags::ABSTRACT != 0 && m.flags & crate::classpath::callable_flags::STATIC == 0 {
                        names.push(m.name.clone());
                    }
                }
            }
        }
    }
    names.sort();
    names.dedup();
    Some(names)
}

/// Whether the class certainly has no abstract member left over from its supertypes: `Some(true)`
/// when it has one, `Some(false)` when it certainly has none, `None` when that cannot be told.
fn inherits_abstract(cx: &mut Sem, class: u32, delegated: &[Ty]) -> Option<bool> {
    let fq = cx.class_fq_of_node(class)?;
    cx.class(&fq)?;
    let me = cx.self_type(&fq);
    for name in candidate_names(cx, &fq)? {
        let (mems, complete) = cx.members(&me, &name);
        if !complete {
            return None;
        }
        for a in &mems {
            let abs = is_abstract(cx, a);
            if abs == Some(false) || a.sig.recv.is_some() {
                continue;
            }
            let arity = a.sig.params.len();
            // A Java interface that names a method of `Object` (Comparator's `equals`) does not
            // make it abstract; a Kotlin one does.
            let java = matches!(cx.class(&a.sig.owner), Some(Cls::Lib(l)) if l.origin == crate::classpath::Origin::Java);
            if java && ((&*a.sig.name == "equals" && arity == 1) || (matches!(&*a.sig.name, "hashCode" | "toString") && arity == 0)) {
                continue;
            }
            // Members of a delegated supertype are implemented by the delegate.
            if delegated.iter().any(|t| matches!(ty::fq_of(t).map(|q| cx.as_super(&ty::cls(q), &a.sig.owner)), Some(Ok(Some(_))))) {
                continue;
            }
            let mut implemented = false;
            for d in &mems {
                if d.sig.kind != a.sig.kind || d.sig.owner == a.sig.owner || d.sig.recv.is_some() || is_abstract(cx, d) != Some(false) {
                    continue;
                }
                if a.sig.kind == SigKind::Fun {
                    let params_same = d.sig.params.len() == arity
                        && d.sig.tparams.len() == a.sig.tparams.len()
                        && a.sig.params.iter().zip(&d.sig.params).all(|(p, q)| same(&ty::subst(&p.ty, &a.env), &ty::subst(&q.ty, &d.env), &a.sig.tparams, &d.sig.tparams));
                    if !params_same {
                        continue;
                    }
                }
                if matches!(cx.as_super(&ty::cls(&d.sig.owner), &a.sig.owner), Ok(Some(_))) {
                    implemented = true;
                    break;
                }
            }
            // Implemented, it does not matter whether the member was abstract.
            if !implemented {
                return if abs == Some(true) { Some(true) } else { None };
            }
        }
    }
    Some(false)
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
        if f.name(n).is_none() || is_interface(f, n) || !f.has_modifier(n, Soft::Abstract) || f.has_modifier(n, Soft::Expect) {
            return;
        }
        let primary = f.tree.child(n, K::PrimaryConstructor);
        let mut has_member = f.tree.child(n, K::ClassBody).is_some_and(|b| f.tree.children(b).any(|c| matches!(f.tree.k(c), K::Fun | K::Property | K::SecondaryConstructor)));
        if let Some(pc) = primary {
            has_member |= value_params(f, pc).any(|p| f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some());
        }
        if !has_member {
            if primary.is_some_and(|pc| value_params(f, pc).next().is_some()) {
                out.name_leaf(f, n, MESSAGE);
            }
            return;
        }
        let body_members = f.tree.child(n, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).filter(|&c| matches!(f.tree.k(c), K::Fun | K::Property | K::SecondaryConstructor));
        if body_members.into_iter().any(|c| f.has_modifier(c, Soft::Abstract)) {
            return;
        }
        // A primary constructor parameter cannot be abstract.
        if let Some(list) = f.tree.child(n, K::SuperTypeList) {
            let mut delegated: Vec<Ty> = Vec::new();
            for e in f.tree.children(list).filter(|&e| f.tree.k(e) == K::DelegatedSuperTypeEntry) {
                match f.tree.child(e, K::TypeReference).map(|t| cx.type_of_ref(t)) {
                    Some(t @ Ty::Class { .. }) => delegated.push(t),
                    _ => return,
                }
            }
            let (_, complete) = cx.node_supers(n);
            if !complete || inherits_abstract(cx, n, &delegated) != Some(false) {
                return;
            }
        }
        out.name_leaf(f, n, MESSAGE);
    }
}
