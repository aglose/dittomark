//! detekt `RedundantHigherOrderMapUsage` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/RedundantHigherOrderMapUsage.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression whose callee is written `map`
//! and takes its lambda: the one trailing lambda, or else the one value argument, looked at through
//! labels and annotations but not parentheses; a lambda whose first parameter is destructured is
//! no lambda. The finding is the callee when
//!
//! - the call resolves to `map` of kotlin.collections or kotlin.sequences and its receiver (explicit
//!   or implicit) has a type that is a subtype of List, Set or Sequence;
//! - the lambda has exactly one parameter (written, or the implicit `it`);
//! - the last statement of the lambda body is a name that means that parameter, or a `return`
//!   with a label of which the same holds (`return@map it`); and
//! - every other `return` below the lambda whose label means this lambda returns a name that means
//!   the parameter (a `return` without a label, or with a label of an inner lambda or function, is
//!   not looked at).
//!
//! The message depends on the lambda having other statements than one (`onEach` or `forEach`), the
//! receiver being a Set (`toList`) or neither (the call can be removed).
//!
//! The resolver answers which functions the call may mean, the receiver's type, and what a name
//! means; the rule reports on yes alone. A label means a lambda when it is the label written on it
//! or, with none, the name of the function the lambda is passed to.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RedundantHigherOrderMapUsage",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `lambda()`: the one trailing lambda of a call, or its one value argument, if that is a lambda
/// (labelled or annotated or not, but not in parentheses) without a destructured first parameter.
fn lambda_of(f: &KtFile, call: u32) -> Option<u32> {
    let lambdas: Vec<u32> = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).collect();
    let arg = if lambdas.len() == 1 {
        f.tree.first_child(lambdas[0])?
    } else {
        let mut all = value_args(f, call).chain(lambdas.iter().copied());
        let (a, rest) = (all.next()?, all.next());
        if rest.is_some() {
            return None;
        }
        if f.tree.k(a) == K::ValueArgument {
            arg_expression(f, a)?
        } else {
            f.tree.first_child(a)?
        }
    };
    let mut e = arg;
    while matches!(f.tree.k(e), K::Labeled | K::Annotated) {
        e = f.tree.last_child(e)?;
    }
    if f.tree.k(e) != K::Lambda {
        return None;
    }
    let lit = f.tree.first_child(e)?;
    if let Some(list) = f.tree.child(lit, K::ValueParameterList) {
        if let Some(first) = f.tree.first_child(list) {
            if f.tree.child(first, K::DestructuringDeclaration).is_some() {
                return None;
            }
        }
    }
    Some(e)
}

