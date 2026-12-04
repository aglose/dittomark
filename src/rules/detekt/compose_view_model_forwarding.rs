//! compose-rules' `ViewModelForwarding` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Options the rule reads all the same (ComposeKtConfig): `allowedStateHolderNames`,
//! `allowedForwarding`, `allowedForwardingOfTypes` (regex lists, or one string split at `,` and `;`).

use super::compose_common::{callee_text, cfg_set, defined_in_interface, is_composable, no_line_terminator, unquote};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ViewModelForwarding",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const AVOID_VIEW_MODEL_FORWARDING: &str = "Forwarding a ViewModel/Presenter through multiple @Composable functions should be avoided. Consider using state hoisting.\n\
See https://mrmans0n.github.io/compose-rules/rules/#hoist-all-the-things for more information.";

const KOTLIN_SCOPE_FUNCTIONS: &[&[u8]] = &[b"with", b"apply", b"run", b"also", b"let"];
const KOTLIN_IT_OBJECT_SCOPE_FUNCTIONS: &[&[u8]] = &[b"let", b"also"];

/// compose-rules' `isRestartableEffect` names.
const RESTARTABLE_EFFECTS: &[&[u8]] = &[
    b"LaunchedEffect",
    b"produceState",
    b"DisposableEffect",
    b"LifecycleEventEffect",
    b"LifecycleResumeEffect",
    b"LifecycleStartEffect",
    b"produceRetainedState",
    b"KeyedEffect",
];

/// `(a|b|…)` of a set of patterns, as `joinToRegex` builds it.
fn join_to_regex(patterns: &[String]) -> Option<Regex> {
    if patterns.is_empty() {
        return None;
    }
    // A pattern the engine cannot read makes the original throw; here it matches nothing.
    Regex::new(&format!("({})", patterns.join("|"))).ok()
}

fn regex_matches(re: &Option<Regex>, text: &[u8]) -> bool {
    match (re, std::str::from_utf8(text)) {
        (Some(re), Ok(s)) => re.matches(s),
        _ => false,
    }
}

/// The scope a call is evaluated in by the original's `scanCallExpressions`: a call that is a
/// statement directly in the body of a trailing lambda of a scope function (`with`, `apply`,
/// `run`, `also`, `let`, by its callee's name) is scanned with that scope function's
/// `scopedParameter` and `usesItObjectRef`; every other call with none. (The original reaches
/// such a call through the scope function first, and marks it processed, so the plain scan
/// never sees it again.)
fn scope_of<'a>(f: &KtFile<'a>, call: u32) -> (Option<&'a [u8]>, bool) {
    let tree = f.tree;
    let up = |n: u32, k: K| tree.parent_of(n).filter(|&p| tree.k(p) == k);
    let Some(lambda) = up(call, K::Block).and_then(|b| up(b, K::FunctionLiteral)).and_then(|fl| up(fl, K::Lambda)) else {
        return (None, false);
    };
    // `KtLambdaArgument.getLambdaExpression()` sees through labels and annotations.
    let mut arg = tree.parent_of(lambda);
    while let Some(a) = arg.filter(|&a| matches!(tree.k(a), K::Labeled | K::Annotated)) {
        arg = tree.parent_of(a);
    }
    let Some(scope) = arg.filter(|&a| tree.k(a) == K::LambdaArgument).and_then(|a| tree.parent_of(a)) else {
        return (None, false);
    };
    if tree.k(scope) != K::Call {
        return (None, false);
    }
    let Some(name) = tree.first_child(scope).filter(|&c| tree.k(c) == K::NameRef).map(|c| unquote(f.text(c))) else {
        return (None, false);
    };
    if !KOTLIN_SCOPE_FUNCTIONS.contains(&name) {
        return (None, false);
    }
    let uses_it = KOTLIN_IT_OBJECT_SCOPE_FUNCTIONS.contains(&name);
    let scoped = if name == b"with" {
        // `valueArguments.firstOrNull()?.getArgumentExpression()?.text`, trailing lambdas included.
        let first = tree.children(scope).find_map(|c| match tree.k(c) {
            K::ValueArgumentList => tree.children(c).find(|&a| tree.k(a) == K::ValueArgument).and_then(|a| arg_expression(f, a)),
            K::LambdaArgument => tree.first_child(c),
            _ => None,
        });
        first.map(|e| f.text(e))
    } else {
        // `(parent as? KtDotQualifiedExpression)?.receiverExpression?.text`.
        tree.parent_of(scope).filter(|&p| tree.k(p) == K::DotQualified).and_then(|p| tree.first_child(p)).map(|r| f.text(r))
    };
    (scoped, uses_it)
}

