//! detekt `UnnecessarySubjectlessWhen` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/UnnecessarySubjectlessWhen.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::ty::Ty;
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessarySubjectlessWhen",
    origin: Origin::Detekt,
    set: "performance",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MUTABLE_COLLECTION_TYPES: &[&str] = &[
    "kotlin.collections.MutableCollection",
    "kotlin.collections.MutableIterable",
    "kotlin.collections.MutableIterator",
    "kotlin.collections.MutableList",
    "kotlin.collections.MutableListIterator",
    "kotlin.collections.MutableMap",
    "kotlin.collections.MutableMap.MutableEntry",
    "kotlin.collections.MutableSet",
];

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn without_parentheses(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Parenthesized {
        match f.tree.last_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

fn is_null_literal(f: &KtFile, n: u32) -> bool {
    f.tree.k(without_parentheses(f, n)) == K::Null
}

fn is_unsupported_type_check(cx: &mut Sem, type_ref: u32) -> bool {
    let ty = cx.type_of_ref(type_ref);
    match &ty {
        Ty::Class { fq, .. } => {
            if fq.starts_with("kotlin.Function") || fq.starts_with("kotlin.coroutines.SuspendFunction") {
                return true;
            }
            MUTABLE_COLLECTION_TYPES.contains(&&**fq)
        }
        // Conservatively treat type parameters / unknown types as unsupported (never over-report).
        _ => true,
    }
}

fn is_primary_ctor_var(f: &KtFile, param: u32) -> bool {
    f.own_token(param, T::Var).is_some()
}

fn resolves_to_stable_value(cx: &mut Sem, name_ref: u32) -> bool {
    let f = cx.f;
    // If inside a qualified expression as selector, `resolve_value` would not mean a local/param.
    if let Some(p) = f.tree.parent_of(name_ref) {
        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(name_ref) {
            return false;
        }
    }
    let name = unquote(f.text(name_ref));
    match cx.resolve_value(name_ref, name) {
        Val::Local(Local::CtorParam(p)) => !is_primary_ctor_var(f, p),
        Val::Local(Local::Var(v)) => match f.tree.k(v) {
            K::ValueParameter => !is_primary_ctor_var(f, v),
            K::Property => f.own_token(v, T::Val).is_some() && f.tree.child(v, K::PropertyDelegate).is_none(),
            K::DestructuringEntry => true,
            _ => false,
        },
        _ => false,
    }
}

fn stable_subject_text<'a>(cx: &mut Sem<'a>, expr: u32) -> Option<&'a str> {
    let f = cx.f;
    let e = without_parentheses(f, expr);
    match f.tree.k(e) {
        K::NameRef => resolves_to_stable_value(cx, e).then(|| f.text_str(e)),
        K::This => Some(f.text_str(e)),
        _ => None,
    }
}

struct SubjectTypeTests<'a> {
    subject: &'a str,
    labels: Vec<&'a str>,
}

fn direct_type_tests<'a>(cx: &mut Sem<'a>, expr: u32) -> Option<SubjectTypeTests<'a>> {
    let f = cx.f;
    let e = without_parentheses(f, expr);
    match f.tree.k(e) {
        K::IsExpr => {
            if f.op_kind(e) != T::Is {
                return None;
            }
            let lhs = f.tree.first_child(e)?;
            let tr = f.tree.child(e, K::TypeReference)?;
            if is_unsupported_type_check(cx, tr) {
                return None;
            }
            let subject = stable_subject_text(cx, lhs)?;
            Some(SubjectTypeTests { subject, labels: vec![f.text_str(tr)] })
        }
        K::Binary => {
            let op = f.op_kind(e);
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (Some(left), Some(right)) = (kids.next(), kids.next()) else { return None };
            if op == T::OrOr {
                let mut l = direct_type_tests(cx, left)?;
                let r = direct_type_tests(cx, right)?;
                if l.subject != r.subject {
                    return None;
                }
                l.labels.extend(r.labels);
                Some(l)
            } else if matches!(op, T::EqEq | T::EqEqEq) {
                if is_null_literal(f, left) {
                    Some(SubjectTypeTests { subject: stable_subject_text(cx, right)?, labels: vec!["null"] })
                } else if is_null_literal(f, right) {
                    Some(SubjectTypeTests { subject: stable_subject_text(cx, left)?, labels: vec!["null"] })
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

fn has_subject(f: &KtFile, when_node: u32) -> bool {
    // In `when (x) { ... }`, subject is either a child expression or `K::Property` before first `WhenEntry`.
    f.tree.children(when_node).any(|c| f.tree.k(c) != K::WhenEntry)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if has_subject(f, n) {
            return;
        }
        let non_else: Vec<u32> = f
            .tree
            .children(n)
            .filter(|&e| f.tree.k(e) == K::WhenEntry && f.tree.children(e).any(|c| matches!(f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern)))
            .collect();
        if non_else.is_empty() || non_else.iter().any(|&e| f.tree.child(e, K::WhenGuard).is_some()) {
            return;
        }
        let mut all_tests = Vec::new();
        for entry in non_else {
            for cond in f.tree.children(entry) {
                match f.tree.k(cond) {
                    K::WhenConditionExpr => {
                        let Some(expr) = f.tree.first_child(cond) else { return };
                        let Some(t) = direct_type_tests(cx, expr) else { return };
                        all_tests.push(t);
                    }
                    K::WhenConditionInRange | K::WhenConditionIsPattern => return,
                    _ => {}
                }
            }
        }
        let Some(first) = all_tests.first() else { return };
        let subject = first.subject;
        if all_tests.iter().any(|t| t.subject != subject) {
            return;
        }
        let labels: Vec<&str> = all_tests.iter().flat_map(|t| t.labels.iter().copied()).collect();
        let mut distinct: Vec<&str> = Vec::new();
        for &l in &labels {
            if !distinct.contains(&l) {
                distinct.push(l);
            }
        }
        if distinct.len() < 2 {
            return;
        }
        out.node(
            f,
            n,
            format!(
                "Rewrite this as `when ({subject})` to enable JVM invokedynamic type-switch compilation for its {} checks.",
                labels.join(", ")
            ),
        );
    }
}
