//! Androidx compose animation and animation-core lint: the checks that ship inside the libraries'
//! AARs (`AnimationIssueRegistry`, `AnimationCoreIssueRegistry`), as shipped in compose 1.13.0.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/compose/animation
//! (`animation-lint`: `AnimatedContentDetector`, `CrossfadeDetector`, `SharedTransitionScopeDetector`,
//! `LookaheadAnimationVisualDebuggingDetector`; `animation-core-lint`: `TransitionDetector`,
//! `ArcAnimationSpecTypeDetector`), checked against the 1.13.0 `lint.jar`s, which are the oracle of
//! every fixture here (`lint-args` beside each).
//! Issues ported: UnusedContentLambdaTargetStateParameter, UnusedTargetStateInContentKeyLambda,
//! UnusedCrossfadeTargetStateParameter, UnusedSharedTransitionModifierParameter,
//! ConstantContentStateKeyInItemsCall, UnusedTransitionTargetStateParameter,
//! ArcAnimationSpecTypeIssue, DisallowLookaheadAnimationVisualDebug.
//!
//! Kotlin only. lint finds these calls by resolving them; greenlight goes by the callee's name and the
//! file's imports (`refers_to`), or a fully qualified call (and resolved types/calls for
//! `ConstantContentStateKeyInItemsCall`).
//!
//! Most of these issues are "the lambda does not use its parameter" (`findUnreferencedParameters`
//! in compose's lint utilities), which is syntax, with one exception: whether a nested lambda that
//! names no parameters has an implicit `it` of its own (and so hides the outer `it`) depends on the
//! function type the nested lambda is expected to have. Where the only uses of `it` are inside such
//! nested lambdas, greenlight cannot tell and reports nothing.

