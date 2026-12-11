//! PSI members and psiUtil / `PsiTreeUtil` / `KtPsiUtil` functions with arguments
//! (`hasModifier(token)`, `getStrictParentOfType<T>()`, `collectDescendantsOfType<T> { }`, ...).
//! Owner: P-psi.
//!
//! Evidence: the member dump prints each of these for every element of the member corpus with
//! fixed arguments (`strictParent.*`, `nonStrictParent.*`, `psiTreeUtil.*`, `desc.*` and the
//! `hasModifier` keys `isPrivate`, `isInternal`, `modifiers`, ...: `tests/rulesrc_psi.rs`); the
//! walk orders are the compilers' (`collectDescendantsOfType` visits with
//! `PsiRecursiveElementVisitor` and adds after the children: post-order, the receiver
//! included; `findDescendantOfType` / `anyDescendantOfType` stop at the first element in
//! pre-order, the receiver and leaves included). Rows without such evidence are `Unverified`.

use super::query::Q;
use super::{FileCx, PsiClass, PsiId};
use crate::rulesrc::allow::{Args, Arity, BuiltinFn, Evidence, Gens, Host, HostClass, MemberKind, Owner, Row, RowStatus, Source, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::spec::Stop;
use crate::rulesrc::value::{Unwind, Value};

const PSI_UTIL: Option<&str> = Some("org.jetbrains.kotlin.psi.psiUtil");

fn stop(h: &dyn Host, what: &str) -> Unwind {
    h.stop(Stop::unsupported(what.to_string()))
}

/// The receiver element and the file.
fn recv<'h>(h: &'h dyn Host, a: &Args<'_>, what: &str) -> Result<(PsiId, FileCx<'h>), Unwind> {
    let Some(Value::Psi(n)) = a.recv else { return Err(stop(h, &format!("{what} on a value that is not a PSI element"))) };
    let Some(cx) = h.file() else { return Err(stop(h, &format!("{what} outside a file"))) };
    Ok((n, cx))
}

/// A PSI class from a reified type argument (`<KtClass>`) or a `C::class.java` argument.
fn class_arg(v: Option<&Value>, ty: Option<&crate::rulesrc::ir::Ty>) -> Option<PsiClass> {
    if let Some(t) = ty {
        if let ClassRef::Psi(c) = t.class {
            return Some(c);
        }
    }
    match v {
        Some(Value::Class(ClassRef::Psi(c))) => Some(*c),
        _ => None,
    }
}

fn node_or_null(o: Option<PsiId>) -> Value {
    o.map_or(Value::Null, Value::Psi)
}

/// `hasModifier(token)`.
fn has_modifier(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "hasModifier")?;
    let Some(Value::ElementType(t)) = a.get(0) else { return Err(stop(h, "hasModifier with an argument that is not a token")) };
    let v = cx.view;
    let has = Q::new(&cx).modifier_list(n).is_some_and(|l| v.all_children(l).into_iter().any(|c| v.element_type(c) == *t));
    Ok(Value::Bool(has))
}

/// `getStrictParentOfType<T>()` (data 0), `getNonStrictParentOfType<T>()` (1),
/// `getParentOfType<T>(strict)` (2).
fn parent_of_type(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "getParentOfType")?;
    let Some(c) = class_arg(None, a.type_args.first()) else { return Err(stop(h, "getParentOfType of a type that is not a PSI class")) };
    let strict = match a.data {
        0 => true,
        1 => false,
        _ => !matches!(a.get(0), Some(Value::Bool(false))),
    };
    Ok(node_or_null(Q::new(&cx).parent_of(n, c, strict)))
}

/// `PsiTreeUtil.getParentOfType(e, C::class.java[, strict = true])`.
fn tree_parent_of_type(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let Some(Value::Psi(n)) = a.get(0).cloned() else {
        return Ok(Value::Null);
    };
    let Some(cx) = h.file() else { return Err(stop(h, "PsiTreeUtil.getParentOfType outside a file")) };
    let Some(c) = class_arg(a.get(1), None) else { return Err(stop(h, "PsiTreeUtil.getParentOfType of a class that is not a PSI class")) };
    let strict = !matches!(a.get(2), Some(Value::Bool(false)));
    Ok(node_or_null(Q::new(&cx).parent_of(n, c, strict)))
}

/// Keep the elements the predicate (argument 0, if any) accepts.
fn filtered(h: &mut dyn Host, a: &Args<'_>, xs: Vec<PsiId>, stop_at_first: bool) -> Result<Vec<PsiId>, Unwind> {
    let pred = a.get(0).cloned();
    let mut out = Vec::new();
    for x in xs {
        h.tick(1)?;
        let ok = match &pred {
            None => true,
            Some(f) => matches!(h.invoke(f, &[Value::Psi(x)])?, Value::Bool(true)),
        };
        if ok {
            out.push(x);
            if stop_at_first {
                break;
            }
        }
    }
    Ok(out)
}

/// `collectDescendantsOfType<T>(predicate?)`: post-order, the receiver included.
fn collect_descendants(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "collectDescendantsOfType")?;
    let Some(c) = class_arg(None, a.type_args.first()) else { return Err(stop(h, "collectDescendantsOfType of a type that is not a PSI class")) };
    let xs = Q::new(&cx).descendants_post(n, c);
    let out = filtered(h, &a, xs, false)?;
    Ok(Value::list(out.into_iter().map(Value::Psi).collect()))
}

/// `findDescendantOfType<T>(predicate?)` (data 0) / `anyDescendantOfType<T>(predicate?)` (1):
/// the first in pre-order, the receiver included.
fn find_descendant(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "findDescendantOfType")?;
    let Some(c) = class_arg(None, a.type_args.first()) else { return Err(stop(h, "findDescendantOfType of a type that is not a PSI class")) };
    let xs = Q::new(&cx).descendants_pre(n, c);
    let first = filtered(h, &a, xs, true)?.into_iter().next();
    Ok(if a.data == 1 { Value::Bool(first.is_some()) } else { node_or_null(first) })
}

