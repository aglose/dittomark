//! lint's `ReadParcelableDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ReadParcelableDetector.java`.
//! Issues:
//! - ParcelClassLoader: Default Parcel Class Loader (kotlin-syntactic)
//!
//! lint takes calls of `readParcelable`, `readParcelableArray`, `readBundle`, `readArray`,
//! `readSparseArray`, `readValue` and `readPersistableBundle` that resolve to methods of
//! `android.os.Parcel`, and reports one with no argument ("Using the default class loader…") or
//! with the single argument `null` (a parenthesized `null` does not count), from the method name.
//!
//! greenlight knows the receiver is a `Parcel` when the source says so:
//!
//! - an explicit receiver (also with `?.`, `!!` or parentheses) that is a name whose declared type
//!   is `Parcel` (see `wrong_call::declared_type`), an `as Parcel` cast, or `Parcel.obtain()`;
//! - no receiver, inside an extension function on `Parcel`, where nothing in between can bring
//!   another implicit receiver: no class, and only lambdas of `run { }` and `apply { }` (on the same receiver) or
//!   of calls that pass the lambda no receiver (`let`, `also`, `forEach`, …), and no local
//!   function of that name.
//!
//! Calls with no argument are reported only for `readBundle` and `readPersistableBundle`, the
//! two methods with a no-argument overload: for the others such a call does not compile, and
//! whether lint resolves it depends on how many overloads the method has (measured: it reports
//! `readValue()` and `readArray()`, not `readParcelable()` or `readSparseArray()`).
//!
//! Not decided (known gaps): receivers whose type is inferred (`it`, `parcel.apply { … }`,
//! `with(parcel) { … }`, a property initialized by a call).
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::lint::wrong_call::{cast_type, declared_type, is_type};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PARCEL_CLASS_LOADER: RuleMeta = RuleMeta {
    id: "ParcelClassLoader",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PARCEL_CLASS_LOADER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PARCEL: &str = "android.os.Parcel";

/// Calls whose lambda gets no receiver, or (`run` and `apply` without a receiver) the same one.
const TRANSPARENT: &[&[u8]] = &[
    b"run", b"apply", b"let", b"also", b"takeIf", b"takeUnless", b"forEach", b"forEachIndexed", b"map", b"mapNotNull", b"filter",
    b"repeat", b"use",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, n) else { return };
        let zero_arg = match name {
            b"readBundle" | b"readPersistableBundle" => true,
            b"readParcelable" | b"readParcelableArray" | b"readArray" | b"readSparseArray" | b"readValue" => false,
            _ => return,
        };
        let mut args = value_args(f, n);
        let first = args.next();
        let more = args.next().is_some() || f.tree.child(n, K::LambdaArgument).is_some();
        let msg = match first {
            None if !more && zero_arg => format!(
                "Using the default class loader will not work if you are restoring your own classes. Consider using for example `{}(getClass().getClassLoader())` instead.",
                String::from_utf8_lossy(name)
            ),
            Some(a) if !more && arg_expression(f, a).is_some_and(|e| f.tree.k(e) == K::Null) => {
                "Passing null here (to use the default class loader) will not work if you are restoring your own classes. Consider using for example `getClass().getClassLoader()` instead.".to_string()
            }
            _ => return,
        };
        if !on_parcel(f, n, name) {
            return;
        }
        let callee = f.tree.first_child(n).unwrap_or(n);
        out.report(&PARCEL_CLASS_LOADER, n, f.span(callee).0, msg);
    }
}

fn on_parcel(f: &KtFile, call: u32, name: &[u8]) -> bool {
    match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && qualified_parts(f, p).map(|(_, s)| s) == Some(call) => {
            let Some((r, _)) = qualified_parts(f, p) else { return false };
            is_parcel_expr(f, r)
        }
        _ => implicit_parcel(f, call, name),
    }
}

fn is_parcel_expr(f: &KtFile, e: u32) -> bool {
    let mut e = deparenthesize(f, e);
    // `p!!`
    while f.tree.k(e) == K::Postfix && f.op_kind(e) == T::ExclExcl {
        let Some(c) = f.tree.first_child(e) else { return false };
        e = deparenthesize(f, c);
    }
    match f.tree.k(e) {
        K::NameRef => declared_type(f, e).is_some_and(|t| is_type(f, t, PARCEL)),
        K::BinaryWithType => cast_type(f, e).is_some_and(|t| is_type(f, t, PARCEL)),
        // `Parcel.obtain()`
        K::DotQualified => {
            let Some((r, s)) = qualified_parts(f, e) else { return false };
            f.tree.k(s) == K::Call
                && callee_name(f, s) == Some(b"obtain")
                && value_args(f, s).next().is_none()
                && match f.tree.k(r) {
                    K::NameRef => f.text(r) == b"Parcel" && refers_to(f, b"Parcel", PARCEL),
                    _ => f.text(r) == b"android.os.Parcel",
                }
        }
        _ => false,
    }
}

/// A call without receiver in an extension function on `Parcel`, with nothing in between that
/// could bring another implicit receiver or a local function of the same name.
fn implicit_parcel(f: &KtFile, call: u32, name: &[u8]) -> bool {
    let mut child = call;
    let mut cur = f.tree.parent_of(call);
    while let Some(a) = cur {
        match f.tree.k(a) {
            K::Fun => {
                if !f.tree.k(child).eq(&K::ModifierList) {
                    if let Some(t) = receiver_type(f, a) {
                        return is_type(f, t, PARCEL);
                    }
                }
                // A local function without receiver: keep looking outwards.
                if !matches!(f.tree.parent_of(a).map(|p| f.tree.k(p)), Some(K::Block)) {
                    return false;
                }
            }
            K::Block => {
                if f.tree.children(a).any(|s| s < child && f.tree.k(s) == K::Fun && f.name(s) == Some(name)) {
                    return false;
                }
            }
            K::Lambda => {
                // The call the lambda is an argument of.
                let mut c = f.tree.parent_of(a);
                if c.map(|x| f.tree.k(x)) == Some(K::ValueArgument) {
                    c = c.and_then(|x| f.tree.parent_of(x));
                }
                if c.map(|x| f.tree.k(x)) == Some(K::ValueArgumentList) || c.map(|x| f.tree.k(x)) == Some(K::LambdaArgument) {
                    c = c.and_then(|x| f.tree.parent_of(x));
                }
                let Some(c) = c.filter(|&x| f.tree.k(x) == K::Call) else { return false };
                let Some(callee) = callee_name(f, c) else { return false };
                if !TRANSPARENT.contains(&callee) {
                    return false;
                }
                let qualified = f.tree.parent_of(c).is_some_and(|p| {
                    matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && qualified_parts(f, p).map(|(_, s)| s) == Some(c)
                });
                if (callee == b"run" || callee == b"apply") && qualified {
                    return false;
                }
            }
            K::Class | K::ObjectDeclaration | K::ClassBody | K::File => return false,
            _ => {}
        }
        child = a;
        cur = f.tree.parent_of(a);
    }
    false
}
