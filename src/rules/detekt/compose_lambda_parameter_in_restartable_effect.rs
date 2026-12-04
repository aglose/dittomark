//! compose-rules' `LambdaParameterInRestartableEffect` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   active: true
//!   treatAsLambda: (none)
//!
//! A lambda parameter of a composable that a restartable effect's trailing lambda invokes or
//! passes on, unless some restartable effect of the composable takes it as an argument (a key)
//! or a local declaration shadows it before an effect.

use super::compose_composable_annotation_naming::{
    argument_expression, call_value_arguments, callee_text, cfg_set, contained, is_composable_function, is_lambda, is_shadowed, lambda_body,
    lambda_of_argument, LambdaTypes,
};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LambdaParameterInRestartableEffect",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Lambda parameters in a @Composable that are referenced directly inside of restarting effects can cause issues or unpredictable behavior.\n\
If restarting the effect is ok, you can add the reference to this parameter as a key in that effect, so when the parameter changes, a new effect is created.\n\
However, if the effect is not to be restarted, you will need to use `rememberUpdatedState` on the parameter and use its result in the effect.\n\
See https://mrmans0n.github.io/compose-rules/rules/#be-mindful-of-the-arguments-you-use-inside-of-a-restarting-effect for more information.";

/// `RestartableEffects`.
fn is_restartable_effect(name: &[u8]) -> bool {
    matches!(
        name,
        b"LaunchedEffect"
            | b"produceState"
            | b"DisposableEffect"
            | b"LifecycleEventEffect"
            | b"LifecycleResumeEffect"
            | b"LifecycleStartEffect"
            | b"produceRetainedState"
            | b"KeyedEffect"
    )
}

/// Kinds that are a `KtReferenceExpression` and can be an argument's expression.
fn is_reference(k: K) -> bool {
    matches!(k, K::NameRef | K::Call | K::ArrayAccess | K::CollectionLiteral)
}

pub struct Rule {
    treat_as_lambda: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { treat_as_lambda: Vec::new() };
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
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let mut types: Option<LambdaTypes> = None;
        for fun in 0..f.tree.len() {
            if matches!(f.tree.k(fun), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor) && is_composable_function(f, fun) {
                self.check(f, fun, &mut types, out);
            }
        }
    }
}

impl Rule {
    fn check<'a>(&'a self, f: &KtFile<'a>, fun: u32, types: &mut Option<LambdaTypes<'a>>, out: &mut Sink) {
        let tree = f.tree;
        let end = tree.end[fun as usize];
        let is_effect = |n: u32| tree.k(n) == K::Call && callee_text(f, n).map_or(false, is_restartable_effect);
        if !(fun..end).any(is_effect) {
            return;
        }
        let lt: &LambdaTypes = types.get_or_insert_with(|| LambdaTypes::of(f, &self.treat_as_lambda, &[]));
        // name -> parameter; the last parameter of a name wins (`associateBy`).
        let mut params: Vec<(&[u8], u32)> = Vec::new();
        for p in value_params(f, fun) {
            if !declared_type(f, p).map_or(false, |t| is_lambda(f, t, &lt.lambda)) {
                continue;
            }
            let Some(name) = f.name(p) else { continue };
            params.retain(|(n, _)| *n != name);
            params.push((name, p));
        }
        if params.is_empty() {
            return;
        }
        let known = |s: &[u8]| params.iter().any(|(n, _)| *n == s);
        let mut used: Vec<&[u8]> = Vec::new();
        let add = |s: &'a [u8], used: &mut Vec<&'a [u8]>| {
            if !used.contains(&s) {
                used.push(s);
            }
        };
        for effect in (fun..end).filter(|&n| is_effect(n)) {
            let Some(last) = tree.children(effect).filter(|&c| tree.k(c) == K::LambdaArgument).last() else { continue };
            let Some(body) = lambda_of_argument(f, last).and_then(|l| lambda_body(f, l)) else { continue };
            let effect_name = callee_text(f, effect);
            let disposable = effect_name == Some(b"DisposableEffect");
            let lifecycle = matches!(effect_name, Some(b"LifecycleStartEffect") | Some(b"LifecycleResumeEffect"));
            for c in body..tree.end[body as usize] {
                // Calls, but not `receiver.call()` selectors.
                if tree.k(c) != K::Call || tree.parent_of(c).map_or(false, |p| tree.k(p) == K::DotQualified && tree.last_child(p) == Some(c)) {
                    continue;
                }
                // Invoked: `myLambda()`.
                if let Some(name) = callee_text(f, c) {
                    let skipped = (disposable && name == b"onDispose") || (lifecycle && matches!(name, b"onStopOrDispose" | b"onPauseOrDispose"));
                    if !skipped && known(name) {
                        add(name, &mut used);
                    }
                }
                // Passed on: `something(myLambda)`, `something(if (x) myLambda else other)`.
                for arg in call_value_arguments(f, c) {
                    let Some(e) = argument_expression(f, arg) else { continue };
                    if is_reference(tree.k(e)) {
                        if known(f.text(e)) {
                            add(f.text(e), &mut used);
                        }
                    } else if tree.k(e) == K::If {
                        let then = contained(f, e, K::Then).map(|t| f.text(t));
                        let els = contained(f, e, K::Else).map(|t| f.text(t));
                        if let Some(t) = then.filter(|t| known(t)) {
                            add(t, &mut used);
                        } else if let Some(t) = els.filter(|t| known(t)) {
                            add(t, &mut used);
                        }
                    }
                }
            }
        }
        for name in used {
            // Used as a key of any of the effects.
            let keyed = (fun..end).filter(|&n| is_effect(n)).any(|effect| {
                call_value_arguments(f, effect).any(|arg| argument_expression(f, arg).map_or(false, |e| is_reference(tree.k(e)) && f.text(e) == name))
            });
            if keyed {
                continue;
            }
            let shadowed = (fun..end).filter(|&n| is_effect(n)).any(|effect| is_shadowed(f, effect, name, fun));
            if shadowed {
                continue;
            }
            if let Some(&(_, p)) = params.iter().find(|(n, _)| *n == name) {
                out.name(f, p, MSG);
            }
        }
    }
}
