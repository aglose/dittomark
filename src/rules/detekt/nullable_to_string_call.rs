//! detekt `NullableToStringCall` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/NullableToStringCall.kt
//! Default options: {}
//!
//! A rule of the second pass. Visits `NameRef`s:
//! - a call `x.toString()` (not `?.`) or `toString()` resolving to `kotlin.toString` (`Any?.toString()`,
//!   i.e. on a nullable receiver, not a platform type);
//! - a string template entry `$x`, `${x}`, `${a.b}`, `${foo()}` whose expression has a nullable
//!   type (or is a safe-qualified expression without `UNNECESSARY_SAFE_CALL`, not a platform type).

use crate::rules::prelude::*;
use crate::sem::flow::{compiler_suppressed, Nn};
use crate::sem::name_b;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NullableToStringCall",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn expr_is_nullable(cx: &mut Sem, expr: u32) -> bool {
    let f = cx.f;
    if f.tree.k(expr) == K::SafeQualified {
        let Some(recv) = f.tree.first_child(expr) else { return false };
        return match cx.flow_type(recv).nn {
            Nn::Nullable | Nn::Platform => true,
            Nn::NotNull => false,
            Nn::Unknown => false,
        };
    }
    cx.flow_type(expr).nn == Nn::Nullable
}

fn is_kotlin_to_string_call(cx: &mut Sem, call: u32, qual: Option<u32>) -> bool {
    let f = cx.f;
    if let Some(q) = qual {
        let Some(recv) = f.tree.first_child(q) else { return false };
        if cx.flow_type(recv).nn != Nn::Nullable {
            return false;
        }
    }
    let Ok(cands) = cx.call_cands(call) else { return false };
    let mut has_kotlin_to_string = false;
    for c in &cands {
        if c.sig.kind != SigKind::Fun {
            return false;
        }
        if !c.sig.member && &*c.sig.owner == "kotlin" && &*c.sig.name == "toString" {
            has_kotlin_to_string = true;
            if qual.is_none() {
                let recv_nullable = matches!(
                    c.recv,
                    Some(Ty::Class { null: Null::Nullable, .. } | Ty::Param { null: Null::Nullable, .. })
                );
                if !recv_nullable {
                    return false;
                }
            }
        } else if !(c.sig.member && c.sig.recv.is_none()) {
            // Another extension `toString()` (or top-level function) could win over `kotlin.toString`.
            return false;
        }
    }
    has_kotlin_to_string
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let call_expr = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::Call && f.tree.first_child(p) == Some(n));
        let sel_or_self = call_expr.unwrap_or(n);
        let qual_expr = f
            .tree
            .parent_of(sel_or_self)
            .filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.children(p).nth(1) == Some(sel_or_self));
        let outer = qual_expr.or(call_expr).unwrap_or(n);
        let template_entry = f
            .tree
            .parent_of(outer)
            .filter(|&p| matches!(f.tree.k(p), K::ShortTemplateEntry | K::LongTemplateEntry));

        let is_to_string_candidate = call_expr.is_some()
            && name_b(f.text(n)) == b"toString"
            && !qual_expr.is_some_and(|q| f.tree.k(q) == K::SafeQualified);

        if !is_to_string_candidate && template_entry.is_none() {
            return;
        }

        if is_to_string_candidate {
            if let Some(call) = call_expr {
                if is_kotlin_to_string_call(cx, call, qual_expr) {
                    let target = qual_expr.unwrap_or(call);
                    out.node(f, target, format!("This call '{}' may return the string \"null\".", f.text_str(target)));
                    return;
                }
            }
        }

        if let Some(entry) = template_entry {
            let Some(expr) = f.tree.first_child(entry) else { return };
            if f.tree.k(expr) == K::SafeQualified && compiler_suppressed(f, expr, "UNNECESSARY_SAFE_CALL") {
                return;
            }
            if expr_is_nullable(cx, expr) {
                out.node(f, entry, format!("This call '{}' may return the string \"null\".", f.text_str(entry)));
            }
        }
    }
}
