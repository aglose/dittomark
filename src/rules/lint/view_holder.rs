//! lint's `ViewHolderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewHolderDetector.java`.
//! Issues:
//! - ViewHolder: View Holder Candidates (kotlin-syntactic)
//!
//! lint visits every method named `getView` whose parameters are exactly `(int, View, ViewGroup)`
//! (`android.view.View`, `android.view.ViewGroup`; in Kotlin `Int`, not `Int?`, and either view
//! type nullable or not; no extension receiver, not `suspend`, which would add a parameter). It
//! walks everything inside the method (lambdas, local and anonymous classes included) for method
//! calls named `inflate` that have a receiver and at least one argument. If any of them has an
//! `if` or `when` anywhere above it (an elvis `?:` counts for its right side, which UAST turns
//! into an `if`), it reports nothing for the method; otherwise it reports every such call, at
//! the call with its receiver: "Unconditional layout inflation from view adapter: …".
//!
//! A function with context parameters (they are parameters of the JVM method), an `internal` member
//! (its JVM name is mangled) or one with `@JvmName` is not `getView` to lint.
//!
//! Quirks kept: the walk goes up through all parents, so a `getView` declared inside an `if`
//! sees every call as conditional; a `getView` of an object nested in another `getView` is
//! walked by both, and its calls are reported twice; a local function is not a method and is
//! not looked at.
//!
//! What greenlight decides from source: the parameter types by their names and the file's imports;
//! a receiver is there when the call is qualified (`a.inflate(…)`, `a?.inflate(…)`). An
//! unqualified `inflate(…)` has a receiver when it is a member or extension called on an
//! implicit `this`, and none when it is a top-level function: that needs resolution, so greenlight
//! reports nothing for a `getView` that contains one.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VIEW_HOLDER: RuleMeta = RuleMeta {
    id: "ViewHolder",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VIEW_HOLDER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MESSAGE: &str = "Unconditional layout inflation from view adapter: Should use View Holder pattern (use recycled view passed into this method as the second parameter) for smoother scrolling";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.name(n) != Some(b"getView") || !is_view_adapter_method(f, n) {
            return;
        }
        let mut found: Vec<(u32, u32)> = Vec::new();
        for c in f.tree.descendants(n) {
            if f.tree.k(c) != K::Call || callee_name(f, c) != Some(b"inflate") {
                continue;
            }
            if f.tree.child(c, K::ValueArgumentList).map_or(true, |l| f.tree.children(l).all(|a| f.tree.k(a) != K::ValueArgument)) && f.tree.child(c, K::LambdaArgument).is_none() {
                continue;
            }
            let qualified = f.tree.parent_of(c).filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && qualified_parts(f, p).map(|(_, s)| s) == Some(c));
            let Some(q) = qualified else {
                // Whether an unqualified call has a receiver needs resolution.
                return;
            };
            if is_conditional(f, c) {
                return;
            }
            found.push((c, f.span(q).0));
        }
        for (c, off) in found {
            out.report(&VIEW_HOLDER, c, off, MESSAGE);
        }
    }
}

/// `getView(int, View, ViewGroup)`, as a method (not a local function).
fn is_view_adapter_method(f: &KtFile, fun: u32) -> bool {
    if f.tree.parent_of(fun).is_some_and(|p| f.tree.k(p) == K::Block) || receiver_type(f, fun).is_some() || f.has_modifier(fun, Soft::Suspend) {
        return false;
    }
    // The light method lint sees: context parameters are parameters of it; an `internal`
    // function's name is mangled; `@JvmName` renames it (each measured: not reported).
    if f.tree.child(fun, K::ModifierList).is_some_and(|m| f.tree.child(m, K::ContextReceiverList).is_some()) || (f.has_modifier(fun, Soft::Internal) && f.tree.parent_of(fun).is_some_and(|p| f.tree.k(p) != K::File)) || f.has_annotation(fun, &[b"JvmName"]) {
        return false;
    }
    let mut params = value_params(f, fun);
    let (Some(a), Some(b), Some(c), None) = (params.next(), params.next(), params.next(), params.next()) else { return false };
    if [a, b, c].iter().any(|&p| f.has_modifier(p, Soft::Vararg)) {
        return false;
    }
    is_type(f, a, "kotlin.Int", false) && is_type(f, b, "android.view.View", true) && is_type(f, c, "android.view.ViewGroup", true)
}

/// Whether a parameter's declared type is the class `fq` (nullable only if allowed).
fn is_type(f: &KtFile, param: u32, fq: &str, nullable_ok: bool) -> bool {
    let Some(mut t) = declared_type(f, param) else { return false };
    if let Some(n) = f.tree.child(t, K::NullableType) {
        if !nullable_ok {
            return false;
        }
        t = n;
    }
    let Some(u) = f.tree.child(t, K::UserType) else { return false };
    if f.tree.child(u, K::TypeArgumentList).is_some() {
        return false;
    }
    // Segments from the last one back.
    let mut parts = fq.as_bytes().rsplit(|&b| b == b'.');
    let Some(last) = f.tree.child(u, K::NameRef) else { return false };
    if parts.next() != Some(f.text(last)) {
        return false;
    }
    match f.tree.child(u, K::UserType) {
        None => {
            if fq.starts_with("kotlin.") && !fq["kotlin.".len()..].contains('.') {
                // A default import: the simple name, unless imported from elsewhere.
                imported(f, f.text(last)).map_or(true, |p| p == fq.as_bytes())
            } else {
                refers_to(f, f.text(last), fq)
            }
        }
        Some(_) => {
            let mut inner = f.tree.child(u, K::UserType);
            while let Some(i) = inner {
                let Some(n) = f.tree.child(i, K::NameRef) else { return false };
                if parts.next() != Some(f.text(n)) {
                    return false;
                }
                inner = f.tree.child(i, K::UserType);
            }
            parts.next().is_none()
        }
    }
}

/// Whether an `if` or `when` (or the right side of an elvis) is anywhere above the call.
fn is_conditional(f: &KtFile, call: u32) -> bool {
    let mut child = call;
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::If | K::When => return true,
            K::Binary if f.op_kind(a) == T::Elvis && f.tree.last_child(a) == Some(child) => return true,
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    false
}
