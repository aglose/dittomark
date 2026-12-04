//! compose-rules' `ModifierClickableOrder` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierClickableOrder",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    types: Vec<String>,
    default_types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { types: Vec::new(), default_types: DEFAULT_TYPES.iter().map(|s| s.to_string()).collect() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "This order of modifiers is likely to cause visual issues. You should have your clickable modifiers after modifiers that use shapes, so that the clickable selected area takes into account the change in shape as well.\nSee https://mrmans0n.github.io/compose-rules/rules/#modifier-order-matters for more information.";

const INTERACTIONS: &[&[u8]] = &[b"clickable", b"selectable", b"toggleable", b"triStateToggleable", b"combinedClickable"];

/// The argument lists of the chains: `argumentsUsingModifiers` is called without the configured
/// `customModifiers` here, so only the default types count.
const DEFAULT_TYPES: &[&str] = &["Modifier", "GlanceModifier"];

fn unquote(s: &[u8]) -> &[u8] {
    if s.len() >= 2 && s[0] == b'`' && s[s.len() - 1] == b'`' {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

impl Rule {
    /// `KtValueArgument.isNamedShape` is `isNamed() && name == "shape"`, but `KtValueArgument`
    /// has no `getName()` of its own: the inherited one answers null, so it is never true and a
    /// `shape = x` argument counts only when `x` itself looks like a shape (measured).
    fn is_named_shape(_f: &KtFile, _arg: u32) -> bool {
        false
    }

    /// `KtValueArgument.referencesShape`.
    fn references_shape(f: &KtFile, arg: u32) -> bool {
        let Some(e) = cx::arg_expr(f, arg) else { return false };
        match f.tree.k(e) {
            K::Call => cx::callee_text(f, e).ends_with(b"Shape"),
            k if cx::is_reference(k) => f.text(e).ends_with(b"Shape"),
            K::If => {
                let branch = |k: K| f.tree.child(e, k).and_then(|c| f.tree.first_child(c)).map_or(false, |b| f.text(b).ends_with(b"Shape"));
                branch(K::Then) || branch(K::Else)
            }
            K::DotQualified => f.text(e).starts_with(b"MaterialTheme.shapes") || cx::contains(f.text(e), b"Shape"),
            _ => false,
        }
    }

    fn with_shape(f: &KtFile, call: u32) -> bool {
        cx::call_args(f, call).any(|a| Self::is_named_shape(f, a) || Self::references_shape(f, a))
    }

    fn is_shape_call(f: &KtFile, call: u32) -> bool {
        match cx::callee_text(f, call) {
            b"clip" => true,
            b"border" | b"background" => Self::with_shape(f, call),
            b"shadow" => Self::is_shadow_with_shape(f, call),
            _ => false,
        }
    }

    /// `shadow(elevation, shape, clip)` clips to its shape unless `clip` is `false`, or omitted
    /// with a literal `0.dp` elevation.
    fn is_shadow_with_shape(f: &KtFile, call: u32) -> bool {
        let args: Vec<u32> = cx::call_args(f, call).collect();
        let named = |a: u32| cx::arg_name(f, a).is_some();
        let has_shape = Self::with_shape(f, call) || args.get(1).map_or(false, |&a| !named(a));
        if !has_shape {
            return false;
        }
        let expr_text = |a: u32| cx::arg_expr(f, a).map(|e| f.text(e));
        let clip_disabled = if let Some(&clip) = args.iter().find(|&&a| cx::arg_name(f, a).map(unquote) == Some(b"clip")) {
            expr_text(clip) == Some(b"false")
        } else if let Some(&clip) = args.get(2).filter(|&&a| !named(a)) {
            expr_text(clip) == Some(b"false")
        } else {
            let elevation = args
                .iter()
                .find(|&&a| cx::arg_name(f, a).map(unquote) == Some(b"elevation"))
                .or_else(|| args.first().filter(|&&a| !named(a)));
            elevation.map_or(false, |&a| expr_text(a) == Some(b"0.dp"))
        };
        !clip_disabled
    }

    /// `modifierChainCalls`: the calls a branch's chain is made of.
    fn chain_has_shape_call(f: &KtFile, e: u32) -> bool {
        match f.tree.k(e) {
            K::Call => Self::is_shape_call(f, e),
            K::DotQualified => {
                let Some((recv, sel)) = qualified_parts(f, e) else { return false };
                Self::chain_has_shape_call(f, recv) || (f.tree.k(sel) == K::Call && Self::is_shape_call(f, sel))
            }
            _ => false,
        }
    }

    /// `findCallExpressionSuspiciousOrder`: walking the chain from its end, an interaction call
    /// found after (that is, written before) a call that changes the shape.
    fn suspicious(f: &KtFile, dot: u32) -> Option<u32> {
        let (mut recv, mut sel) = qualified_parts(f, dot)?;
        let mut candidate = false;
        loop {
            if f.tree.k(sel) == K::Call {
                let name = cx::callee_text(f, sel);
                if candidate && INTERACTIONS.contains(&name) {
                    return Some(sel);
                } else if Self::is_shape_call(f, sel) {
                    candidate = true;
                } else if name == b"then" {
                    if let Some(e) = cx::call_args(f, sel).next().and_then(|a| cx::arg_expr(f, a)) {
                        if f.tree.k(e) == K::If {
                            let branch = |k: K| f.tree.child(e, k).and_then(|c| f.tree.first_child(c));
                            if [K::Then, K::Else].iter().filter_map(|&k| branch(k)).any(|b| Self::chain_has_shape_call(f, b)) {
                                candidate = true;
                            }
                        }
                    }
                }
            }
            if f.tree.k(recv) == K::DotQualified {
                let (r, s) = qualified_parts(f, recv)?;
                recv = r;
                sel = s;
            } else {
                return None;
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        let Some(code) = body_block(f, n) else { return };
        // Nothing to look at without a call that has a `.` chain among its arguments.
        let any_chain = f.tree.descendants(code).any(|c| {
            f.tree.k(c) == K::DotQualified && f.tree.parent_of(c).map_or(false, |p| f.tree.k(p) == K::ValueArgument)
        });
        if !any_chain {
            return;
        }
        let mut names: Vec<&[u8]> = Vec::new();
        for p in value_params(f, n).filter(|&p| cx::is_modifier_param(f, p, &self.types)) {
            if let Some(name) = f.name(p) {
                for alias in cx::obtain_all_modifier_names(f, code, name) {
                    if !names.contains(&alias) {
                        names.push(alias);
                    }
                }
            }
        }
        names.push(b"Modifier");
        for c in f.tree.descendants(code) {
            if f.tree.k(c) != K::Call || !cx::callee_starts_upper(f, c) {
                continue;
            }
            for arg in cx::arguments_using_modifiers(f, c, &names, &self.default_types) {
                let Some(e) = cx::arg_expr(f, arg) else { continue };
                if f.tree.k(e) != K::DotQualified {
                    continue;
                }
                if let Some(call) = Self::suspicious(f, e) {
                    out.node(f, call, MSG);
                }
            }
        }
    }
}
