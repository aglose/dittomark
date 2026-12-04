//! Androidx compose foundation lint: the checks that ship inside the library's AAR
//! (`FoundationIssueRegistry`), as shipped in compose foundation 1.13.0.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/compose/foundation/foundation-lint/src/main/java/androidx/compose/foundation/lint
//! (`NonLambdaOffsetModifierDetector`, `BoxWithConstraintsDetector`, `TextFieldBufferAppendDetector`),
//! checked against the 1.13.0 `lint.jar`, the oracle of every fixture here (`lint-args` beside each).
//! Issues ported: UseOfNonLambdaOffsetOverload. The rest are in `UNPORTED`.
//!
//! Kotlin only. lint resolves the call and the declarations the arguments name, and asks for their
//! types; lintel reads the types where the source spells them out or where a library function with
//! a known return type produces them (see `UseOfNonLambdaOffsetOverload` below), and leaves the
//! rest out (a miss, never a guess).

use crate::rules::lint::chrome_os_source::{resolve_local, type_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USE_OF_NON_LAMBDA_OFFSET_OVERLOAD: RuleMeta = RuleMeta {
    id: "UseOfNonLambdaOffsetOverload",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USE_OF_NON_LAMBDA_OFFSET_OVERLOAD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "UnusedBoxWithConstraintsScope",
        "needs resolved calls: whether a name or call inside the content lambda resolves to a member of BoxWithConstraintsScope (or a call's receiver type is one)",
    ),
    (
        "TextFieldBufferInternalAppend",
        "needs the receiver type of `append` (a TextFieldBuffer), and only reports inside androidx.compose.foundation's own packages",
    ),
];

const LAYOUT: &str = "androidx.compose.foundation.layout";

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
        let Some(name @ (b"offset" | b"absoluteOffset")) = callee_name(f, call) else { return };
        non_lambda_offset(f, call, name, out);
    }
}

/// `NonLambdaOffsetModifierDetector`: `Modifier.offset(x, y)` / `absoluteOffset(x, y)` (the `Dp`
/// overloads, not the `Density.() -> IntOffset` ones) whose arguments name something
/// "state backed": a local variable delegated (`by`) to a `State`, or a variable or parameter
/// whose type is a `State` or an `Animatable` (lint also counts a member of those classes, such as
/// `.value`, which needs its receiver's type: lintel sees it through the receiver when that is a
/// name it can type).
///
/// Types lintel knows: a declared type naming `State`, `MutableState`, their primitive
/// specialisations (`IntState`, `MutableFloatState`, …) or `Animatable`; and an initializer (or
/// delegate) that is a call of a compose function returning one of them (`mutableStateOf`,
/// `derivedStateOf`, `animate*AsState`, `Transition.animate*`, `collectAsState`, `Animatable`, …),
/// possibly inside `remember { }`, or a name of such a variable. Any other name is taken as not
/// state backed, which can only make lintel miss a finding.
fn non_lambda_offset(f: &KtFile, call: u32, name: &[u8], out: &mut Sink) {
    // The lambda overload takes a lambda; the `Dp` one cannot.
    if f.tree.child(call, K::LambdaArgument).is_some() {
        return;
    }
    let args: Vec<u32> = value_args(f, call).filter_map(|a| arg_expression(f, a)).collect();
    if args.is_empty() || args.iter().any(|&e| f.tree.k(deparenthesize(f, e)) == K::Lambda) {
        return;
    }
    let state_backed = args.iter().any(|&e| f.tree.descendants(e).chain(std::iter::once(e)).any(|n| is_state_backed_reference(f, n)));
    if !state_backed {
        return;
    }
    if !is_call_to(f, call, name, LAYOUT) {
        return;
    }
    out.report(&USE_OF_NON_LAMBDA_OFFSET_OVERLOAD, call, f.span(call).0, "State backed values should use the lambda overload of Modifier.offset");
}

/// Whether a call of `name` is the top-level (extension) function `package.name`: by the file's
/// imports, or written with the package in front.
fn is_call_to(f: &KtFile, call: u32, name: &[u8], package: &str) -> bool {
    if let Some(p) = f.tree.parent_of(call).filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)) {
        if let Some((r, s)) = qualified_parts(f, p) {
            if s == call && f.text(r) == package.as_bytes() {
                return true;
            }
        }
    }
    refers_to(f, name, &format!("{package}.{}", String::from_utf8_lossy(name)))
}

/// A `USimpleNameReferenceExpression` UAST visits in an argument whose declaration is state
/// backed. UAST does not visit a callee, a type's name or a named argument's name as one; a
/// selector (`x.name`) is looked up only after `this.`, where it is a member of the class around.
fn is_state_backed_reference(f: &KtFile, n: u32) -> bool {
    if f.tree.k(n) != K::NameRef {
        return false;
    }
    let Some(parent) = f.tree.parent_of(n) else { return false };
    match f.tree.k(parent) {
        K::Call if f.tree.first_child(parent) == Some(n) => return false,
        K::UserType | K::ValueArgumentName => return false,
        K::DotQualified | K::SafeQualified => {
            if let Some((recv, sel)) = qualified_parts(f, parent) {
                if sel == n && !(f.tree.k(recv) == K::This && f.tree.child(recv, K::LabelQualifier).is_none()) {
                    return false;
                }
            }
        }
        _ => {}
    }
    let Some(decl) = resolve_local(f, n, f.text(n)) else { return false };
    decl_is_state(f, decl, 0)
}

