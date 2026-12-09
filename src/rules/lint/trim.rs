//! lint's `TrimDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TrimDetector.kt`.
//! Issues:
//! - TrimLambda: Unnecessary lambda with trim() (kotlin-syntactic)
//!
//! lint looks at calls of the standard library's `trim(predicate)` (`kotlin.text`, on `String` or
//! `CharSequence`) with exactly one value argument that is a function literal. If the literal's
//! body is a single statement that, without its parentheses, is either
//!
//! - `p <= ' '` (the right side exactly the character literal `' '`, the left side a plain name),
//!   or
//! - `p.isWhitespace()` (a dot call with no arguments, resolving to the library's
//!   `isWhitespace`; the receiver may be parenthesized),
//!
//! where `p` is the literal's implicit `it` or its first declared parameter, it reports at the
//! literal: "The lambda argument (`<its text>`) is unnecessary".
//!
//! What greenlight decides from source:
//!
//! - the callee is `kotlin.text.trim`: written `trim`, with no explicit import of another `trim`
//!   and no aliased import of `kotlin.text.trim` (an alias takes the simple name away), or the
//!   alias of `kotlin.text.trim`; and the project declares no function `trim` of one parameter
//!   that could take a lambda (its type not a basic one such as `Int`, `Char` or `String`).
//!   Which `trim` a call picks when the project does declare one depends on the receiver's
//!   type, so greenlight then reports no `trim` call;
//! - `isWhitespace` likewise: written so, not imported from elsewhere nor aliased away, or the
//!   alias of `kotlin.text.isWhitespace`; and the project declares no `isWhitespace` extension
//!   (one could shadow the library's, depending on packages and imports), else that branch is
//!   not reported;
//! - `it` names the literal's implicit parameter when the literal declares none. When it does
//!   declare parameters, `it` would be an enclosing lambda's implicit parameter, which lint also
//!   accepts (`isImplicitLambdaParameter`); whether the enclosing lambda has one depends on its
//!   expected type, so greenlight does not report that case.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin (the detector only looks at
//! Kotlin lambdas anyway).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TRIM_LAMBDA: RuleMeta = RuleMeta {
    id: "TrimLambda",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TRIM_LAMBDA];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

// Facts.
/// A finding, if no declaration of the project competes: a = the lambda's text, n = `USES_WS`
/// when it relies on `isWhitespace` being the library's.
const CANDIDATE: u16 = 1;
/// The project declares a `trim` that could take a lambda.
const TRIM_DECL: u16 = 2;
/// The project declares an extension `isWhitespace()`.
const WS_DECL: u16 = 3;

const USES_WS: u64 = 1;

/// Parameter types that never accept a lambda.
const PLAIN_TYPES: [&[u8]; 12] = [b"Int", b"Long", b"Short", b"Byte", b"Char", b"Boolean", b"String", b"Float", b"Double", b"CharArray", b"CharSequence", b"Regex"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Fun {
            declaration(f, n, out);
            return;
        }
        let Some(callee) = callee_name(f, n) else { return };
        // Cheap first: the shape of the call.
        let Some(lambda) = only_lambda_argument(f, n) else { return };
        let Some(uses_ws) = is_default_lambda(f, lambda) else { return };
        if !resolves(f, callee, b"trim", "kotlin.text.trim") {
            return;
        }
        out.fact(CANDIDATE, lambda, f.span(lambda).0, f.text(lambda), b"", b"", if uses_ws { USES_WS } else { 0 });
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let candidates = p.own(CANDIDATE);
        if candidates.is_empty() || !p.own(TRIM_DECL).is_empty() {
            return;
        }
        let ws_declared = !p.own(WS_DECL).is_empty();
        for c in candidates {
            if c.n & USES_WS != 0 && ws_declared {
                continue;
            }
            out.report(&TRIM_LAMBDA, c, format!("The lambda argument (`{}`) is unnecessary", p.str(c.a)));
        }
    }
}

/// Note the project's own `trim(x)` that could take a lambda, and `isWhitespace` extensions.
fn declaration(f: &KtFile, fun: u32, out: &mut Sink) {
    let Some(name) = f.name(fun) else { return };
    match name {
        b"trim" => {
            let mut params = value_params(f, fun);
            let (Some(p), None) = (params.next(), params.next()) else { return };
            let plain = declared_type(f, p).and_then(|t| f.tree.child(t, K::UserType)).is_some_and(|u| {
                f.tree.child(u, K::UserType).is_none() && f.tree.child(u, K::TypeArgumentList).is_none() && f.tree.child(u, K::NameRef).is_some_and(|r| PLAIN_TYPES.contains(&f.text(r)))
            });
            if !plain {
                out.fact(TRIM_DECL, fun, f.span(fun).0, b"", b"", b"", 0);
            }
        }
        b"isWhitespace" => {
            if receiver_type(f, fun).is_some() && value_params(f, fun).next().is_none() {
                out.fact(WS_DECL, fun, f.span(fun).0, b"", b"", b"", 0);
            }
        }
        _ => {}
    }
}

