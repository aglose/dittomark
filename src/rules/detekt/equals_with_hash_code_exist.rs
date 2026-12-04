//! detekt `EqualsWithHashCodeExist` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/EqualsWithHashCodeExist.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EqualsWithHashCodeExist",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// detekt's `hasCorrectEqualsParameter` (detekt-psi-utils, MethodSignature.kt): exactly one
/// parameter, whose type is written `Any?` or `kotlin.Any?`. The comparison is on the type's text,
/// so `Any ?`, `(Any?)` or an annotated `Any?` are not "correct".
pub(super) fn has_correct_equals_parameter(f: &KtFile, fun: u32) -> bool {
    let mut params = value_params(f, fun);
    let (Some(only), None) = (params.next(), params.next()) else { return false };
    matches!(declared_type(f, only).map(|t| f.text(t)), Some(b"Any?") | Some(b"kotlin.Any?"))
}

/// detekt's `isEqualsFunction`: `override fun equals(x: Any?)` without a receiver.
pub(super) fn is_equals_function(f: &KtFile, fun: u32) -> bool {
    f.name(fun) == Some(b"equals") && is_override(f, fun) && has_correct_equals_parameter(f, fun) && receiver_type(f, fun).is_none()
}

/// detekt's `isHashCodeFunction`: `override fun hashCode()` without a receiver.
pub(super) fn is_hash_code_function(f: &KtFile, fun: u32) -> bool {
    f.name(fun) == Some(b"hashCode") && is_override(f, fun) && value_params(f, fun).next().is_none() && receiver_type(f, fun).is_none()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // `KtClassOrObject`: a class, an object (the one inside an object literal too), an enum
        // entry (`KtEnumEntry` is a `KtClass`).
        &[K::Class, K::ObjectDeclaration, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if tree.k(n) == K::Class && f.has_modifier(n, Soft::Data) {
            return;
        }
        // detekt keeps a stack of classes and marks the innermost one when it visits a function;
        // it does not descend into functions, nor into data classes. So the functions that count
        // for this class are the ones reached from it without passing through another class,
        // object or function, wherever they are (a body member, or a function declared in a
        // lambda of a property initializer).
        let (mut equals, mut hash_code) = (false, false);
        let end = tree.end[n as usize];
        let mut i = n + 1;
        while i < end {
            match tree.k(i) {
                K::Fun => {
                    equals = equals || is_equals_function(f, i);
                    hash_code = hash_code || is_hash_code_function(f, i);
                    i = tree.end[i as usize];
                }
                K::Class | K::ObjectDeclaration | K::EnumEntry => i = tree.end[i as usize],
                _ => i += 1,
            }
        }
        if equals == hash_code {
            return;
        }
        // The class itself is not visited when it is inside a function or a data class.
        let mut cur = tree.parent_of(n);
        while let Some(a) = cur {
            match tree.k(a) {
                K::Fun => return,
                K::Class if f.has_modifier(a, Soft::Data) => return,
                _ => {}
            }
            cur = tree.parent_of(a);
        }
        // `Entity.atName`: the name, or for a declaration without one (a companion object, an
        // object literal) where it starts. A companion's start includes its comments; the object
        // of an object literal is not parsed as a declaration and has none bound to it.
        let off = match f.name_node(n) {
            Some(name) => f.span(name).0,
            None if tree.parent_of(n).map_or(false, |p| tree.k(p) == K::ObjectLiteral) => f.span(n).0,
            None => psi_start(f, n),
        };
        out.at(n, off, "A class should always override hashCode when overriding equals and the other way around.");
    }
}
