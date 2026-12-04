//! compose-rules' `ComposableParamOrder` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   treatAsLambda / treatAsComposableLambda / customModifiers: (none)
//!
//! The rule's class is `ParameterOrder`; it visits the file and checks every composable in it.

use super::compose_common::{report_at_name, 
    cfg_set, has_default_value, is_composable_function, is_composable_lambda, is_lambda, is_modifier_param, modifier_type_names, param_text, trim_indent, LambdaTypes,
};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComposableParamOrder",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    treat_as_lambda: Vec<String>,
    treat_as_composable_lambda: Vec<String>,
    /// `modifierTypeNames`: `Modifier`, `GlanceModifier` and `customModifiers`.
    modifier_types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { treat_as_lambda: Vec::new(), treat_as_composable_lambda: Vec::new(), modifier_types: Vec::new() };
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
        self.modifier_types = modifier_type_names(cfg);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let mut types: Option<LambdaTypes> = None;
        for n in 0..f.tree.len() {
            if matches!(f.tree.k(n), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor) && is_composable_function(f, n) {
                self.check(f, n, &mut types, out);
            }
        }
    }
}

impl Rule {
    /// The sort key of a parameter with a default: modifiers first, then the one named `modifier`.
    fn key(&self, f: &KtFile, p: u32) -> (bool, bool) {
        (!is_modifier_param(f, p, &self.modifier_types), f.name(p) != Some(b"modifier"))
    }

    /// Whether the first `take` parameters are already in the order the rule wants: those without
    /// a default first, then those with one, already sorted by `key` (so the stable sort keeps them).
    fn in_order(&self, f: &KtFile, fun: u32, take: usize) -> bool {
        let mut prev: Option<(bool, bool)> = None;
        for p in value_params(f, fun).take(take) {
            if has_default_value(f, p) {
                let k = self.key(f, p);
                if prev.map_or(false, |q| q > k) {
                    return false;
                }
                prev = Some(k);
            } else if prev.is_some() {
                return false;
            }
        }
        true
    }

    fn check<'a>(&'a self, f: &KtFile<'a>, fun: u32, types: &mut Option<LambdaTypes<'a>>, out: &mut Sink) {
        // Nothing to report (and nothing allocated) when the parameters are in order with or
        // without the last one counted as the trailing lambda.
        let count = value_params(f, fun).count();
        if count == 0 || self.in_order(f, fun, count) {
            return;
        }
        let params: Vec<u32> = value_params(f, fun).collect();
        let last = params[count - 1];
        // Computed once per file, for the first composable that needs them.
        let lt: &LambdaTypes = types.get_or_insert_with(|| LambdaTypes::of(f, &self.treat_as_lambda, &self.treat_as_composable_lambda));
        let trailing = declared_type(f, last).map_or(false, |t| is_lambda(f, t, &lt.lambda));
        let head = if trailing { &params[..params.len() - 1] } else { &params[..] };
        let mut proper: Vec<u32> = head.iter().copied().filter(|&p| !has_default_value(f, p)).collect();
        let mut with_defaults: Vec<u32> = head.iter().copied().filter(|&p| has_default_value(f, p)).collect();
        // Stable: modifiers first, then the one named `modifier` first among equals.
        with_defaults.sort_by_key(|&p| self.key(f, p));
        proper.extend(with_defaults);
        if trailing {
            proper.push(last);
        }
        // Lenient when that order would make a non-composable lambda with a default the trailing
        // parameter.
        let lenient = !trailing
            && proper.last().map_or(false, |&p| {
                has_default_value(f, p)
                    && declared_type(f, p).map_or(false, |t| is_lambda(f, t, &lt.lambda) && !is_composable_lambda(f, t, lt))
            });
        if lenient || proper == params {
            return;
        }
        let join = |ps: &[u32]| ps.iter().map(|&p| String::from_utf8_lossy(param_text(f, p)).into_owned()).collect::<Vec<_>>().join(", ");
        let raw = format!(
            "\n            Parameters in a composable function should be ordered following this pattern: params without defaults, modifiers, params with defaults and optionally, a trailing function that might not have a default param.\n            Current params are: [{}] but could be [{}].\n            See https://mrmans0n.github.io/compose-rules/rules/#ordering-composable-parameters-properly for more information.\n        ",
            join(&params),
            join(&proper)
        );
        // detekt's checkstyle report trims each message (`toString().trim()`), which matters when
        // a multi-line parameter left the first line indented.
        report_at_name(f, fun, out, trim_indent(&raw).trim_matches(java::kotlin_is_whitespace).to_string());
    }
}
