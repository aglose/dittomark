//! lint's `CheckResultDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CheckResultDetector.kt`.
//! Issues:
//! - CheckResult: Ignoring results (kotlin-semantic)
//! - UseCheckPermission: Using the result of check permission calls (kotlin-semantic)
//!
//! A check of the second pass (`types`): a call whose value is not used, of a function that
//! `@CheckResult` or a `@CheckReturnValue` says must be used. The annotation may be on the
//! function, on a function it overrides, on its class or an outer class, on its file or its
//! package (`types::Typed::context`), in a class file, in the SDK's external annotations, or in
//! the project's source; `@CanIgnoreReturnValue` nearer by takes it back, and
//! `@Contract(pure = true)` counts as one. lint reports once for each annotation that asks.
//!
//! Whether the value is used is lint's `isExpressionValueUnused`, on Kotlin's tree as UAST
//! shapes it: a statement of a block that is not the block's last, or the last where the
//! block's own value goes nowhere (a function's body, an `if`, `try`, loop or `when` that is
//! itself unused, a lambda typed as returning `Unit`).
//!
//! Silent where the answer is not known: a callee the resolver cannot name or whose overloads
//! disagree, a lambda whose result type its own body decides (`run { … }`), an annotation whose
//! class is not on the classpath.

use super::types::{Callee, LambdaResult, Origin as From, Typed};
use crate::classpath::AnnValue;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static CHECK_RESULT: RuleMeta = RuleMeta {
    id: "CheckResult",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_CHECK_PERMISSION: RuleMeta = RuleMeta {
    id: "UseCheckPermission",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CHECK_RESULT, &USE_CHECK_PERMISSION];

/// What this check leaves to lint, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `CheckResultDetector.applicableAnnotations`.
const ANNOTATIONS: &[&str] = &["CheckResult", "CheckReturnValue", "CanIgnoreReturnValue", "org.jetbrains.annotations.Contract"];

/// Those of them that ask for a result to be used.
const ASKING: &[&str] = &["CheckResult", "CheckReturnValue", "org.jetbrains.annotations.Contract"];

#[derive(Default)]
pub struct Check;

/// The expression whose value `e`'s is, and what it is written in: a call's value is its
/// qualified expression's; parentheses and annotations are no use of it.
fn holder(f: &KtFile, e: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    let mut prev = e;
    let mut curr = tree.parent_of(prev)?;
    loop {
        let through = match tree.k(curr) {
            K::DotQualified | K::SafeQualified => tree.last_child(curr) == Some(prev),
            K::Parenthesized | K::Annotated => true,
            _ => false,
        };
        if !through {
            return Some((prev, curr));
        }
        prev = curr;
        curr = tree.parent_of(curr)?;
    }
}

/// lint's `isExpressionValueUnused` for the expression `e`. `None`: not known.
fn value_unused(cx: &mut Typed, e: u32) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    let (prev, curr) = holder(f, e)?;
    match tree.k(curr) {
        K::Block => {
            let last = tree.last_child(curr) == Some(prev);
            let holder = tree.parent_of(curr)?;
            let kind = tree.k(holder);
            if kind == K::WhenEntry {
                // A `when` branch's block is a list of expressions to UAST, not a block: only
                // its last is looked at, as the branch's value.
                return if last { value_unused(cx, tree.parent_of(holder)?) } else { Some(false) };
            }
            if !last {
                return Some(true);
            }
            match kind {
                K::FunctionLiteral => match cx.lambda_result(tree.parent_of(holder)?)? {
                    LambdaResult::Unit => Some(true),
                    LambdaResult::Value | LambdaResult::Suspend | LambdaResult::SamConstructor => Some(false),
                },
                K::Fun => {
                    // A member or top-level function's body. A local or anonymous function
                    // is a lambda to UAST: unused when it returns `Unit`.
                    let declared = tree.parent_of(holder).is_some_and(|p| matches!(tree.k(p), K::ClassBody | K::File));
                    Some(declared || return_type(f, holder).is_none_or(|t| f.text(t) == b"Unit"))
                }
                K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor => Some(true),
                K::Then | K::Else | K::Body | K::Catch | K::Finally => value_unused(cx, tree.parent_of(holder)?),
                K::Try => value_unused(cx, holder),
                _ => None,
            }
        }
        // A branch without braces: the `if`'s value.
        K::Then | K::Else => value_unused(cx, tree.parent_of(curr)?),
        // `x -> call()`: the `when`'s value. (A condition is in a node of its own.)
        K::WhenEntry => value_unused(cx, tree.parent_of(curr)?),
        // An argument, an operand, an initializer, an expression body, a loop's body without
        // braces: used, or at least not a statement of a block.
        _ => Some(false),
    }
}