/// `PsiTreeUtil.collectElementsOfType(e, C::class.java)`: pre-order, `e` included.
fn tree_collect_elements(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let Some(Value::Psi(n)) = a.get(0).cloned() else { return Err(stop(h, "PsiTreeUtil.collectElementsOfType of a value that is not a PSI element")) };
    let Some(cx) = h.file() else { return Err(stop(h, "PsiTreeUtil.collectElementsOfType outside a file")) };
    let Some(c) = class_arg(a.get(1), None) else { return Err(stop(h, "PsiTreeUtil.collectElementsOfType of a class that is not a PSI class")) };
    let xs = Q::new(&cx).descendants_pre(n, c);
    h.tick(xs.len() as u64)?;
    Ok(Value::list(xs.into_iter().map(Value::Psi).collect()))
}

/// `isAncestor(element, strict = false)` (psiUtil; `PsiTreeUtil.isAncestor`).
fn is_ancestor(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "isAncestor")?;
    let Some(Value::Psi(e)) = a.get(0).cloned() else { return Ok(Value::Bool(false)) };
    let strict = matches!(a.get(1), Some(Value::Bool(true)));
    if e == n {
        return Ok(Value::Bool(!strict));
    }
    Ok(Value::Bool(Q::new(&cx).parents(e).contains(&n)))
}

/// `containingClass()`: `getStrictParentOfType<KtClass>()`.
fn containing_class(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "containingClass")?;
    Ok(node_or_null(Q::new(&cx).parent_of(n, super::query::cls("KtClass"), true)))
}

/// `getChildrenOfType<T>()`: the children (leaves included) that are `T`.
fn children_of_type(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let (n, cx) = recv(h, &a, "getChildrenOfType")?;
    let Some(c) = class_arg(None, a.type_args.first()) else { return Err(stop(h, "getChildrenOfType of a type that is not a PSI class")) };
    let q = Q::new(&cx);
    Ok(Value::list(q.kids(n).into_iter().filter(|&k| q.is_class(k, c)).map(Value::Psi).collect()))
}

#[allow(clippy::too_many_arguments)]
fn row(owner: Owner, name: &'static str, kind: MemberKind, arity: Arity, params: &'static [&'static str], extension: bool, verified: bool, inline: bool, f: BuiltinFn, data: u32, doc: &'static str) -> Row {
    Row {
        source: Source::Psi,
        owner,
        name,
        kind,
        arity,
        params,
        extension,
        import: if extension { PSI_UTIL } else { None },
        gens: Gens::Both,
        status: if verified { RowStatus::Verified } else { RowStatus::Unverified },
        evidence: if verified { Evidence::MemberDump } else { Evidence::None },
        inline,
        f,
        data,
        doc,
    }
}

/// Register the rows.
pub fn register(t: &mut Table) {
    use MemberKind::{Method, Static};
    let psi = |c: &str| Owner::Class(ClassRef::Psi(super::query::cls(c)));
    let tree = Owner::Class(ClassRef::Host(HostClass::PsiTreeUtil));
    t.add(row(psi("KtModifierListOwner"), "hasModifier", Method, Arity::exactly(1), &["modifier"], false, true, false, has_modifier, 0, "a child of the modifier list of that token type"));
    t.add(row(psi("PsiElement"), "getStrictParentOfType", Method, Arity::exactly(0), &[], true, true, false, parent_of_type, 0, "from the parent up; null at the file"));
    t.add(row(psi("PsiElement"), "getNonStrictParentOfType", Method, Arity::exactly(0), &[], true, true, false, parent_of_type, 1, "from the element itself up"));
    t.add(row(psi("PsiElement"), "getParentOfType", Method, Arity::exactly(1), &["strict"], true, true, false, parent_of_type, 2, "strict: from the parent"));
    t.add(row(tree, "getParentOfType", Static, Arity::range(2, 3), &["element", "aClass", "strict"], false, true, false, tree_parent_of_type, 0, "strict by default"));
    t.add(row(psi("PsiElement"), "collectDescendantsOfType", Method, Arity::range(0, 1), &["predicate"], true, true, true, collect_descendants, 0, "post-order, the receiver included"));
    t.add(row(psi("PsiElement"), "findDescendantOfType", Method, Arity::range(0, 1), &["predicate"], true, true, true, find_descendant, 0, "the first in pre-order, the receiver and leaves included"));
    t.add(row(psi("PsiElement"), "anyDescendantOfType", Method, Arity::range(0, 1), &["predicate"], true, true, true, find_descendant, 1, "findDescendantOfType != null"));
    t.add(row(tree, "collectElementsOfType", Static, Arity::exactly(2), &["element", "classes"], false, true, false, tree_collect_elements, 0, "pre-order, the element included"));
    t.add(row(psi("PsiElement"), "isAncestor", Method, Arity::range(1, 2), &["element", "strict"], true, false, false, is_ancestor, 0, "PsiTreeUtil.isAncestor(this, element, strict)"));
    t.add(row(psi("KtElement"), "containingClass", Method, Arity::exactly(0), &[], true, false, false, containing_class, 0, "getStrictParentOfType<KtClass>()"));
    t.add(row(psi("PsiElement"), "getChildrenOfType", Method, Arity::exactly(0), &[], true, false, false, children_of_type, 0, "children, leaves included, that are T"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_register() {
        let mut t = Table::new();
        register(&mut t);
        assert!(t.named("getStrictParentOfType").len() == 1 && t.named("getParentOfType").len() == 2);
    }
}
