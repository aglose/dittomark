//! detekt `OptionalUnit` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/optional/OptionalUnit.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "OptionalUnit",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn type_element_is_unit(f: &KtFile, type_ref: u32) -> bool {
    f.tree.children(type_ref).find(|&c| f.tree.k(c) != K::ModifierList).is_some_and(|te| f.text(te) == b"Unit")
}

/// `Some(is_generic_return_type ^ is_nothing_type)`, or `None` when unknown.
fn is_generic_or_nothing(cx: &mut Sem, init: u32) -> Option<bool> {
    let f = cx.f;
    let ft = cx.flow_type(init);
    if ft.ty == Ty::Unknown {
        return None;
    }
    let is_nothing = matches!(&ft.ty, Ty::Class { fq, null: Null::NotNull, .. } if &**fq == "kotlin.Nothing");
    let is_generic = match f.tree.k(init) {
        K::Call => {
            let Ok(cands) = cx.call_cands(init) else { return None };
            if cands.is_empty() {
                return None;
            }
            let first = matches!(cands[0].sig.ret, Ty::Param { .. });
            if cands.iter().any(|c| matches!(c.sig.ret, Ty::Param { .. }) != first) {
                return None;
            }
            first
        }
        K::DotQualified | K::SafeQualified => {
            let Some((_, sel)) = qualified_parts(f, init) else { return None };
            if f.tree.k(sel) == K::Call {
                let Ok(cands) = cx.call_cands(sel) else { return None };
                if cands.is_empty() {
                    return None;
                }
                let first = matches!(cands[0].sig.ret, Ty::Param { .. });
                if cands.iter().any(|c| matches!(c.sig.ret, Ty::Param { .. }) != first) {
                    return None;
                }
                first
            } else {
                // Property access on qualified expr: conservative if unknown.
                match cx.qualifier(init) {
                    crate::sem::infer::Qual::Unknown(_) => return None,
                    _ => false,
                }
            }
        }
        K::NameRef => {
            let name = f.text(init);
            match cx.resolve_value(init, name) {
                crate::sem::infer::Val::Member(m) => matches!(m.sig.ret, Ty::Param { .. }),
                crate::sem::infer::Val::Top(sigs) if sigs.len() == 1 => matches!(sigs[0].ret, Ty::Param { .. }),
                crate::sem::infer::Val::Top(_) | crate::sem::infer::Val::Unknown(_) => return None,
                _ => false,
            }
        }
        _ => false,
    };
    Some(is_generic ^ is_nothing)
}

fn expr_used_as_expression(f: &KtFile, expr: u32) -> Option<bool> {
    let mut cur = expr;
    while let Some(p) = f.tree.parent_of(cur) {
        match f.tree.k(p) {
            K::Parenthesized | K::Labeled | K::Annotated => cur = p,
            K::Then | K::Else | K::WhenEntry | K::Catch => cur = p,
            K::If | K::When | K::Try => cur = p,
            K::Block => {
                let last = statements(f, p).last()?;
                if cur != last {
                    return Some(false);
                }
                cur = p;
            }
            K::Fun => {
                // Block body of a function is not used as an expression; `=` expression body is.
                return Some(f.tree.k(cur) != K::Block && f.own_token(p, T::Eq).is_some());
            }
            K::FunctionLiteral | K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor | K::Body | K::Finally | K::Script => {
                return Some(false);
            }
            K::Property => {
                return Some(initializer(f, p) == Some(cur));
            }
            K::Return | K::Throw | K::ValueArgument | K::Condition | K::LongTemplateEntry | K::ArrayAccess | K::Indices | K::Prefix | K::Postfix | K::IsExpr | K::BinaryWithType => {
                return Some(true);
            }
            K::Binary => {
                if f.op_kind(p) == T::Eq && f.tree.first_child(p) == Some(cur) {
                    return Some(false);
                }
                return Some(true);
            }
            K::DotQualified | K::SafeQualified => {
                return Some(f.tree.first_child(p) == Some(cur));
            }
            _ => return None,
        }
    }
    None
}

fn can_be_used_as_value(f: &KtFile, expr: u32) -> bool {
    match f.tree.k(expr) {
        K::If => {
            let Some(else_node) = f.tree.child(expr, K::Else) else { return false };
            match f.tree.first_child(else_node) {
                Some(e) if f.tree.k(e) == K::If => can_be_used_as_value(f, e),
                Some(_) => true,
                None => false,
            }
        }
        K::When => {
            // If there is an `else` entry it can be used as a value; without `else`, only exhaustive
            // `when`s can, which we leave conservative (false).
            f.tree.children(expr).any(|c| f.tree.k(c) == K::WhenEntry && !f.tree.children(c).any(|g| matches!(f.tree.k(g), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern)))
        }
        _ => true,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun, K::Block]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(n) {
            K::Fun => {
                let fn_name = f.name(n).map(crate::sem::name_str).unwrap_or("null");
                if let Some(tr) = return_type(f, n) {
                    if !type_element_is_unit(f, tr) {
                        return;
                    }
                    if f.own_token(n, T::Eq).is_some() {
                        if let Some(init) = body_expression(f, n) {
                            if is_generic_or_nothing(cx, init) != Some(false) {
                                return;
                            }
                        }
                    }
                    out.node(f, tr, format!("The function {fn_name} defines a return type of Unit. This is unnecessary and can safely be removed."));
                } else if !is_override(f, n) && body_block(f, n).is_none() {
                    if let Some(body) = body_expression(f, n) {
                        if f.tree.k(body) == K::NameRef && f.text(body) == b"Unit" {
                            out.node(f, body, format!("The function {fn_name} defines a return type of Unit. This is unnecessary and can safely be removed."));
                        }
                    }
                }
            }
            K::Block => {
                let stmts: Vec<u32> = statements(f, n).collect();
                let Some(&last) = stmts.last() else { return };
                for (idx, &stmt) in stmts.iter().enumerate() {
                    if f.tree.k(stmt) != K::NameRef || f.text(stmt) != b"Unit" {
                        continue;
                    }
                    if stmt != last {
                        out.node(f, n, "A single Unit expression is unnecessary and can safely be removed.");
                        continue;
                    }
                    let Some(used) = expr_used_as_expression(f, stmt) else { continue };
                    if !used {
                        out.node(f, n, "A single Unit expression is unnecessary and can safely be removed.");
                        continue;
                    }
                    let prev = stmts[..idx].iter().rev().copied().find(|&s| is_expression(f.tree.k(s)));
                    if let Some(prev) = prev {
                        if matches!(cx.type_of(prev), Ty::Class { ref fq, .. } if &**fq == "kotlin.Unit") && can_be_used_as_value(f, prev) {
                            out.node(f, n, "A single Unit expression is unnecessary and can safely be removed.");
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
