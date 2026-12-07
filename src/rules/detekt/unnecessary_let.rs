//! detekt `UnnecessaryLet` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UnnecessaryLet.kt
//! Default options: {}

use crate::rules::detekt::unnecessary_apply::used_as_expression;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryLet",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

fn in_call_chains(f: &KtFile, call: u32) -> bool {
    let Some(p) = f.tree.parent_of(call).filter(|&p| is_qualified(f, p)) else { return false };
    f.tree.parent_of(p).is_some_and(|gp| is_qualified(f, gp)) || f.tree.first_child(p).is_some_and(|r| is_qualified(f, r))
}

fn root_expression(f: &KtFile, mut e: u32) -> u32 {
    while is_qualified(f, e) {
        match f.tree.first_child(e) {
            Some(r) => e = r,
            None => break,
        }
    }
    e
}

fn can_be_replaced_with_call(f: &KtFile, lambda: u32) -> bool {
    let Some(lit) = f.tree.first_child(lambda) else { return false };
    let Some(body) = f.tree.child(lit, K::Block) else { return false };
    let mut stmts = f.tree.children(body);
    let (Some(stmt), None) = (stmts.next(), stmts.next()) else { return false };
    if !is_qualified(f, stmt) {
        return false;
    }
    let root = root_expression(f, stmt);
    let root_text = unquote(f.text(root));
    match f.tree.child(lit, K::ValueParameterList) {
        None => root_text == b"it",
        Some(list) => {
            let params: Vec<u32> = f.tree.children(list).collect();
            let [param] = params[..] else { return false };
            if f.name(param).map(unquote) == Some(root_text) {
                return true;
            }
            if let Some(destr) = f.tree.child(param, K::DestructuringDeclaration) {
                return f.tree.children(destr).filter(|&c| f.tree.k(c) == K::DestructuringEntry).any(|e| f.name(e).map(unquote) == Some(root_text));
            }
            false
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    It(u32),
    Var(u32),
}

/// Counts references to the lambda parameter(s) and, if the outer qualified receiver is a
/// variable, references to that variable too. Returns `None` if an ambiguous/unresolvable
/// identifier with a matching name is encountered.
fn count_lambda_parameter_refs(cx: &mut Sem, lambda: u32) -> Option<usize> {
    let f = cx.f;
    let lit = f.tree.first_child(lambda)?;
    let body = f.tree.child(lit, K::Block)?;
    let mut targets: Vec<(Target, Vec<u8>)> = Vec::new();
    match f.tree.child(lit, K::ValueParameterList) {
        None => targets.push((Target::It(lambda), b"it".to_vec())),
        Some(list) => {
            let params: Vec<u32> = f.tree.children(list).collect();
            if let [param] = params[..] {
                if let Some(destr) = f.tree.child(param, K::DestructuringDeclaration) {
                    for e in f.tree.children(destr).filter(|&c| f.tree.k(c) == K::DestructuringEntry) {
                        if let Some(nm) = f.name(e) {
                            targets.push((Target::Var(e), unquote(nm).to_vec()));
                        }
                    }
                } else if let Some(nm) = f.name(param) {
                    targets.push((Target::Var(param), unquote(nm).to_vec()));
                }
            }
        }
    }
    if let Some(q) = f.tree.ancestor(lambda, &[K::DotQualified, K::SafeQualified]) {
        if let Some(recv) = f.tree.first_child(q) {
            if f.tree.k(recv) == K::NameRef {
                let rname = unquote(f.text(recv));
                match cx.resolve_value(recv, rname) {
                    Val::Local(Local::Var(v)) => targets.push((Target::Var(v), rname.to_vec())),
                    Val::Local(Local::CtorParam(p)) => targets.push((Target::Var(p), rname.to_vec())),
                    Val::Unknown(_) => return None,
                    _ => {}
                }
            }
        }
    }
    let mut count = 0usize;
    for d in f.tree.descendants(body) {
        if f.tree.k(d) != K::NameRef {
            continue;
        }
        if let Some(p) = f.tree.parent_of(d) {
            if matches!(f.tree.k(p), K::UserType | K::ValueArgumentName) {
                continue;
            }
            if is_qualified(f, p) && f.tree.first_child(p) != Some(d) {
                continue;
            }
            if f.tree.k(p) == K::Call && f.tree.first_child(p) == Some(d) {
                continue;
            }
        }
        let name = unquote(f.text(d));
        if !targets.iter().any(|(_, nm)| nm.as_slice() == name) {
            continue;
        }
        match cx.resolve_value(d, name) {
            Val::Local(Local::It(l)) => {
                if targets.iter().any(|(t, _)| *t == Target::It(l)) {
                    count += 1;
                }
            }
            Val::Local(Local::Var(v)) | Val::Local(Local::CtorParam(v)) => {
                if targets.iter().any(|(t, _)| *t == Target::Var(v)) {
                    count += 1;
                }
            }
            Val::Unknown(_) => return None,
            _ => {}
        }
    }
    Some(count)
}

/// Three-valued `receiverIsUsed`: `Some(false)` when unused, `Some(true)` when used, `None` when unknown.
fn receiver_is_used(cx: &mut Sem, call: u32) -> Option<bool> {
    let f = cx.f;
    let Some(q) = f.tree.parent_of(call).filter(|&p| is_qualified(f, p)) else {
        return Some(true);
    };
    let Some(gp) = f.tree.parent_of(q) else {
        return Some(true);
    };
    if f.tree.k(gp) != K::Block {
        return Some(true);
    }
    used_as_expression(cx, q, 0)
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
        if callee_name(f, n).map(unquote) != Some(b"let") {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin" && &*c.sig.name == "let") {
            return;
        }
        let lambda = f
            .tree
            .children(n)
            .find(|&c| f.tree.k(c) == K::LambdaArgument)
            .and_then(|la| f.tree.first_child(la))
            .filter(|&l| f.tree.k(l) == K::Lambda);
        let let_count = match lambda {
            Some(l) => match count_lambda_parameter_refs(cx, l) {
                Some(c) => c,
                None => return,
            },
            None => 0,
        };
        if let_count > 1 {
            return;
        }
        let is_safe = f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::SafeQualified);
        if is_safe {
            let Some(l) = lambda else { return };
            if let_count == 0 && receiver_is_used(cx, n) == Some(false) {
                out.node(f, n, "let expression can be replaced with a simple if");
            } else if let_count == 1 && can_be_replaced_with_call(f, l) {
                out.node(f, n, "let expression can be omitted");
            }
        } else if let_count == 0 || lambda.is_some_and(|l| can_be_replaced_with_call(f, l)) || !in_call_chains(f, n) {
            out.node(f, n, "let expression can be omitted");
        }
    }
}