/// What lint reports for a call of `callee`: for each annotation that asks, whether the issue
/// is `UseCheckPermission` and the message. `None`: not known.
fn asked(cx: &mut Typed, call: u32, written: &str, callee: &Callee) -> Option<Vec<(bool, String)>> {
    let sig = &callee.sig;
    // A function called by another name (an import's alias, `invoke` on a value): which name
    // lint's message has is not known.
    if &*sig.name != written {
        return None;
    }
    match sig.kind {
        SigKind::Fun => {}
        SigKind::Ctor => return Some(Vec::new()),
        SigKind::Prop => return None,
    }
    // Nothing to use: a function declared to return `Unit` (Java's `void`), and a call whose
    // type lint sees as `java.lang.Void` (`Nothing`). A type parameter that this call makes
    // `Unit` is still reported (`generic(Unit)`).
    let void = |t: &Ty| matches!(ty::fq_of(t), Some("kotlin.Nothing" | "java.lang.Void"));
    match &sig.ret {
        Ty::Class { fq, .. } => {
            if &**fq == "kotlin.Unit" || void(&sig.ret) {
                return Some(Vec::new());
            }
        }
        Ty::Unknown => return None,
        // A type parameter: what this call makes of it.
        _ => match cx.sem.call_type(call) {
            Ty::Unknown => return None,
            t if void(&t) => return Some(Vec::new()),
            _ => {}
        },
    }
    let context = cx.context(callee)?;
    if context.is_empty() {
        return Some(Vec::new());
    }
    let infos = cx.relevant(&context, ANNOTATIONS)?;
    let ignorable = |fq: &str| fq.ends_with(".CanIgnoreReturnValue");
    // lint's order among the annotations of several overridden methods is not modelled.
    if infos.iter().any(|i| ignorable(i.fq())) && infos.iter().any(|i| i.unordered) {
        return None;
    }
    let mut out = Vec::new();
    for (at, info) in infos.iter().enumerate() {
        if ignorable(info.fq()) {
            continue;
        }
        if info.fq() == "org.jetbrains.annotations.Contract" {
            match info.ann.value("pure") {
                Some(AnnValue::Bool(true)) => {}
                Some(AnnValue::Bool(false)) | None => continue,
                Some(_) => return None,
            }
        }
        // A class's or package's `@CheckReturnValue` is for its own methods, not for those of
        // its subclasses.
        if info.origin != From::Method {
            if info.external() {
                return None;
            }
            if info.inherited {
                continue;
            }
        }
        if infos[..at].iter().any(|closer| ignorable(closer.fq())) {
            continue;
        }
        let name = &*sig.name;
        let suggested = match info.ann.value("suggest") {
            None => None,
            Some(AnnValue::Str(s)) => Some(&**s),
            Some(_) => return None,
        };
        let mut message = format!("The result of `{name}` is not used");
        if let Some(s) = suggested {
            message = format!("The result of `{name}` is not used; did you mean to call `{s}`?");
        } else if name == "intersect" && sig.member && &*sig.owner == "android.graphics.Rect" {
            message.push_str(". If the rectangles do not intersect, no change is made and the original rectangle is not modified. These methods return false to indicate that this has happened.");
        }
        out.push((name.starts_with("check") && name.contains("Permission"), message));
    }
    Some(out)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ASKING]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        // Most calls are an argument, an operand or an initializer: used, whatever they call.
        if !holder(f, call).is_some_and(|(_, in_what)| matches!(tree.k(in_what), K::Block | K::Then | K::Else | K::WhenEntry)) {
            return;
        }
        let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        let written = f.text_str(callee).trim_matches('`');
        // No declaration of this name is asked to have its result used: nothing to resolve.
        if !cx.may_be_annotated(written, ASKING) {
            return;
        }
        // In a test, lint lets a call go whose failing is the point (`expectsSideEffect`: a
        // `fail()` after it, `assertThrows { … }`, a mock being set up); that is not ported,
        // so tests are left alone.
        if cx.is_test_source() {
            return;
        }
        if value_unused(cx, call) != Some(true) {
            return;
        }
        let Some(reports) = cx.for_all_callees(call, |cx, callee| asked(cx, call, written, callee)) else { return };
        // lint's place for a call is its qualified expression's.
        let mut at = call;
        while let Some(p) = tree.parent_of(at) {
            if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
                at = p;
            } else {
                break;
            }
        }
        for (permission, message) in reports {
            out.report(if permission { &USE_CHECK_PERMISSION } else { &CHECK_RESULT }, call, f.span(at).0, message);
        }
    }
}