/// Whether the name `written` used in this file is the library function `fq` (simple name
/// `simple`): itself, not imported from elsewhere nor aliased away, or an alias of it.
fn resolves(f: &KtFile, written: &[u8], simple: &[u8], fq: &str) -> bool {
    let fq = fq.as_bytes();
    let written = strip_backticks(written);
    let mut aliased_away = false;
    for i in imports(f) {
        if i.star {
            continue;
        }
        if strip_backticks(i.local_name()) == written {
            return i.path == fq;
        }
        aliased_away |= i.alias.is_some() && i.path == fq;
    }
    written == simple && !aliased_away
}

/// The function literal that is the call's one value argument (in parentheses, named or
/// trailing; not labeled, annotated or parenthesized).
fn only_lambda_argument(f: &KtFile, call: u32) -> Option<u32> {
    let mut found = None;
    for c in f.tree.children(call) {
        match f.tree.k(c) {
            K::ValueArgumentList => {
                for a in f.tree.children(c).filter(|&a| f.tree.k(a) == K::ValueArgument) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(arg_expression(f, a)?);
                }
            }
            K::LambdaArgument => {
                if found.is_some() {
                    return None;
                }
                found = Some(f.tree.first_child(c)?);
            }
            _ => {}
        }
    }
    // UAST drops a function literal's annotations (`@A { … }` is reported at the `{`, measured);
    // a labeled one is not a lambda to it.
    let mut e = found?;
    while f.tree.k(e) == K::Annotated {
        e = f.tree.last_child(e)?;
    }
    (f.tree.k(e) == K::Lambda).then_some(e)
}

/// lint's `isDefaultLambda`: `Some(uses isWhitespace)` when the literal is `{ it <= ' ' }` or
/// `{ it.isWhitespace() }` in one of their forms.
fn is_default_lambda(f: &KtFile, lambda: u32) -> Option<bool> {
    let literal = f.tree.child(lambda, K::FunctionLiteral)?;
    let body = f.tree.child(literal, K::Block)?;
    let mut it = statements(f, body);
    let (Some(only), None) = (it.next(), it.next()) else { return None };
    let statement = skip_parentheses(f, only);
    match f.tree.k(statement) {
        K::DotQualified => {
            let (receiver, selector) = qualified_parts(f, statement)?;
            if f.tree.k(selector) != K::Call || value_args(f, selector).next().is_some() || f.tree.child(selector, K::LambdaArgument).is_some() {
                return None;
            }
            if !is_parameter_reference(f, literal, skip_parentheses(f, receiver)) {
                return None;
            }
            let name = callee_name(f, selector)?;
            resolves(f, name, b"isWhitespace", "kotlin.text.isWhitespace").then_some(true)
        }
        K::Binary => {
            if f.op_kind(statement) != T::LtEq {
                return None;
            }
            let left = f.tree.first_child(statement)?;
            let right = f.tree.last_child(statement)?;
            if f.tree.k(right) != K::CharConst || f.text(right) != b"' '" || f.tree.k(left) != K::NameRef {
                return None;
            }
            is_parameter_reference(f, literal, left).then_some(false)
        }
        _ => None,
    }
}

/// `KtPsiUtil`'s `skipParenthesizedExprDown`: parentheses only.
fn skip_parentheses(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Parenthesized {
        match f.tree.last_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

fn strip_backticks(t: &[u8]) -> &[u8] {
    t.strip_prefix(b"`").and_then(|t| t.strip_suffix(b"`")).unwrap_or(t)
}

/// Whether `e` names the literal's implicit `it` or its first declared parameter.
fn is_parameter_reference(f: &KtFile, literal: u32, e: u32) -> bool {
    if f.tree.k(e) != K::NameRef {
        return false;
    }
    // A backticked name is the same name (`` `it` `` is `it`, measured).
    let name = strip_backticks(f.text(e));
    match f.tree.child(literal, K::ValueParameterList) {
        None => name == b"it",
        Some(list) => f.tree.children(list).next().and_then(|p| f.name(p)).map(strip_backticks).is_some_and(|first| first == name && first != b"_"),
    }
}
