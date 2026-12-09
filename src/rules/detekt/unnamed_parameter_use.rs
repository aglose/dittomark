//! detekt `UnnamedParameterUse` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnnamedParameterUse.kt
//! Default options: {"allowAdjacentDifferentTypeParams": true, "allowSingleParamUse": true, "ignoreArgumentsMatchingNames": true, "ignoreFunctionCall": []}
//!
//! A rule of the second pass. For every call with arguments in parentheses that resolves to one
//! function or constructor with stable parameter names (Kotlin, not the `invoke` of a function
//! type) and is not ignored, detekt maps each of those arguments to what it knows of it: the
//! parameter's name, whether the argument is named, whether the parameter is `vararg`, and
//! whether the argument's text is the parameter's name. It returns when
//!
//! - `allowSingleParamUse` and there is at most one distinct such record;
//! - `allowAdjacentDifferentTypeParams` and every two neighbouring arguments are allowed: one of
//!   them has its parameter's name as its text (with `ignoreArgumentsMatchingNames`), both have
//!   the same text, one is named or `vararg`, or neither's type is a subtype of the other's;
//!
//! and otherwise reports the callee when an argument is not named (and does not have its
//! parameter's name as its text, with `ignoreArgumentsMatchingNames`).
//!
//! The types are the resolver's. Two neighbours are taken as not allowed only when both types
//! are known in full and one is certainly a subtype of the other; an integer literal has the type
//! of its parameter when that is an integer type, as the compiler gives it. An argument the
//! compiler cannot type (a name of generated code that is not there) is a subtype of nothing to
//! it, so a type is used only where it certainly comes from declarations
//! (`call_args::robust`). When that is not known for any pair, the rule says nothing.

use super::call_args::{self, Matcher, Param};
use crate::classpath::Null;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty, Variance};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnamedParameterUse",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allow_adjacent_different_type_params: bool,
    allow_single_param_use: bool,
    ignore_arguments_matching_names: bool,
    ignore_function_call: Vec<Matcher>,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { allow_adjacent_different_type_params: true, allow_single_param_use: true, ignore_arguments_matching_names: true, ignore_function_call: Vec::new() }
    }
}

/// `ParamInfo`.
#[derive(Clone, PartialEq)]
struct Info {
    name: Option<Box<str>>,
    named: bool,
    vararg: bool,
    same_named: bool,
}

/// Whether a type is known in full: no part of it unknown.
fn known(t: &Ty) -> bool {
    match t {
        Ty::Unknown => false,
        Ty::Param { .. } => true,
        Ty::Class { args, .. } => args.iter().all(|a| a.variance == Variance::Star || known(&a.ty)),
    }
}

/// Whether `a` is certainly a subtype of `b` (both known in full).
fn certainly_sub(cx: &mut Sem, a: &Ty, b: &Ty) -> bool {
    let null = |t: &Ty| match t {
        Ty::Class { null, .. } | Ty::Param { null, .. } => *null,
        Ty::Unknown => Null::Platform,
    };
    // A flexible type `T!` is a subtype of `T` and `T?`; only `T?` is no subtype of `T`.
    if null(a) == Null::Nullable && null(b) == Null::NotNull {
        return false;
    }
    let a0 = ty::with_null(a.clone(), Null::NotNull);
    let b0 = ty::with_null(b.clone(), Null::NotNull);
    if a0 == b0 {
        return true;
    }
    let (Ty::Class { fq: afq, .. }, Ty::Class { fq: bfq, args: bargs, .. }) = (&a0, &b0) else { return false };
    if &**afq == "kotlin.Nothing" || &**bfq == "kotlin.Any" {
        return true;
    }
    match cx.as_super(&a0, bfq) {
        Ok(Some(Ty::Class { args, .. })) => args.len() == bargs.len() && args.iter().zip(bargs).all(|(x, y)| y.variance == Variance::Star || (x.variance == y.variance && x.ty == y.ty)),
        _ => false,
    }
}

/// An integer literal, perhaps with a sign.
fn is_int_literal(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::IntConst => true,
        K::Prefix => matches!(f.op_kind(e), T::Minus | T::Plus) && f.tree.last_child(e).is_some_and(|c| f.tree.k(c) == K::IntConst),
        _ => false,
    }
}

/// Whether the type of an expression may come from an integer literal in it, which the compiler
/// types by what is expected.
fn literal_typed(f: &KtFile, e: u32) -> bool {
    let e = deparenthesize(f, e);
    if is_int_literal(f, e) {
        return true;
    }
    match f.tree.k(e) {
        // An operator's type comes from its operands: only a constant expression of literals
        // alone (`1 + 2`) is typed by what is expected.
        K::Binary => f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef).all(|c| literal_typed(f, c)),
        K::If | K::Then | K::Else | K::When | K::WhenEntry | K::Try | K::Catch | K::Finally | K::Block | K::Parenthesized | K::Labeled | K::Annotated => f.tree.children(e).any(|c| literal_typed(f, c)),
        _ => false,
    }
}