pub struct Rule {
    /// The whole state holder alternation, when names are configured.
    state_holder_names: Option<Regex>,
    allowed_forwarding: Option<Regex>,
    allowed_forwarding_of_types: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { state_holder_names: None, allowed_forwarding: None, allowed_forwarding_of_types: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// The type's text matches `(…allowedStateHolderNames…|.*ViewModel|.*Presenter)` and not
    /// `allowedForwardingOfTypes`.
    fn is_state_holder_type(&self, text: &[u8]) -> bool {
        let holder = match &self.state_holder_names {
            Some(_) => regex_matches(&self.state_holder_names, text),
            None => (text.ends_with(b"ViewModel") || text.ends_with(b"Presenter")) && no_line_terminator(text),
        };
        holder && !regex_matches(&self.allowed_forwarding_of_types, text)
    }

    /// How many value arguments of `call` forward a state holder parameter of `fun`.
    fn forwarded(&self, f: &KtFile, fun: u32, call: u32, scoped: Option<&[u8]>, uses_it: bool) -> usize {
        let tree = f.tree;
        // `function.valueParameterList?.parameters`: none, nothing to do.
        let is_holder = |name: &[u8]| {
            value_params(f, fun).any(|p| {
                f.name(p) == Some(name) && tree.child(p, K::TypeReference).map_or(false, |t| self.is_state_holder_type(f.text(t)))
            })
        };
        let mut count = 0;
        for c in tree.children(call) {
            let expr = match tree.k(c) {
                K::ValueArgumentList => {
                    for a in tree.children(c).filter(|&a| tree.k(a) == K::ValueArgument) {
                        if let Some(e) = arg_expression(f, a) {
                            if self.forwards(f, e, scoped, uses_it, &is_holder) {
                                count += 1;
                            }
                        }
                    }
                    continue;
                }
                K::LambdaArgument => tree.first_child(c),
                _ => None,
            };
            if let Some(e) = expr {
                if self.forwards(f, e, scoped, uses_it, &is_holder) {
                    count += 1;
                }
            }
        }
        count
    }

    /// An argument that is a reference (or `this`) whose text is a state holder parameter's name,
    /// or `it` / `this` inside a scope function whose scoped value's text is one. The texts are
    /// compared as written: a backticked argument never matches (parameter names are unquoted).
    fn forwards(&self, f: &KtFile, e: u32, scoped: Option<&[u8]>, uses_it: bool, is_holder: &dyn Fn(&[u8]) -> bool) -> bool {
        if !matches!(f.tree.k(e), K::NameRef | K::This) {
            return false;
        }
        let text = f.text(e);
        if is_holder(text) {
            return true;
        }
        let scoped_holder = || scoped.map_or(false, |s| is_holder(s));
        (uses_it && text == b"it" && scoped_holder()) || (!uses_it && text == b"this" && scoped_holder())
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // The original joins the configured names and its defaults (a set: a default already
        // configured keeps its configured place) into one alternation, and the whole of it has
        // to go through the engine: an inline flag such as `(?i)` in a configured name lasts to
        // the end of the group, so it applies to the defaults after it too. Without configured
        // names the defaults alone are tested by hand.
        let mut names = Vec::new();
        for n in cfg_set(cfg, "allowedStateHolderNames").into_iter().chain([".*ViewModel".to_string(), ".*Presenter".to_string()]) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        self.state_holder_names = if names.len() > 2 { join_to_regex(&names) } else { None };
        self.allowed_forwarding = join_to_regex(&cfg_set(cfg, "allowedForwarding"));
        self.allowed_forwarding_of_types = join_to_regex(&cfg_set(cfg, "allowedForwardingOfTypes"));
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    /// The original scans the calls in a composable's block body; here each call that could be
    /// reported walks up to the composable bodies it is in and is reported, for each, once per
    /// argument that forwards one of that function's state holder parameters.
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = callee_text(f, n) else { return };
        // `calleeExpression?.text?.first()?.isUpperCase()` on the first UTF-16 unit.
        let upper = std::str::from_utf8(callee).ok().and_then(|s| s.chars().next()).map_or(false, |c| (c as u32) <= 0xFFFF && java::is_upper_case(c));
        if !upper || RESTARTABLE_EFFECTS.contains(&callee) || regex_matches(&self.allowed_forwarding, callee) {
            return;
        }
        // Only a reference or `this` as an argument can forward anything.
        let has_candidate = tree.children(n).any(|c| match tree.k(c) {
            K::ValueArgumentList => tree
                .children(c)
                .any(|a| tree.k(a) == K::ValueArgument && arg_expression(f, a).map_or(false, |e| matches!(tree.k(e), K::NameRef | K::This))),
            K::LambdaArgument => tree.first_child(c).map_or(false, |e| matches!(tree.k(e), K::NameRef | K::This)),
            _ => false,
        });
        if !has_candidate {
            return;
        }
        let (scoped, uses_it) = scope_of(f, n);
        let mut cur = tree.parent_of(n);
        while let Some(a) = cur {
            let parent = tree.parent_of(a);
            if tree.k(a) == K::Block {
                if let Some(fun) = parent.filter(|&p| matches!(tree.k(p), K::Fun | K::SecondaryConstructor)) {
                    if is_composable(f, fun)
                        && !is_override(f, fun)
                        && !defined_in_interface(f, fun)
                        && !f.has_modifier(fun, Soft::Actual)
                    {
                        for _ in 0..self.forwarded(f, fun, n, scoped, uses_it) {
                            out.node(f, n, AVOID_VIEW_MODEL_FORWARDING);
                        }
                    }
                }
            }
            cur = parent;
        }
    }
}
