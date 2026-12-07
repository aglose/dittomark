//! detekt `CoroutineLaunchedInTestWithoutRunTest` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/CoroutineLaunchedInTestWithoutRunTest.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::stub::DeclId;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CoroutineLaunchedInTestWithoutRunTest",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const COROUTINE_SCOPE: &str = "kotlinx.coroutines.CoroutineScope";
const FLOW: &str = "kotlinx.coroutines.flow.Flow";
const MESSAGE: &str = "Launching coroutines in tests without a `runTest` block.";

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn runs_in_run_test_block(cx: &mut Sem, fun: u32) -> bool {
    let f = cx.f;
    let Some(body) = body_expression(f, fun) else { return false };
    let call = match f.tree.k(body) {
        K::Call => body,
        K::DotQualified | K::SafeQualified => match f.tree.last_child(body).filter(|&c| f.tree.k(c) == K::Call) {
            Some(c) => c,
            None => return false,
        },
        _ => return false,
    };
    let Ok(cands) = cx.call_cands(call) else {
        // Conservatively treat unresolved `runTest(...)` expression bodies as running in `runTest`.
        return callee_name(f, call).map(unquote) == Some(b"runTest");
    };
    !cands.is_empty()
        && cands
            .iter()
            .all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlinx.coroutines.test" && &*c.sig.name == "runTest")
}

fn is_subtype(cx: &mut Sem, ty: &Ty, fq: &str) -> bool {
    matches!(ty, Ty::Class { .. }) && matches!(cx.as_super(&ty::with_null(ty.clone(), Null::NotNull), fq), Ok(Some(_)))
}

fn is_launching_coroutine(cx: &mut Sem, fun: u32) -> bool {
    let f = cx.f;
    for d in f.tree.descendants(fun) {
        if f.tree.k(d) != K::DotQualified {
            continue;
        }
        let Some((recv, sel)) = qualified_parts(f, d) else { continue };
        let callee = match f.tree.k(sel) {
            K::Call => callee_name(f, sel),
            K::NameRef => Some(f.text(sel)),
            _ => None,
        };
        let Some(callee) = callee.map(unquote) else { continue };
        let is_launch_async = matches!(callee, b"launch" | b"async");
        let is_launch_in = callee == b"launchIn";
        if !is_launch_async && !is_launch_in {
            continue;
        }
        let recv_ty = cx.flow_type(recv).ty;
        if is_launch_async && is_subtype(cx, &recv_ty, COROUTINE_SCOPE) {
            return true;
        }
        if is_launch_in && is_subtype(cx, &recv_ty, FLOW) {
            return true;
        }
    }
    false
}

fn child_named_functions_in_file(cx: &mut Sem, fun: u32) -> Vec<(DeclId, u32)> {
    let f = cx.f;
    let file_id = cx.fs.file;
    let fsd = &cx.w.files[file_id as usize];
    let mut out = Vec::new();
    for d in f.tree.descendants(fun) {
        if !matches!(f.tree.k(d), K::Call | K::DotQualified) {
            continue;
        }
        let Ok(cands) = cx.call_cands(d) else { continue };
        if cands.len() != 1 {
            continue;
        }
        let Some(id) = cands[0].sig.decl else { continue };
        if id.0 == file_id {
            let node = fsd.decls[id.1 as usize].node;
            if node < f.tree.len() && f.tree.k(node) == K::Fun && f.name(node).is_some() {
                out.push((id, node));
            }
        }
    }
    out
}

fn check_and_traverse(
    cx: &mut Sem,
    fun: u32,
    fun_id: Option<DeclId>,
    visited: &mut HashSet<u32>,
    ancestors: &mut Vec<u32>,
    cache: &mut HashMap<u32, bool>,
) {
    if !cache.contains_key(&fun) {
        let launching = is_launching_coroutine(cx, fun);
        cache.insert(fun, launching);
        if launching {
            for &anc in ancestors.iter() {
                cache.insert(anc, true);
            }
        }
    }
    let children = child_named_functions_in_file(cx, fun);
    let _ = fun_id;
    for (cid, cnode) in children {
        visited.insert(cnode);
        if !cache.contains_key(&cnode) {
            ancestors.push(cnode);
            check_and_traverse(cx, cnode, Some(cid), visited, ancestors, cache);
            ancestors.pop();
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        let mut cache: HashMap<u32, bool> = HashMap::new();
        for n in 0..f.tree.len() as u32 {
            if f.tree.k(n) != K::Fun || f.name(n).is_none() || body_expression(f, n).is_none() {
                continue;
            }
            if !f.has_annotation(n, &[b"Test"]) {
                continue;
            }
            if runs_in_run_test_block(cx, n) {
                continue;
            }
            let mut visited: HashSet<u32> = HashSet::new();
            visited.insert(n);
            let mut ancestors = vec![n];
            check_and_traverse(cx, n, None, &mut visited, &mut ancestors, &mut cache);
            if visited.iter().any(|fn_node| cache.get(fn_node).copied() == Some(true)) {
                out.at(n, psi_start(f, n), MESSAGE);
            }
        }
    }
}
