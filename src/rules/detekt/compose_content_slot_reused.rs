//! compose-rules' `ContentSlotReused` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   treatAsLambda / treatAsComposableLambda: (none)
//!
//! A content slot (a `@Composable` lambda parameter returning `Unit`, or one of the file's
//! composable lambda types) invoked twice or more in the composable, not counting invocations
//! where a local declaration of the same name shadows it. The original computes the file's lambda
//! types for each composable; here they are computed once per file.

use super::compose_common::{
    callee_text, cfg_set, is_composable_function, is_composable_ui_emitter_lambda, is_shadowed, type_element, LambdaTypes, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ContentSlotReused",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Content slots should not be reused in different code branches/scopes of a composable function, to preserve the slot internal state.\n\
You can wrap the slot in a remember { movableContentOf { ... }} block to make sure their internal state is preserved correctly.\n\
See https://mrmans0n.github.io/compose-rules/rules/#content-slots-should-not-be-reused-in-branching-code for more information.";

pub struct Rule {
    treat_as_lambda: Vec<String>,
    treat_as_composable_lambda: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { treat_as_lambda: Vec::new(), treat_as_composable_lambda: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.treat_as_lambda = cfg_set(cfg, "treatAsLambda");
        self.treat_as_composable_lambda = cfg_set(cfg, "treatAsComposableLambda");
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let mut types: Option<LambdaTypes> = None;
        for fun in 0..f.tree.len() {
            if !matches!(f.tree.k(fun), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor) || !is_composable_function(f, fun) {
                continue;
            }
            for p in value_params(f, fun) {
                let Some(tr) = declared_type(f, p) else { continue };
                let Some(el) = type_element(f, tr) else { continue };
                // A function type needs no lambda types; the file's are computed at most once.
                let slot = if f.tree.k(el) == K::FunctionType {
                    is_composable_ui_emitter_lambda(f, tr, &LambdaTypes::EMPTY)
                } else {
                    let lt: &LambdaTypes = types.get_or_insert_with(|| LambdaTypes::of(f, &self.treat_as_lambda, &self.treat_as_composable_lambda));
                    is_composable_ui_emitter_lambda(f, tr, lt)
                };
                if !slot {
                    continue;
                }
                let Some(name) = f.name(p).filter(|n| !n.is_empty()) else { continue };
                let nullable = f.tree.k(el) == K::NullableType;
                if usages(f, fun, name, nullable) >= 2 {
                    report_at_name(f, p, out, MSG);
                }
            }
        }
    }
}

/// `findNotShadowedUsagesOf(slot).count()`: `slot?.invoke()` for a nullable slot, `slot()`
/// otherwise, anywhere in the function.
fn usages(f: &KtFile, fun: u32, name: &[u8], nullable: bool) -> usize {
    let tree = f.tree;
    let mut count = 0;
    for n in fun..tree.end[fun as usize] {
        let call = if nullable {
            if tree.k(n) != K::SafeQualified {
                continue;
            }
            let mut kids = tree.children(n);
            let (Some(recv), Some(sel)) = (kids.next(), kids.next()) else { continue };
            if f.text(recv) != name || tree.k(sel) != K::Call || callee_text(f, sel) != Some(b"invoke") {
                continue;
            }
            sel
        } else {
            if tree.k(n) != K::Call || callee_text(f, n) != Some(name) {
                continue;
            }
            n
        };
        if !is_shadowed(f, call, name, fun) {
            count += 1;
        }
    }
    count
}
