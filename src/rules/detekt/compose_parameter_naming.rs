//! compose-rules' `ParameterNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Options the rule reads all the same (ComposeKtConfig): `allowedLambdaParameterNames`,
//! `treatAsLambda` (lists, or one string split at `,` and `;`).

use super::compose_common::{cfg_set, in_set, is_composable_function, is_lambda_element, report_at_name, type_element, LambdaTypes};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ParameterNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const IRREGULAR_VERBS_IN_PAST_TENSE: &[&[u8]] = &[
    b"Arose", b"Arisen", b"Ate", b"Awoke", b"Awoken", b"Beaten", b"Became", b"Been", b"Began", b"Begun", b"Bent", b"Bit",
    b"Bitten", b"Bled", b"Blew", b"Blown", b"Bore", b"Borne", b"Bought", b"Bound", b"Bred", b"Broke", b"Broken",
    b"Brought", b"Built", b"Burnt", b"Burst", b"Came", b"Caught", b"Chose", b"Chosen", b"Clung", b"Crept", b"Dealt",
    b"Did", b"Done", b"Drank", b"Drawn", b"Dreamt", b"Drew", b"Driven", b"Drove", b"Drunk", b"Eaten", b"Fallen", b"Fed",
    b"Felt", b"Fled", b"Flew", b"Flown", b"Forbade", b"Forbidden", b"Forgave", b"Forgiven", b"Forgot", b"Forgotten",
    b"Fought", b"Found", b"Froze", b"Frozen", b"Gave", b"Given", b"Gone", b"Got", b"Gotten", b"Grew", b"Grown", b"Had",
    b"Heard", b"Held", b"Hid", b"Hidden", b"Hung", b"Kept", b"Knew", b"Known", b"Laid", b"Lain", b"Lay", b"Led",
    // "Left" is left out by the original (an adjective as often as a verb).
    b"Lent", b"Lit", b"Lost", b"Made", b"Meant", b"Met", b"Paid", b"Ran", b"Rang", b"Ridden", b"Risen", b"Rode",
    b"Rose", b"Rung", b"Said", b"Sang", b"Sank", b"Sat", b"Saw", b"Seen", b"Sent", b"Shaken", b"Shone", b"Shook",
    b"Shot", b"Showed", b"Shown", b"Shrank", b"Shrunk", b"Slept", b"Slid", b"Sold", b"Sought", b"Spent", b"Spoke",
    b"Spoken", b"Sprang", b"Sprung", b"Spun", b"Stole", b"Stolen", b"Stood", b"Struck", b"Stuck", b"Stung", b"Sung",
    b"Sunk", b"Swam", b"Swept", b"Swore", b"Sworn", b"Swum", b"Swung", b"Taken", b"Taught", b"Thought", b"Threw",
    b"Thrown", b"Told", b"Took", b"Tore", b"Torn", b"Understood", b"Was", b"Went", b"Were", b"Woke", b"Woken", b"Won",
    b"Wore", b"Worn", b"Wound", b"Written", b"Wrote",
];

const VERBS_PRESENT_TENSE_ENDING_IN_ED: &[&[u8]] = &[
    b"Bed", b"Bleed", b"Embed", b"Exceed", b"Feed", b"Heed", b"Need", b"Proceed", b"Seed", b"Shed", b"Shred", b"Sled",
    b"Speed", b"Succeed", b"Wed", b"Weed",
];

const EXCEPTIONS_IN_COMPOSE: &[&[u8]] = &[b"onFocusChanged", b"onPlaced", b"onValueChangeFinished", b"onDone"];

const LAMBDA_PARAMETERS_IN_PRESENT_TENSE: &str = "Lambda parameters in a composable function should be in present tense, not past tense.\n\
Examples: `onClick` and not `onClicked`, `onTextChange` and not `onTextChanged`, etc.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-parameters-properly for more information.";

/// The original's `isPastTense` (case-sensitive suffixes: the verb lists are capitalized, `ed`
/// is not).
fn is_past_tense(name: &[u8]) -> bool {
    !VERBS_PRESENT_TENSE_ENDING_IN_ED.iter().any(|v| name.ends_with(v))
        && (name.ends_with(b"ed") || IRREGULAR_VERBS_IN_PAST_TENSE.iter().any(|v| name.ends_with(v)))
}

pub struct Rule {
    allowed: Vec<String>,
    treat_as_lambda: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed: Vec::new(), treat_as_lambda: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed = cfg_set(cfg, "allowedLambdaParameterNames");
        self.treat_as_lambda = cfg_set(cfg, "treatAsLambda");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable_function(f, n) {
            return;
        }
        // The file's lambda types, computed only for a parameter that needs them.
        let mut types: Option<LambdaTypes> = None;
        for p in value_params(f, n) {
            let Some(name) = f.name(p) else { continue };
            // The cheap tests first; the original filters lambdas first, which decides nothing.
            if !name.starts_with(b"on") || in_set(&self.allowed, name) || EXCEPTIONS_IN_COMPOSE.contains(&name) || !is_past_tense(name) {
                continue;
            }
            let Some(elem) = f.tree.child(p, K::TypeReference).and_then(|t| type_element(f, t)) else { continue };
            let lambda = match f.tree.k(elem) {
                K::FunctionType => true,
                _ => {
                    let lt: &LambdaTypes = types.get_or_insert_with(|| LambdaTypes::of(f, &self.treat_as_lambda, &[]));
                    is_lambda_element(f, elem, &lt.lambda)
                }
            };
            if lambda {
                report_at_name(f, p, out, LAMBDA_PARAMETERS_IN_PRESENT_TENSE);
            }
        }
    }
}
