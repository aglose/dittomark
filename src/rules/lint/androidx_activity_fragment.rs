//! Androidx activity, activity-compose and fragment lint: the checks that ship inside the library's AAR.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/activity (`activity-lint`,
//! `activity-compose-lint`) and `…/fragment` (`fragment-lint`, `fragment-testing-lint`,
//! `fragment-testing-manifest-lint`); measured against the jars HomeSafe and Element X load:
//! activity 1.13.0, activity-compose 1.13.0, fragment 1.9.1, fragment-testing(-manifest) 1.8.9.
//! Registries: ActivityIssueRegistry, ActivityComposeIssueRegistry, FragmentIssueRegistry,
//! FragmentTestingIssueRegistry, FragmentTestingManifestIssueRegistry.
//! Issues:
//! - FragmentTagUsage (FragmentTagDetector): every `<fragment>` element of a layout, at its name.
//! - DialogFragmentCallbacksDetector (OnCreateDialogIncorrectCallbackDetector): a call named
//!   `setOnCancelListener` / `setOnDismissListener` anywhere in the body of a method named
//!   `onCreateDialog` of a class or object whose first supertype, as written, has the simple name
//!   `DialogFragment` (`KtClassOrObject.getSuperNames().firstOrNull()`: names, not resolution). The
//!   names of the calls are not resolved either. At the call, its receiver included.
//! - UseGetLayoutInflater: `android.view.LayoutInflater.from(x)` in a class whose superclass's
//!   simple name is `DialogFragment` (`superClassType.presentableText`), at the call (receiver
//!   included). Kotlin message.
//! - InvalidUseOfOnBackPressed (OnBackPressedDetector): a call of any method named `onBackPressed`
//!   whose nearest enclosing UAST method is named `handledOnBackPressed` (sic: the callback's method
//!   is `handleOnBackPressed`, so only code that names a method so is reported). Local functions and
//!   lambdas are not methods in UAST; constructors, `init` blocks and accessors are.
//! - NoCollectCallFound (CollectProgressDetector): `androidx.activity.compose.PredictiveBackHandler`'s
//!   `onBack` lambda that never names its parameter, or names it but never names
//!   `collect`/`collectIndexed`/`collectLatest`.
//! - UnsafeRepeatOnLifecycleDetector: a call named `repeatOnLifecycle` in `onCreateView`,
//!   `onViewCreated`, `onActivityCreated` or `onViewStateRestored` of a class that inherits from
//!   `androidx.fragment.app.Fragment` but not through `DialogFragment`, unless the call's enclosing
//!   call has a receiver and the text of its outermost enclosing expression says
//!   `viewLifecycleOwner` (any case).
//!
//! Kotlin only (dittomark does not parse Java). Calls are taken to resolve (the code compiles): lint
//! drops calls it cannot resolve, and a call of a variable of function type is an `invoke`, which
//! dittomark recognises when the variable is declared in scope in the file. Not decided (lint
//! reports, dittomark does not): an `onBack` lambda whose `it` is named only inside nested lambdas
//! without declared parameters (whether those have an implicit `it` depends on their callee's
//! type), and superclass chains through library classes outside `supers::LIBRARY`. dittomark reports
//! where lint does not only for code that does not compile, and for `x.onBackPressed()` inside a
//! `handledOnBackPressed` when `onBackPressed` is a property of function type of `x`'s type.
//! NoCollectCallFound's scope includes `Scope.TEST_SOURCES` (lint runs it on test sources too).
//!
//! Class hierarchies (UnsafeRepeatOnLifecycleDetector, and RepeatOnLifecycleWrongUsage in
//! `androidx_lifecycle.rs`) are followed through the project's own Kotlin classes and typealiases
//! (resolved as the compiler does from the source: enclosing classes, explicit import, package,
//! `*` imports) and through the library classes in `supers::LIBRARY` (their superclasses read from
//! the AARs' classes with javap). A chain that reaches another library class is not decided and
//! nothing is reported for it.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_start, names_class, receiver, resolve, selector_parent};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static FRAGMENT_TAG_USAGE: RuleMeta = RuleMeta {
    id: "FragmentTagUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DIALOG_FRAGMENT_CALLBACKS_DETECTOR: RuleMeta = RuleMeta {
    id: "DialogFragmentCallbacksDetector",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_GET_LAYOUT_INFLATER: RuleMeta = RuleMeta {
    id: "UseGetLayoutInflater",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_USE_OF_ON_BACK_PRESSED: RuleMeta = RuleMeta {
    id: "InvalidUseOfOnBackPressed",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NO_COLLECT_CALL_FOUND: RuleMeta = RuleMeta {
    id: "NoCollectCallFound",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSAFE_REPEAT_ON_LIFECYCLE_DETECTOR: RuleMeta = RuleMeta {
    id: "UnsafeRepeatOnLifecycleDetector",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &FRAGMENT_TAG_USAGE,
    &DIALOG_FRAGMENT_CALLBACKS_DETECTOR,
    &USE_GET_LAYOUT_INFLATER,
    &INVALID_USE_OF_ON_BACK_PRESSED,
    &NO_COLLECT_CALL_FOUND,
    &UNSAFE_REPEAT_ON_LIFECYCLE_DETECTOR,
];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("InvalidFragmentVersionForActivityResult", "needs the build variant's resolved dependencies (the Gradle model's fragment version)"),
    ("LaunchDuringComposition", "needs to know whether a lambda is @Composable: the parameter type of the library function it is passed to, and inline/noinline resolution"),
    ("ContextCastToActivity", "measured silent: lint 9.6 with activity-compose 1.13.0's jar reports no `LocalContext.current as Activity` (that version compares the resolved receiver's name to `LocalContext` only; androidx-main also accepts `getLocalContext`); the newer check needs the cast's target class hierarchy across libraries"),
    ("FragmentLiveDataObserve", "needs the resolved method's class (LiveData.observe), argument and parameter types (Fragment, LifecycleOwner) and recursion into resolved methods"),
    ("FragmentBackPressedCallback", "needs the resolved method's class (OnBackPressedDispatcher.addCallback), argument and parameter types and recursion into resolved methods"),
    ("FragmentAddMenuProvider", "needs the resolved method's class (MenuHost.addMenuProvider), argument and parameter types and recursion into resolved methods"),
    ("UseRequireInsteadOfGet", "needs the receiver's type (a Fragment subclass) and UAST's asSourceString rendering of the replaced expression for the message"),
    ("DetachAndAttachSameFragment", "needs the receiver types (FragmentManager, FragmentTransaction), argument types and data flow from beginTransaction()"),
    ("FragmentGradleConfiguration", "a build-script check defined twice under this id (fragment-testing and fragment-testing-manifest): how many incidents lint makes depends on which of the two jars the dependency graph loads; Groovy scripts are not parsed"),
];

const DIALOG_FRAGMENT: &[u8] = b"DialogFragment";
const PREDICTIVE_BACK_HANDLER: &str = "androidx.activity.compose.PredictiveBackHandler";
const LAYOUT_INFLATER: &str = "android.view.LayoutInflater";

/// Facts: a candidate `repeatOnLifecycle` call (`a` = the enclosing class's superclass, encoded by
/// `supers::encode_superclass`; `n` = how many times UAST visits it, and `supers::AMBIGUOUS`).
const UNSAFE_REPEAT: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["fragment"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // `context.getNameLocation(element)`: the tag name, after the `<`.
        out.report(&FRAGMENT_TAG_USAGE, e, f.elem(e).name_start, "Replace the <fragment> tag with FragmentContainerView.");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Class, K::ObjectDeclaration, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) != K::Call {
            if out.is_enabled(&UNSAFE_REPEAT_ON_LIFECYCLE_DETECTOR) {
                supers::record(f, n, out);
            }
            return;
        }
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"setOnCancelListener" | b"setOnDismissListener" => dialog_callbacks(f, n, name, out),
            b"from" => layout_inflater(f, n, out),
            b"onBackPressed" => on_back_pressed(f, n, out),
            b"repeatOnLifecycle" => unsafe_repeat(f, n, out),
            b"PredictiveBackHandler" => no_collect(f, n, name, out),
            _ => {}
        }
    }

    /// `PredictiveBackHandler` called through an import alias.
    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            if i.path != PREDICTIVE_BACK_HANDLER.as_bytes() || alias == b"PredictiveBackHandler" {
                continue;
            }
            for n in 0..f.tree.len() as u32 {
                if f.tree.k(n) == K::Call && callee_name(f, n) == Some(alias) && receiver(f, n).is_none() {
                    no_collect(f, n, alias, out);
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let calls = p.own(UNSAFE_REPEAT);
        if calls.is_empty() {
            return;
        }
        let h = supers::Hierarchy::new(p);
        for c in calls {
            // `hasFragmentAsSuperType`: `DialogFragment` before `Fragment`, along the superclasses.
            let verdict = h.walk(p.s(c.a), c.n & supers::AMBIGUOUS != 0, |fq| match fq {
                b"androidx.fragment.app.DialogFragment" => Some(false),
                b"androidx.fragment.app.Fragment" => Some(true),
                _ => None,
            });
            if verdict == Some(true) {
                for _ in 0..(c.n >> 8) {
                    out.report(&UNSAFE_REPEAT_ON_LIFECYCLE_DETECTOR, c, "The repeatOnLifecycle API should be used with viewLifecycleOwner");
                }
            }
        }
    }
}

