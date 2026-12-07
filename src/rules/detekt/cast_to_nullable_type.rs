//! detekt `CastToNullableType` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/CastToNullableType.kt
//! Default options: {}
//!
//! A rule of the second pass. Reports `expr as T?` when `expr` is not literally `null`, the
//! written type reference is a `KtNullableType`, and `expr`'s type (with smart casts) is neither
//! the same class as `T` nor a subtype of `T`.

use crate::rules::prelude::*;
use crate::sem::name_str;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CastToNullableType",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// Returns `Some(true)` if `lhs` is a subtype of `rhs_fq`, `Some(false)` if definitely not,
/// or `None` if unknown.
fn is_subtype_of_fq(cx: &mut Sem, lhs: &Ty, at: u32, rhs_fq: &str) -> Option<bool> {
    match lhs {
        Ty::Class { fq, .. } => {
            if &**fq == "kotlin.Nothing" || &**fq == rhs_fq {
                return Some(true);
            }
            let non_null = ty::with_null(lhs.clone(), Null::NotNull);
            match cx.as_super(&non_null, rhs_fq) {
                Ok(Some(_)) => Some(true),
                Err(()) => Some(false),
                Ok(None) => None,
            }
        }
        Ty::Param { name, .. } => {
            let f = cx.f;
            let mut cur = Some(at);
            while let Some(n) = cur {
                if matches!(f.tree.k(n), K::Fun | K::Class | K::Property | K::TypeAlias | K::ObjectDeclaration) {
                    if let Some(list) = f.tree.child(n, K::TypeParameterList) {
                        for tp in f.tree.children(list).filter(|&c| f.tree.k(c) == K::TypeParameter) {
                            if f.name(tp).is_some_and(|nm| name_str(nm) == &**name) {
                                let mut bounds: Vec<u32> = f.tree.children(tp).filter(|&c| f.tree.k(c) == K::TypeReference).collect();
                                if let Some(cl) = f.tree.child(n, K::TypeConstraintList) {
                                    for tc in f.tree.children(cl).filter(|&c| f.tree.k(c) == K::TypeConstraint) {
                                        if f.tree.child(tc, K::NameRef).is_some_and(|nr| name_str(f.text(nr)) == &**name) {
                                            if let Some(tr) = f.tree.child(tc, K::TypeReference) {
                                                bounds.push(tr);
                                            }
                                        }
                                    }
                                }
                                if bounds.is_empty() {
                                    // Unbounded type parameter has upper bound `Any?`.
                                    return Some(rhs_fq == "kotlin.Any");
                                }
                                let mut all_known_false = true;
                                for b in bounds {
                                    let bt = cx.type_of_ref(b);
                                    match is_subtype_of_fq(cx, &bt, b, rhs_fq) {
                                        Some(true) => return Some(true),
                                        Some(false) => {}
                                        None => all_known_false = false,
                                    }
                                }
                                return if all_known_false { Some(false) } else { None };
                            }
                        }
                    }
                }
                cur = f.tree.parent_of(n);
            }
            None
        }
        Ty::Unknown => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::BinaryWithType]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(op) = f.tree.child(n, K::OperationRef) else { return };
        if f.first_tok(op).kind != T::As {
            return;
        }
        let Some(left) = f.tree.first_child(n) else { return };
        if f.text(left) == b"null" {
            return;
        }
        let Some(right) = f.tree.child(n, K::TypeReference) else { return };
        let Some(nullable_ty) = f.tree.child(right, K::NullableType) else { return };
        let Some(inner_ty) = f.tree.first_child(nullable_ty) else { return };
        // Double-parenthesized `( (T) )?` is unparsed as `NullableType > UserType` without the inner
        // parens; detekt prints `innerType.text` including one pair of parens. Stay silent there.
        if f.tree.k(inner_ty) != K::FunctionType && f.span(inner_ty).0 > f.span(nullable_ty).0 + 1 {
            return;
        }

        let Ty::Class { fq: rhs_fq, .. } = cx.type_of_ref(right) else { return };
        let lhs_ty = cx.flow_type(left).ty;
        if is_subtype_of_fq(cx, &lhs_ty, left, &rhs_fq) != Some(false) {
            return;
        }
        out.node(f, op, format!("Use the safe cast ('as? {}') instead of 'as {}'.", f.text_str(inner_ty), f.text_str(nullable_ty)));
    }
}
