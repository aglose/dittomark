//! compose-rules' `ContentEmitterReturningValues` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   contentEmitters / contentEmittersDenylist: (none)
//!
//! The original counts, for every composable of the file with a block body and no receiver, the
//! content it emits (`uiEmitterCount`), then refines the counts until they settle
//! (`refineComposableToEmissionCountMapping`), and reports those left above zero that return a
//! value. Quirks kept: each refining pass *replaces* a count with the number of the body's
//! direct call statements that emit or call a composable of the file (by name, the last one in
//! breadth-first order winning) whose count is above zero, so content emitted only inside an
//! `if` or a loop drops out after the first pass.

use super::compose_composable_annotation_naming::{report_at_name, 
    bfs_key, callee_text, contained, fun_body_block, fun_name, has_block_body, has_receiver_type, is_composable, is_composable_function, is_scope_function,
    lambda_body, lambda_of_argument, returns_value, when_entry_expression, Emitters,
};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ContentEmitterReturningValues",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Composable functions should either emit content into the composition or return a value, but not both.\n\
If a composable should offer additional control surfaces to its caller, those control surfaces or callbacks should be provided as parameters to the composable function by the caller.\n\
See https://mrmans0n.github.io/compose-rules/rules/#do-not-emit-content-and-return-a-result for more information.";

/// The original loops until the counts stop changing, which never happens when they cycle; a
/// cap keeps lintel from hanging where detekt would.
const MAX_PASSES: usize = 10_000;

pub struct Rule {
    emitters: Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { emitters: Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `uiEmitterCount`'s running state.
struct Count {
    total: i64,
    block_started: i64,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.emitters = Emitters::from_config(cfg);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let candidate = |n: u32| {
            matches!(f.tree.k(n), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor)
                && is_composable_function(f, n)
                && has_block_body(f, n)
                && !has_receiver_type(f, n)
        };
        // Only a composable that returns a value can be reported: without one, nothing to count.
        if !(0..f.tree.len()).any(|n| candidate(n) && returns_value(f, n)) {
            return;
        }
        let mut funs: Vec<(u32, u32)> = (0..f.tree.len()).filter(|&n| candidate(n)).map(|n| bfs_key(f, n)).collect();
        funs.sort_unstable();
        let funs: Vec<u32> = funs.into_iter().map(|(_, n)| n).collect();
        let mut counts: Vec<i64> = funs
            .iter()
            .map(|&fun| {
                let mut st = Count { total: 0, block_started: 0 };
                self.count(f, Some(fun), fun, &mut st).max(0)
            })
            .collect();
        for _ in 0..MAX_PASSES {
            let next: Vec<i64> = funs.iter().map(|&fun| self.indirect(f, fun, &funs, &counts)).collect();
            if next == counts {
                break;
            }
            counts = next;
        }
        for (i, &fun) in funs.iter().enumerate() {
            if counts[i] > 0 && returns_value(f, fun) {
                report_at_name(f, fun, out, MSG);
            }
        }
    }
}

impl Rule {
    /// `uiEmitterCount`'s recursive `emitterCount`.
    fn count(&self, f: &KtFile, cur: Option<u32>, origin: u32, st: &mut Count) -> i64 {
        let Some(c) = cur else { return 0 };
        let tree = f.tree;
        match tree.k(c) {
            K::Fun => {
                if c != origin && is_composable(f, c) && tree.ancestor(c, &[K::Fun]).is_some() {
                    0
                } else {
                    self.count(f, fun_body_block(f, c), origin, st)
                }
            }
            // Other `KtDeclarationWithBody`s.
            K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral | K::PropertyAccessor => {
                let body = tree.child(c, K::Block);
                self.count(f, body, origin, st)
            }
            K::Block => {
                st.block_started = st.total;
                let mut sum = 0;
                for s in tree.children(c) {
                    sum += self.count(f, Some(s), origin, st);
                }
                sum
            }
            K::Call => {
                if self.emitters.call_emits_content(f, c) {
                    st.total += 1;
                    1
                } else if callee_text(f, c).map_or(false, is_scope_function) {
                    let body = single_lambda_body(f, c);
                    self.count(f, body, origin, st)
                } else {
                    0
                }
            }
            K::For | K::While | K::DoWhile => {
                let body = contained(f, c, K::Body);
                let emitters = self.count(f, body, origin, st);
                if emitters > 0 {
                    st.total += 1;
                    emitters + 1
                } else {
                    0
                }
            }
            K::SafeQualified => {
                let sel = tree.children(c).nth(1).filter(|&s| tree.k(s) == K::Call && callee_text(f, s).map_or(false, is_scope_function));
                let body = sel.and_then(|s| single_lambda_body(f, s));
                self.count(f, body, origin, st)
            }
            K::Binary => {
                if f.op_kind(c) == T::Elvis {
                    let l = self.count(f, tree.first_child(c), origin, st);
                    let r = self.count(f, tree.last_child(c), origin, st);
                    l.max(r)
                } else {
                    0
                }
            }
            K::If => {
                let a = self.count(f, contained(f, c, K::Then), origin, st);
                let b = self.count(f, contained(f, c, K::Else), origin, st);
                a.max(b)
            }
            K::When => {
                let mut best: Option<i64> = None;
                for e in tree.children(c) {
                    if tree.k(e) == K::WhenEntry {
                        let v = self.count(f, when_entry_expression(f, e), origin, st);
                        best = Some(best.map_or(v, |b| b.max(v)));
                    }
                }
                best.unwrap_or(0)
            }
            K::Return => {
                // An early `return` right after the first emitter of the function cancels it.
                if tree.child(c, K::LabelQualifier).is_none() {
                    let current = st.total - st.block_started;
                    if current == 1 && st.block_started == 0 {
                        -1
                    } else {
                        0
                    }
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    /// `indirectUiEmitterCount`.
    fn indirect(&self, f: &KtFile, fun: u32, funs: &[u32], counts: &[i64]) -> i64 {
        let Some(body) = fun_body_block(f, fun) else { return 0 };
        let mut n = 0;
        for s in f.tree.children(body) {
            if f.tree.k(s) != K::Call {
                continue;
            }
            if self.emitters.call_emits_content(f, s) {
                n += 1;
                continue;
            }
            let Some(name) = callee_text(f, s) else { continue };
            // `mapping.mapKeys { it.key.name }[name]`: the last composable with that name.
            if let Some(i) = funs.iter().rposition(|&g| fun_name(f, g) == Some(name)) {
                if counts[i] > 0 {
                    n += 1;
                }
            }
        }
        n
    }
}

/// `lambdaArguments.singleOrNull()?.getLambdaExpression()?.bodyExpression`.
fn single_lambda_body(f: &KtFile, call: u32) -> Option<u32> {
    let mut args = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument);
    let first = args.next()?;
    if args.next().is_some() {
        return None;
    }
    lambda_of_argument(f, first).and_then(|l| lambda_body(f, l))
}