// --- DialogFragmentCallbacksDetector ---------------------------------------------------------

/// `OnCreateDialogIncorrectCallbackDetector`: lint visits each class whose first super name is
/// `DialogFragment` and walks the bodies of its methods named `onCreateDialog`, everything inside
/// included (lambdas, local functions, object literals). A call inside two such bodies (an object
/// literal that is itself such a class) is reported once for each.
fn dialog_callbacks(f: &KtFile, call: u32, name: &[u8], out: &mut Sink) {
    let msg = if name == b"setOnCancelListener" {
        "Use onCancel() instead of calling setOnCancelListener() from onCreateDialog()"
    } else {
        "Use onDismiss() instead of calling setOnDismissListener() from onCreateDialog()"
    };
    let mut child = call;
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        if f.tree.k(a) == K::Fun && f.name(a) == Some(b"onCreateDialog") && in_body(f, a, child) {
            if let Some(class) = f.tree.parent_of(a).filter(|&b| f.tree.k(b) == K::ClassBody).and_then(|b| f.tree.parent_of(b)) {
                if matches!(f.tree.k(class), K::Class | K::ObjectDeclaration) && first_super_name(f, class) == Some(DIALOG_FRAGMENT) {
                    for _ in 0..uast_visits(f, class) {
                        out.report(&DIALOG_FRAGMENT_CALLBACKS_DETECTOR, call, call_start(f, call), msg);
                    }
                }
            }
        }
        child = a;
        p = f.tree.parent_of(a);
    }
}

