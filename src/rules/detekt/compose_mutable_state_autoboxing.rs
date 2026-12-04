//! compose-rules' `MutableStateAutoboxing` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MutableStateAutoboxing",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const SEE: &str = "\nSee https://mrmans0n.github.io/compose-rules/rules/#use-mutablestateof-type-specific-variants-when-possible for more information.";

fn primitive(kind: &str) -> String {
    format!("Using mutable{kind}StateOf is recommended over mutableStateOf<{kind}>, as it uses the {kind} primitive directly which is more performant.{SEE}")
}

fn collection(variant: &str, generic: &str) -> String {
    format!("Using {variant} is recommended over mutableStateOf Immutable/Persistent/{generic} due to its better performance.{SEE}")
}

/// The parameter types the rule follows, each with the variant it recommends, in the order the
/// original reports them.
const TYPED: &[(&str, &str)] = &[
    ("Int", ""),
    ("Long", ""),
    ("Double", ""),
    ("Float", ""),
    ("List<Int>", "mutableIntListOf"),
    ("List<Long>", "mutableLongListOf"),
    ("List<Float>", "mutableFloatListOf"),
    ("Set<Int>", "mutableIntSetOf"),
    ("Set<Long>", "mutableLongSetOf"),
    ("Set<Float>", "mutableFloatSetOf"),
    ("Map<Int, Int>", "mutableIntIntMapOf"),
    ("Map<Int, Long>", "mutableIntLongMapOf"),
    ("Map<Int, Float>", "mutableIntFloatMapOf"),
    ("Map<Long, Int>", "mutableLongIntMapOf"),
    ("Map<Long, Long>", "mutableLongLongMapOf"),
    ("Map<Long, Float>", "mutableLongFloatMapOf"),
    ("Map<Float, Int>", "mutableFloatIntMapOf"),
    ("Map<Float, Long>", "mutableFloatLongMapOf"),
    ("Map<Float, Float>", "mutableFloatFloatMapOf"),
];

/// Which entry of `TYPED` a parameter type is (`SupportedTypes`): the type itself, or for the
/// collections also its `Persistent…` and `Immutable…` forms.
fn typed_index(t: &[u8]) -> Option<usize> {
    TYPED.iter().position(|(ty, variant)| {
        let ty = ty.as_bytes();
        t == ty
            || (!variant.is_empty()
                && [&b"Persistent"[..], &b"Immutable"[..]].iter().any(|p| t.strip_prefix(*p) == Some(ty)))
    })
}

fn message(i: usize) -> String {
    let (ty, variant) = TYPED[i];
    if variant.is_empty() {
        primitive(ty)
    } else {
        collection(variant, ty)
    }
}

/// `mutableStateOf(…)` with exactly one argument (a trailing lambda counts), and that argument.
fn mutable_state_of_arg(f: &KtFile, call: u32) -> Option<u32> {
    if f.tree.k(call) != K::Call || cx::callee_text(f, call) != b"mutableStateOf" {
        return None;
    }
    let mut args = cx::call_args(f, call);
    let only = args.next()?;
    if args.next().is_some() {
        return None;
    }
    cx::arg_expr(f, only)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    // `visitFile` looks at every call; `visitFunction` at every `KtFunction`, lambdas included.
    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun, K::PrimaryConstructor, K::SecondaryConstructor, K::FunctionLiteral]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Call {
            self.constant(f, n, out);
        } else {
            self.function(f, n, out);
        }
    }
}

impl Rule {
    /// `visitFile`: `mutableStateOf` of an integer or floating-point constant.
    fn constant(&self, f: &KtFile, c: u32, out: &mut Sink) {
        let Some(e) = mutable_state_of_arg(f, c) else { return };
        let t = f.text(e);
        let unsigned = t.ends_with(b"u") || t.ends_with(b"U") || {
            let l = t.len();
            l >= 2 && t[l - 2..].eq_ignore_ascii_case(b"ul")
        };
        let kind = match f.tree.k(e) {
            K::IntConst if !unsigned && !t.ends_with(b"L") => "Int",
            K::IntConst if !unsigned => "Long",
            // `isFloat` wants a lower-case `f`: `1F` counts as a double.
            K::FloatConst if !t.ends_with(b"f") => "Double",
            K::FloatConst => "Float",
            _ => return,
        };
        out.node(f, c, primitive(kind));
    }

    /// `visitFunction`: `mutableStateOf(param)` of a parameter of a supported type.
    fn function(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Parameter name -> index into TYPED (`associateBy`: the last of a name wins).
        let mut params: Vec<(&[u8], usize)> = Vec::new();
        for p in value_params(f, n) {
            let Some(i) = cx::param_type_text(f, p).and_then(typed_index) else { continue };
            // `nameAsSafeName`: an unnamed parameter is `<no name provided>`, which no
            // reference can spell.
            let Some(name) = f.name(p) else { continue };
            params.retain(|(nm, _)| *nm != name);
            params.push((name, i));
        }
        if params.is_empty() {
            return;
        }
        let mut found: Vec<(u32, usize)> = Vec::new();
        for c in f.tree.descendants(n) {
            let Some(e) = mutable_state_of_arg(f, c) else { continue };
            if !cx::is_reference(f.tree.k(e)) {
                continue;
            }
            let text = f.text(e);
            if let Some(&(_, i)) = params.iter().find(|(nm, _)| *nm == text) {
                found.push((c, i));
            }
        }
        for i in 0..TYPED.len() {
            for &(c, _) in found.iter().filter(|(_, j)| *j == i) {
                out.node(f, c, message(i));
            }
        }
    }
}
