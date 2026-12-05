//! detekt `UseIsNullOrEmpty` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseIsNullOrEmpty.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every `left || right` whose `left` is (not in
//! parentheses) a `==` comparison, and reports it when
//!
//! - one side of `left` is the keyword `null` and the other, the null-checked expression, has a
//!   type that is marked nullable or is a platform type;
//! - `right` is an emptiness check of an expression, one of
//!   `e.isEmpty()` (the member of List, Set, Collection, Map or their mutable kinds, or the
//!   extension of Array or CharSequence), `e.count() == 0` (the extension of the same package
//!   `kotlin.collections` or `kotlin.text`; any arguments), `e.size == 0`, `e.length == 0`, `e == ""`,
//!   with `0` and `""` on either side of the `==`, and `e` is of a type whose class is exactly List,
//!   Set, Collection, Map, MutableList, MutableSet, MutableCollection, MutableMap, Array or String
//!   (`size` is not asked of a String, `length` only of one); where the selector in `e.<selector> == 0`
//!   is neither a call, `size` nor `length`, nothing at all is asked of `e` (detekt's `when` falls
//!   through to the receiver);
//! - the two expressions are each a plain name or a qualified expression ending in a plain name,
//!   written with the same text.
//!
//! The finding is the whole `||` expression and its text is in the message.
//!
//! The resolver answers the types and which function the call is; the rule reports on yes alone.
//! One thing it does not do: smart casts. A name tested before, assigned, `!!`ed, or named in a
//! call with a contract is not reported (`may_be_smart_cast`, shared with UseOrEmpty), since the
//! compiler's type of the name is then the smart cast one.

use crate::rules::detekt::use_or_empty::may_be_smart_cast;
use crate::rules::prelude::*;
use crate::sem::infer::Cand;
use crate::sem::ty::Ty;
use crate::sem::{Sem, SigKind};
use crate::classpath::Null;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseIsNullOrEmpty",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const COLLECTIONS: &[&str] = &[
    "kotlin.collections.List",
    "kotlin.collections.Set",
    "kotlin.collections.Collection",
    "kotlin.collections.Map",
    "kotlin.collections.MutableList",
    "kotlin.collections.MutableSet",
    "kotlin.collections.MutableCollection",
    "kotlin.collections.MutableMap",
];

/// `isSimpleNameExpression`: a name, or a qualified expression whose selector is one.
fn is_simple_name(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::NameRef => true,
        K::DotQualified | K::SafeQualified => f.tree.last_child(e).is_some_and(|s| f.tree.k(s) == K::NameRef),
        _ => false,
    }
}

fn is_null(f: &KtFile, e: u32) -> bool {
    f.text(e) == b"null"
}

/// The operands of a `==` expression, or none.
fn eq_operands(f: &KtFile, n: u32) -> Option<(u32, u32)> {
    if f.tree.k(n) != K::Binary || f.op_kind(n) != T::EqEq {
        return None;
    }
    let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
    Some((kids.next()?, kids.next()?))
}

/// What the type of `e` is: its class, or `None` when it is not known to be a class.
fn class_of(cx: &mut Sem, e: u32) -> Option<String> {
    match cx.type_of(e) {
        Ty::Class { fq, .. } => Some(fq.to_string()),
        _ => None,
    }
}

fn collection_or_array(fq: &str) -> bool {
    COLLECTIONS.contains(&fq) || fq == "kotlin.Array"
}

/// Whether every function the call may mean is one of those `pred` names.
fn all_cands(cx: &mut Sem, call: u32, pred: impl Fn(&Cand) -> bool) -> bool {
    match cx.call_cands(call) {
        Ok(c) => !c.is_empty() && c.iter().all(pred),
        Err(_) => false,
    }
}