/// Whether `child` (a direct child of the function `fun`) is its body (`uastBody`).
fn in_body(f: &KtFile, fun: u32, child: u32) -> bool {
    body_block(f, fun) == Some(child) || body_expression(f, fun) == Some(child)
}

/// `KtClassOrObject.getSuperNames().firstOrNull()`: the referenced name of the first supertype
/// entry whose type is a user type (`a.b.C<T>` gives `C`), as written.
fn first_super_name<'a>(f: &KtFile<'a>, class: u32) -> Option<&'a [u8]> {
    let list = f.tree.child(class, K::SuperTypeList)?;
    for e in f.tree.children(list) {
        let Some(t) = f.tree.child(e, K::TypeReference) else { continue };
        let Some(ut) = f.tree.child(t, K::UserType) else { continue };
        if let Some(name) = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last() {
            return Some(unquote(f.text(name)));
        }
    }
    None
}

fn unquote(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

// --- UseGetLayoutInflater ----------------------------------------------------------------------

fn layout_inflater(f: &KtFile, call: u32, out: &mut Sink) {
    // `LayoutInflater.from(Context)`: the method of `android.view.LayoutInflater` with one parameter.
    let is_from = match receiver(f, call) {
        Some(r) => names_class(f, r, LAYOUT_INFLATER),
        None => refers_to(f, b"from", "android.view.LayoutInflater.from"),
    };
    if !is_from || f.tree.child(call, K::LambdaArgument).is_some() || value_args(f, call).count() != 1 {
        return;
    }
    // `node.getContainingUClass()?.superClassType?.presentableText == "DialogFragment"`.
    let Some(class) = f.tree.ancestor(call, &[K::Class, K::ObjectDeclaration, K::EnumEntry]) else { return };
    let sup = match f.tree.k(class) {
        // An enum constant's body is a class whose superclass is the enum.
        K::EnumEntry => {
            if f.tree.child(class, K::ClassBody).is_none() {
                return;
            }
            f.tree.ancestor(class, &[K::Class]).and_then(|e| f.name(e))
        }
        _ => superclass_simple_name(f, class),
    };
    if sup != Some(DIALOG_FRAGMENT) {
        return;
    }
    for _ in 0..uast_visits(f, call) {
        out.report(&USE_GET_LAYOUT_INFLATER, call, call_start(f, call), "Use of LayoutInflater.from(Context) detected. Consider using layoutInflater instead");
    }
}

/// The simple name of a class's superclass as written: the supertype called with arguments, or,
/// in a class with only secondary constructors, a supertype entry (only a class can be named
/// `DialogFragment` there).
fn superclass_simple_name<'a>(f: &KtFile<'a>, class: u32) -> Option<&'a [u8]> {
    let list = f.tree.child(class, K::SuperTypeList)?;
    let simple = |e: u32| -> Option<&'a [u8]> {
        let t = f.tree.child(e, K::TypeReference)?;
        let ut = f.tree.child(t, K::UserType)?;
        f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last().map(|n| unquote(f.text(n)))
    };
    if let Some(e) = f.tree.children(list).find(|&e| f.tree.k(e) == K::SuperTypeCallEntry) {
        return simple(e);
    }
    if f.tree.k(class) == K::Class && f.tree.child(class, K::PrimaryConstructor).is_none() && members(f, class).any(|m| f.tree.k(m) == K::SecondaryConstructor) {
        return f.tree.children(list).filter(|&e| f.tree.k(e) == K::SuperTypeEntry).filter_map(simple).find(|&s| s == DIALOG_FRAGMENT);
    }
    None
}

