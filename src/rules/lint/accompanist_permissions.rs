//! Accompanist permissions lint (com.google.accompanist.permissions.lint.PermissionsIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: https://github.com/google/accompanist/tree/v0.37.3/permissions-lint
//! (`PermissionsLaunchDetector.kt`, `util/ComposableUtils.kt`), checked against the `lint.jar` of
//! accompanist-permissions 0.37.3, the oracle of the fixtures (`lint-args` beside each).
//! Issues:
//! - PermissionLaunchedDuringComposition: `PermissionState.launchPermissionRequest()` or
//!   `MultiplePermissionsState.launchMultiplePermissionRequest()` called in the Composition
//!   (kotlin-syntactic, where the source decides it). Its scope includes test sources.
//!
//! lint visits calls named `launchPermissionRequest` / `launchMultiplePermissionRequest` that
//! resolve into the package `com.google.accompanist.permissions`, and reports the call's name
//! when `isInvokedWithinComposable()`: going up from the call to the nearest lambda or method
//! (passing local variables and object literals, stopping at any other declaration: a class's
//! property, a parameter's default value, an `init` block), that lambda or method is composable.
//! A method is composable by its `@Composable` annotation; a lambda by the `@Composable` type of
//! the parameter it is passed to, or, when it initializes a variable (a property, a parameter's
//! default value, a local function, which UAST makes a lambda in a variable), by `@Composable`
//! on the lambda (or local function) or on the variable's type.
//!
//! greenlight decides the call where the receiver's type is written: a name whose declaration
//! (parameter, property, local variable) declares `PermissionState` / `MultiplePermissionsState`
//! (named by the file's imports or in full), a cast to it, or a variable initialized by
//! `rememberPermissionState(…)` / `rememberMultiplePermissionsState(…)`, or such a call itself.
//! These are interfaces whose member wins over any extension, so the call is theirs.
//!
//! Not decided (lint reports, greenlight does not): a lambda passed to a call (its composability is
//! the callee's parameter's type: `Column { state.launchPermissionRequest() }`), a receiver whose
//! type comes from elsewhere (`multi.permissions.first()`, a function's result, an implicit
//! receiver), and a `@Composable` function type written nullable. Kotlin only (greenlight does not
//! parse Java).

use crate::rules::lint::compose_stability::{accessor_is, names, own_entries, target};
use crate::rules::lint::hardware_id::{declared_type, receiver, receiver_has_type, resolve, type_is};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PERMISSION_LAUNCHED_DURING_COMPOSITION: RuleMeta = RuleMeta {
    id: "PermissionLaunchedDuringComposition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PERMISSION_LAUNCHED_DURING_COMPOSITION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const COMPOSABLE: &str = "androidx.compose.runtime.Composable";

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
        let (name, class, factory): (&[u8], &str, &str) = match callee_name(f, n) {
            Some(b"launchPermissionRequest") => (b"launchPermissionRequest", "com.google.accompanist.permissions.PermissionState", "com.google.accompanist.permissions.rememberPermissionState"),
            Some(b"launchMultiplePermissionRequest") => {
                (b"launchMultiplePermissionRequest", "com.google.accompanist.permissions.MultiplePermissionsState", "com.google.accompanist.permissions.rememberMultiplePermissionsState")
            }
            _ => return,
        };
        // A call with arguments is not the interface's (it takes none).
        if f.tree.child(n, K::ValueArgumentList).is_some_and(|l| f.tree.children(l).next().is_some()) || f.tree.child(n, K::LambdaArgument).is_some() {
            return;
        }
        let Some(recv) = receiver(f, n) else { return };
        if !receiver_is(f, recv, class, factory) {
            return;
        }
        if !within_composable(f, n) {
            return;
        }
        let callee = f.tree.first_child(n).unwrap_or(n);
        out.report(
            &PERMISSION_LAUNCHED_DURING_COMPOSITION,
            n,
            f.span(callee).0,
            format!("Calls to {} should happen inside a regular lambda or  a side-effect, but never in the Composition.", String::from_utf8_lossy(name)),
        );
    }
}

/// Whether the receiver's type is the interface `class`, as the source writes it.
fn receiver_is(f: &KtFile, recv: u32, class: &str, factory: &str) -> bool {
    if receiver_has_type(f, recv, class) {
        return true;
    }
    let r = deparenthesize(f, recv);
    match f.tree.k(r) {
        K::Call => is_factory_call(f, r, factory),
        K::DotQualified => f.tree.last_child(r).is_some_and(|c| f.tree.k(c) == K::Call && is_factory_call(f, c, factory)),
        K::NameRef => {
            let Some(d) = resolve(f, r).or_else(|| earlier_parameter(f, r)) else { return false };
            if f.tree.k(d) == K::ValueParameter {
                return declared_type(f, d).is_some_and(|t| type_is(f, t, class));
            }
            if f.tree.k(d) != K::Property || declared_type(f, d).is_some() || f.tree.child(d, K::PropertyDelegate).is_some() {
                return false;
            }
            initializer(f, d).is_some_and(|i| {
                let i = deparenthesize(f, i);
                f.tree.k(i) == K::Call && is_factory_call(f, i, factory)
            })
        }
        _ => false,
    }
}