use super::composable::callee_is_composable;
use super::compose_runtime::shadowed;
use super::types::Typed;
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::{flag, DeclId, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::{Cache as SemCache, Cls, Local, Sem, Sig, SigKind};

pub const IMPLEMENTED: bool = true;

pub static UNUSED_CONTENT: RuleMeta = RuleMeta {
    id: "UnusedContentLambdaTargetStateParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_CONTENT_KEY: RuleMeta = RuleMeta {
    id: "UnusedTargetStateInContentKeyLambda",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_CROSSFADE: RuleMeta = RuleMeta {
    id: "UnusedCrossfadeTargetStateParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_SHARED_MODIFIER: RuleMeta = RuleMeta {
    id: "UnusedSharedTransitionModifierParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOOKAHEAD_DEBUG: RuleMeta = RuleMeta {
    id: "DisallowLookaheadAnimationVisualDebug",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    // `Severity.FATAL`.
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// `AnimationCoreIssueRegistry`.
pub static UNUSED_TRANSITION: RuleMeta = RuleMeta {
    id: "UnusedTransitionTargetStateParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ARC_SPEC_TYPE: RuleMeta = RuleMeta {
    id: "ArcAnimationSpecTypeIssue",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static CONSTANT_CONTENT_STATE_KEY: RuleMeta = RuleMeta {
    id: "ConstantContentStateKeyInItemsCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &UNUSED_CONTENT,
    &UNUSED_CONTENT_KEY,
    &UNUSED_CROSSFADE,
    &UNUSED_SHARED_MODIFIER,
    &CONSTANT_CONTENT_STATE_KEY,
    &LOOKAHEAD_DEBUG,
    &UNUSED_TRANSITION,
    &ARC_SPEC_TYPE,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ANIMATION: &str = "androidx.compose.animation";
const ANIMATION_CORE: &str = "androidx.compose.animation.core";

/// `AnimatedContent(targetState, modifier, transitionSpec, contentAlignment, label, contentKey, content)`.
const ANIMATED_CONTENT: &[&[u8]] = &[b"targetState", b"modifier", b"transitionSpec", b"contentAlignment", b"label", b"contentKey", b"content"];
/// `Transition<S>.AnimatedContent(modifier, transitionSpec, contentAlignment, contentKey, content)`.
const TRANSITION_ANIMATED_CONTENT: &[&[u8]] = &[b"modifier", b"transitionSpec", b"contentAlignment", b"contentKey", b"content"];
/// `Transition<S>.animateFloat(transitionSpec, label, targetValueByState)` and its siblings.
const ANIMATE: &[&[u8]] = &[b"transitionSpec", b"label", b"targetValueByState"];
/// `Transition<S>.animateValue(typeConverter, transitionSpec, label, targetValueByState)`.
const ANIMATE_VALUE: &[&[u8]] = &[b"typeConverter", b"transitionSpec", b"label", b"targetValueByState"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, call: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, call) else { return };
        // Every name of interest starts with one of these letters; most calls stop here.
        match name.first() {
            Some(b'A' | b'C' | b'S' | b'L' | b'a') => {}
            _ => return,
        }
        match name {
            b"AnimatedContent" => animated_content(f, call, out),
            b"Crossfade" => {
                if !is_call_to(f, call, name, ANIMATION, true) {
                    return;
                }
                // `node.valueArguments.filterIsInstance<ULambdaExpression>().firstOrNull()`: the
                // first argument, in source order, that is a lambda, whatever parameter it is for.
                let first = value_args(f, call)
                    .filter_map(|a| arg_expression(f, a))
                    .chain(f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).filter_map(|a| f.tree.first_child(a)))
                    .map(|e| unannotated(f, e))
                    .find(|&e| f.tree.k(e) == K::Lambda);
                if let Some(lambda) = first {
                    report_unreferenced(f, call, lambda, &UNUSED_CROSSFADE, None, out);
                }
            }
            b"SharedTransitionScope" => {
                if !is_call_to(f, call, name, ANIMATION, false) {
                    return;
                }
                if let Some(lambda) = lambda_for(f, call, &[b"content"], b"content") {
                    report_unreferenced(
                        f,
                        call,
                        lambda,
                        &UNUSED_SHARED_MODIFIER,
                        Some("Supplied Modifier parameter should be used on the top most Composable. Otherwise, consider using `SharedTransitionLayout`."),
                        out,
                    );
                }
            }
            b"LookaheadAnimationVisualDebugging" | b"CustomizedLookaheadAnimationVisualDebugging" => {
                if !is_call_to(f, call, name, ANIMATION, false) {
                    return;
                }
                // `context.getLocation(node)` of a call: the call with its receiver.
                out.report(
                    &LOOKAHEAD_DEBUG,
                    call,
                    call_start(f, call),
                    "LookaheadAnimationVisualDebugging and CustomizedLookaheadAnimationVisualDebugging are disallowed in production code.",
                );
            }
            b"ArcAnimationSpec" => arc_animation_spec(f, call, out),
            b"animateValue" | b"animateFloat" | b"animateDp" | b"animateOffset" | b"animateSize" | b"animateIntOffset" | b"animateInt" | b"animateIntSize" | b"animateRect" | b"animateColor" => {
                // lint asks for any call on a `Transition<S>` whose name starts with `animate` and
                // takes a lambda of `(S) -> …`. Without types, greenlight knows the ones the library
                // itself declares: an `animate*` imported from animation-core (`animateColor` from
                // animation) that is given a lambda for `targetValueByState` can only be the
                // `Transition` extension (`InfiniteTransition`'s take no lambda), and that lambda's
                // one parameter is the `S` of the receiver. Its `transitionSpec` lambda has no value
                // parameter, so it never matches (measured).
                let (pkg, params) = match name {
                    b"animateColor" => (ANIMATION, ANIMATE),
                    b"animateValue" => (ANIMATION_CORE, ANIMATE_VALUE),
                    _ => (ANIMATION_CORE, ANIMATE),
                };
                // Cheap test first: is there a lambda where `targetValueByState` goes?
                let Some(lambda) = lambda_for(f, call, params, b"targetValueByState") else { return };
                if !is_call_to(f, call, name, pkg, true) {
                    return;
                }
                report_unreferenced(f, call, lambda, &UNUSED_TRANSITION, None, out);
            }
            _ => {}
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        if out.is_enabled(&CONSTANT_CONTENT_STATE_KEY) {
            check_constant_content_state_key(cx, call, out);
        }
    }
}

/// `AnimatedContentDetector`.
fn animated_content(f: &KtFile, call: u32, out: &mut Sink) {
    if !is_call_to(f, call, b"AnimatedContent", ANIMATION, true) {
        return;
    }
    // Two functions have this name: `AnimatedContent(targetState, …)` and the extension
    // `Transition<S>.AnimatedContent(…)`. It is the extension when the call has a receiver (other
    // than the package), or when nothing is passed for `targetState`, which the other requires
    // (the receiver is then implicit).
    let extension = match receiver_of(f, call) {
        Some(r) => f.text(r) != ANIMATION.as_bytes(),
        None => match value_args(f, call).next() {
            Some(first) => is_named_arg(f, first) && !value_args(f, call).any(|a| arg_name(f, a) == Some(b"targetState")),
            None => true,
        },
    };
    if extension {
        // A quirk of lint on this extension function (measured): `computeKotlinArgumentMapping`
        // pairs each argument with the parameter *before* its own. So the `content` lambda is
        // checked as if it were `contentKey`, and reported under that issue; the real `contentKey`
        // lambda is paired with `contentAlignment` and never checked.
        if let Some(lambda) = lambda_for(f, call, TRANSITION_ANIMATED_CONTENT, b"content") {
            report_unreferenced(f, call, lambda, &UNUSED_CONTENT_KEY, None, out);
        }
        return;
    }
    if let Some(lambda) = lambda_for(f, call, ANIMATED_CONTENT, b"content") {
        report_unreferenced(f, call, lambda, &UNUSED_CONTENT, None, out);
    }
    if let Some(lambda) = lambda_for(f, call, ANIMATED_CONTENT, b"contentKey") {
        report_unreferenced(f, call, lambda, &UNUSED_CONTENT_KEY, None, out);
    }
}

/// `ArcAnimationSpecTypeDetector`: `ArcAnimationSpec<T>(…)` with an explicit `T` that is not one
/// of the 2D types (`typeArg.canonicalText`, which expands a type alias). greenlight reports where the
/// written `T` cannot be an alias of one of them: a Kotlin built-in type, a type parameter of an
/// enclosing declaration, or a class imported (or written) from an `androidx.compose` package.
/// Any other type (a class of the project, a star import) is left out.
fn arc_animation_spec(f: &KtFile, call: u32, out: &mut Sink) {
    let Some(type_args) = f.tree.child(call, K::TypeArgumentList) else { return };
    let Some(projection) = f.tree.first_child(type_args) else { return };
    let Some(type_ref) = f.tree.child(projection, K::TypeReference) else { return };
    let mut ty = f.tree.first_child(type_ref);
    if let Some(t) = ty.filter(|&t| f.tree.k(t) == K::NullableType) {
        ty = f.tree.first_child(t);
    }
    let Some(ut) = ty.filter(|&t| f.tree.k(t) == K::UserType) else { return };
    // The class's name without its type arguments.
    let end = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last().map(|c| f.span(c).1);
    let Some(end) = end else { return };
    let name = &f.src[f.span(ut).0 as usize..end as usize];
    const PREFERRED: &[&str] = &["androidx.compose.ui.geometry.Offset", "androidx.compose.ui.unit.IntOffset", "androidx.compose.ui.unit.DpOffset"];
    let not_preferred = if name.contains(&b'.') {
        !PREFERRED.iter().any(|p| p.as_bytes() == name) && (name.starts_with(b"androidx.compose.") || name.starts_with(b"kotlin."))
    } else if PREFERRED.iter().any(|p| refers_to_type(f, name, p)) {
        false
    } else if let Some(path) = imported(f, name) {
        // An explicit import (an alias rules it out: it could rename one of the three).
        path.starts_with(b"androidx.compose.") && imports(f).any(|i| !i.star && i.alias.is_none() && i.path == path && i.last() == name)
    } else {
        is_builtin(f, name) || is_type_parameter(f, call, name)
    };
    if !not_preferred {
        return;
    }
    if !is_call_to(f, call, b"ArcAnimationSpec", ANIMATION_CORE, false) {
        return;
    }
    // `context.getNameLocation(node)`: the callee's name.
    out.report(
        &ARC_SPEC_TYPE,
        call,
        f.span(call).0,
        "Arc animation is intended for 2D values such as Offset, IntOffset or DpOffset.\nOtherwise, the animation might not be what you expect.",
    );
}

/// A Kotlin built-in type, as the name resolves in this file.
fn is_builtin(f: &KtFile, name: &[u8]) -> bool {
    const BUILTINS: &[&str] = &[
        "kotlin.Any", "kotlin.Boolean", "kotlin.Byte", "kotlin.Char", "kotlin.Double", "kotlin.Float", "kotlin.Int", "kotlin.Long",
        "kotlin.Short", "kotlin.String", "kotlin.Number", "kotlin.Unit", "kotlin.Pair", "kotlin.Triple", "kotlin.collections.List",
        "kotlin.collections.Map", "kotlin.collections.Set",
    ];
    BUILTINS.iter().any(|b| b.rsplit('.').next().is_some_and(|last| last.as_bytes() == name) && refers_to_type(f, name, b))
}

/// Whether `name` is a type parameter of a function or class around `at`.
fn is_type_parameter(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let mut cur = f.tree.parent_of(at);
    while let Some(n) = cur {
        if matches!(f.tree.k(n), K::Fun | K::Class | K::Property) {
            if let Some(list) = f.tree.child(n, K::TypeParameterList) {
                if f.tree.children(list).any(|p| f.name(p) == Some(name)) {
                    return true;
                }
            }
        }
        cur = f.tree.parent_of(n);
    }
    false
}

// --- findUnreferencedParameters ----------------------------------------------------------------

const UNUSED_TARGET_STATE: &str = "Target state parameter `";

/// `findUnreferencedParameters` and the report every caller makes of it: one finding per
/// parameter of the lambda that its body does not mention, at the parameter, or at the lambda
/// when the parameter is the implicit `it` (each lambda checked here is expected to take one
/// parameter, so it has an `it` when it names none).
fn report_unreferenced(f: &KtFile, call: u32, lambda: u32, issue: &'static RuleMeta, message: Option<&str>, out: &mut Sink) {
    let Some(literal) = f.tree.child(lambda, K::FunctionLiteral) else { return };
    let mut report = |at: u32, name: &[u8]| {
        let msg = match message {
            Some(m) => m.to_string(),
            None => format!("{UNUSED_TARGET_STATE}{}` is not used", String::from_utf8_lossy(name)),
        };
        out.report(issue, call, at, msg);
    };
    let Some(list) = f.tree.child(literal, K::ValueParameterList) else {
        // No parameters named: the one parameter is the implicit `it`.
        if referenced(f, literal, b"it") == Some(false) {
            report(f.span(lambda).0, b"it");
        }
        return;
    };
    for p in f.tree.children(list) {
        // "Ignore parameters with a destructuring declaration instead of a named parameter".
        if f.tree.k(p) != K::ValueParameter || f.tree.child(p, K::DestructuringDeclaration).is_some() {
            continue;
        }
        let Some(name) = f.name(p) else { continue };
        if referenced(f, literal, name) == Some(false) {
            report(f.span(p).0, name);
        }
    }
}

/// The name a `KtSimpleNameExpression` inside the lambda refers by (`getReferencedName`): a name
/// reference (a callee, a type's name, a named argument's name, a `$name` in a string), an infix
/// call's operation reference, or a label.
fn referenced_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    let t = match f.tree.k(n) {
        K::NameRef | K::OperationRef => f.text(n),
        K::LabelQualifier => {
            let t = f.text(n);
            t.strip_prefix(b"@").or_else(|| t.strip_suffix(b"@")).unwrap_or(t)
        }
        _ => return None,
    };
    if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
        Some(&t[1..t.len() - 1])
    } else {
        Some(t)
    }
}

/// `LambdaParameterVisitor.isParameterReferenced`: whether a name is mentioned inside a lambda
/// somewhere no nested lambda hides it. `None` when that depends on a nested lambda's type.
fn referenced(f: &KtFile, literal: u32, name: &[u8]) -> Option<bool> {
    let mut unsure = false;
    for n in f.tree.descendants(literal) {
        if referenced_name(f, n) != Some(name) {
            continue;
        }
        // "Find lambdas that shadow this parameter name": a lambda between here and the outer one
        // that has a (non-destructuring) parameter of the same name, or an implicit `it` when the
        // name is `it`.
        let mut hidden = false;
        let mut maybe_hidden = false;
        let mut cur = f.tree.parent_of(n);
        while let Some(c) = cur {
            if c == literal {
                break;
            }
            if f.tree.k(c) == K::FunctionLiteral {
                match f.tree.child(c, K::ValueParameterList) {
                    Some(list) => {
                        let shadows = f.tree.children(list).any(|p| {
                            f.tree.k(p) == K::ValueParameter && f.tree.child(p, K::DestructuringDeclaration).is_none() && f.name(p) == Some(name)
                        });
                        if shadows {
                            hidden = true;
                            break;
                        }
                    }
                    None if name == b"it" => match implicit_it(f, c) {
                        Some(true) => {
                            hidden = true;
                            break;
                        }
                        Some(false) => {}
                        None => maybe_hidden = true,
                    },
                    None => {}
                }
            }
            cur = f.tree.parent_of(c);
        }
        if hidden {
            continue;
        }
        if !maybe_hidden {
            return Some(true);
        }
        unsure = true;
    }
    if unsure {
        None
    } else {
        Some(false)
    }
}

/// Whether a lambda that names no parameters has an implicit `it`: it does when the function type
/// it is expected to have takes exactly one parameter. That is known from syntax only for the
/// initializer of a variable: no declared type means no parameters, a declared function type says
/// how many. For a lambda passed to a call it takes resolving the call: `None`.
fn implicit_it(f: &KtFile, literal: u32) -> Option<bool> {
    let lambda = f.tree.parent_of(literal)?;
    let holder = f.tree.parent_of(lambda)?;
    if f.tree.k(holder) != K::Property || initializer(f, holder) != Some(lambda) {
        return None;
    }
    let Some(ty) = declared_type(f, holder) else { return Some(false) };
    let function_type = f.tree.child(ty, K::FunctionType)?;
    let params = f.tree.child(function_type, K::ValueParameterList)?;
    Some(f.tree.children(params).count() == 1)
}

// --- calls and their arguments ------------------------------------------------------------------

/// The receiver of a call that is the selector of `receiver.call(…)` or `receiver?.call(…)`.
fn receiver_of(f: &KtFile, call: u32) -> Option<u32> {
    let parent = f.tree.parent_of(call)?;
    if !matches!(f.tree.k(parent), K::DotQualified | K::SafeQualified) {
        return None;
    }
    let (receiver, selector) = qualified_parts(f, parent)?;
    (selector == call).then_some(receiver)
}

/// Where lint's `getLocation` of a call starts: the call with its receiver, if it has one.
fn call_start(f: &KtFile, call: u32) -> u32 {
    match receiver_of(f, call) {
        Some(_) => f.span(f.tree.parent_of(call).unwrap_or(call)).0,
        None => f.span(call).0,
    }
}

/// Whether a call of `name` is a call of the function (or constructor) `package.name`: written
/// with the package in front, or by the file's imports (also an extension function called on a
/// receiver, when `extension`).
fn is_call_to(f: &KtFile, call: u32, name: &[u8], package: &str, extension: bool) -> bool {
    if let Some(r) = receiver_of(f, call) {
        if f.text(r) == package.as_bytes() {
            return true;
        }
        if !extension {
            return false;
        }
    }
    refers_to(f, name, &format!("{package}.{}", String::from_utf8_lossy(name))) && !shadowed(f, call, name)
}

/// The name a value argument is passed by, if it is named.
fn arg_name<'a>(f: &KtFile<'a>, arg: u32) -> Option<&'a [u8]> {
    f.tree.child(arg, K::ValueArgumentName).map(|n| f.text(n))
}

