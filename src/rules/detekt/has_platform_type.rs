//! detekt `HasPlatformType` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/HasPlatformType.kt
//! Default options: {}
//!
//! A rule of the second pass. A function without a declared return type, or a property without
//! a declared type, that is not local, not in a local class or an object expression, is public,
//! and whose inferred type is a platform type (`String!`, from a Java call):
//! "FUN has implicit platform type. Type must be declared explicitly." (`PROPERTY` for a
//! property: detekt prints the element's node type).
//!
//! Only the shapes whose type the resolver infers are looked at: a function with an expression
//! body, and a property with an initializer and no delegate. An `override` without a visibility
//! of its own is left alone, since it takes the overridden declaration's (which may be
//! `protected`). Where the type is not known, nothing is reported.

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "HasPlatformType",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// A top-level declaration, or a member of a class that is not local (no function, block or
/// object expression around it on the way to the file).
fn not_local(f: &KtFile, n: u32) -> bool {
    let mut p = f.tree.parent_of(n);
    while let Some(x) = p {
        match f.tree.k(x) {
            K::File => return true,
            K::ClassBody | K::Class | K::ObjectDeclaration | K::EnumEntry => p = f.tree.parent_of(x),
            _ => return false,
        }
    }
    false
}

/// `symbol.visibility == PUBLIC`: no visibility modifier but `public`, and not an override
/// that would take another one.
fn is_public(f: &KtFile, n: u32) -> bool {
    let has = |m: Soft| f.has_modifier(n, m);
    if has(Soft::Private) || has(Soft::Protected) || has(Soft::Internal) {
        return false;
    }
    !has(Soft::Override) || has(Soft::Public)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun, K::Property]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !not_local(f, n) || !is_public(f, n) {
            return;
        }
        let (what, value) = match f.tree.k(n) {
            K::Fun => {
                if f.name(n).is_none() || return_type(f, n).is_some() || body_block(f, n).is_some() {
                    return;
                }
                ("FUN", body_expression(f, n))
            }
            _ => {
                if declared_type(f, n).is_some() || f.tree.child(n, K::PropertyDelegate).is_some() {
                    return;
                }
                // Without an initializer, the type is the getter's (`val x get() = …`).
                let getter = || f.tree.children(n).find(|&c| f.tree.k(c) == K::PropertyAccessor && f.text(c).starts_with(b"get")).and_then(|g| body_expression(f, g));
                ("PROPERTY", initializer(f, n).or_else(getter))
            }
        };
        let Some(value) = value else { return };
        if matches!(cx.type_of(value), Ty::Class { null: Null::Platform, .. }) {
            out.node(f, n, format!("{what} has implicit platform type. Type must be declared explicitly."));
        }
    }
}