/// `isDelegateOfState() || isStateOrAnimatableVariable()` for a declaration lintel found.
fn decl_is_state(f: &KtFile, decl: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    match f.tree.k(decl) {
        K::Property => {
            if let Some(delegate) = f.tree.child(decl, K::PropertyDelegate) {
                // A delegated variable's type is the value's; only a local one counts, by its
                // delegate's type (`ULocalVariable`).
                return is_local(f, decl) && f.tree.first_child(delegate).is_some_and(|e| expr_is_state(f, e, depth + 1));
            }
            match declared_type(f, decl) {
                Some(t) => type_is_state(f, t),
                None => initializer(f, decl).is_some_and(|e| expr_is_state(f, e, depth + 1)),
            }
        }
        K::ValueParameter => declared_type(f, decl).is_some_and(|t| type_is_state(f, t)),
        _ => false,
    }
}

const RUNTIME: &str = "androidx.compose.runtime";
const ANIMATION_CORE: &str = "androidx.compose.animation.core";
const ANIMATION: &str = "androidx.compose.animation";

/// The classes whose type (or subtype) makes a variable state backed, by package.
const STATE_TYPES: &[(&str, &[&str])] = &[
    (
        RUNTIME,
        &[
            "State", "MutableState", "IntState", "MutableIntState", "FloatState", "MutableFloatState", "LongState", "MutableLongState",
            "DoubleState", "MutableDoubleState",
        ],
    ),
    (ANIMATION_CORE, &["Animatable"]),
];

/// Functions that return a `State` (or a subtype) or an `Animatable`, by package.
const STATE_FACTORIES: &[(&str, &[&str])] = &[
    (
        RUNTIME,
        &[
            "mutableStateOf", "mutableIntStateOf", "mutableFloatStateOf", "mutableLongStateOf", "mutableDoubleStateOf", "derivedStateOf",
            "rememberUpdatedState", "produceState", "collectAsState",
        ],
    ),
    (
        ANIMATION_CORE,
        &[
            "Animatable", "animateDpAsState", "animateFloatAsState", "animateIntAsState", "animateOffsetAsState", "animateSizeAsState",
            "animateIntOffsetAsState", "animateIntSizeAsState", "animateRectAsState", "animateValueAsState", "animateFloat", "animateDp",
            "animateOffset", "animateSize", "animateIntOffset", "animateInt", "animateIntSize", "animateRect", "animateValue",
        ],
    ),
    (ANIMATION, &["animateColorAsState", "animateColor"]),
    ("androidx.lifecycle.compose", &["collectAsStateWithLifecycle"]),
];

/// The functions whose value is their lambda's: `remember { mutableStateOf(…) }` is a
/// `MutableState`.
const REMEMBER: &[(&str, &str)] = &[(RUNTIME, "remember"), ("androidx.compose.runtime.saveable", "rememberSaveable")];

fn type_is_state(f: &KtFile, typeref: u32) -> bool {
    let Some(name) = type_name(f, typeref) else { return false };
    STATE_TYPES.iter().any(|(pkg, names)| {
        names.iter().any(|n| {
            let fq = format!("{pkg}.{n}");
            if name.contains(&b'.') {
                name == fq.as_bytes()
            } else {
                name == n.as_bytes() && refers_to_type(f, name, &fq)
            }
        })
    })
}

/// Whether an expression's type is known to be a `State` or an `Animatable`.
fn expr_is_state(f: &KtFile, e: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let e = deparenthesize(f, e);
    // A call, possibly the selector of `receiver.call()` (an extension such as `collectAsState`).
    let call = match f.tree.k(e) {
        K::Call => e,
        K::DotQualified | K::SafeQualified => match qualified_parts(f, e) {
            Some((_, s)) if f.tree.k(s) == K::Call => s,
            _ => return false,
        },
        K::NameRef => {
            return resolve_local(f, e, f.text(e)).is_some_and(|d| decl_is_state(f, d, depth + 1));
        }
        _ => return false,
    };
    let Some(name) = callee_name(f, call) else { return false };
    let name_str = std::str::from_utf8(name).unwrap_or("");
    let calls = |pkg: &str| is_call_to(f, call, name, pkg);
    if STATE_FACTORIES.iter().any(|(pkg, names)| names.contains(&name_str) && calls(pkg)) {
        return true;
    }
    if REMEMBER.iter().any(|(pkg, n)| *n == name_str && calls(pkg)) {
        // The trailing lambda's last statement.
        let lambda = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).last().and_then(|a| f.tree.first_child(a));
        let last = lambda
            .filter(|&l| f.tree.k(l) == K::Lambda)
            .and_then(|l| f.tree.child(l, K::FunctionLiteral))
            .and_then(|fl| f.tree.child(fl, K::Block))
            .and_then(|b| f.tree.last_child(b));
        return last.is_some_and(|s| expr_is_state(f, s, depth + 1));
    }
    false
}