/// The lambda passed for the parameter `want` of a function whose parameters are `params`, as
/// Kotlin pairs arguments with parameters: by name, else by position, and a trailing lambda for
/// the last parameter. Only a lambda written right there counts (`expression is
/// ULambdaExpression`): not one in parentheses, labelled, or held in a variable.
fn lambda_for(f: &KtFile, call: u32, params: &[&[u8]], want: &[u8]) -> Option<u32> {
    let mut found = None;
    for c in f.tree.children(call) {
        match f.tree.k(c) {
            K::ValueArgumentList => {
                for (i, a) in f.tree.children(c).filter(|&a| f.tree.k(a) == K::ValueArgument).enumerate() {
                    let is_it = match arg_name(f, a) {
                        Some(n) => n == want,
                        None => params.get(i).is_some_and(|p| *p == want),
                    };
                    if is_it {
                        found = arg_expression(f, a);
                    }
                }
            }
            K::LambdaArgument => {
                if params.last().is_some_and(|p| *p == want) {
                    found = f.tree.first_child(c);
                }
            }
            _ => {}
        }
    }
    found.map(|e| unannotated(f, e)).filter(|&e| f.tree.k(e) == K::Lambda)
}

/// An expression without the annotations in front of it: UAST drops them, so `@Composable { … }`
/// is a `ULambdaExpression` (measured: reported at the lambda, after the annotation). A label is
/// kept (`l@{ … }` is a `ULabeledExpression`, and not reported).
fn unannotated(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Annotated {
        match f.tree.last_child(e) {
            Some(c) => e = c,
            None => break,
        }
    }
    e
}

