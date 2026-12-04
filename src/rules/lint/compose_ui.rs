//! Androidx compose ui lint, ui-graphics lint, ui-text lint and ui-test-manifest lint: the checks
//! that ship inside those libraries' AARs (`UiIssueRegistry`, `UiGraphicsIssueRegistry`,
//! `UiTextIssueRegistry`, `TestManifestIssueRegistry`), as shipped in compose ui 1.13.0.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/compose/ui/ui-lint/src/main/java/androidx/compose/ui/lint
//! (and `ui-graphics-lint`, `ui-text-lint`, `ui-test-manifest-lint`); checked against the 1.13.0
//! `lint.jar`s, which are the oracle of every fixture here (`lint-args` beside each).
//! Issues ported: ModifierParameter, ModifierFactoryExtensionFunction,
//! ModifierNodeInspectableProperties, LocalContextConfigurationRead, LocalContextResourcesRead,
//! LocalContextGetResourceValueCall, ReturnFromAwaitPointerEventScope,
//! SuspiciousCompositionLocalModifierRead, NonObservableLocale, MissingColorAlphaChannel,
//! InvalidColorHexValue, InvalidLanguageTagDelimiter. The rest are in `UNPORTED`.
//!
//! Kotlin only. lint resolves calls and types; dittomark goes by the names written and the file's
//! imports (`refers_to`), or fully qualified names. Where lint's answer depends on a type the
//! source does not spell out, dittomark reports nothing (a miss, never a guess); each issue's notes
//! say which branches those are.

