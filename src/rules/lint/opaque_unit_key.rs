//! androidx Compose runtime lint's `OpaqueUnitKeyDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/OpaqueUnitKeyDetector.kt
//! Issues:
//! - OpaqueUnitKey: Passing an expression which always returns `Unit` as a key argument
//!   (kotlin-semantic)
//!
//! A call of `remember`, `DisposableEffect`, `LaunchedEffect`, `produceState`, `ReusableContent`
//! or `key` that resolves to a top-level function of the package `androidx.compose.runtime`
//! itself (so not `rememberSaveable`, which is in `…runtime.saveable`; an aliased import counts,
//! a function of the same name elsewhere does not). Each argument passed for a parameter of type
//! `Any?`, or for a `vararg` parameter of `Any?`, is reported when its type is `Unit` (nullable
//! or not; a Java method's `void` too) and it is not the `Unit` object written by its simple name
//! (in parentheses or not; `kotlin.Unit` written in full is reported, as in lint). An argument
//! of type `Nothing` is not `Unit`.
//!
//! Where lint puts the finding: at the argument's expression; around an annotated expression
//! (`@Suppress("X") f()`), at the expression without the annotation (UAST has no node for it);
//! parentheses and labels are part of it.
//!
//! Choosing the overload: the resolver may leave a call to several of the runtime's overloads.
//! Those that certainly cannot be called so are dropped (an argument named for a parameter they
//! lack, a spread passed for a parameter that is not `vararg`, a required parameter left without
//! an argument or given two, a `Unit` argument for a parameter of a class other than `Any` and
//! `Unit`, such as `produceState`'s `policy`); of the rest, those that need no `vararg` win, as in
//! Kotlin (their key parameters are all `Any?`, as equally specific as the `vararg`'s). The
//! remaining ones must all report the same arguments under the same parameter names.
//!
//! Not ported (left to lint, counted in the fixtures' `missed.txt`): an argument whose type the
//! resolver cannot infer (`kotlin.Unit` written in full, `this@label` on a `Unit` receiver, a call
//! of a property of function type), and a call the resolver cannot resolve, such as one that a
//! function of the same name in the file's own package (preferred over a `*` import) may or may
//! not mean.

use super::types::Typed;
use crate::rules::android::imports;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::ty::{self, Ty};
use crate::sem::SigKind;
use crate::classpath::Null;

pub const IMPLEMENTED: bool = true;

/// `Category.CORRECTNESS`, priority 3, `Severity.WARNING`; scope `JAVA_FILE` and test sources.
pub static OPAQUE_UNIT_KEY: RuleMeta = RuleMeta {
    id: "OpaqueUnitKey",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&OPAQUE_UNIT_KEY];

pub static UNPORTED: &[(&str, &str)] = &[];

const RUNTIME: &str = "androidx.compose.runtime";

/// `getApplicableMethodNames()` without `rememberSaveable`, which is never in the runtime's own
/// package and so is never reported.
const NAMES: &[&[u8]] = &[b"remember", b"DisposableEffect", b"LaunchedEffect", b"produceState", b"ReusableContent", b"key"];

#[derive(Default)]
pub struct Check;

