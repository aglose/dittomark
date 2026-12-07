//! detekt `UseIfEmptyOrIfBlank` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseIfEmptyOrIfBlank.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseIfEmptyOrIfBlank",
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

fn is_array_or_primitive_array(ty: &Ty) -> bool {
    match ty {
        Ty::Class { fq, .. } => &**fq == "kotlin.Array" || (fq.starts_with("kotlin.") && fq.ends_with("Array")),
        _ => false,
    }
}

struct Replacement {
    fn_name: &'static str,
    negative: bool,
}

fn replacement(cx: &mut Sem, call: u32, recv_expr: Option<u32>) -> Option<Replacement> {
    let cands = cx.call_cands(call).ok()?;
    if cands.is_empty() {
        return None;
    }
    // Array / primitive array receivers are excluded for `kotlin.collections.isNotEmpty` etc.
    if let Some(r) = recv_expr {
        let rty = cx.flow_type(r).ty;
        if matches!(rty, Ty::Unknown) || is_array_or_primitive_array(&rty) {
            return None;
        }
    }
    let mut found: Option<(&'static str, bool)> = None;
    for c in &cands {
        if c.sig.kind != SigKind::Fun {
            return None;
        }
        if c.sig.recv.as_ref().is_some_and(is_array_or_primitive_array) {
            return None;
        }
        // detekt checks exact `callableId` against `List`, `Set`, `Map`, `Collection`, `String`,
        // `kotlin.text`, `kotlin.collections`. Note: `MutableList.isEmpty` has `callableId`
        // `MutableCollection`/`MutableList`, which is NOT in `replacements` in detekt!
        if c.sig.member {
            if let Some(r) = recv_expr {
                if let Ty::Class { fq, .. } = cx.flow_type(r).ty {
                    if !matches!(&*fq, "kotlin.collections.List" | "kotlin.collections.Set" | "kotlin.collections.Map" | "kotlin.collections.Collection" | "kotlin.String") {
                        return None;
                    }
                }
            }
        }
        let item = match (c.sig.member, &*c.sig.owner, &*c.sig.name) {
            (false, "kotlin.text", "isBlank") => ("ifBlank", false),
            (false, "kotlin.text", "isEmpty") => ("ifEmpty", false),
            (true, "kotlin.collections.List" | "kotlin.collections.Set" | "kotlin.collections.Map" | "kotlin.collections.Collection" | "kotlin.String", "isEmpty") => ("ifEmpty", false),
            (false, "kotlin.text", "isNotBlank") => ("ifBlank", true),
            (false, "kotlin.text" | "kotlin.collections", "isNotEmpty") => ("ifEmpty", true),
            _ => return None,
        };
        match found {
            None => found = Some(item),
            Some(prev) if prev == item => {}
            Some(_) => return None,
        }
    }
    found.map(|(fn_name, negative)| Replacement { fn_name, negative })
}

fn single_expr(f: &KtFile, branch: u32) -> Option<u32> {
    let inner = f.tree.first_child(branch)?;
    if f.tree.k(inner) == K::Block {
        let mut stmts = f.tree.children(inner);
        match (stmts.next(), stmts.next()) {
            (Some(only), None) => Some(only),
            _ => None,
        }
    } else {
        Some(inner)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Else) {
            return;
        }
        let Some(then_b) = f.tree.child(n, K::Then) else { return };
        let Some(else_b) = f.tree.child(n, K::Else) else { return };
        if f.tree.first_child(else_b).is_some_and(|c| f.tree.k(c) == K::If) {
            return;
        }
        let Some(raw_cond) = f.tree.child(n, K::Condition).and_then(|c| f.tree.first_child(c)) else { return };
        let (cond_expr, is_negated) = if f.tree.k(raw_cond) == K::Prefix {
            if f.op_kind(raw_cond) != T::Excl {
                return;
            }
            let Some(base) = f.tree.last_child(raw_cond) else { return };
            (base, true)
        } else {
            (raw_cond, false)
        };
        let (call, dot_recv) = match f.tree.k(cond_expr) {
            K::Call => (cond_expr, None),
            K::DotQualified | K::SafeQualified => {
                let Some((recv, sel)) = qualified_parts(f, cond_expr) else { return };
                if f.tree.k(sel) != K::Call {
                    return;
                }
                (sel, Some((f.tree.k(cond_expr) == K::DotQualified, recv)))
            }
            _ => return,
        };
        let Some(callee) = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
        let callee_text = f.text_str(callee);
        if !matches!(unquote(callee_text.as_bytes()), b"isBlank" | b"isEmpty" | b"isNotBlank" | b"isNotEmpty") {
            return;
        }
        let Some(repl) = replacement(cx, call, dot_recv.map(|(_, r)| r)) else { return };
        let checked_branch = if is_negated ^ repl.negative { then_b } else { else_b };
        let Some(single) = single_expr(f, checked_branch) else { return };
        match dot_recv {
            Some((true, recv)) => {
                if f.text(single) != f.text(recv) {
                    return;
                }
            }
            _ => {
                if f.tree.k(single) != K::This {
                    return;
                }
            }
        }
        out.node(f, callee, format!("This '{callee_text}' call can be replaced with '{}'", repl.fn_name));
    }
}