// --- InvalidUseOfOnBackPressed -----------------------------------------------------------------

fn on_back_pressed(f: &KtFile, call: u32, out: &mut Sink) {
    if is_variable_invoke(f, call) {
        return;
    }
    if nearest_uast_method(f, call).and_then(|m| f.name(m)) != Some(b"handledOnBackPressed") {
        return;
    }
    for _ in 0..uast_visits(f, call) {
        out.report(&INVALID_USE_OF_ON_BACK_PRESSED, call, call_start(f, call), "Should not call onBackPressed inside of OnBackPressedCallback.handledOnBackPressed");
    }
}

/// Whether an unqualified call invokes a variable of function type declared in scope in this file
/// (UAST's method name is then `invoke`, and lint's method-name dispatch does not see it).
pub(super) fn is_variable_invoke(f: &KtFile, call: u32) -> bool {
    if selector_parent(f, call).is_some() {
        return false;
    }
    let Some(callee) = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef) else { return false };
    resolve(f, callee).is_some()
}

/// `getParentOfType<UMethod>()`: the nearest enclosing function UAST makes a method of. A local
/// or anonymous function is a lambda there; an accessor, a constructor (with its parameters'
/// defaults) and an `init` block are methods (`Some` of a node that is not a named function).
pub(super) fn nearest_uast_method(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Fun if !is_local(f, a) && f.name(a).is_some() => return Some(a),
            K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor | K::PrimaryConstructor => return Some(a),
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    None
}

// --- NoCollectCallFound ------------------------------------------------------------------------

fn no_collect(f: &KtFile, call: u32, name: &[u8], out: &mut Sink) {
    let is_pbh = match receiver(f, call) {
        None => refers_to(f, name, PREDICTIVE_BACK_HANDLER),
        Some(r) => name == b"PredictiveBackHandler" && f.tree.k(r) == K::DotQualified && f.text(r) == b"androidx.activity.compose",
    };
    if !is_pbh || is_variable_invoke(f, call) {
        return;
    }
    // `computeKotlinArgumentMapping`: `PredictiveBackHandler(enabled: Boolean = true, onBack: …)`.
    let mut back = None;
    let mut position = 0;
    for arg in value_args(f, call) {
        let Some(e) = arg_expression(f, arg) else { continue };
        let is_on_back = match f.tree.child(arg, K::ValueArgumentName) {
            Some(nm) => f.text(nm) == b"onBack",
            None => {
                position += 1;
                position == 2
            }
        };
        if is_on_back {
            back = Some(e);
        }
    }
    if let Some(l) = f.tree.child(call, K::LambdaArgument) {
        back = f.tree.first_child(l);
    }
    let Some(mut back) = back else { return };
    // UAST hands an annotated expression as the expression itself.
    while f.tree.k(back) == K::Annotated {
        match f.tree.children(back).find(|&c| f.tree.k(c) != K::AnnotationEntry && f.tree.k(c) != K::Annotation) {
            Some(e) => back = e,
            None => return,
        }
    }
    let report =|out: &mut Sink, at: u32, what: &str| {
        let msg = format!("You must call collect() on Flow {what}");
        for _ in 0..uast_visits(f, call) {
            out.report(&NO_COLLECT_CALL_FOUND, call, at, msg.clone());
        }
    };
    match f.tree.k(back) {
        // An anonymous function is a lambda in UAST, but not a `KtLambdaExpression`: no parameter
        // is found unreferenced, no reference is found, and the lambda's `name` is null.
        K::Fun if f.name(back).is_none() => report(out, f.span(back).0, "null"),
        K::Lambda => {
            let Some(lit) = f.tree.child(back, K::FunctionLiteral) else { return };
            match unreferenced_parameter(f, lit) {
                Unref::Unknown => {}
                Unref::Param(name, at) => report(out, at.unwrap_or(f.span(back).0), &String::from_utf8_lossy(name)),
                Unref::None => {
                    let refs = || f.tree.descendants(lit).filter(|&d| simple_name(f, d).is_some());
                    if refs().any(|d| matches!(simple_name(f, d), Some(b"collect" | b"collectIndexed" | b"collectLatest"))) {
                        return;
                    }
                    let at = refs().next().map_or(f.span(back).0, |d| f.span(d).0);
                    // `KtLambdaExpression.name` is null.
                    report(out, at, "null");
                }
            }
        }
        _ => {}
    }
}