/// `Any?` (`isNullableAny`), or, for a `vararg` parameter, `Any`/`Any?` elements
/// (`isPotentiallyVarArgs`: an `Object[]`).
fn is_key_param(ty: &Ty, vararg: bool) -> bool {
    match ty {
        Ty::Class { fq, null, .. } if &**fq == "kotlin.Any" => vararg || *null == Null::Nullable,
        _ => false,
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(name) = psi::callee_name(f, call) else { return };
        if !NAMES.contains(&name) && !imports(f).any(|i| i.alias.is_some() && i.local_name() == name) {
            return;
        }
        if tree.child(call, K::ValueArgumentList).is_none() {
            return;
        }
        // The declarations the call can mean: all of them the runtime's, or nothing is reported.
        let Ok(callees) = cx.callees(call) else { return };
        if callees.is_empty() {
            return;
        }
        let named: Vec<&str> = psi::value_args(f, call).filter_map(|a| tree.child(a, K::ValueArgumentName)).map(|n| f.text_str(n).trim_matches('`')).collect();
        // The expressions passed with `*`: only a `vararg` parameter takes them.
        let spread: Vec<u32> = psi::value_args(f, call)
            .filter(|&a| f.tok(tree.tok_start[a as usize]).kind == T::Mul || (psi::is_named_arg(f, a) && f.own_token(a, T::Mul).is_some()))
            .filter_map(|a| psi::arg_expression(f, a))
            .collect();
        // The type of each argument, asked once.
        let mut types: Vec<(u32, Ty)> = Vec::new();
        // For each declaration that can be called so: whether it takes arguments through its
        // `vararg` parameter, and the arguments passed for key parameters with the parameter's
        // name.
        let mut each: Vec<(bool, Vec<(u32, Box<str>)>)> = Vec::new();
        'callees: for c in &callees {
            let sig = &c.sig;
            if sig.kind != SigKind::Fun || sig.member || &*sig.owner != RUNTIME || !NAMES.contains(&sig.name.as_bytes()) {
                return;
            }
            // Certainly not applicable: an argument named for a parameter it does not have.
            if named.iter().any(|n| !sig.params.iter().any(|p| &*p.name == *n)) {
                continue;
            }
            let Some(args) = cx.arguments(call, c) else { return };
            let mut given = vec![0usize; sig.params.len()];
            let mut keys: Vec<(u32, Box<str>)> = Vec::new();
            let mut uses_vararg = false;
            for &(e, i) in &args {
                let Some(p) = sig.params.get(i) else { return };
                if !p.vararg && spread.contains(&e) {
                    continue 'callees;
                }
                given[i] += 1;
                uses_vararg |= p.vararg;
                if is_key_param(&p.ty, p.vararg) {
                    keys.push((e, p.name.clone()));
                }
                // Certainly not applicable: a `Unit` argument for a parameter of a class `Unit`
                // does not inherit from (`produceState(0, policy, …)` for `produceState(0, f())`).
                if let Ty::Class { fq, .. } = &p.ty {
                    if !matches!(&**fq, "kotlin.Any" | "kotlin.Unit") {
                        let t = match types.iter().find(|(x, _)| *x == e) {
                            Some((_, t)) => t.clone(),
                            None => {
                                let t = cx.sem.type_of(e);
                                types.push((e, t.clone()));
                                t
                            }
                        };
                        if ty::is_class(&t, "kotlin.Unit") {
                            continue 'callees;
                        }
                    }
                }
            }
            // Certainly not applicable: a parameter without a default given no argument, or one
            // that is not a `vararg` given several.
            if sig.params.iter().zip(&given).any(|(p, &n)| !p.vararg && (n > 1 || (n == 0 && !p.has_default))) {
                continue;
            }
            each.push((uses_vararg, keys));
        }
        // The resolver may leave `remember(k1) { }` to both `remember(key1, …)` and
        // `remember(vararg keys, …)`: their key parameters are all `Any?`, and Kotlin prefers the
        // overload that does not need the `vararg`.
        if each.iter().any(|(v, _)| !v) {
            each.retain(|(v, _)| !v);
        }
        let Some((_, keys)) = each.first().cloned() else { return };
        if each.iter().any(|(_, k)| *k != keys) {
            return;
        }
        for (e, param) in keys {
            // UAST has no node for an annotated expression: the expression stands for it.
            let mut at = e;
            while tree.k(at) == K::Annotated {
                match tree.last_child(at) {
                    Some(c) => at = c,
                    None => return,
                }
            }
            // The `Unit` literal (`isUnitLiteral`): a simple name that resolves to a class. Any
            // other class or object a simple name may name is not known to be `Unit`.
            let bare = psi::deparenthesize(f, at);
            if tree.k(bare) == K::NameRef && matches!(cx.sem.resolve_value(bare, f.text(bare)), Val::Classifier(_) | Val::Unknown(_)) {
                continue;
            }
            if !ty::is_class(&cx.sem.type_of(at), "kotlin.Unit") {
                continue;
            }
            out.report(&OPAQUE_UNIT_KEY, at, f.span(at).0, format!("Implicitly passing `Unit` as argument to {param}"));
        }
    }
}