/// `e.isEmpty()`'s call: the member of a collection class, or `isEmpty` of kotlin.collections or
/// kotlin.text.
fn is_empty_call(cx: &mut Sem, sel: u32) -> bool {
    let f = cx.f;
    if f.tree.k(sel) != K::Call || callee_name(f, sel) != Some(b"isEmpty") {
        return false;
    }
    all_cands(cx, sel, |c| {
        c.sig.kind == SigKind::Fun && &*c.sig.name == "isEmpty" && if c.sig.member { COLLECTIONS.contains(&&*c.sig.owner) } else { c.sig.recv.is_some() && matches!(&*c.sig.owner, "kotlin.collections" | "kotlin.text") }
    })
}

/// `e.count()`'s call: `count` of kotlin.collections or kotlin.text, with whatever arguments.
fn is_count_call(cx: &mut Sem, sel: u32) -> bool {
    let f = cx.f;
    if f.tree.k(sel) != K::Call || callee_name(f, sel) != Some(b"count") {
        return false;
    }
    all_cands(cx, sel, |c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.name == "count" && matches!(&*c.sig.owner, "kotlin.collections" | "kotlin.text"))
}

/// `sizeCheckedEqualToZero`: the receiver of `e.count()`, `e.size`, `e.length` (or of any other
/// selector) when `dot` is one.
fn size_checked_zero(cx: &mut Sem, dot: u32) -> Option<u32> {
    let f = cx.f;
    if f.tree.k(dot) != K::DotQualified {
        return None;
    }
    let (receiver, selector) = qualified_parts(f, dot)?;
    if f.tree.k(selector) == K::Call {
        let fq = class_of(cx, receiver)?;
        if !(collection_or_array(&fq) || fq == "kotlin.String") || !is_count_call(cx, selector) {
            return None;
        }
    } else if f.text(selector) == b"size" {
        if !collection_or_array(&class_of(cx, receiver)?) {
            return None;
        }
    } else if f.text(selector) == b"length" && class_of(cx, receiver)? != "kotlin.String" {
        return None;
    }
    Some(receiver)
}

/// `sizeCheckedExpression` of the right side.
fn size_checked(cx: &mut Sem, right: u32) -> Option<u32> {
    let f = cx.f;
    match f.tree.k(right) {
        K::DotQualified => {
            let (receiver, selector) = qualified_parts(f, right)?;
            if !is_empty_call(cx, selector) {
                return None;
            }
            let fq = class_of(cx, receiver)?;
            (collection_or_array(&fq) || fq == "kotlin.String").then_some(receiver)
        }
        K::Binary => {
            let (l, r) = eq_operands(f, right)?;
            if f.text(r) == b"\"\"" || f.text(l) == b"\"\"" {
                let e = if f.text(r) == b"\"\"" { l } else { r };
                return (class_of(cx, e)? == "kotlin.String").then_some(e);
            }
            if f.text(r) == b"0" {
                return size_checked_zero(cx, l);
            }
            if f.text(l) == b"0" {
                return size_checked_zero(cx, r);
            }
            None
        }
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.op_kind(n) != T::OrOr {
            return;
        }
        let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
        let (Some(left), Some(right)) = (kids.next(), kids.next()) else { return };
        let Some((a, b)) = eq_operands(f, left) else { return };
        let checked = if is_null(f, b) {
            a
        } else if is_null(f, a) {
            b
        } else {
            return;
        };
        if !is_simple_name(f, checked) {
            return;
        }
        // The size-checked side is looked at before the type of the null-checked one, as detekt
        // does, but both must hold.
        let Some(sized) = size_checked(cx, right) else { return };
        if !is_simple_name(f, sized) || f.text(sized) != f.text(checked) {
            return;
        }
        if !matches!(cx.type_of(checked), Ty::Class { null: Null::Nullable | Null::Platform, .. }) || may_be_smart_cast(f, checked) {
            return;
        }
        out.node(f, n, format!("This '{}' can be replaced with 'isNullOrEmpty()' call", f.text_str(n)));
    }
}