/// `KtSimpleNameExpression.getReferencedName()` of a node that is one in PSI: a name reference,
/// an operation reference, a label, and the `this` / `super` reference.
fn simple_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    match f.tree.k(n) {
        K::NameRef => Some(unquote(f.text(n))),
        K::OperationRef => Some(f.text(n)),
        K::LabelQualifier => {
            let t = f.text(n);
            Some(if t.first() == Some(&b'@') { &t[1..] } else { &t[..t.len().saturating_sub(1)] })
        }
        K::This => Some(b"this"),
        K::Super => Some(b"super"),
        _ => None,
    }
}

enum Unref<'a> {
    /// Every parameter is referenced (or there is none to look at).
    None,
    /// The first unreferenced parameter: its name and where it is declared (none for `it`).
    Param(&'a [u8], Option<u32>),
    /// Depends on how many parameters a nested lambda takes (its callee's type).
    Unknown,
}

/// `findUnreferencedParameters().firstOrNull()` for the `onBack` lambda (one parameter). A name
/// counts as referenced anywhere in the lambda, except inside a nested lambda that declares a
/// parameter of that name, or, for `it`, a nested lambda with an implicit `it`. Whether a nested
/// lambda without declared parameters has an implicit `it` depends on the function it is passed
/// to: when that decides the answer, dittomark does not report.
fn unreferenced_parameter<'a>(f: &KtFile<'a>, lit: u32) -> Unref<'a> {
    let Some(list) = f.tree.child(lit, K::ValueParameterList) else {
        return match referenced(f, lit, b"it") {
            Some(true) => Unref::None,
            Some(false) => Unref::Param(b"it", None),
            None => Unref::Unknown,
        };
    };
    for p in f.tree.children(list) {
        if f.tree.k(p) != K::ValueParameter || f.tree.child(p, K::DestructuringDeclaration).is_some() {
            continue;
        }
        let Some(name) = f.name(p) else { continue };
        match referenced(f, lit, name) {
            Some(true) => {}
            Some(false) => return Unref::Param(name, Some(f.span(p).0)),
            None => return Unref::Unknown,
        }
    }
    Unref::None
}

/// `isParameterReferenced(name)`; `None` when only lambdas of unknown arity stand between.
fn referenced(f: &KtFile, lit: u32, name: &[u8]) -> Option<bool> {
    let mut unknown = false;
    for d in f.tree.descendants(lit) {
        if simple_name(f, d) != Some(name) {
            continue;
        }
        let mut shadow = Some(false);
        let mut p = f.tree.parent_of(d);
        while let Some(a) = p {
            if a == lit {
                break;
            }
            if f.tree.k(a) == K::FunctionLiteral {
                match f.tree.child(a, K::ValueParameterList) {
                    Some(l) => {
                        let declares = f.tree.children(l).any(|q| f.tree.k(q) == K::ValueParameter && f.tree.child(q, K::DestructuringDeclaration).is_none() && f.name(q) == Some(name));
                        if declares {
                            shadow = Some(true);
                            break;
                        }
                    }
                    None if name == b"it" => shadow = shadow.and(None),
                    None => {}
                }
            }
            p = f.tree.parent_of(a);
        }
        match shadow {
            Some(false) => return Some(true),
            Some(true) => {}
            None => unknown = true,
        }
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}

// --- UnsafeRepeatOnLifecycleDetector -----------------------------------------------------------

fn unsafe_repeat(f: &KtFile, call: u32, out: &mut Sink) {
    if !out.is_enabled(&UNSAFE_REPEAT_ON_LIFECYCLE_DETECTOR) || is_variable_invoke(f, call) {
        return;
    }
    // In a lifecycle function that has the view.
    let Some(method) = nearest_uast_method(f, call) else { return };
    if f.tree.k(method) != K::Fun || !matches!(f.name(method), Some(b"onCreateView" | b"onViewCreated" | b"onActivityCreated" | b"onViewStateRestored")) {
        return;
    }
    // `node.getParentOfType<UCallExpression>()?.receiver`, then the enclosing expressions' text.
    let Some(outer) = f.tree.ancestor(call, &[K::Call]) else { return };
    if receiver(f, outer).is_some() && mentions_view_lifecycle_owner(top_expression_text(f, outer)) {
        return;
    }
    let Some(class) = f.tree.ancestor(call, &[K::Class, K::ObjectDeclaration]) else { return };
    if f.tree.k(class) == K::Class && is_interface(f, class) {
        return;
    }
    let mut enc = Vec::new();
    let ambiguous = supers::encode_superclass(f, class, &mut enc);
    let times = uast_visits(f, call) as u64;
    out.fact(UNSAFE_REPEAT, call, call_start(f, call), &enc, b"", b"", (times << 8) | if ambiguous { supers::AMBIGUOUS } else { 0 });
}

/// The text of the outermost UAST expression around `n` (the walk up through
/// `getParentOfType<UExpression>()` stops at the first that mentions `viewLifecycleOwner`, and each
/// expression's text contains its children's, so the outermost one decides).
fn top_expression_text<'a>(f: &KtFile<'a>, n: u32) -> &'a [u8] {
    let mut top = n;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        let k = f.tree.k(a);
        let expr = match k {
            // A named member function, a class and its body are declarations, not expressions; a
            // local function or property is a `UDeclarationsExpression` (without text: skipped
            // too, its block holds it).
            K::Fun => f.name(a).is_none(),
            _ => is_expression(k),
        };
        if expr {
            top = a;
        }
        p = f.tree.parent_of(a);
    }
    f.text(top)
}

