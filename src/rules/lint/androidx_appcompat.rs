//! Androidx appcompat lint (AppCompatIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `appcompat/appcompat-lint` (`ColorStateListAlphaDetector`,
//! `ImageViewTintDetector`, `OnClickXmlDetector`, `SwitchUsageXmlDetector`,
//! `TextViewCompoundDrawablesXmlDetector`, `SwitchUsageCodeDetector`, and the
//! `BaseMethodDeprecationDetector`s `DrawableLoadingDetector`, `ColorStateListLoadingDetector`,
//! `TextViewCompoundDrawablesApiDetector`, `SetActionBarDetector`), checked against appcompat
//! 1.7.1's `lint.jar` (`lint-args` beside each fixture's `expected.xml`).
//! Issues: UseAndroidAlpha, UseAppTint, UsingOnClickInXml, UseSwitchCompatOrMaterialXml,
//! UseCompatTextViewDrawableXml, UseCompatLoadingForDrawables, UseCompatLoadingForColorStateLists,
//! UseCompatTextViewDrawableApis, UseSwitchCompatOrMaterialCode, UseSupportActionBar.
//!
//! lint runs these checks in a module whose dependencies include appcompat (often only
//! transitively: HomeSafe imports nothing from it, and lint ran them there). greenlight cannot see the
//! dependency graph and runs them everywhere.
//!
//! The Kotlin issues are about a call's resolved method (`Context.getDrawable(int)`, …), so they
//! depend on the receiver's type. greenlight reports a call only where the source spells that type
//! out: the receiver is a name (behind parentheses or `!!`) declared in the file with one of the
//! classes below as its type (see `typed_receiver`). Calls on an implicit `this`, on an
//! expression (`context.resources.getDrawable(…)`) or on a name whose type is inferred are not
//! decided and not reported. Java sources are not parsed. `UseSupportActionBar` runs in the
//! semantic pass (`sem_node`) using resolved method signatures and class hierarchy.

use super::chrome_os_source::{call_start, resolve_local, type_is_one_of, visit_count};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::{ty, Sig, SigKind};

pub const IMPLEMENTED: bool = true;