/// `expressionType` of an argument, as far as it is certain.
fn arg_type(cx: &mut Sem, r: &call_args::Resolved, arg: u32, e: u32) -> Ty {
    let f = cx.f;
    let d = deparenthesize(f, e);
    if is_int_literal(f, d) {
        let lit = cx.type_of(d);
        // A literal with `L` or too large for an `Int` is a `Long` wherever it is.
        if ty::is_class(&lit, "kotlin.Long") {
            return lit;
        }
        // Otherwise the parameter's integer type, or `Int` where a supertype of it is taken.
        let mut out: Option<Ty> = None;
        for c in &r.cands {
            let Some(p) = param_of(f, &c.sig, arg) else { return Ty::Unknown };
            let pt = crate::sem::ty::subst(&p.ty, &c.env);
            let t = match ty::fq_of(&pt) {
                Some(fq @ ("kotlin.Int" | "kotlin.Long" | "kotlin.Short" | "kotlin.Byte")) => ty::cls(fq),
                Some("kotlin.Any" | "kotlin.Number" | "kotlin.Comparable" | "java.io.Serializable") => ty::cls("kotlin.Int"),
                _ => return Ty::Unknown,
            };
            match &out {
                None => out = Some(t),
                Some(o) if *o == t => {}
                Some(_) => return Ty::Unknown,
            }
        }
        return out.unwrap_or(Ty::Unknown);
    }
    if literal_typed(f, d) {
        return Ty::Unknown;
    }
    cx.type_of(e)
}

/// The parameter a value argument is mapped to by one candidate.
fn param_of<'s>(f: &KtFile, sig: &'s crate::sem::Sig, arg: u32) -> Option<&'s crate::sem::SParam> {
    let call = f.tree.parent_of(f.tree.parent_of(arg)?)?;
    let args: Vec<u32> = value_args(f, call).collect();
    let i = args.iter().position(|&a| a == arg)?;
    let mapped = call_args::map_args(f, sig, &args)?;
    let Param { name, .. } = mapped.get(i)?.as_ref()?;
    sig.params.iter().find(|p| p.name == *name)
}

impl Rule {
    /// Whether two neighbours are certainly not allowed (`isAdjacentUnnamedParamsAllowed` false).
    fn not_allowed(&self, cx: &mut Sem, r: &call_args::Resolved, a: (u32, &Info), b: (u32, &Info)) -> bool {
        let f = cx.f;
        if self.ignore_arguments_matching_names && (a.1.same_named || b.1.same_named) {
            return false;
        }
        if f.text(a.0) == f.text(b.0) {
            return false;
        }
        if a.1.named || a.1.vararg || b.1.named || b.1.vararg {
            return false;
        }
        let (Some(ea), Some(eb)) = (arg_expression(f, a.0), arg_expression(f, b.0)) else { return false };
        let ta = arg_type(cx, r, a.0, ea);
        let tb = arg_type(cx, r, b.0, eb);
        if !known(&ta) || !known(&tb) {
            return false;
        }
        // An argument the compiler has no type for is a subtype of nothing.
        if !call_args::robust(cx, ea, 0) || !call_args::robust(cx, eb, 0) {
            return false;
        }
        certainly_sub(cx, &ta, &tb) || certainly_sub(cx, &tb, &ta)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_adjacent_different_type_params = cfg.bool("allowAdjacentDifferentTypeParams", true);
        self.allow_single_param_use = cfg.bool("allowSingleParamUse", true);
        self.ignore_arguments_matching_names = cfg.bool("ignoreArgumentsMatchingNames", true);
        self.ignore_function_call = cfg.list("ignoreFunctionCall", &[]).iter().map(|s| Matcher::parse(s)).collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, call: u32, out: &mut Sink) {
        let f = cx.f;
        let args: Vec<u32> = value_args(f, call).collect();
        if args.is_empty() {
            return;
        }
        let Some(r) = call_args::resolve(cx, call) else { return };
        if !r.stable || r.java {
            return;
        }
        if r.cands.iter().any(|c| c.sig.kind == SigKind::Prop) {
            return;
        }
        if call_args::any_matches(&self.ignore_function_call, &r) != Some(false) {
            return;
        }
        let infos: Vec<Info> = args
            .iter()
            .zip(&r.params)
            .map(|(&a, p)| {
                let text = arg_expression(f, a).map(|e| f.text(e));
                Info {
                    name: p.as_ref().map(|p| p.name.clone()),
                    named: is_named_arg(f, a),
                    vararg: p.as_ref().is_some_and(|p| p.vararg),
                    same_named: matches!((p, text), (Some(p), Some(t)) if p.name.as_bytes() == t),
                }
            })
            .collect();
        if self.allow_single_param_use {
            let mut distinct: Vec<&Info> = Vec::new();
            for i in &infos {
                if !distinct.contains(&i) {
                    distinct.push(i);
                }
            }
            if distinct.len() <= 1 {
                return;
            }
        }
        if self.allow_adjacent_different_type_params {
            let mut any = false;
            for w in 0..infos.len().saturating_sub(1) {
                if self.not_allowed(cx, &r, (args[w], &infos[w]), (args[w + 1], &infos[w + 1])) {
                    any = true;
                    break;
                }
            }
            if !any {
                return;
            }
        }
        let unnamed = infos.iter().any(|i| if self.ignore_arguments_matching_names { !(i.named || i.same_named) } else { !i.named });
        if unnamed {
            let target = f.tree.first_child(call).unwrap_or(call);
            out.node(f, target, format!("Consider using named parameters in {} as they make usage of the function more safe.", f.text_str(target)));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's options, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. Needs `GREENLIGHT_TEST_CLASSPATH`, as the fixture test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("unnamed_parameter_use::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/UnnamedParameterUse");
        for (name, allowed) in [("no-adjacent", 4), ("no-single", 12), ("no-matching", 12), ("ignore", 5)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["UnnamedParameterUse".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["UnnamedParameterUse"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