/// `contains("viewLifecycleOwner", ignoreCase = true) || contains("getViewLifecycleOwner", …)`
/// (the second is in the first). Kotlin's `Char.equals(ignoreCase)`: equal upper cases, or equal
/// lower cases of the upper cases, so `İ` and `ı` match `i`.
fn mentions_view_lifecycle_owner(text: &[u8]) -> bool {
    const NEEDLE: &[u8] = b"viewlifecycleowner";
    'start: for i in 0..text.len() {
        let mut at = i;
        for &n in NEEDLE {
            let Some(&b) = text.get(at) else { return false };
            if b.to_ascii_lowercase() == n {
                at += 1;
            } else if n == b'i' && b == 0xC4 && matches!(text.get(at + 1), Some(0xB0 | 0xB1)) {
                // `İ` (U+0130) and `ı` (U+0131), in UTF-8.
                at += 2;
            } else {
                continue 'start;
            }
        }
        return true;
    }
    false
}

// --- class hierarchy across the project ----------------------------------------------------------

/// Superclass chains through the project's Kotlin classes and known library classes.
pub(super) mod supers {
    use super::*;
    use std::collections::HashMap;

    /// A named class or object (`a` = fully qualified name, `b` = its superclass as
    /// `encode_superclass` writes it, `n` = `INTERFACE` / `AMBIGUOUS`).
    pub const CLASS: u16 = 0;
    /// A typealias (`a` = fully qualified name, `b` = its target, encoded the same way).
    pub const ALIAS: u16 = 1;
    pub const INTERFACE: u64 = 1;
    /// The superclass is one of several supertype entries written without a constructor call (a
    /// class with only secondary constructors): `b` lists them, separated by line ends.
    pub const AMBIGUOUS: u64 = 2;

    /// Library classes and their superclasses (javap on fragment 1.9.1, activity 1.13.0, core
    /// 1.19.1, appcompat 1.7.1, material 1.12.0, preference 1.2.1, navigation-fragment 2.9.6);
    /// `None`: a root as far as these checks go (no Fragment or ComponentActivity above).
    pub const LIBRARY: &[(&str, Option<&str>)] = &[
        ("androidx.fragment.app.Fragment", None),
        ("androidx.fragment.app.DialogFragment", Some("androidx.fragment.app.Fragment")),
        ("androidx.fragment.app.ListFragment", Some("androidx.fragment.app.Fragment")),
        ("androidx.appcompat.app.AppCompatDialogFragment", Some("androidx.fragment.app.DialogFragment")),
        ("com.google.android.material.bottomsheet.BottomSheetDialogFragment", Some("androidx.appcompat.app.AppCompatDialogFragment")),
        ("androidx.preference.PreferenceFragmentCompat", Some("androidx.fragment.app.Fragment")),
        ("androidx.preference.PreferenceDialogFragmentCompat", Some("androidx.fragment.app.DialogFragment")),
        ("androidx.navigation.fragment.NavHostFragment", Some("androidx.fragment.app.Fragment")),
        ("android.app.Activity", None),
        ("androidx.core.app.ComponentActivity", Some("android.app.Activity")),
        ("androidx.activity.ComponentActivity", Some("androidx.core.app.ComponentActivity")),
        ("androidx.fragment.app.FragmentActivity", Some("androidx.activity.ComponentActivity")),
        ("androidx.appcompat.app.AppCompatActivity", Some("androidx.fragment.app.FragmentActivity")),
        ("kotlin.Any", None),
        ("java.lang.Object", None),
    ];