// --- ConstantContentStateKeyInItemsCall (SharedTransitionScopeDetector) ------------------------

fn sig_package<'a>(cx: &'a Typed, sig: &'a Sig) -> &'a str {
    if !sig.member {
        return &sig.owner;
    }
    if let Some(id) = sig.decl {
        return &cx.sem.w.files[id.0 as usize].package;
    }
    let mut cur: &str = &sig.owner;
    while let Some((before, last)) = cur.rsplit_once('.') {
        if cx.sem.w.cp.class(before).is_some_and(|c| c.nested.iter().any(|n| &**n == last)) {
            cur = before;
        } else {
            return before;
        }
    }
    ""
}

fn check_constant_content_state_key(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    if callee_name(f, call) != Some(b"rememberSharedContentState") {
        return;
    }
    let Ok(callees) = cx.callees(call) else { return };
    if callees.is_empty() {
        return;
    }
    let is_remember_state = callees.iter().all(|c| {
        c.sig.kind == SigKind::Fun
            && &*c.sig.name == "rememberSharedContentState"
            && sig_package(cx, &c.sig) == ANIMATION
    });
    if !is_remember_state {
        return;
    }

    // Parameter 0 (`key`) must evaluate to a non-null constant (`keyArg?.evaluate() != null`).
    let mut key_arg: Option<u32> = None;
    for c in &callees {
        let Some(args) = cx.arguments(call, c) else { return };
        let Some(&(expr, _)) = args.iter().find(|&&(_, idx)| idx == 0) else { return };
        match key_arg {
            None => key_arg = Some(expr),
            Some(prev) if prev == expr => {}
            Some(_) => return,
        }
    }
    let Some(key_expr) = key_arg else { return };
    if !is_constant_expr(cx.sem, key_expr, 0) {
        return;
    }

    // 1st enclosing UCallExpression: `sharedElement` or `sharedBounds` in `androidx.compose.animation`.
    let Some(parent_call) = f.tree.ancestor(call, &[K::Call]) else { return };
    let Ok(parent_callees) = cx.callees(parent_call) else { return };
    if parent_callees.is_empty()
        || !parent_callees.iter().all(|c| {
            c.sig.kind == SigKind::Fun
                && matches!(&*c.sig.name, "sharedElement" | "sharedBounds")
                && sig_package(cx, &c.sig) == ANIMATION
        })
    {
        return;
    }

    // 2nd enclosing UCallExpression: must resolve to a `@Composable` method.
    let Some(grand_call) = f.tree.ancestor(parent_call, &[K::Call]) else { return };
    let Ok(grand_callees) = cx.callees(grand_call) else { return };
    if grand_callees.is_empty()
        || !grand_callees.iter().all(|c| callee_is_composable(cx, c) == Some(true))
    {
        return;
    }

    // 3rd enclosing UCallExpression: `items` or `itemsIndexed` in an `androidx.*foundation*` package.
    let Some(great_grand_call) = f.tree.ancestor(grand_call, &[K::Call]) else { return };
    let Ok(great_callees) = cx.callees(great_grand_call) else { return };
    if great_callees.is_empty()
        || !great_callees.iter().all(|c| {
            let pkg = sig_package(cx, &c.sig);
            c.sig.kind == SigKind::Fun
                && matches!(&*c.sig.name, "items" | "itemsIndexed")
                && pkg.starts_with("androidx")
                && pkg.contains("foundation")
        })
    {
        return;
    }

    out.report(
        &CONSTANT_CONTENT_STATE_KEY,
        call,
        call_start(f, call),
        "Each Composable within a LazyList `items` call should have unique content state keys. Make sure to either associate a unique key related to the item's data, or simply append the item's index to the key.",
    );
}

