//! detekt `UnnecessaryChainedSafeCall` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryChainedSafeCall.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryChainedSafeCall",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Postfix, K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(n) {
            K::Postfix => {
                if f.op_kind(n) != T::ExclExcl {
                    return;
                }
                let Some(base) = f.tree.first_child(n) else { return };
                if f.tree.k(base) == K::SafeQualified {
                    out.node(
                        f,
                        n,
                        "`!!` evaluates the result of the entire safe call chain. Assert non-nullability on the specific nullable values before chaining further calls.",
                    );
                }
            }
            K::Call => {
                let Some(arg) = value_args(f, n).next() else { return };
                let Some(expr) = arg_expression(f, arg) else { return };
                if f.tree.k(expr) != K::SafeQualified {
                    return;
                }
                let Ok(cands) = cx.call_cands(n) else { return };
                if cands.is_empty()
                    || !cands.iter().all(|c| {
                        c.sig.kind == SigKind::Fun && !c.sig.member && c.sig.recv.is_none() && &*c.sig.owner == "kotlin" && matches!(&*c.sig.name, "requireNotNull" | "checkNotNull")
                    })
                {
                    return;
                }
                let Some(callee) = f.tree.first_child(n) else { return };
                let callee_text = f.text_str(callee);
                out.node(
                    f,
                    n,
                    format!("`{callee_text}` evaluates the result of the entire safe call chain. Assert non-nullability on the specific nullable values before chaining further calls."),
                );
            }
            _ => {}
        }
    }
}