pub static USE_ANDROID_ALPHA: RuleMeta = RuleMeta {
    id: "UseAndroidAlpha",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_APP_TINT: RuleMeta = RuleMeta {
    id: "UseAppTint",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USING_ON_CLICK_IN_XML: RuleMeta = RuleMeta {
    id: "UsingOnClickInXml",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_SWITCH_XML: RuleMeta = RuleMeta {
    id: "UseSwitchCompatOrMaterialXml",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_COMPAT_DRAWABLE_XML: RuleMeta = RuleMeta {
    id: "UseCompatTextViewDrawableXml",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_COMPAT_LOADING_DRAWABLES: RuleMeta = RuleMeta {
    id: "UseCompatLoadingForDrawables",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_COMPAT_LOADING_CSL: RuleMeta = RuleMeta {
    id: "UseCompatLoadingForColorStateLists",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_COMPAT_DRAWABLE_APIS: RuleMeta = RuleMeta {
    id: "UseCompatTextViewDrawableApis",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_SWITCH_CODE: RuleMeta = RuleMeta {
    id: "UseSwitchCompatOrMaterialCode",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_SUPPORT_ACTION_BAR: RuleMeta = RuleMeta {
    id: "UseSupportActionBar",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &USE_ANDROID_ALPHA,
    &USE_APP_TINT,
    &USING_ON_CLICK_IN_XML,
    &USE_SWITCH_XML,
    &USE_COMPAT_DRAWABLE_XML,
    &USE_COMPAT_LOADING_DRAWABLES,
    &USE_COMPAT_LOADING_CSL,
    &USE_COMPAT_DRAWABLE_APIS,
    &USE_SWITCH_CODE,
    &USE_SUPPORT_ACTION_BAR,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SWITCH_MSG: &str = "Use `SwitchCompat` from AppCompat or `MaterialSwitch` from Material library";
const SUPPORT_ACTION_BAR_MSG: &str = "Use `AppCompatActivity.setSupportActionBar`";

/// `TextViewCompoundDrawablesXmlDetector.ATTRS_MAP`, in its order.
const ATTRS_MAP: &[(&str, &str)] = &[
    ("drawableLeft", "drawableLeftCompat"),
    ("drawableRight", "drawableRightCompat"),
    ("drawableTop", "drawableTopCompat"),
    ("drawableBottom", "drawableBottomCompat"),
    ("drawableStart", "drawableStartCompat"),
    ("drawableEnd", "drawableEndCompat"),
    ("drawableTint", "drawableTint"),
    ("drawableTintMode", "drawableTintMode"),
];

/// Classes whose `getDrawable(int)` is `android.content.Context`'s (a final method there): the
/// receiver types greenlight accepts for `MethodLocation("android.content.Context", "getDrawable")`.
const CONTEXTS: &[&str] = &[
    "android.content.Context",
    "android.content.ContextWrapper",
    "android.view.ContextThemeWrapper",
    "android.app.Activity",
    "android.app.Application",
    "android.app.Service",
];
const RESOURCES: &[&str] = &["android.content.res.Resources"];
/// `TextView` and framework subclasses that do not override the compound drawable tint setters.
const TEXT_VIEWS: &[&str] = &["android.widget.TextView", "android.widget.Button", "android.widget.EditText"];
const SWITCH: &[&str] = &["android.widget.Switch"];

#[derive(Default)]
pub struct Check {
    min_sdk: u32,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    // --- XML -----------------------------------------------------------------------------------

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // `ColorStateListAlphaDetector` applies to every resource folder; the others are
        // `LayoutDetector`s (tested per file below).
        ALL_RESOURCES
    }

    fn elements(&self) -> &'static [&'static str] {
        &["selector", "ImageView", "ImageButton", "Switch", "TextView"]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["onClick"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"selector" {
            color_state_list_alpha(f, e, out);
            return;
        }
        if f.kind != XmlKind::Layout {
            return;
        }
        match f.name(e) {
            b"ImageView" | b"ImageButton" => {
                if let Some(a) = f.attr_uri(e, ANDROID_URI, b"tint") {
                    out.report_attr(&USE_APP_TINT, e, a, "Must use `app:tint` instead of `android:tint`");
                }
            }
            b"Switch" => out.report_elem(&USE_SWITCH_XML, f, e, SWITCH_MSG),
            _ => {
                for (from, to) in ATTRS_MAP {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, from.as_bytes()) {
                        out.report_attr(&USE_COMPAT_DRAWABLE_XML, e, a, format!("Use `app:{to}` instead of `android:{from}`"));
                    }
                }
            }
        }
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // `OnClickXmlDetector` (a `LayoutDetector`): `onClick` in any namespace, or none.
        // `context.report(incident, minSdkLessThan(23))`.
        if f.kind != XmlKind::Layout || self.min_sdk >= 23 {
            return;
        }
        if f.value(a).starts_with(b"@{") {
            return;
        }
        out.report_attr(&USING_ON_CLICK_IN_XML, e, a, "Use databinding or explicit wiring of click listener in code");
    }

    // --- Kotlin --------------------------------------------------------------------------------

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Binary, K::ValueParameter, K::Property, K::SuperTypeCallEntry, K::SuperTypeEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Call => self.call(f, n, out),
            K::Binary => tint_property_assignment(f, n, out),
            K::ValueParameter => switch_parameter(f, n, out),
            K::Property => switch_property(f, n, out),
            _ => switch_supertype(f, n, out),
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        use_support_action_bar(cx, n, out);
    }
}

const APPCOMPAT_ACTIVITY: &str = "androidx.appcompat.app.AppCompatActivity";

fn is_activity_set_action_bar(sig: &Sig) -> bool {
    sig.member
        && sig.kind == SigKind::Fun
        && &*sig.owner == "android.app.Activity"
        && &*sig.name == "setActionBar"
        && sig.params.len() == 1
        && ty::fq_of(&sig.params[0].ty) == Some("android.widget.Toolbar")
}

/// `SetActionBarDetector` (`UseSupportActionBar`): `android.app.Activity.setActionBar(Toolbar)`
/// called on a receiver whose static type extends `androidx.appcompat.app.AppCompatActivity`.
fn use_support_action_bar(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    if callee_name(f, call) != Some(b"setActionBar") {
        return;
    }
    if let Some(recv) = cx.sem.call_receiver(call) {
        if f.tree.k(recv) == K::Super {
            let Some(class) = f.tree.ancestor(call, &[K::Class, K::ObjectDeclaration]) else { return };
            let Some(supers) = cx.super_callees(recv, call, class) else { return };
            if supers.is_empty() || !supers.iter().all(|s| is_activity_set_action_bar(s)) {
                return;
            }
            let ok = if let Some(ty_ref) = f.tree.child(recv, K::TypeReference) {
                let t = cx.sem.type_of_ref(ty_ref);
                ty::fq_of(&t).is_some_and(|fq| cx.is_subclass_of(fq, APPCOMPAT_ACTIVITY))
            } else {
                cx.class_node_is_subclass_of(class, APPCOMPAT_ACTIVITY)
            };
            if ok {
                out.report(&USE_SUPPORT_ACTION_BAR, call, call_start(f, call), SUPPORT_ACTION_BAR_MSG);
            }
            return;
        }
        let Ok(callees) = cx.callees(call) else { return };
        if callees.is_empty() || !callees.iter().all(|c| is_activity_set_action_bar(&c.sig)) {
            return;
        }
        // UAST `UCallExpression.receiverType` uses the un-narrowed variable type rather than a
        // Kotlin smart cast (`if (a is AppCompatActivity) a.setActionBar(tb)` does not report).
        let bare = deparenthesize(f, recv);
        if f.tree.k(bare) == K::NameRef {
            let v = cx.sem.resolve_value(bare, f.text(bare));
            let raw_ty = cx.sem.val_type(&v);
            let Some(raw_fq) = ty::fq_of(&raw_ty) else { return };
            if !cx.is_subclass_of(raw_fq, APPCOMPAT_ACTIVITY) {
                return;
            }
        }
        let recv_ty = cx.sem.type_of(recv);
        let Some(fq) = ty::fq_of(&recv_ty) else { return };
        if !cx.is_subclass_of(fq, APPCOMPAT_ACTIVITY) {
            return;
        }
        out.report(&USE_SUPPORT_ACTION_BAR, call, call_start(f, call), SUPPORT_ACTION_BAR_MSG);
        return;
    }

    // Implicit receiver (`setActionBar(tb)` inside an AppCompatActivity, extension, or scope lambda).
    let Ok(callees) = cx.callees(call) else { return };
    if callees.is_empty() || !callees.iter().all(|c| is_activity_set_action_bar(&c.sig)) {
        return;
    }
    let Ok(cands) = cx.sem.call_cands(call) else { return };
    if cands.is_empty() {
        return;
    }
    if !cands.iter().all(|c| c.recv.as_ref().and_then(ty::fq_of).is_some_and(|fq| cx.is_subclass_of(fq, APPCOMPAT_ACTIVITY))) {
        return;
    }
    out.report(&USE_SUPPORT_ACTION_BAR, call, call_start(f, call), SUPPORT_ACTION_BAR_MSG);
}

/// `ColorStateListAlphaDetector`: every `<item>` below a `<selector>` (`getElementsByTagName`,
/// so an item of a nested selector is reported once for each selector around it) with
/// `android:color` and `app:alpha` but not `android:alpha`, at its `app:alpha`.
fn color_state_list_alpha(f: &XmlFile, e: u32, out: &mut Sink) {
    for item in e + 1..f.elem(e).end {
        if f.name(item) != b"item" || f.attr_uri(item, ANDROID_URI, b"color").is_none() {
            continue;
        }
        if let Some(a) = f.attr_uri(item, AUTO_URI, b"alpha") {
            if f.attr_uri(item, ANDROID_URI, b"alpha").is_none() {
                out.report_attr(&USE_ANDROID_ALPHA, item, a, "Must use `android:alpha` if `app:alpha` is used");
            }
        }
    }
}

impl Check {
    /// The `BaseMethodDeprecationDetector`s: a call of one of the methods on a receiver whose
    /// declared type makes the resolved method the one the detector names.
    fn call(&self, f: &KtFile, call: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, call) else { return };
        let (issue, classes, arity, msg): (&'static RuleMeta, &[&str], &[usize], &str) = match name {
            b"getDrawable" => (&USE_COMPAT_LOADING_DRAWABLES, CONTEXTS, &[1], ""),
            b"getColorStateList" => (&USE_COMPAT_LOADING_CSL, RESOURCES, &[1], ""),
            b"setCompoundDrawableTintList" => {
                (&USE_COMPAT_DRAWABLE_APIS, TEXT_VIEWS, &[1], "Use `TextViewCompat.setCompoundDrawableTintList()`")
            }
            b"setCompoundDrawableTintMode" => {
                (&USE_COMPAT_DRAWABLE_APIS, TEXT_VIEWS, &[1], "Use `TextViewCompat.setCompoundDrawableTintMode()`")
            }
            _ => return,
        };
        let Some(q) = f.tree.parent_of(call) else { return };
        if !matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) || f.tree.last_child(q) != Some(call) {
            return;
        }
        let Some(recv) = f.tree.first_child(q) else { return };
        // The overloads the conditions name: one `int` (or `ColorStateList`, `Mode`) parameter;
        // `Resources.getDrawable(int, Theme)` too.
        let args = value_args(f, call).count() + f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
        let Some(t) = typed_receiver(f, recv) else { return };
        let (issue, msg) = if name == b"getDrawable" {
            if type_is_one_of(f, t, CONTEXTS) && args == 1 {
                (issue, "Use `AppCompatResources.getDrawable()`")
            } else if type_is_one_of(f, t, RESOURCES) && (args == 1 || args == 2) {
                (issue, "Use `ResourcesCompat.getDrawable()`")
            } else {
                return;
            }
        } else {
            if !type_is_one_of(f, t, classes) || !arity.contains(&args) {
                return;
            }
            if name == b"getColorStateList" {
                // Two conditions, `minSdkAtLeast(24)` and `minSdkLessThan(24)`: one survives.
                if self.min_sdk >= 24 {
                    (issue, "Use `ContextCompat.getColorStateList()`")
                } else {
                    (issue, "Use `AppCompatResources.getColorStateList()`")
                }
            } else {
                (issue, msg)
            }
        };
        report_visits(f, call, out, issue, call_start(f, call), msg);
    }
}

/// `tv.compoundDrawableTintList = x`: UAST makes the assignment to the Java bean property a call
/// of its setter, which `visitMethodCall` meets once, located at the whole assignment.
fn tint_property_assignment(f: &KtFile, n: u32, out: &mut Sink) {
    if f.op_kind(n) != T::Eq {
        return;
    }
    let Some(left) = f.tree.first_child(n) else { return };
    if !matches!(f.tree.k(left), K::DotQualified | K::SafeQualified) {
        return;
    }
    let Some((recv, sel)) = qualified_parts(f, left) else { return };
    if f.tree.k(sel) != K::NameRef {
        return;
    }
    let msg = match f.text(sel) {
        b"compoundDrawableTintList" => "Use `TextViewCompat.setCompoundDrawableTintList()`",
        b"compoundDrawableTintMode" => "Use `TextViewCompat.setCompoundDrawableTintMode()`",
        _ => return,
    };
    if !typed_receiver(f, recv).is_some_and(|t| type_is_one_of(f, t, TEXT_VIEWS)) {
        return;
    }
    report_visits(f, n, out, &USE_COMPAT_DRAWABLE_APIS, f.span(n).0, msg);
}

/// Reports `k` times where lint's visitors meet the node `k` times (an assignment to a Java bean
/// property visits its parts twice: `visit_count`); not at all where that is not known.
fn report_visits(f: &KtFile, n: u32, out: &mut Sink, issue: &'static RuleMeta, off: u32, msg: &str) {
    report_times(f, n, 1, out, issue, off, msg);
}

fn report_times(f: &KtFile, n: u32, times: u32, out: &mut Sink, issue: &'static RuleMeta, off: u32, msg: &str) {
    let Some(k) = visit_count(f, n) else { return };
    for _ in 0..k * times {
        out.report(issue, n, off, msg);
    }
}

/// The declared type of an explicit receiver, where the source says it: a name (behind
/// parentheses or `!!`) that resolves in the file to a parameter or variable with a written type.
/// A member of an enclosing class counts only where no lambda, extension function or other class
/// stands between the use and the class (an implicit receiver there could have a member of that
/// name, which would win over the outer class's).
pub(crate) fn typed_receiver(f: &KtFile, recv: u32) -> Option<u32> {
    let mut e = recv;
    loop {
        match f.tree.k(e) {
            K::Parenthesized => e = f.tree.first_child(e)?,
            K::Postfix if f.op_kind(e) == T::ExclExcl => e = f.tree.first_child(e)?,
            _ => break,
        }
    }
    if f.tree.k(e) != K::NameRef {
        return None;
    }
    let d = resolve_name(f, e)?;
    if !matches!(f.tree.k(d), K::Property | K::ValueParameter) {
        return None;
    }
    if f.tree.k(d) == K::ValueParameter && f.tree.child(d, K::ModifierList).is_some_and(|m| f.modifier_list_has(m, Soft::Vararg)) {
        return None;
    }
    declared_type(f, d)
}

/// The declaration a simple name resolves to in the file (`resolve_local`), where that is certain:
/// a member of an enclosing class counts only where no lambda, extension function or other class
/// stands between the use and the class (an implicit receiver there could have a member of that
/// name, which would win over the outer class's).
pub(crate) fn resolve_name(f: &KtFile, e: u32) -> Option<u32> {
    let d = resolve_local(f, e, f.text(e))?;
    if let Some(body) = member_scope(f, d) {
        let mut cur = e;
        while let Some(p) = f.tree.parent_of(cur) {
            if p == body {
                break;
            }
            match f.tree.k(p) {
                K::FunctionLiteral | K::ClassBody => return None,
                K::Fun if receiver_type_of_fun(f, p) => return None,
                K::Property if psi_receiver(f, p) => return None,
                _ => {}
            }
            cur = p;
        }
    }
    Some(d)
}

/// The class body a member declaration (a property of the class, or a primary constructor
/// parameter) belongs to.
fn member_scope(f: &KtFile, d: u32) -> Option<u32> {
    let p = f.tree.parent_of(d)?;
    match f.tree.k(p) {
        K::ClassBody => Some(p),
        K::ValueParameterList => {
            let ctor = f.tree.parent_of(p)?;
            if f.tree.k(ctor) != K::PrimaryConstructor {
                return None;
            }
            f.tree.child(f.tree.parent_of(ctor)?, K::ClassBody)
        }
        _ => None,
    }
}

fn receiver_type_of_fun(f: &KtFile, fun: u32) -> bool {
    receiver_type(f, fun).is_some()
}

/// Whether a property is an extension property (a type before its name).
fn psi_receiver(f: &KtFile, prop: u32) -> bool {
    let Some(name) = f.name_node(prop) else { return false };
    f.tree.children(prop).any(|c| c < name && f.tree.k(c) == K::TypeReference)
}

// --- SwitchUsageCodeDetector -------------------------------------------------------------------
//
// `visitVariable` for every `UVariable` whose type is `android.widget.Switch`, at the variable's
// location (its declaration, KDoc included), and `visitClass` for every class listing `Switch`
// among its `uastSuperTypes`, at that type reference. A Kotlin property is several UAST
// variables: its backing field, and for a non-private `var` its setter's parameter (located at
// the property when the setter is not written); a `val` primary-constructor parameter is a
// parameter and a field. Measured with lint 9.6: `val`/`var` members and top-level properties,
// `private`, `lateinit`, `@JvmField`; a `for` loop's variable and a function type's parameter
// are not visited. Where the count is not known (written accessors, `@JvmStatic`, delegation,
// abstract or `expect` properties, a `var` constructor parameter, destructuring, an implicit
// `it`, inferred types other than a constructor call) greenlight reports nothing.

fn switch_parameter(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(list) = f.tree.parent_of(n) else { return };
    if f.tree.k(list) != K::ValueParameterList {
        return;
    }
    let Some(owner) = f.tree.parent_of(list) else { return };
    let times = match f.tree.k(owner) {
        K::Fun | K::SecondaryConstructor | K::FunctionLiteral => 1,
        K::PrimaryConstructor => {
            if f.own_token(n, T::Val).is_some() {
                2
            } else if f.own_token(n, T::Var).is_some() {
                return;
            } else {
                1
            }
        }
        _ => return,
    };
    if f.tree.child(n, K::ModifierList).is_some_and(|m| f.modifier_list_has(m, Soft::Vararg)) {
        return;
    }
    let Some(t) = declared_type(f, n) else { return };
    if !type_is_one_of(f, t, SWITCH) {
        return;
    }
    report_times(f, n, times, out, &USE_SWITCH_CODE, psi_start(f, n), SWITCH_MSG);
}

fn switch_property(f: &KtFile, n: u32, out: &mut Sink) {
    if f.script || psi_receiver(f, n) || f.tree.child(n, K::PropertyDelegate).is_some() {
        return;
    }
    let is_switch = match declared_type(f, n) {
        Some(t) => type_is_one_of(f, t, SWITCH),
        None => initializer(f, n).is_some_and(|i| is_switch_constructor(f, deparenthesize(f, i))),
    };
    if !is_switch {
        return;
    }
    let times = if is_local(f, n) {
        1
    } else {
        let Some(parent) = f.tree.parent_of(n) else { return };
        if !matches!(f.tree.k(parent), K::ClassBody | K::File) {
            return;
        }
        if f.tree.child(n, K::PropertyAccessor).is_some()
            || f.has_modifier(n, Soft::Abstract)
            || f.has_modifier(n, Soft::Expect)
            || f.has_modifier(n, Soft::External)
            || f.has_annotation(n, &[b"JvmStatic"])
        {
            return;
        }
        if f.tree.k(parent) == K::ClassBody && f.tree.parent_of(parent).is_some_and(|c| f.tree.k(c) == K::Class && is_interface(f, c)) {
            return;
        }
        let setter = f.own_token(n, T::Var).is_some() && !f.has_modifier(n, Soft::Private) && !f.has_annotation(n, &[b"JvmField"]);
        1 + setter as u32
    };
    report_times(f, n, times, out, &USE_SWITCH_CODE, psi_start(f, n), SWITCH_MSG);
}

/// `Switch(…)` or `android.widget.Switch(…)`: a constructor call, whose type is the class.
fn is_switch_constructor(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::Call => callee_name(f, e).is_some_and(|c| c == b"Switch" && refers_to(f, c, "android.widget.Switch")),
        K::DotQualified => {
            let Some((_, sel)) = qualified_parts(f, e) else { return false };
            f.tree.k(sel) == K::Call && callee_name(f, sel) == Some(b"Switch".as_slice()) && {
                let (s, _) = f.span(e);
                let (_, ce) = f.span(f.tree.first_child(sel).unwrap_or(sel));
                &f.src[s as usize..ce as usize] == b"android.widget.Switch"
            }
        }
        _ => false,
    }
}

fn switch_supertype(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(t) = f.tree.child(n, K::TypeReference) else { return };
    if !type_is_one_of(f, t, SWITCH) {
        return;
    }
    let Some(list) = f.tree.parent_of(n) else { return };
    let Some(class) = f.tree.parent_of(list) else { return };
    if !matches!(f.tree.k(class), K::Class | K::ObjectDeclaration) {
        return;
    }
    report_visits(f, class, out, &USE_SWITCH_CODE, f.span(t).0, SWITCH_MSG);
}