/// Conservative approximation of UAST `UExpression.evaluate() != null` for compile-time and
/// immutable-`val` constant expressions.
fn is_constant_expr(sem: &mut Sem, expr: u32, depth: u8) -> bool {
    if depth > 16 {
        return false;
    }
    let f = sem.f;
    let tree = f.tree;
    let e = deparenthesize(f, expr);
    match tree.k(e) {
        K::IntConst | K::FloatConst | K::BoolConst | K::CharConst => true,
        K::StringTemplate => tree.children(e).all(|c| match tree.k(c) {
            K::LiteralStringEntry | K::EscapeStringEntry => true,
            K::ShortTemplateEntry | K::LongTemplateEntry => {
                tree.first_child(c).is_some_and(|inner| is_constant_expr(sem, inner, depth + 1))
            }
            _ => false,
        }),
        K::Prefix => {
            matches!(f.op_kind(e), T::Plus | T::Minus | T::Excl)
                && tree.last_child(e).is_some_and(|inner| is_constant_expr(sem, inner, depth + 1))
        }
        K::Binary => {
            let op_ok = matches!(
                f.op_kind(e),
                T::Plus
                    | T::Minus
                    | T::Mul
                    | T::Div
                    | T::Perc
                    | T::AndAnd
                    | T::OrOr
                    | T::EqEq
                    | T::ExclEq
                    | T::Lt
                    | T::LtEq
                    | T::Gt
                    | T::GtEq
            );
            if !op_ok {
                return false;
            }
            let (Some(lhs), Some(rhs)) = (tree.first_child(e), tree.last_child(e)) else { return false };
            lhs != rhs && is_constant_expr(sem, lhs, depth + 1) && is_constant_expr(sem, rhs, depth + 1)
        }
        K::NameRef => {
            let name = f.text(e);
            match sem.resolve_value(e, name) {
                Val::Local(Local::Var(prop)) => {
                    f.own_token(prop, T::Var).is_none()
                        && tree.child(prop, K::PropertyDelegate).is_none()
                        && initializer(f, prop).is_some_and(|init| is_constant_expr(sem, init, depth + 1))
                }
                Val::Member(m) if m.sig.kind == SigKind::Prop => {
                    m.sig.decl.is_some_and(|id| is_constant_decl_prop(sem, id, depth + 1))
                }
                Val::Top(sigs) if sigs.len() == 1 && sigs[0].kind == SigKind::Prop => {
                    sigs[0].decl.is_some_and(|id| is_constant_decl_prop(sem, id, depth + 1))
                }
                _ => false,
            }
        }
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, e) else { return false };
            if tree.k(sel) != K::NameRef {
                return false;
            }
            let prop_name = f.text_str(sel).trim_matches('`');
            resolve_qualified_prop_decl(sem, recv, prop_name)
                .is_some_and(|id| is_constant_decl_prop(sem, id, depth + 1))
        }
        _ => false,
    }
}