    /// Record a named class, object or typealias for `Hierarchy`. Every one is recorded, those
    /// without supertypes too: a name the project declares hides one a `*` import would bring.
    pub fn record(f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
            return;
        }
        let mut fq = Vec::new();
        if !qualified_name(f, n, &mut fq) {
            return;
        }
        let mut b = Vec::new();
        let at = f.name_node(n).map_or(f.span(n).0, |nm| f.span(nm).0);
        if f.tree.k(n) == K::TypeAlias {
            if let Some(ut) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) {
                encode(f, n, ut, &mut b);
            }
            out.fact(ALIAS, n, at, &fq, &b, b"", 0);
            return;
        }
        let interface = f.tree.k(n) == K::Class && is_interface(f, n);
        let ambiguous = !interface && encode_superclass(f, n, &mut b);
        let flags = if interface { INTERFACE } else { 0 } | if ambiguous { AMBIGUOUS } else { 0 };
        out.fact(CLASS, n, at, &fq, &b, b"", flags);
    }

    /// The superclass of a class or object, as candidate names (see `encode`). True when it is
    /// one of several entries written without a call (a class with only secondary
    /// constructors), each listed on its own line. Empty: no superclass but `Any`.
    pub fn encode_superclass(f: &KtFile, class: u32, out: &mut Vec<u8>) -> bool {
        let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
        let user_type = |e: u32| f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType));
        if let Some(e) = f.tree.children(list).find(|&e| f.tree.k(e) == K::SuperTypeCallEntry) {
            if let Some(ut) = user_type(e) {
                encode(f, class, ut, out);
            }
            return false;
        }
        let secondary_only = f.tree.k(class) == K::Class && f.tree.child(class, K::PrimaryConstructor).is_none() && members(f, class).any(|m| f.tree.k(m) == K::SecondaryConstructor);
        if !secondary_only {
            return false;
        }
        for e in f.tree.children(list).filter(|&e| f.tree.k(e) == K::SuperTypeEntry) {
            if let Some(ut) = user_type(e) {
                if !out.is_empty() {
                    out.push(b'\n');
                }
                encode(f, class, ut, out);
            }
        }
        true
    }

    /// The fully qualified name of a class, object or typealias; false for one declared inside a
    /// function or an object literal.
    fn qualified_name(f: &KtFile, n: u32, out: &mut Vec<u8>) -> bool {
        let mut parts: Vec<&[u8]> = Vec::new();
        let mut cur = Some(n);
        while let Some(c) = cur {
            match f.tree.k(c) {
                K::Class | K::ObjectDeclaration | K::TypeAlias => match f.name(c) {
                    Some(name) => parts.push(name),
                    None if f.tree.k(c) == K::ObjectDeclaration && is_companion(f, c) => parts.push(b"Companion"),
                    None => return false,
                },
                K::Fun | K::Lambda | K::PropertyAccessor | K::ObjectLiteral | K::Block => return false,
                _ => {}
            }
            cur = f.tree.parent_of(c);
        }
        out.extend_from_slice(package_name(f));
        for p in parts.iter().rev() {
            if !out.is_empty() {
                out.push(b'.');
            }
            out.extend_from_slice(p);
        }
        true
    }

    /// A user type as its candidate fully qualified names, best first, separated by spaces, each
    /// led by `D` (an explicit import: that or nothing) or `C` (taken if the project declares it
    /// or it is a known library class): enclosing classes' nested classes, the import, the name
    /// as written if qualified, the file's package, `*` imports.
    fn encode(f: &KtFile, at: u32, ut: u32, out: &mut Vec<u8>) {
        let mut path = Vec::new();
        user_type_path(f, ut, &mut path);
        if path.is_empty() {
            return;
        }
        let first_end = path.iter().position(|&b| b == b'.').unwrap_or(path.len());
        let put = |kind: u8, prefix: &[u8], name: &[u8], out: &mut Vec<u8>| {
            if out.last().is_some_and(|&b| b != b'\n') {
                out.push(b' ');
            }
            out.push(kind);
            out.extend_from_slice(prefix);
            if !prefix.is_empty() {
                out.push(b'.');
            }
            out.extend_from_slice(name);
        };
        let mut c = f.tree.parent_of(at);
        while let Some(o) = c {
            if matches!(f.tree.k(o), K::Class | K::ObjectDeclaration) {
                let mut fq = Vec::new();
                if qualified_name(f, o, &mut fq) {
                    put(b'C', &fq, &path, out);
                }
            }
            c = f.tree.parent_of(o);
        }
        let (first, rest) = path.split_at(first_end);
        if let Some(i) = imports(f).find(|i| !i.star && i.local_name() == first) {
            let mut full = i.path.to_vec();
            full.extend_from_slice(rest);
            put(b'D', b"", &full, out);
            return;
        }
        if first_end < path.len() {
            put(b'C', b"", &path, out);
        }
        put(b'C', package_name(f), &path, out);
        for i in imports(f).filter(|i| i.star) {
            put(b'C', i.path, &path, out);
        }
    }

    /// `a.b.C` of the user type `a.b.C<Int>`.
    fn user_type_path(f: &KtFile, ut: u32, out: &mut Vec<u8>) {
        for c in f.tree.children(ut) {
            match f.tree.k(c) {
                K::UserType => user_type_path(f, c, out),
                K::NameRef => {
                    if !out.is_empty() {
                        out.push(b'.');
                    }
                    out.extend_from_slice(unquote(f.text(c)));
                }
                _ => {}
            }
        }
    }

    pub struct Hierarchy<'p> {
        p: &'p Project<'p>,
        classes: HashMap<&'p [u8], &'p Fact>,
        aliases: HashMap<&'p [u8], &'p Fact>,
    }

    enum Step<'p> {
        Class(&'p [u8]),
        Unknown,
    }

    impl<'p> Hierarchy<'p> {
        pub fn new(p: &'p Project<'p>) -> Self {
            let mut classes = HashMap::new();
            for c in p.own(CLASS) {
                classes.entry(p.s(c.a)).or_insert(c);
            }
            let mut aliases = HashMap::new();
            for a in p.own(ALIAS) {
                aliases.entry(p.s(a.a)).or_insert(a);
            }
            Hierarchy { p, classes, aliases }
        }

        /// Walk the superclass chain from an encoded superclass, asking `stop` about each class
        /// met; its first answer is the result. `None` when the chain ends (`Any`) without an
        /// answer or leaves what dittomark knows.
        pub fn walk(&self, enc: &'p [u8], ambiguous: bool, stop: impl Fn(&[u8]) -> Option<bool>) -> Option<bool> {
            let mut enc = enc;
            let mut ambiguous = ambiguous;
            for _ in 0..64 {
                let fq = if ambiguous {
                    // A class has one superclass: an entry known to be a class is it (the others
                    // are interfaces, whether dittomark knows them or not).
                    let mut found = None;
                    for entry in enc.split(|&b| b == b'\n') {
                        if let Step::Class(fq) = self.resolve(entry, 0) {
                            if self.classes.get(fq).is_some_and(|c| c.n & INTERFACE != 0) {
                                continue;
                            }
                            found = Some(fq);
                            break;
                        }
                    }
                    match found {
                        Some(fq) => fq,
                        None => return None,
                    }
                } else {
                    if enc.is_empty() {
                        return None;
                    }
                    match self.resolve(enc, 0) {
                        Step::Class(fq) => fq,
                        Step::Unknown => return None,
                    }
                };
                if let Some(v) = stop(fq) {
                    return Some(v);
                }
                if let Some(c) = self.classes.get(fq) {
                    if c.n & INTERFACE != 0 {
                        return None;
                    }
                    enc = self.p.s(c.b);
                    ambiguous = c.n & AMBIGUOUS != 0;
                    continue;
                }
                // A library class: on along the table (it never leads back into the project).
                let mut lib = fq;
                loop {
                    match LIBRARY.iter().find(|(name, _)| name.as_bytes() == lib) {
                        Some((_, Some(sup))) => lib = sup.as_bytes(),
                        _ => return None,
                    }
                    if let Some(v) = stop(lib) {
                        return Some(v);
                    }
                }
            }
            None
        }

        /// The class an encoded type names, following typealiases.
        fn resolve(&self, enc: &'p [u8], depth: u32) -> Step<'p> {
            if depth > 16 {
                return Step::Unknown;
            }
            for cand in enc.split(|&b| b == b' ') {
                let Some((&kind, fq)) = cand.split_first() else { continue };
                if let Some(a) = self.aliases.get(fq) {
                    return self.resolve(self.p.s(a.b), depth + 1);
                }
                let known = self.classes.contains_key(fq) || LIBRARY.iter().any(|(n, _)| n.as_bytes() == fq);
                if known {
                    return Step::Class(fq);
                }
                if kind == b'D' {
                    return Step::Unknown;
                }
            }
            Step::Unknown
        }
    }
}
