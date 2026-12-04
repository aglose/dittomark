//! compose-rules' `MultipleEmitters` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MultipleEmitters",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    emitters: cx::Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { emitters: cx::Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "Composable functions should only be emitting content into the composition from one source at their top level.\nSee https://mrmans0n.github.io/compose-rules/rules/#do-not-emit-multiple-pieces-of-content for more information.";

const SCOPE_FUNCTIONS: &[&[u8]] = &[b"with", b"apply", b"run", b"also", b"let"];

/// The state `uiEmitterCount` threads through its recursion.
struct Counter<'r> {
    emitters: &'r cx::Emitters,
    origin: u32,
    total: i64,
    block_started_at: i64,
}

impl Counter<'_> {
    /// The single trailing lambda's body of a call (`lambdaArguments.singleOrNull()…bodyExpression`).
    fn single_lambda_body(f: &KtFile, call: u32) -> Option<u32> {
        let mut lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument);
        let only = lambdas.next()?;
        if lambdas.next().is_some() {
            return None;
        }
        // `getLambdaExpression()`: the lambda, through annotations and labels.
        let mut e = f.tree.first_child(only)?;
        while matches!(f.tree.k(e), K::Annotated | K::Labeled) {
            e = f.tree.last_child(e)?;
        }
        if f.tree.k(e) != K::Lambda {
            return None;
        }
        let lit = f.tree.child(e, K::FunctionLiteral)?;
        f.tree.child(lit, K::Block)
    }

    fn count(&mut self, f: &KtFile, cur: Option<u32>) -> i64 {
        let Some(cur) = cur else { return 0 };
        let tree = f.tree;
        match tree.k(cur) {
            K::Fun => {
                if cur != self.origin && cx::is_composable(f, cur) && cx::is_nested(f, cur) {
                    0
                } else {
                    self.count(f, body_block(f, cur))
                }
            }
            // Other `KtDeclarationWithBody`s.
            K::PropertyAccessor | K::SecondaryConstructor | K::FunctionLiteral => self.count(f, body_block(f, cur)),
            K::Block => {
                self.block_started_at = self.total;
                let mut sum = 0;
                for st in tree.children(cur) {
                    sum += self.count(f, Some(st));
                }
                sum
            }
            K::Call => {
                if self.emitters.call_emits(f, cur) {
                    self.total += 1;
                    1
                } else if SCOPE_FUNCTIONS.contains(&cx::callee_text(f, cur)) {
                    let body = Self::single_lambda_body(f, cur);
                    self.count(f, body)
                } else {
                    0
                }
            }
            K::For | K::While | K::DoWhile => {
                let body = tree.child(cur, K::Body).and_then(|b| tree.first_child(b));
                let n = self.count(f, body);
                if n > 0 {
                    self.total += 1;
                    n + 1
                } else {
                    0
                }
            }
            K::SafeQualified => {
                let body = cx::selector(f, cur)
                    .filter(|&s| tree.k(s) == K::Call && SCOPE_FUNCTIONS.contains(&cx::callee_text(f, s)))
                    .and_then(|s| Self::single_lambda_body(f, s));
                self.count(f, body)
            }
            K::Binary => {
                if f.op_kind(cur) == T::Elvis {
                    let mut kids = tree.children(cur).filter(|&c| tree.k(c) != K::OperationRef);
                    let (l, r) = (kids.next(), kids.next());
                    let left = self.count(f, l);
                    let right = self.count(f, r);
                    left.max(right)
                } else {
                    0
                }
            }
            K::If => {
                let then = tree.child(cur, K::Then).and_then(|c| tree.first_child(c));
                let els = tree.child(cur, K::Else).and_then(|c| tree.first_child(c));
                let a = self.count(f, then);
                let b = self.count(f, els);
                a.max(b)
            }
            K::When => {
                let mut best: Option<i64> = None;
                for entry in tree.children(cur).filter(|&e| tree.k(e) == K::WhenEntry) {
                    let body = Self::when_entry_expression(f, entry);
                    let v = self.count(f, body);
                    best = Some(best.map_or(v, |b| b.max(v)));
                }
                best.unwrap_or(0)
            }
            K::Return => {
                // An unlabeled return right after a block's only emitter, in a block that started
                // with nothing emitted, cancels that emitter (an early return).
                if tree.child(cur, K::LabelQualifier).is_none() {
                    let in_block = self.total - self.block_started_at;
                    if in_block == 1 && self.block_started_at == 0 {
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

    /// `KtWhenEntry.expression`: the entry's body, the expression after `->`.
    fn when_entry_expression(f: &KtFile, entry: u32) -> Option<u32> {
        let arrow = f.own_token(entry, T::Arrow)?;
        f.tree.children(entry).find(|&c| f.tree.tok_start[c as usize] > arrow && is_expression(f.tree.k(c)))
    }
}

impl Rule {
    /// `uiEmitterCount`, never below zero.
    fn emitter_count(&self, f: &KtFile, fun: u32) -> i64 {
        let mut c = Counter { emitters: &self.emitters, origin: fun, total: 0, block_started_at: 0 };
        c.count(f, Some(fun)).max(0)
    }

    /// `indirectUiEmitterCount`: the body's own call statements that emit, or that call a
    /// composable of this file (by name; the last of a name wins) known to emit.
    fn indirect_count(&self, f: &KtFile, fun: u32, mapping: &[(u32, i64)]) -> i64 {
        let Some(body) = body_block(f, fun) else { return 0 };
        let mut n = 0;
        for st in f.tree.children(body) {
            if f.tree.k(st) != K::Call {
                continue;
            }
            if self.emitters.call_emits(f, st) {
                n += 1;
                continue;
            }
            let name = cx::callee_text(f, st);
            if let Some(&(_, v)) = mapping.iter().rev().find(|(g, _)| f.name(*g) == Some(name)) {
                if v > 0 {
                    n += 1;
                }
            }
        }
        n
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.emitters = cx::Emitters::from_cfg(cfg);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        if !(0..tree.len()).any(|n| tree.k(n) == K::Fun && cx::is_composable(f, n)) {
            return;
        }
        // The file's named functions in breadth-first order (`findAllChildrenByClass`): the
        // order decides which of two composables with one name the refinement passes use.
        let mut composables: Vec<u32> = Vec::new();
        let mut level: Vec<u32> = vec![0];
        let mut next: Vec<u32> = Vec::new();
        while !level.is_empty() {
            for &n in &level {
                for c in tree.children(n) {
                    if tree.k(c) == K::Fun
                        && cx::is_composable(f, c)
                        // `hasBlockBody()`: no `=` (a function without a body counts too).
                        && f.own_token(c, T::Eq).is_none()
                        && !cx::has_any_context_arguments(f, c)
                        && receiver_type(f, c).is_none()
                    {
                        composables.push(c);
                    }
                    if tree.first_child(c).is_some() {
                        next.push(c);
                    }
                }
            }
            std::mem::swap(&mut level, &mut next);
            next.clear();
        }
        if composables.is_empty() {
            return;
        }
        let mut mapping: Vec<(u32, i64)> = composables.iter().map(|&c| (c, self.emitter_count(f, c))).collect();
        let direct: Vec<u32> = mapping.iter().filter(|(_, v)| *v > 1).map(|(c, _)| *c).collect();
        for &c in &direct {
            out.name(f, c, MSG);
        }
        // Refine until nothing changes (bounded: the original would loop forever on a cycle
        // that never settles).
        for _ in 0..10_000 {
            let updated: Vec<(u32, i64)> = mapping.iter().map(|&(c, _)| (c, self.indirect_count(f, c, &mapping))).collect();
            if updated == mapping {
                break;
            }
            mapping = updated;
        }
        for &(c, v) in &mapping {
            if v > 1 && !direct.contains(&c) {
                out.name(f, c, MSG);
            }
        }
    }
}