/// The labels a lambda or function can be returned from with `return@label`.
fn labels_of(f: &KtFile, a: u32) -> Vec<Vec<u8>> {
    match f.tree.k(a) {
        K::Lambda => {
            let mut top = a;
            let mut explicit = None;
            if let Some(p) = f.tree.parent_of(a) {
                if f.tree.k(p) == K::Labeled && f.tree.last_child(p) == Some(a) {
                    top = p;
                    explicit = f.tree.child(p, K::LabelQualifier).map(|q| f.text(q).iter().copied().filter(|&b| b != b'@').collect::<Vec<u8>>());
                }
            }
            if let Some(e) = explicit {
                return vec![e];
            }
            // The name of the function it is passed to.
            let call = f.tree.parent_of(top).and_then(|p| match f.tree.k(p) {
                K::LambdaArgument => f.tree.parent_of(p),
                K::ValueArgument => f.tree.parent_of(p).and_then(|l| f.tree.parent_of(l)),
                _ => None,
            });
            call.filter(|&c| f.tree.k(c) == K::Call).and_then(|c| callee_name(f, c)).map(|n| vec![n.to_vec()]).unwrap_or_default()
        }
        K::Fun => f.name(a).map(|n| vec![n.to_vec()]).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Whether `return@label` written at `ret` returns from `lambda`.
fn label_means(f: &KtFile, ret: u32, label: &[u8], lambda: u32) -> bool {
    let mut p = f.tree.parent_of(ret);
    while let Some(a) = p {
        if matches!(f.tree.k(a), K::Lambda | K::Fun) && labels_of(f, a).iter().any(|l| l == label) {
            return a == lambda;
        }
        p = f.tree.parent_of(a);
    }
    false
}

/// `isReferenceTo`: `e` (or the value it returns) is a name that means the one parameter.
/// `Some(false)` is a name that certainly means something else, `None` is unknown.
fn refers_to_param(cx: &mut Sem, e: u32, lambda: u32, param: Option<u32>) -> Option<bool> {
    let f = cx.f;
    let e = if f.tree.k(e) == K::Return { f.tree.children(e).find(|&c| f.tree.k(c) != K::LabelQualifier) } else { Some(e) };
    let Some(e) = e else { return Some(false) };
    if f.tree.k(e) != K::NameRef {
        return Some(false);
    }
    let name = f.text(e);
    let name = name.strip_prefix(b"`").and_then(|n| n.strip_suffix(b"`")).unwrap_or(name);
    match cx.resolve_value(e, name) {
        Val::Local(Local::It(l)) => Some(param.is_none() && l == lambda),
        Val::Local(Local::Var(v)) => Some(param == Some(v)),
        Val::Unknown(_) => None,
        _ => Some(false),
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if callee_name(f, n) != Some(b"map") {
            return;
        }
        let Some(lambda) = lambda_of(f, n) else { return };
        let Some(lit) = f.tree.first_child(lambda) else { return };
        let Some(body) = f.tree.child(lit, K::Block) else { return };
        let statements: Vec<u32> = f.tree.children(body).collect();
        let Some(&last) = statements.last() else { return };
        // The one parameter: written, or the implicit `it`.
        let param = match f.tree.child(lit, K::ValueParameterList) {
            None => None,
            Some(list) => {
                let mut ps = f.tree.children(list);
                match (ps.next(), ps.next()) {
                    (Some(p), None) => Some(p),
                    _ => return,
                }
            }
        };
        // The cheap syntax first: the last statement is a name, or a `return` of one.
        let last_returns_name = |e: u32| f.tree.k(e) == K::NameRef;
        let tail = if f.tree.k(last) == K::Return { f.tree.children(last).find(|&c| f.tree.k(c) != K::LabelQualifier) } else { Some(last) };
        if !tail.is_some_and(last_returns_name) {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.name == "map" && matches!(&*c.sig.owner, "kotlin.collections" | "kotlin.sequences")) {
            return;
        }
        let Some(recv) = cands[0].recv.clone() else { return };
        if cands.iter().any(|c| c.recv.as_ref() != Some(&recv)) {
            return;
        }
        let mut kinds = [false; 3];
        for (i, target) in ["kotlin.collections.List", "kotlin.collections.Set", "kotlin.sequences.Sequence"].iter().enumerate() {
            match cx.as_super(&recv, target) {
                Ok(Some(_)) => kinds[i] = true,
                Ok(None) => return,
                Err(()) => {}
            }
        }
        let [is_list, is_set, is_sequence] = kinds;
        if !is_list && !is_set && !is_sequence {
            return;
        }
        // `isRedundant`
        if refers_to_param(cx, last, lambda, param) != Some(true) {
            return;
        }
        let returns: Vec<u32> = f.tree.descendants(lambda).filter(|&d| f.tree.k(d) == K::Return && d != last).collect();
        for r in returns {
            let Some(q) = f.tree.child(r, K::LabelQualifier) else { continue };
            let label: Vec<u8> = f.text(q).iter().copied().filter(|&b| b != b'@').collect();
            if !label_means(f, r, &label, lambda) {
                continue;
            }
            if refers_to_param(cx, r, lambda, param) != Some(true) {
                return;
            }
        }
        let message = if statements.len() != 1 {
            "This 'map' call can be replaced with 'onEach' or 'forEach'."
        } else if is_set {
            "This 'map' call can be replaced with 'toList'."
        } else {
            "This 'map' call can be removed."
        };
        if let Some(callee) = f.tree.first_child(n) {
            out.node(f, callee, message);
        }
    }
}