fn is_constant_decl_prop(sem: &mut Sem, id: DeclId, depth: u8) -> bool {
    let d = sem.w.decl(id);
    if d.flags & (flag::VAR | flag::OPEN | flag::ABSTRACT | flag::OVERRIDE | flag::GETTER | flag::DELEGATED | flag::CTOR_PROP) != 0 {
        return false;
    }
    let other_fs = &sem.w.files[id.0 as usize];
    let prop_node = d.node;
    if other_fs.file == sem.fs.file {
        initializer(sem.f, prop_node).is_some_and(|init| is_constant_expr(sem, init, depth))
    } else {
        let mut ws = KtWorkspace::default();
        ws.parse(&other_fs.src);
        let other_f = KtFile::new("", &other_fs.src, &ws.lexed, &ws.tree);
        let Some(init) = initializer(&other_f, prop_node) else { return false };
        let mut tmp_cache = SemCache::default();
        let mut other_sem = Sem::new(&other_f, sem.w, other_fs, &mut tmp_cache);
        is_constant_expr(&mut other_sem, init, depth)
    }
}

fn resolve_qualified_prop_decl(sem: &mut Sem, recv: u32, prop_name: &str) -> Option<DeclId> {
    match sem.qualifier(recv) {
        Qual::Value => {
            let t = sem.type_of(recv);
            if !matches!(t, Ty::Class { .. }) {
                return None;
            }
            let (mems, _) = sem.members(&t, prop_name);
            mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl)
        }
        Qual::Class(fq) => {
            let t = sem.self_type(&fq);
            let (mems, _) = sem.members(&t, prop_name);
            if let Some(id) = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl) {
                return Some(id);
            }
            let Cls::Proj(cid) = sem.class(&fq)? else { return None };
            let comp_fq = {
                let fs = &sem.w.files[cid.0 as usize];
                let d = &fs.decls[cid.1 as usize];
                d.children
                    .iter()
                    .copied()
                    .find(|&k| fs.decls[k as usize].kind == DeclKind::Companion)
                    .map(|k| fs.decls[k as usize].fq.clone())
            }?;
            let ct = sem.self_type(&comp_fq);
            let (cmems, _) = sem.members(&ct, prop_name);
            cmems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl)
        }
        Qual::Package(pkg) => {
            let tops = sem.w.top_level(&pkg, prop_name);
            let mut props = tops.iter().copied().filter(|&id| sem.w.decl(id).kind == DeclKind::Prop);
            match (props.next(), props.next()) {
                (Some(id), None) => Some(id),
                _ => None,
            }
        }
        Qual::Unknown(_) => None,
    }
}