use super::compose_runtime::{shadowed, times};
use crate::rules::lint::chrome_os_source::{resolve_local, type_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MODIFIER_PARAMETER: RuleMeta = RuleMeta {
    id: "ModifierParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MODIFIER_FACTORY_EXTENSION_FUNCTION: RuleMeta = RuleMeta {
    id: "ModifierFactoryExtensionFunction",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MODIFIER_NODE_INSPECTABLE_PROPERTIES: RuleMeta = RuleMeta {
    id: "ModifierNodeInspectableProperties",
    origin: Origin::Lint,
    set: "Productivity",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCAL_CONTEXT_CONFIGURATION_READ: RuleMeta = RuleMeta {
    id: "LocalContextConfigurationRead",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCAL_CONTEXT_GET_RESOURCE_VALUE_CALL: RuleMeta = RuleMeta {
    id: "LocalContextGetResourceValueCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCAL_CONTEXT_RESOURCES_READ: RuleMeta = RuleMeta {
    id: "LocalContextResourcesRead",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RETURN_FROM_AWAIT_POINTER_EVENT_SCOPE: RuleMeta = RuleMeta {
    id: "ReturnFromAwaitPointerEventScope",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SUSPICIOUS_COMPOSITION_LOCAL_MODIFIER_READ: RuleMeta = RuleMeta {
    id: "SuspiciousCompositionLocalModifierRead",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// `UiGraphicsIssueRegistry`.
pub static MISSING_COLOR_ALPHA_CHANNEL: RuleMeta = RuleMeta {
    id: "MissingColorAlphaChannel",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_COLOR_HEX_VALUE: RuleMeta = RuleMeta {
    id: "InvalidColorHexValue",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

/// `UiTextIssueRegistry`.
pub static INVALID_LANGUAGE_TAG_DELIMITER: RuleMeta = RuleMeta {
    id: "InvalidLanguageTagDelimiter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static NON_OBSERVABLE_LOCALE: RuleMeta = RuleMeta {
    id: "NonObservableLocale",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &MODIFIER_PARAMETER,
    &MODIFIER_FACTORY_EXTENSION_FUNCTION,
    &MODIFIER_NODE_INSPECTABLE_PROPERTIES,
    &LOCAL_CONTEXT_CONFIGURATION_READ,
    &LOCAL_CONTEXT_GET_RESOURCE_VALUE_CALL,
    &LOCAL_CONTEXT_RESOURCES_READ,
    &RETURN_FROM_AWAIT_POINTER_EVENT_SCOPE,
    &SUSPICIOUS_COMPOSITION_LOCAL_MODIFIER_READ,
    &NON_OBSERVABLE_LOCALE,
    &MISSING_COLOR_ALPHA_CHANNEL,
    &INVALID_COLOR_HEX_VALUE,
    &INVALID_LANGUAGE_TAG_DELIMITER,
];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("UnnecessaryComposedModifier", "needs resolved calls: whether any call or reference inside `composed { }` resolves to a @Composable function"),
    ("ModifierFactoryReturnType", "needs resolved types: it reports factories whose return type is a subtype of Modifier (declared or inferred), which takes the type's supertypes"),
    ("ModifierFactoryUnreferencedReceiver", "needs resolved calls: whether a call's implicit receiver is the factory's own Modifier receiver"),
    ("MultipleAwaitPointerEventScopes", "needs expression types: the scope searched ends at the nearest enclosing expression whose type is a Modifier"),
    (
        "ConfigurationScreenWidthHeight",
        "needs expression types (the receiver must be an android.content.res.Configuration, from anywhere) and the merged manifest: lint drops it in a Wear project, which a library's manifest can make one",
    ),
    ("SuspiciousModifierThen", "needs resolved calls: the receiver type of each call inside `then(…)` and the declaration its implicit receiver comes from"),
    ("TestManifestGradleConfiguration", "Gradle-only (checkDslPropertyAssignment on build scripts): lint's command line refuses a Gradle project, so no case can be measured"),
];

const MODIFIER: &str = "androidx.compose.ui.Modifier";
const COMPOSABLE: &str = "androidx.compose.runtime.Composable";
const MODIFIER_NODE_ELEMENT: &str = "androidx.compose.ui.node.ModifierNodeElement";
const INSPECTOR_INFO: &str = "androidx.compose.ui.platform.InspectorInfo";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::Property, K::Class, K::ObjectDeclaration, K::Call]
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        local_context_reads(f, out);
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Fun => {
                // lint visits `UMethod`s: local and anonymous functions are lambdas in UAST.
                if is_local(f, n) || f.name_node(n).is_none() {
                    return;
                }
                modifier_parameter(f, n, out);
                modifier_factory_function(f, n, out);
            }
            K::Property => modifier_factory_property(f, n, out),
            K::Call => match callee_name(f, n) {
                Some(b"awaitPointerEventScope") => return_from_await(f, n, out),
                Some(b"currentValueOf") => composition_local_read(f, n, out),
                Some(b"Color") => color(f, n, out),
                Some(b"Locale" | b"LocaleList") => language_tag(f, n, out),
                Some(b"getDefault" | b"getAdjustedDefault") => non_observable_locale(f, n, out),
                _ => {}
            },
            _ => inspectable_properties(f, n, out),
        }
    }
}

// --- types as written --------------------------------------------------------------------------

/// Whether a written type (a `TypeReference`, nullable or not) names this class: fully qualified,
/// or by a simple name the file's imports (or package) make that class.
fn type_is(f: &KtFile, typeref: u32, fq: &str) -> bool {
    let Some(name) = type_name(f, typeref) else { return false };
    name_is_type(f, name, fq)
}

fn name_is_type(f: &KtFile, name: &[u8], fq: &str) -> bool {
    if name.contains(&b'.') {
        name == fq.as_bytes()
    } else {
        refers_to_type(f, name, fq)
    }
}

/// `PsiMethod.isComposable`: annotated `@androidx.compose.runtime.Composable`.
fn is_composable(f: &KtFile, decl: u32) -> bool {
    f.annotations(decl).any(|a| {
        let Some(t) = f.tree.child(a, K::TypeReference) else { return false };
        // An annotation's type arguments, if any, are not part of its name.
        type_is(f, t, COMPOSABLE)
    })
}

// --- ModifierParameterDetector -----------------------------------------------------------------

/// `ModifierParameterDetector`: the first parameter of a `@Composable` function returning `Unit`
/// whose type is a `Modifier`.
///
/// lint takes the first parameter whose type *inherits from* `Modifier`; dittomark knows a
/// parameter's type is a `Modifier` when it is written `Modifier` (or `Modifier?`). A parameter
/// before it whose type could be a subtype (`Modifier.Element`, `LayoutModifier`, an alias or a
/// class of this file that could be one, a bounded type parameter: see `may_be_modifier`) would
/// be the one lint looks at, so then nothing is reported (a miss, where lint reports about that
/// parameter). The return type is `Unit` when declared so or when the body is a block without a
/// declared type; an expression body without a declared type needs inference (left out).
fn modifier_parameter(f: &KtFile, fun: u32, out: &mut Sink) {
    if !returns_unit(f, fun) || !is_composable(f, fun) {
        return;
    }
    let Some(list) = f.tree.child(fun, K::ValueParameterList) else { return };
    let params = || f.tree.children(list).filter(|&p| f.tree.k(p) == K::ValueParameter);
    // A `vararg` parameter's type is an array.
    let Some((index, param)) = params()
        .enumerate()
        .find(|&(_, p)| !f.has_modifier(p, Soft::Vararg) && declared_type(f, p).is_some_and(|t| type_is(f, t, MODIFIER)))
    else {
        return;
    };
    let Some(name_node) = f.name_node(param) else { return };
    let mut messages: [Option<&str>; 3] = [None; 3];
    if f.name(param) != Some(b"modifier") {
        messages[0] = Some("Modifier parameter should be named modifier");
    }
    // "should have a type of Modifier": never, as only a parameter written `Modifier` is taken
    // (`Modifier?` is the same class to lint).
    if let Some(default) = default_value(f, param) {
        // `defaultValue as? KtNameReferenceExpression` whose `getReferencedName()` is `Modifier`
        // (backticks are not part of the name): not parenthesized, not qualified.
        if !(f.tree.k(default) == K::NameRef && matches!(f.text(default), b"Modifier" | b"`Modifier`")) {
            messages[1] = Some("Optional Modifier parameter should have a default value of `Modifier`");
        }
        let first_optional = params().position(|p| default_value(f, p).is_some());
        if first_optional != Some(index) {
            messages[2] = Some("Modifier parameter should be the first optional parameter");
        }
    }
    if messages.iter().all(Option::is_none) {
        return;
    }
    if params().take(index).any(|p| !f.has_modifier(p, Soft::Vararg) && declared_type(f, p).is_some_and(|t| may_be_modifier(f, fun, t))) {
        return;
    }
    let at = f.span(name_node).0;
    // A `@JvmStatic` member of a companion is two methods to lint, and each is reported.
    let times = f.tree.child(fun, K::ModifierList).map_or(1, |l| times(f, fun, l));
    for msg in messages.into_iter().flatten() {
        for _ in 0..times {
            out.report(&MODIFIER_PARAMETER, param, at, msg);
        }
    }
}

/// Whether a parameter's written type could be a subtype of `Modifier` (`inheritsFrom`), as far
/// as the name and this file tell: a function type cannot; a name that says `Modifier` anywhere
/// (`Modifier.Element`, `LayoutModifier`, an import from inside `Modifier`), a type alias or a
/// class with supertypes declared in this file, or a type parameter with a bound can. Any other
/// name is taken not to be one: a class of another file implementing `Modifier`, or a library
/// subtype whose name does not say so, is the gap.
fn may_be_modifier(f: &KtFile, fun: u32, typeref: u32) -> bool {
    let Some(name) = type_name(f, typeref) else { return false };
    if name.windows(8).any(|w| w == b"Modifier") {
        return true;
    }
    if name.contains(&b'.') {
        return false;
    }
    if imported(f, name).is_some_and(|path| path.windows(8).any(|w| w == b"Modifier")) {
        return true;
    }
    let type_parameter = f.tree.child(fun, K::TypeParameterList).and_then(|l| f.tree.children(l).find(|&tp| f.name(tp) == Some(name)));
    if let Some(tp) = type_parameter {
        return f.tree.child(tp, K::TypeReference).is_some() || f.tree.child(fun, K::TypeConstraintList).is_some();
    }
    f.tree.descendants(0).any(|d| match f.tree.k(d) {
        K::TypeAlias => f.name(d) == Some(name),
        K::Class | K::ObjectDeclaration => f.name(d) == Some(name) && f.tree.child(d, K::SuperTypeList).is_some(),
        _ => false,
    })
}

/// A parameter's default value: the expression after its `=`.
fn default_value(f: &KtFile, param: u32) -> Option<u32> {
    initializer(f, param)
}

/// `PsiMethod.returnsUnit`, where the source decides it: a declared `Unit`, or a block body (or
/// no body) without a declared type.
fn returns_unit(f: &KtFile, fun: u32) -> bool {
    match return_type(f, fun) {
        Some(t) => {
            matches!(f.tree.first_child(t).map(|c| f.tree.k(c)), Some(K::UserType)) && type_is(f, t, "kotlin.Unit")
        }
        None => f.own_token(fun, T::Eq).is_none(),
    }
}

// --- ModifierDeclarationDetector ---------------------------------------------------------------

/// `ModifierDeclarationDetector` for a function (`ModifierFactoryExtensionFunction`): a function
/// whose return type is a `Modifier` and whose receiver is not one.
///
/// lint takes every function whose return type inherits from `Modifier`, declared or inferred;
/// dittomark takes the ones declared `Modifier` (or `Modifier?`). A `suspend` function's return type
/// is `Object` to lint.
fn modifier_factory_function(f: &KtFile, fun: u32, out: &mut Sink) {
    if f.has_modifier(fun, Soft::Suspend) {
        return;
    }
    let Some(ret) = return_type(f, fun) else { return };
    if !type_is(f, ret, MODIFIER) {
        return;
    }
    check_receiver(f, fun, fun, out);
}

/// The same for a property's getter: lint visits it as a method when the property is a top-level
/// `val` with a getter; its return type is the property's declared type, else the getter's.
fn modifier_factory_property(f: &KtFile, prop: u32, out: &mut Sink) {
    if !is_top_level(f, prop) || f.own_token(prop, T::Val).is_none() {
        return;
    }
    let Some(getter) = f.tree.children(prop).find(|&c| f.tree.k(c) == K::PropertyAccessor && is_getter(f, c)) else { return };
    let ty = declared_type(f, prop).or_else(|| return_type(f, getter));
    if !ty.is_some_and(|t| type_is(f, t, MODIFIER)) {
        return;
    }
    check_receiver(f, prop, prop, out);
}

fn is_getter(f: &KtFile, accessor: u32) -> bool {
    f.tok_range(accessor).take(8).any(|i| f.tok_text(i) == b"get")
}

/// `checkReceiver`: no receiver, or a receiver that is not `Modifier`, is reported at the name.
fn check_receiver(f: &KtFile, decl: u32, report_on: u32, out: &mut Sink) {
    let Some(name_node) = f.name_node(decl) else { return };
    let report = match receiver_type(f, decl) {
        None => true,
        Some(r) => {
            let mut te = f.tree.first_child(r);
            if te.is_some_and(|t| f.tree.k(t) == K::NullableType) {
                te = te.and_then(|t| f.tree.first_child(t));
            }
            match te {
                // A function type or anything else as the receiver: lint returns.
                Some(ut) if f.tree.k(ut) == K::UserType => !receiver_is_modifier(f, r),
                _ => false,
            }
        }
    };
    if report {
        // A `@JvmStatic` function of a companion is two methods to lint, and each is reported.
        let times = if f.tree.k(decl) == K::Fun { f.tree.child(decl, K::ModifierList).map_or(1, |l| times(f, decl, l)) } else { 1 };
        for _ in 0..times {
            out.report(&MODIFIER_FACTORY_EXTENSION_FUNCTION, report_on, f.span(name_node).0, "Modifier factory functions should be extensions on Modifier");
        }
    }
}

/// lint resolves the receiver's class and compares its qualified name with `Modifier`'s; when it
/// cannot resolve it, it compares the simple name. So `Modifier` is accepted unless an import
/// makes it another class; a qualified `x.Modifier` that is not compose's is left out (whether
/// `x.Modifier` exists decides it).
fn receiver_is_modifier(f: &KtFile, typeref: u32) -> bool {
    let Some(name) = type_name(f, typeref) else { return true };
    if name.contains(&b'.') {
        return name == MODIFIER.as_bytes() || name.ends_with(b".Modifier");
    }
    if name != b"Modifier" {
        return false;
    }
    match imported(f, name) {
        Some(path) => path == MODIFIER.as_bytes(),
        None => true,
    }
}

// --- ModifierNodeInspectablePropertiesDetector -------------------------------------------------

/// `ModifierNodeInspectablePropertiesDetector`: a class extending `ModifierNodeElement` that
/// declares no `fun InspectorInfo.inspectableProperties()`.
///
/// lint visits every subclass, direct or not, and looks for the override up the superclasses;
/// dittomark sees direct subclasses (whose superclass is `ModifierNodeElement` itself, so only the
/// class's own members count). A class extending it through another class is a miss.
fn inspectable_properties(f: &KtFile, class: u32, out: &mut Sink) {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return };
    let direct = f.tree.children(list).any(|e| {
        f.tree.k(e) == K::SuperTypeCallEntry && f.tree.child(e, K::TypeReference).is_some_and(|t| type_is(f, t, MODIFIER_NODE_ELEMENT))
    });
    if !direct {
        return;
    }
    let overrides = f.tree.child(class, K::ClassBody).is_some_and(|body| {
        f.tree.children(body).any(|m| {
            f.tree.k(m) == K::Fun
                && f.name(m) == Some(b"inspectableProperties")
                && value_params(f, m).next().is_none()
                && receiver_type(f, m).is_some_and(|r| type_is(f, r, INSPECTOR_INFO))
        })
    });
    if overrides {
        return;
    }
    // `context.getNameLocation(declaration)`: the name, or `object` for an object literal (whose
    // name is null, and so is the message's).
    let (at, name) = match f.name_node(class) {
        Some(nn) => (f.span(nn).0, f.text_str(nn).trim_matches('`').to_string()),
        None => match f.own_token(class, T::Object) {
            Some(t) => (f.tok(t).start, "null".to_string()),
            None => return,
        },
    };
    out.report(
        &MODIFIER_NODE_INSPECTABLE_PROPERTIES,
        class,
        at,
        format!(
            "{name} does not override inspectableProperties(). The layout inspector will use the default implementation of this function, which will attempt to read {name}'s properties reflectively. Override inspectableProperties() if you'd like to customize this modifier's presentation in the layout inspector."
        ),
    );
}

// --- LocalContextResourcesConfigurationReadDetector -------------------------------------------

const PLATFORM: &[&[u8]] = &[b"androidx", b"compose", b"ui", b"platform"];
const CONFIG_READ_MSG: &str = "Reading Configuration using LocalContext.current.resources.configuration is not configuration-aware and may return stale values if the Configuration changes";
const RESOURCES_READ_MSG: &str = "Reading Resources using LocalContext.current.resources is not configuration-aware and may return stale values if the Configuration changes";
const GET_VALUE_MSG: &str = "Querying resource values using LocalContext.current is not configuration-aware and may return stale values if the Configuration changes";

#[derive(Clone, Copy, PartialEq)]
enum Selector {
    Configuration,
    Resources,
    GetValue,
}

/// What a qualified expression's selector reads: `configuration` / `getConfiguration()`,
/// `resources` / `getResources()`, or one of `Context`'s resource value getters. Which class the
/// member belongs to (lint resolves it) follows from where the receiver comes from, which every
/// report below requires to be `LocalContext.current`: a `Context`, whose `resources` is a
/// `Resources`.
fn selector_kind(f: &KtFile, sel: u32) -> Option<Selector> {
    match f.tree.k(sel) {
        K::NameRef => match f.text(sel) {
            b"configuration" => Some(Selector::Configuration),
            b"resources" => Some(Selector::Resources),
            _ => None,
        },
        K::Call => {
            let name = callee_name(f, sel)?;
            let no_args = || value_args(f, sel).next().is_none() && f.tree.child(sel, K::LambdaArgument).is_none();
            match name {
                b"getConfiguration" if no_args() => Some(Selector::Configuration),
                b"getResources" if no_args() => Some(Selector::Resources),
                b"getText" | b"getString" | b"getColor" | b"getDrawable" | b"getColorStateList" => Some(Selector::GetValue),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

/// UAST's `matchesQualified(path)` with the detector's `matchesQualifiedCallInPackageName`: the
/// expression is a chain of simple names spelling `path`, either preceded by
/// `androidx.compose.ui.platform` or with its first name resolving into that package.
fn matches_platform_path(f: &KtFile, n: u32, path: &[&[u8]]) -> bool {
    // The names of the chain, last first; `None` if some part is not a simple name.
    let mut names: Vec<u32> = Vec::with_capacity(8);
    let mut cur = n;
    loop {
        if is_qualified(f, cur) {
            let Some((recv, sel)) = qualified_parts(f, cur) else { return false };
            if f.tree.k(sel) != K::NameRef {
                return false;
            }
            names.push(sel);
            cur = deparenthesize(f, recv);
        } else if f.tree.k(cur) == K::NameRef {
            names.push(cur);
            break;
        } else {
            return false;
        }
        if names.len() > PLATFORM.len() + path.len() {
            return false;
        }
    }
    names.reverse();
    let texts: Vec<&[u8]> = names.iter().map(|&x| f.text(x)).collect();
    if texts.len() == path.len() {
        texts.iter().zip(path).all(|(a, b)| a == b) && refers_to(f, path[0], "androidx.compose.ui.platform.LocalContext")
    } else if texts.len() == PLATFORM.len() + path.len() {
        texts.iter().zip(PLATFORM.iter().chain(path)).all(|(a, b)| a == b)
    } else {
        false
    }
}

/// `tryResolveUDeclaration() as? UVariable` then its `uastInitializer`, for a simple name: a
/// variable or parameter declared around it in this file (a parameter's initializer is its
/// default value).
fn variable_initializer(f: &KtFile, name_ref: u32) -> Option<u32> {
    let decl = resolve_local_exact(f, name_ref, f.text(name_ref))?;
    match f.tree.k(decl) {
        K::Property | K::ValueParameter => initializer(f, decl),
        _ => None,
    }
}

/// `findContextExpressionFromResourcesConfigurationExpression`: for `X.resources.configuration`
/// (or `val r = X.resources; r.configuration`), `X`.
fn context_of_resources(f: &KtFile, resources: u32) -> Option<u32> {
    let q = match f.tree.k(resources) {
        K::DotQualified | K::SafeQualified => resources,
        K::NameRef => {
            let init = variable_initializer(f, resources)?;
            if !is_qualified(f, init) {
                return None;
            }
            init
        }
        _ => return None,
    };
    let (recv, sel) = qualified_parts(f, q)?;
    if selector_kind(f, sel) != Some(Selector::Resources) {
        return None;
    }
    Some(deparenthesize(f, recv))
}

/// Whether `inner` is `outer` or inside it (`isUastChildOf`, not strict).
fn within(f: &KtFile, inner: u32, outer: u32) -> bool {
    inner >= outer && inner < f.tree.end[outer as usize]
}

/// `LocalContextResourcesConfigurationReadDetector`: every qualified expression of the file, then
/// the resources reads that no configuration read accounts for (lint's `afterCheckFile`).
///
/// A name (`context`, `resources`) is followed to its initializer when it is a variable or a
/// parameter declared around it in this file, as `tryResolveUDeclaration` does; lint's
/// `matchesQualified` reads parenthesized receivers through.
fn local_context_reads(f: &KtFile, out: &mut Sink) {
    let mut fq_resources: Vec<u32> = Vec::new();
    let mut fq_configuration: Vec<u32> = Vec::new();
    let mut context_resources: Vec<u32> = Vec::new();
    let mut contexts_for_configuration: Vec<u32> = Vec::new();
    for q in 0..f.tree.len() {
        if !is_qualified(f, q) {
            continue;
        }
        let Some((recv, sel)) = qualified_parts(f, q) else { continue };
        let Some(kind) = selector_kind(f, sel) else { continue };
        let at = f.span(q).0;
        match kind {
            Selector::Configuration if matches_platform_path(f, q, &[b"LocalContext", b"current", b"resources", b"configuration"]) => {
                fq_configuration.push(q);
                out.report(&LOCAL_CONTEXT_CONFIGURATION_READ, q, at, CONFIG_READ_MSG);
                continue;
            }
            Selector::Resources if matches_platform_path(f, q, &[b"LocalContext", b"current", b"resources"]) => {
                fq_resources.push(q);
                continue;
            }
            _ => {}
        }
        let parent = deparenthesize(f, recv);
        let context = if kind == Selector::Configuration {
            match context_of_resources(f, parent) {
                Some(c) => c,
                None => continue,
            }
        } else {
            parent
        };
        let source = match f.tree.k(context) {
            K::DotQualified | K::SafeQualified => context,
            K::NameRef => match variable_initializer(f, context) {
                Some(init) if is_qualified(f, init) => init,
                _ => continue,
            },
            _ => continue,
        };
        if !matches_platform_path(f, source, &[b"LocalContext", b"current"]) {
            continue;
        }
        match kind {
            Selector::Configuration => {
                contexts_for_configuration.push(context);
                out.report(&LOCAL_CONTEXT_CONFIGURATION_READ, q, at, CONFIG_READ_MSG);
            }
            Selector::Resources => context_resources.push(q),
            Selector::GetValue => out.report(&LOCAL_CONTEXT_GET_RESOURCE_VALUE_CALL, q, at, GET_VALUE_MSG),
        }
    }
    for &r in &fq_resources {
        let inside_configuration = fq_configuration.iter().any(|&c| within(f, r, c));
        let holds_context = contexts_for_configuration.iter().any(|&c| within(f, c, r));
        if !inside_configuration && !holds_context {
            out.report(&LOCAL_CONTEXT_RESOURCES_READ, r, f.span(r).0, RESOURCES_READ_MSG);
        }
    }
    for &r in &context_resources {
        if !contexts_for_configuration.iter().any(|&c| within(f, c, r)) {
            out.report(&LOCAL_CONTEXT_RESOURCES_READ, r, f.span(r).0, RESOURCES_READ_MSG);
        }
    }
}

/// `resolve_local`, except where it finds a declaration that a closer one hides from the name:
/// the subject variable of a `when` around it (`when (val c = …) { else -> c }`), which
/// `resolve_local` does not see, and a primary-constructor parameter (not a property) seen from
/// inside a function or accessor of the class, where it is not in scope. `None` then: what the
/// name is, dittomark does not know.
pub(super) fn resolve_local_exact(f: &KtFile, at: u32, name: &[u8]) -> Option<u32> {
    let decl = resolve_local(f, at, name)?;
    let decl_end = f.tree.end[decl as usize];
    let mut child = at;
    while let Some(p) = f.tree.parent_of(child) {
        // Past the scope the declaration was found in: nothing closer hid it.
        if p <= decl && decl_end <= f.tree.end[p as usize] {
            break;
        }
        match f.tree.k(p) {
            K::When => {
                let subject = f.tree.children(p).find(|&c| f.tree.k(c) == K::Property);
                if subject.is_some_and(|s| s != child && f.name(s) == Some(name)) {
                    return None;
                }
            }
            K::Fun | K::PropertyAccessor if f.tree.k(decl) == K::ValueParameter => {
                // A member function or accessor of the class whose constructor declares it.
                let ctor = f.tree.parent_of(decl).and_then(|l| f.tree.parent_of(l)).filter(|&c| f.tree.k(c) == K::PrimaryConstructor);
                let member_of = if f.tree.k(p) == K::Fun { f.tree.parent_of(p) } else { f.tree.parent_of(p).and_then(|prop| f.tree.parent_of(prop)) };
                let class_body = ctor.and_then(|c| f.tree.parent_of(c)).and_then(|class| f.tree.child(class, K::ClassBody));
                if class_body.is_some() && member_of == class_body && f.own_token(decl, T::Val).is_none() && f.own_token(decl, T::Var).is_none() {
                    return None;
                }
            }
            _ => {}
        }
        child = p;
    }
    Some(decl)
}

// --- calls -------------------------------------------------------------------------------------

/// Whether a call of `name` is a call of the top-level function (or constructor) `package.name`:
/// written with the package in front, or resolved by the file's imports (an extension function
/// called on a receiver too).
fn is_call_to(f: &KtFile, call: u32, name: &[u8], package: &str, extension: bool) -> bool {
    match f.tree.parent_of(call) {
        Some(p) if is_qualified(f, p) && f.tree.last_child(p) == Some(call) => {
            if qualified_parts(f, p).is_some_and(|(r, _)| f.text(r) == package.as_bytes()) {
                return true;
            }
            // An extension called on a receiver is resolved by the imports; for anything else the
            // qualifier is another package or class.
            extension && refers_to(f, name, &format!("{package}.{}", String::from_utf8_lossy(name))) && !shadowed(f, call, name)
        }
        _ => {
            let fq = format!("{package}.{}", String::from_utf8_lossy(name));
            refers_to(f, name, &fq) && !shadowed(f, call, name)
        }
    }
}

/// Where lint's `getLocation` of a call starts: at the qualified expression it is the selector
/// of (`this.f()` starts at `this`), else at the call.
fn call_start(f: &KtFile, call: u32) -> u32 {
    match f.tree.parent_of(call) {
        Some(p) if is_qualified(f, p) && f.tree.last_child(p) == Some(call) => f.span(p).0,
        _ => f.span(call).0,
    }
}

// --- ReturnFromAwaitPointerEventScopeDetector --------------------------------------------------

/// `ReturnFromAwaitPointerEventScopeDetector`: `awaitPointerEventScope { … }` whose value is kept
/// in a local variable, or returned (outside `pointerInput`, `PointerInputEventHandler`,
/// `coroutineScope` and a variable typed `suspend PointerInputScope.() -> …`).
///
/// `awaitPointerEventScope` is a member of compose's `PointerInputScope`, called on an implicit
/// receiver: dittomark goes by the name (an explicit import of another `awaitPointerEventScope` rules
/// it out). Where UAST puts the call, measured with lint:
/// - its `uastParent` (through parentheses) must be the variable or the return itself, so
///   `this.awaitPointerEventScope { }` (parent: the qualified expression) never reports;
/// - a local variable: `val x = …`, a destructuring declaration, and the left side of `?:` (UAST
///   keeps it in a temporary variable: quirk);
/// - a return: `return …`, a function's expression body, and the last statement of *any* lambda
///   (UAST wraps it in an implicit return whatever the lambda's type, even `Unit`).
fn return_from_await(f: &KtFile, call: u32, out: &mut Sink) {
    if imported(f, b"awaitPointerEventScope").is_some() {
        return;
    }
    // `skipParenthesizedExprUp(node.uastParent)`.
    let mut child = call;
    let mut parent = match f.tree.parent_of(call) {
        Some(p) => p,
        None => return,
    };
    // UAST drops an expression's annotations: `val x = @A awaitPointerEventScope { }` is the
    // variable's initializer (measured).
    while matches!(f.tree.k(parent), K::Parenthesized | K::Annotated) {
        child = parent;
        parent = match f.tree.parent_of(parent) {
            Some(p) => p,
            None => return,
        };
    }
    let assigned = match f.tree.k(parent) {
        K::Property => is_local(f, parent) && initializer(f, parent) == Some(child),
        K::DestructuringDeclaration => f.tree.last_child(parent) == Some(child),
        K::Binary => f.op_kind(parent) == T::Elvis && f.tree.first_child(parent) == Some(child),
        _ => false,
    };
    let returned = !assigned
        && match f.tree.k(parent) {
            K::Return => f.tree.last_child(parent) == Some(child),
            K::Fun => f.own_token(parent, T::Eq).is_some() && f.tree.last_child(parent) == Some(child),
            K::Block => {
                f.tree.parent_of(parent).is_some_and(|l| f.tree.k(l) == K::FunctionLiteral) && f.tree.last_child(parent) == Some(child)
            }
            _ => false,
        };
    if !assigned && !returned {
        return;
    }
    if returned {
        // Inside an anonymous function lint reported nothing (measured); left out.
        let mut up = Some(parent);
        while let Some(n) = up {
            if f.tree.k(n) == K::Fun && f.name_node(n).is_none() {
                return;
            }
            up = f.tree.parent_of(n);
        }
        match valid_return(f, parent) {
            Some(false) => {}
            // Valid, or it depends on a type dittomark cannot read.
            _ => return,
        }
    }
    // A declaration of this file by that name is what the call is (lint resolves it to
    // `PointerInputScope`'s member, or reports nothing).
    if shadowed(f, call, b"awaitPointerEventScope") {
        return;
    }
    out.report(&RETURN_FROM_AWAIT_POINTER_EVENT_SCOPE, call, f.span(call).0, "Returning from awaitPointerEventScope may cause some input events to be dropped");
}

/// `validUseOfAwaitPointerEventScopeWithReturn`: some enclosing call is named `pointerInput`,
/// `PointerInputEventHandler` or `coroutineScope`, or some enclosing variable's initializer is a
/// lambda whose expected type is `suspend PointerInputScope.(…) -> …`. `None` when a variable's
/// declared type is not written as a function type (a type alias): lint expands it.
fn valid_return(f: &KtFile, from: u32) -> Option<bool> {
    let mut cur = Some(from);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::Call => {
                if matches!(callee_name(f, n), Some(b"pointerInput" | b"PointerInputEventHandler" | b"coroutineScope")) {
                    return Some(true);
                }
            }
            K::Property | K::ValueParameter => {
                if let Some(init) = initializer(f, n).filter(|&i| f.tree.k(i) == K::Lambda) {
                    match declared_type(f, n) {
                        None => {}
                        Some(t) => match suspend_pointer_input_type(f, t) {
                            Some(true) => return Some(true),
                            Some(false) => {}
                            None => return None,
                        },
                    }
                    let _ = init;
                }
            }
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
    Some(false)
}

/// Whether a written type is `suspend PointerInputScope.(…) -> …` (parenthesized or nullable);
/// `None` when it is not written as a function type.
fn suspend_pointer_input_type(f: &KtFile, typeref: u32) -> Option<bool> {
    let mut holder = typeref;
    if let Some(n) = f.tree.child(holder, K::NullableType) {
        holder = n;
    }
    let Some(ft) = f.tree.child(holder, K::FunctionType) else {
        return None;
    };
    let suspend = f.tree.child(holder, K::ModifierList).is_some_and(|m| f.modifier_list_has(m, Soft::Suspend));
    let receiver = f.tree.child(ft, K::FunctionTypeReceiver).and_then(|r| f.tree.child(r, K::TypeReference));
    Some(suspend && receiver.is_some_and(|r| type_is(f, r, "androidx.compose.ui.input.pointer.PointerInputScope")))
}

// --- SuspiciousCompositionLocalModifierReadDetector --------------------------------------------

/// `SuspiciousCompositionLocalModifierReadDetector`: `currentValueOf(local)` in `onAttach` /
/// `onDetach` or a constructor (an `init` block) of a class that lists
/// `CompositionLocalConsumerModifierNode` among its direct supertypes, or anywhere inside a
/// `lazy { }` call.
fn composition_local_read(f: &KtFile, call: u32, out: &mut Sink) {
    if !is_call_to(f, call, b"currentValueOf", "androidx.compose.ui.node", true) {
        return;
    }
    let local = || {
        // `getArgumentForParameter(1)` (0 is the receiver): `local`, by name or first.
        let args: Vec<u32> = value_args(f, call).collect();
        let arg = args.iter().copied().find(|&a| f.tree.child(a, K::ValueArgumentName).is_some_and(|n| f.text(n) == b"local")).or_else(|| {
            args.first().copied().filter(|&a| !is_named_arg(f, a))
        });
        match arg.and_then(|a| arg_expression(f, a)) {
            Some(e) => f.text_str(e).to_string(),
            None => "a composition local".to_string(),
        }
    };
    let at = call_start(f, call);
    // `reportIfInNodeLifecycleCallback`: up to the nearest method, stopping at a lambda's body.
    let mut cur = f.tree.parent_of(call);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::Block if f.tree.parent_of(n).is_some_and(|l| f.tree.k(l) == K::FunctionLiteral) => break,
            K::Fun if is_local(f, n) || f.name_node(n).is_none() => break,
            K::Fun => {
                if is_consumer_node(f, n) {
                    if let Some(name @ (b"onAttach" | b"onDetach")) = f.name(n) {
                        let name = String::from_utf8_lossy(name);
                        let action = if name == "onAttach" { "attach" } else { "detach" };
                        out.report(
                            &SUSPICIOUS_COMPOSITION_LOCAL_MODIFIER_READ,
                            call,
                            at,
                            format!(
                                "Reading {} in {name} will only access the CompositionLocal's value when the modifier is {action}ed. To be notified of the latest value of the CompositionLocal, read the value in one of the modifier's other callbacks.",
                                local()
                            ),
                        );
                    }
                }
                break;
            }
            K::PropertyAccessor => break,
            K::ClassInitializer | K::SecondaryConstructor | K::PrimaryConstructor => {
                if is_consumer_node(f, n) {
                    out.report(&SUSPICIOUS_COMPOSITION_LOCAL_MODIFIER_READ, call, at, "CompositionLocals cannot be read in modifiers before the node is attached.");
                }
                break;
            }
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
    // `reportIfInLazyBlock`: any enclosing call of `kotlin.lazy`.
    let mut cur = f.tree.parent_of(call);
    while let Some(n) = cur {
        if f.tree.k(n) == K::Call && callee_name(f, n) == Some(b"lazy") && is_call_to(f, n, b"lazy", "kotlin", false) {
            out.report(
                &SUSPICIOUS_COMPOSITION_LOCAL_MODIFIER_READ,
                call,
                at,
                format!(
                    "Reading {} lazily will only access the CompositionLocal's value once. To be notified of the latest value of the CompositionLocal, read the value in one of the modifier's callbacks.",
                    local()
                ),
            );
            break;
        }
        cur = f.tree.parent_of(n);
    }
}

/// Whether the class a member is declared in implements `CompositionLocalConsumerModifierNode`
/// directly (`implementsListTypes`).
fn is_consumer_node(f: &KtFile, member: u32) -> bool {
    let class = match f.tree.k(member) {
        K::PrimaryConstructor => f.tree.parent_of(member),
        _ => f.tree.parent_of(member).filter(|&b| f.tree.k(b) == K::ClassBody).and_then(|b| f.tree.parent_of(b)),
    };
    let Some(class) = class.filter(|&c| matches!(f.tree.k(c), K::Class | K::ObjectDeclaration)) else { return false };
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| {
        f.tree.k(e) == K::SuperTypeEntry
            && f.tree.child(e, K::TypeReference).is_some_and(|t| type_is(f, t, "androidx.compose.ui.node.CompositionLocalConsumerModifierNode"))
    })
}

// --- ColorDetector (ui-graphics) ---------------------------------------------------------------

/// `ColorDetector`: `Color(0x…)` with one argument, an integer literal written in hex, whose
/// digits (without `_` and `L`) are not eight.
fn color(f: &KtFile, call: u32, out: &mut Sink) {
    let mut args = value_args(f, call);
    let (Some(arg), None) = (args.next(), args.next()) else { return };
    if f.tree.child(call, K::LambdaArgument).is_some() {
        return;
    }
    let Some(lit) = arg_expression(f, arg).filter(|&e| f.tree.k(e) == K::IntConst) else { return };
    let text = f.text(lit);
    if text.len() < 2 || !text[..2].eq_ignore_ascii_case(b"0x") {
        return;
    }
    // An unsigned literal (`0xFF0000u`) is not reported (measured).
    if text.iter().any(|&b| b == b'u' || b == b'U') {
        return;
    }
    if !is_call_to(f, call, b"Color", "androidx.compose.ui.graphics", false) {
        return;
    }
    let hex = &text[2..];
    let len = hex.iter().filter(|&&b| b != b'_' && b != b'L').count();
    let at = f.span(lit).0;
    match len {
        8 => {}
        6 => out.report(&MISSING_COLOR_ALPHA_CHANNEL, call, at, "Missing Color alpha channel"),
        _ => out.report(&INVALID_COLOR_HEX_VALUE, call, at, "Invalid Color hex value"),
    }
}

// --- LocaleInvalidLanguageTagDetector (ui-text) ------------------------------------------------

/// `LocaleInvalidLanguageTagDetector`: the constructors `Locale(languageTag: String)` and
/// `LocaleList(languageTags: String)` of `androidx.compose.ui.text.intl`, with a tag that
/// evaluates to a string holding `_`. dittomark evaluates string literals and templates of constant
/// parts, `+` and parentheses of them, and `const val`s of this file; lint's evaluator follows
/// more (a constant elsewhere): those are misses.
fn language_tag(f: &KtFile, call: u32, out: &mut Sink) {
    let name = callee_name(f, call).unwrap_or(b"");
    let param: &[u8] = if name == b"Locale" { b"languageTag" } else { b"languageTags" };
    let args: Vec<u32> = value_args(f, call).collect();
    let arg = match args.iter().copied().find(|&a| is_named_arg(f, a)) {
        Some(_) => args.iter().copied().find(|&a| f.tree.child(a, K::ValueArgumentName).is_some_and(|n| f.text(n) == param)),
        None if args.len() == 1 => Some(args[0]),
        None => None,
    };
    let Some(expr) = arg.and_then(|a| arg_expression(f, a)) else { return };
    let expr = deparenthesize_only(f, expr);
    let Some(value) = eval_string(f, expr, 0) else { return };
    if !value.contains('_') {
        return;
    }
    if !is_call_to(f, call, name, "androidx.compose.ui.text.intl", false) {
        return;
    }
    out.report(&INVALID_LANGUAGE_TAG_DELIMITER, call, f.span(expr).0, "A hyphen (-), not an underscore (_) delimiter should be used in a language tag");
}

/// `skipParenthesizedExprDown`: parentheses only.
fn deparenthesize_only(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        match f.tree.first_child(e) {
            Some(c) => e = c,
            None => break,
        }
    }
    e
}

/// UAST's `evaluate()` for a string, as far as this file says.
fn eval_string(f: &KtFile, e: u32, depth: u32) -> Option<String> {
    if depth > 16 {
        return None;
    }
    let e = deparenthesize_only(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let mut s = String::new();
            for c in f.tree.children(e) {
                match f.tree.k(c) {
                    K::LiteralStringEntry => s.push_str(std::str::from_utf8(f.text(c)).ok()?),
                    K::EscapeStringEntry => s.push(unescape(f.text(c))?),
                    K::LongTemplateEntry => s.push_str(&eval_string(f, f.tree.first_child(c)?, depth + 1)?),
                    _ => return None,
                }
            }
            Some(s)
        }
        K::Binary if f.op_kind(e) == T::Plus => {
            let mut s = eval_string(f, f.tree.first_child(e)?, depth + 1)?;
            s.push_str(&eval_string(f, f.tree.last_child(e)?, depth + 1)?);
            Some(s)
        }
        K::NameRef => {
            // A top-level `const val` of this file that nothing closer or imported hides.
            let name = f.text(e);
            if resolve_local(f, e, name).is_some() || imported(f, name).is_some() {
                return None;
            }
            let d = f.tree.children(0).find(|&d| f.tree.k(d) == K::Property && f.name(d) == Some(name))?;
            if !f.has_modifier(d, Soft::Const) {
                return None;
            }
            eval_string(f, initializer(f, d)?, depth + 1)
        }
        _ => None,
    }
}

fn unescape(t: &[u8]) -> Option<char> {
    match t {
        b"\\t" => Some('\t'),
        b"\\b" => Some('\u{8}'),
        b"\\n" => Some('\n'),
        b"\\r" => Some('\r'),
        b"\\'" => Some('\''),
        b"\\\"" => Some('"'),
        b"\\\\" => Some('\\'),
        b"\\$" => Some('$'),
        _ if t.len() == 6 && t.starts_with(b"\\u") => char::from_u32(u32::from_str_radix(std::str::from_utf8(&t[2..]).ok()?, 16).ok()?),
        _ => None,
    }
}

// --- NonObservableLocaleDetector ---------------------------------------------------------------

/// `isInvokedWithinComposable`, where the source decides it: the expression is in the body of a
/// `@Composable` function (or getter) with no lambda in between. lint goes up to the nearest
/// lambda or method, passing local variables and object literals; a lambda passed to an inline
/// function is passed too, and a lambda's own composability is its parameter's type: both need
/// the call resolved, so any lambda (or local function, a lambda to UAST) gives `None`.
fn in_composable_body(f: &KtFile, e: u32) -> Option<bool> {
    let mut cur = f.tree.parent_of(e);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::FunctionLiteral => return None,
            K::Fun => {
                if is_local(f, n) || f.name_node(n).is_none() {
                    return None;
                }
                return Some(is_composable(f, n));
            }
            K::PropertyAccessor => {
                if is_composable(f, n) {
                    return Some(true);
                }
                // An annotation on the property could target its getter (`@get:Composable`).
                let prop = f.tree.parent_of(n)?;
                return if f.annotations(prop).next().is_some() { None } else { Some(false) };
            }
            // A property of an object literal: lint looks past the anonymous class.
            K::Property if !is_local(f, n) && !in_object_literal(f, n) => return Some(false),
            // A default value: the parameter is the declaration lint stops at.
            K::ValueParameter | K::ClassInitializer | K::SecondaryConstructor | K::PrimaryConstructor | K::File => return Some(false),
            K::Class => return Some(false),
            K::ObjectDeclaration if !f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) => return Some(false),
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
    Some(false)
}

fn in_object_literal(f: &KtFile, member: u32) -> bool {
    f.tree
        .parent_of(member)
        .filter(|&b| f.tree.k(b) == K::ClassBody)
        .and_then(|b| f.tree.parent_of(b))
        .and_then(|o| f.tree.parent_of(o))
        .is_some_and(|l| f.tree.k(l) == K::ObjectLiteral)
}

/// `NonObservableLocaleDetector`: `java.util.Locale.getDefault(…)`,
/// `android.os.LocaleList.getAdjustedDefault()` or `androidx.core.os.LocaleListCompat
/// .getAdjustedDefault()` invoked within a composable (see `in_composable_body`).
fn non_observable_locale(f: &KtFile, call: u32, out: &mut Sink) {
    let name = callee_name(f, call).unwrap_or(b"");
    let classes: &[&str] = if name == b"getDefault" { &["java.util.Locale"] } else { &["android.os.LocaleList", "androidx.core.os.LocaleListCompat"] };
    let static_of = |class: &str| {
        let simple = class.rsplit('.').next().unwrap_or(class).as_bytes();
        match f.tree.parent_of(call).filter(|&p| is_qualified(f, p) && f.tree.last_child(p) == Some(call)) {
            Some(p) => match qualified_parts(f, p) {
                Some((r, _)) => {
                    let r = f.text(r);
                    r == class.as_bytes() || (r == simple && refers_to(f, simple, class))
                }
                None => false,
            },
            // A statically imported `getDefault`.
            None => imported(f, name).is_some_and(|path| path.len() == class.len() + 1 + name.len() && path.starts_with(class.as_bytes())),
        }
    };
    if !classes.iter().any(|c| static_of(c)) {
        return;
    }
    if in_composable_body(f, call) != Some(true) {
        return;
    }
    out.report(&NON_OBSERVABLE_LOCALE, call, call_start(f, call), "Reading locale in a non-observable way in a composable function");
}
