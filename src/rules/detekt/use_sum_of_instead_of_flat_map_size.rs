//! detekt `UseSumOfInsteadOfFlatMapSize` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseSumOfInsteadOfFlatMapSize.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseSumOfInsteadOfFlatMapSize",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

fn is_collections_call(cx: &mut Sem, call: u32, names: &[&str]) -> bool {
    let Ok(cands) = cx.call_cands(call) else { return false };
    !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin.collections" && names.contains(&&*c.sig.name))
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
        let Some(callee) = f.tree.first_child(n) else { return };
        let callee_text = f.text_str(callee);
        if !matches!(callee_text, "flatMap" | "flatten") {
            return;
        }
        if !is_collections_call(cx, n, &["flatMap", "flatten"]) {
            return;
        }
        let q = f.tree.parent_of(n).filter(|&p| is_qualified(f, p) && f.tree.last_child(p) == Some(n)).unwrap_or(n);
        let Some(outer_q) = f.tree.parent_of(q).filter(|&p| is_qualified(f, p) && f.tree.first_child(p) == Some(q)) else { return };
        let Some(selector) = f.tree.last_child(outer_q) else { return };
        let sel_name = match f.tree.k(selector) {
            K::NameRef if f.text(selector) == b"size" => {
                let ty = cx.flow_type(q).ty;
                if !matches!(ty, Ty::Class { .. }) || !matches!(cx.as_super(&ty::with_null(ty, Null::NotNull), "kotlin.collections.List"), Ok(Some(_))) {
                    return;
                }
                "size"
            }
            K::Call => {
                if !is_collections_call(cx, selector, &["count"]) {
                    return;
                }
                let Some(sc) = f.tree.first_child(selector) else { return };
                f.text_str(sc)
            }
            _ => return,
        };
        out.node(f, n, format!("Use 'sumOf' instead of '{callee_text}' and '{sel_name}'"));
    }
}