/// A name in a parameter's default value that names an earlier parameter of the same function
/// (`fun F(state: S, content: … = { state… })`), which `resolve` does not look at.
fn earlier_parameter(f: &KtFile, name_ref: u32) -> Option<u32> {
    let name = f.text(name_ref);
    let param = f.tree.ancestor(name_ref, &[K::ValueParameter])?;
    let list = f.tree.parent_of(param).filter(|&l| f.tree.k(l) == K::ValueParameterList)?;
    if !f.tree.parent_of(list).is_some_and(|o| matches!(f.tree.k(o), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor)) {
        return None;
    }
    // Only from within the default value (not the parameter's type or annotations).
    if !f.tree.children(param).last().is_some_and(|d| !matches!(f.tree.k(d), K::Name | K::TypeReference | K::ModifierList) && f.span(d).0 <= f.span(name_ref).0) {
        return None;
    }
    f.tree.children(list).take_while(|&p| p != param).filter(|&p| f.tree.k(p) == K::ValueParameter && f.name(p) == Some(name)).last()
}

/// A call of `rememberPermissionState` (or the multiple one) by its imported or written name.
fn is_factory_call(f: &KtFile, call: u32, factory: &str) -> bool {
    let simple = factory.rsplit('.').next().unwrap_or(factory).as_bytes();
    let Some(name) = callee_name(f, call) else { return false };
    if receiver(f, call).is_some() {
        // `com.google.accompanist.permissions.rememberPermissionState(…)`.
        let q = f.tree.parent_of(call).unwrap_or(call);
        let (s, _) = f.span(q);
        let (_, e) = f.span(f.tree.first_child(call).unwrap_or(call));
        return &f.src[s as usize..e as usize] == factory.as_bytes();
    }
    (name == simple || imports(f).any(|i| i.alias.is_some() && i.local_name() == name)) && refers_to(f, name, factory)
}

/// `isInvokedWithinComposable`, where the source decides it (see the module comment): `false`
/// when it is not composable or greenlight cannot tell.
fn within_composable(f: &KtFile, e: u32) -> bool {
    let mut cur = f.tree.parent_of(e);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::FunctionLiteral => return lambda_is_composable(f, n),
            K::Fun => {
                if f.name_node(n).is_none() {
                    // An anonymous function: a lambda in UAST, whose parent decides.
                    return false;
                }
                // A local function is a lambda held by a variable: `@Composable` on it decides,
                // as on a method.
                return own_entries(f, n).any(|a| names(f, a, COMPOSABLE));
            }
            K::PropertyAccessor => {
                let getter = !accessor_is_setter(f, n);
                let want = if getter { Soft::Get } else { Soft::Set };
                let prop = f.tree.parent_of(n);
                return own_entries(f, n).any(|a| names(f, a, COMPOSABLE))
                    || prop.is_some_and(|p| own_entries(f, p).any(|a| target(f, a) == Some(want) && names(f, a, COMPOSABLE)));
            }
            K::SecondaryConstructor => return own_entries(f, n).any(|a| names(f, a, COMPOSABLE)),
            // A property: local ones are passed, as are an object literal's.
            K::Property => {
                if !is_local(f, n) && !in_object_literal(f, n) {
                    return false;
                }
            }
            // A parameter's default value, an `init` block, a class: the declaration lint stops at.
            K::ValueParameter | K::ClassInitializer | K::PrimaryConstructor | K::Class | K::File | K::Script | K::EnumEntry | K::TypeAlias => return false,
            K::ObjectDeclaration => {
                if !f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
                    return false;
                }
            }
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
    false
}

/// `ULambdaExpression.isComposable` where the lambda is a variable's initializer: a property's
/// (not through parentheses) or a parameter's default value, with `@Composable` on the lambda
/// (properties) or on the declared type. A lambda passed to a call: not decided (`false`).
fn lambda_is_composable(f: &KtFile, literal: u32) -> bool {
    let Some(lambda) = f.tree.parent_of(literal) else { return false };
    let mut top = lambda;
    let mut annotated = false;
    if let Some(a) = f.tree.parent_of(lambda).filter(|&a| f.tree.k(a) == K::Annotated) {
        annotated = f.tree.children(a).any(|c| f.tree.k(c) == K::AnnotationEntry && names(f, c, COMPOSABLE));
        top = a;
    }
    let Some(holder) = f.tree.parent_of(top) else { return false };
    match f.tree.k(holder) {
        K::Property if initializer(f, holder) == Some(top) => annotated || declared_type(f, holder).is_some_and(|t| type_is_composable(f, t)),
        K::ValueParameter if f.tree.last_child(holder) == Some(top) => declared_type(f, holder).is_some_and(|t| type_is_composable(f, t)),
        _ => false,
    }
}

/// A type reference written `@Composable …` (its own annotations).
fn type_is_composable(f: &KtFile, t: u32) -> bool {
    f.tree.child(t, K::ModifierList).is_some_and(|l| f.tree.children(l).any(|e| f.tree.k(e) == K::AnnotationEntry && names(f, e, COMPOSABLE)))
}

fn accessor_is_setter(f: &KtFile, acc: u32) -> bool {
    accessor_is(f, acc, Soft::Set)
}

fn in_object_literal(f: &KtFile, member: u32) -> bool {
    f.tree
        .parent_of(member)
        .filter(|&b| f.tree.k(b) == K::ClassBody)
        .and_then(|b| f.tree.parent_of(b))
        .and_then(|o| f.tree.parent_of(o))
        .is_some_and(|l| f.tree.k(l) == K::ObjectLiteral)
}
