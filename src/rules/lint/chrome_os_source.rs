//! lint's `ChromeOsSourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChromeOsSourceDetector.kt`.
//! Issues:
//! - ChromeOsOnConfigurationChanged: Poor performance with APIs inside onConfigurationChanged() (kotlin-syntactic)
//! - UnsupportedChromeOsCameraSystemFeature: Looking for Rear Camera only feature (kotlin-syntactic)
//! - SourceLockedOrientationActivity: Incompatible setRequestedOrientation value (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java).
//!
//! - ChromeOsOnConfigurationChanged: every call `finish()` with no arguments (by name; lint does
//!   not look at the class) inside the body of a function named `onConfigurationChanged` that is a
//!   method in UAST: a member or top-level function, not a local one. Lambdas, local functions and
//!   the methods of local and anonymous classes inside the body are searched too.
//! - SourceLockedOrientationActivity / UnsupportedChromeOsCameraSystemFeature: a call named
//!   `setRequestedOrientation` / `hasSystemFeature` (lint checks no class: any method that resolves)
//!   whose first argument is a reference whose *resolved* name is one of the portrait orientations /
//!   `FEATURE_CAMERA`. The resolved name is the declaration's own name: through an import alias it
//!   is the original name, for a parenthesized argument there is none, and for a Kotlin property
//!   that is not `const` it is its getter's name (so lint reports nothing). greenlight decides it where
//!   the source does: `ActivityInfo.X` / `PackageManager.X` (by import, or fully qualified), a name
//!   imported from those classes (alias included), and a local variable, parameter or `const`
//!   member of an enclosing class declared in the file. Other references (a constant of a class in
//!   another file, a member inherited from a supertype) are left out.
//!   Kotlin's property assignment `x.requestedOrientation = V` is a call of the Java setter in UAST
//!   and is reported the same way, at the whole assignment; greenlight reports it where the receiver is
//!   known to be an `Activity`: a parameter or local variable declared with that type, or the
//!   implicit/`this` receiver of a class or extension function whose (direct) supertype or
//!   receiver type is `Activity` or one of the androidx activity classes. An implicit receiver
//!   inside a lambda (which may have a receiver of its own) is left out.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CHROME_OS_ON_CONFIGURATION_CHANGED: RuleMeta = RuleMeta {
    id: "ChromeOsOnConfigurationChanged",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_CHROME_OS_CAMERA_SYSTEM_FEATURE: RuleMeta = RuleMeta {
    id: "UnsupportedChromeOsCameraSystemFeature",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SOURCE_LOCKED_ORIENTATION_ACTIVITY: RuleMeta = RuleMeta {
    id: "SourceLockedOrientationActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CHROME_OS_ON_CONFIGURATION_CHANGED, &UNSUPPORTED_CHROME_OS_CAMERA_SYSTEM_FEATURE, &SOURCE_LOCKED_ORIENTATION_ACTIVITY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const UNSUPPORTED_ORIENTATIONS: &[&[u8]] = &[
    b"SCREEN_ORIENTATION_PORTRAIT",
    b"SCREEN_ORIENTATION_REVERSE_PORTRAIT",
    b"SCREEN_ORIENTATION_SENSOR_PORTRAIT",
    b"SCREEN_ORIENTATION_USER_PORTRAIT",
];
const CAMERA: &[&[u8]] = &[b"FEATURE_CAMERA"];

/// Classes whose instances have `Activity`'s Java property `requestedOrientation`.
const ACTIVITY_CLASSES: &[&str] = &[
    "android.app.Activity",
    "androidx.core.app.ComponentActivity",
    "androidx.activity.ComponentActivity",
    "androidx.fragment.app.FragmentActivity",
    "androidx.appcompat.app.AppCompatActivity",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Binary {
            return self.assignment(f, n, out);
        }
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"finish" => {
                if call_arg_count(f, n) == 0 && in_on_configuration_changed(f, n) {
                    report_visits(f, n, out, &CHROME_OS_ON_CONFIGURATION_CHANGED, call_start(f, n), "Calling `finish()` within `onConfigurationChanged()` can lead to redraws");
                }
            }
            b"setRequestedOrientation" => {
                if let Some(arg) = first_arg(f, n) {
                    if resolved_name_in(f, arg, UNSUPPORTED_ORIENTATIONS, "android.content.pm.ActivityInfo") {
                        report_visits(f, n, out, &SOURCE_LOCKED_ORIENTATION_ACTIVITY, call_start(f, n), ORIENTATION_MESSAGE);
                    }
                }
            }
            b"hasSystemFeature" => {
                if let Some(arg) = first_arg(f, n) {
                    if resolved_name_in(f, arg, CAMERA, "android.content.pm.PackageManager") {
                        report_visits(f, n, out, &UNSUPPORTED_CHROME_OS_CAMERA_SYSTEM_FEATURE, call_start(f, n), "You should look for any camera available on the device, not just the rear");
                    }
                }
            }
            _ => {}
        }
    }
}

const ORIENTATION_MESSAGE: &str = "You should not lock orientation of your activities, so that you can support a good user experience for any device or orientation";

impl Check {
    /// `receiver.requestedOrientation = value`: UAST's call of `Activity.setRequestedOrientation`.
    fn assignment(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.op_kind(n) != T::Eq {
            return;
        }
        let Some(left) = f.tree.first_child(n) else { return };
        let Some(right) = f.tree.last_child(n) else { return };
        if right == left || f.tree.k(right) == K::OperationRef {
            return;
        }
        let receiver_ok = match f.tree.k(left) {
            K::NameRef => f.text(left) == b"requestedOrientation" && implicit_receiver_is(f, n, ACTIVITY_CLASSES) && resolve_local(f, left, b"requestedOrientation").is_none(),
            K::DotQualified | K::SafeQualified => {
                let Some((recv, sel)) = qualified_parts(f, left) else { return };
                if f.tree.k(sel) != K::NameRef || f.text(sel) != b"requestedOrientation" {
                    return;
                }
                expression_is(f, recv, n, ACTIVITY_CLASSES)
            }
            _ => false,
        };
        if receiver_ok && resolved_name_in(f, right, UNSUPPORTED_ORIENTATIONS, "android.content.pm.ActivityInfo") {
            report_visits(f, n, out, &SOURCE_LOCKED_ORIENTATION_ACTIVITY, f.span(n).0, ORIENTATION_MESSAGE);
        }
    }
}

/// Whether the source says an explicit receiver is one of these classes: `this` (`this@Class`), a
/// variable or parameter declared with that type (also behind `!!`), or a cast to it.
pub(crate) fn expression_is(f: &KtFile, recv: u32, at: u32, classes: &[&str]) -> bool {
    match f.tree.k(recv) {
        K::This => match f.tree.first_child(recv) {
            None => implicit_receiver_is(f, at, classes),
            Some(label) => {
                let name = f.text(label);
                let name = name.strip_prefix(b"@").unwrap_or(name);
                let mut cur = recv;
                while let Some(p) = f.tree.parent_of(cur) {
                    if matches!(f.tree.k(p), K::Class | K::ObjectDeclaration) && f.name(p) == Some(name) {
                        return extends_one_of(f, p, classes);
                    }
                    cur = p;
                }
                false
            }
        },
        K::NameRef => match resolve_local(f, recv, f.text(recv)) {
            Some(d) if matches!(f.tree.k(d), K::ValueParameter | K::Property) => declared_type(f, d).map_or(false, |t| type_is_one_of(f, t, classes)),
            _ => false,
        },
        K::Postfix if f.op_kind(recv) == T::ExclExcl => f.tree.first_child(recv).map_or(false, |e| expression_is(f, e, at, classes)),
        K::Parenthesized => f.tree.first_child(recv).map_or(false, |e| expression_is(f, e, at, classes)),
        K::BinaryWithType if f.op_kind(recv) == T::As => f.tree.child(recv, K::TypeReference).map_or(false, |t| type_is_one_of(f, t, classes)),
        _ => false,
    }
}

/// Whether a call is inside the body of a function named `onConfigurationChanged` that UAST
/// sees as a method (not a local function).
fn in_on_configuration_changed(f: &KtFile, call: u32) -> bool {
    let mut child = call;
    while let Some(p) = f.tree.parent_of(child) {
        if f.tree.k(p) == K::Fun
            && f.name(p) == Some(b"onConfigurationChanged".as_slice())
            && matches!(f.tree.parent_of(p).map(|g| f.tree.k(g)), Some(K::ClassBody) | Some(K::File))
            && body_expression(f, p) == Some(child)
        {
            return true;
        }
        child = p;
    }
    false
}

/// Whether the receiver an unqualified member (or `this`) refers to at `n` is one of these
/// classes: the nearest enclosing extension function's receiver type, else the enclosing class's
/// direct supertypes. Inside a lambda (which may bring a receiver) it is not decided.
pub(crate) fn implicit_receiver_is(f: &KtFile, n: u32, classes: &[&str]) -> bool {
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        match f.tree.k(p) {
            K::FunctionLiteral => return false,
            K::Fun => {
                if let Some(r) = receiver_type(f, p) {
                    return type_is_one_of(f, r, classes);
                }
                if !matches!(f.tree.parent_of(p).map(|g| f.tree.k(g)), Some(K::ClassBody)) {
                    // A local function sees the enclosing scopes' receivers; a top-level one has none.
                    if is_top_level(f, p) {
                        return false;
                    }
                }
            }
            K::PropertyAccessor => {}
            K::ClassBody => {
                let Some(class) = f.tree.parent_of(p) else { return false };
                return extends_one_of(f, class, classes);
            }
            K::File => return false,
            _ => {}
        }
        cur = p;
    }
    false
}

/// Reports once per time lint visits the node (see `visit_count`); not at all where that is
/// unknown.
pub(crate) fn report_visits(f: &KtFile, n: u32, out: &mut Sink, issue: &'static RuleMeta, off: u32, msg: &str) {
    let Some(k) = visit_count(f, n) else { return };
    for _ in 0..k {
        out.report(issue, n, off, msg);
    }
}

// --- helpers shared by this batch's Kotlin ports -----------------------------------------------

/// Where lint's `getLocation` of a call starts: at the qualified expression the call is the
/// selector of (`a.b.finish()` starts at `a`), else at the call.
pub(crate) fn call_start(f: &KtFile, call: u32) -> u32 {
    match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(call) => f.span(p).0,
        _ => f.span(call).0,
    }
}

/// UAST's `valueArgumentCount`: the value arguments plus trailing lambdas.
pub(crate) fn call_arg_count(f: &KtFile, call: u32) -> usize {
    let mut n = value_args(f, call).count();
    n += f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
    n
}

/// UAST's `valueArguments.firstOrNull()` as an expression: `None` when it is a trailing lambda
/// (which is not a reference) or there is none.
pub(crate) fn first_arg(f: &KtFile, call: u32) -> Option<u32> {
    let arg = value_args(f, call).next()?;
    arg_expression(f, arg)
}

/// The declaration a simple name refers to when it is declared in an enclosing scope of the file:
/// a local variable or destructuring entry declared before it in an enclosing block, a parameter
/// of an enclosing function, lambda (`it` gives the `FunctionLiteral`), `for` or `catch`, or a
/// property (or primary-constructor parameter) of an enclosing class. `None` when the name is not
/// declared around it in this file (an import, a top-level or inherited declaration).
pub(crate) fn resolve_local(f: &KtFile, at: u32, name: &[u8]) -> Option<u32> {
    let mut child = at;
    while let Some(p) = f.tree.parent_of(child) {
        match f.tree.k(p) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(p) {
                    if s >= child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(s),
                        K::DestructuringDeclaration => {
                            for e in f.tree.children(s) {
                                if f.tree.k(e) == K::DestructuringEntry && f.name(e) == Some(name) {
                                    found = Some(e);
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if found.is_some() {
                    return found;
                }
            }
            K::Fun | K::Catch | K::SecondaryConstructor | K::PropertyAccessor => {
                if f.tree.k(child) != K::ValueParameterList {
                    if let Some(l) = f.tree.child(p, K::ValueParameterList) {
                        for prm in f.tree.children(l) {
                            if f.tree.k(prm) == K::ValueParameter && f.name(prm) == Some(name) {
                                return Some(prm);
                            }
                        }
                    }
                }
            }
            K::FunctionLiteral => match f.tree.child(p, K::ValueParameterList) {
                Some(l) => {
                    for prm in f.tree.descendants(l) {
                        if matches!(f.tree.k(prm), K::ValueParameter | K::DestructuringEntry) && f.name(prm) == Some(name) {
                            return Some(prm);
                        }
                    }
                }
                None if name == b"it" => return Some(p),
                None => {}
            },
            K::For => {
                if f.tree.k(child) == K::Body {
                    for c in f.tree.children(p) {
                        match f.tree.k(c) {
                            K::ValueParameter if f.name(c) == Some(name) => return Some(c),
                            K::DestructuringDeclaration => {
                                for e in f.tree.children(c) {
                                    if f.tree.k(e) == K::DestructuringEntry && f.name(e) == Some(name) {
                                        return Some(e);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            K::ClassBody => {
                for m in f.tree.children(p) {
                    if f.tree.k(m) == K::Property && f.name(m) == Some(name) {
                        return Some(m);
                    }
                }
                if let Some(class) = f.tree.parent_of(p) {
                    if let Some(ctor) = f.tree.child(class, K::PrimaryConstructor) {
                        for prm in value_params(f, ctor) {
                            if f.name(prm) == Some(name) {
                                return Some(prm);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        child = p;
    }
    None
}

/// The written name of a type reference's class, without nullability or type arguments:
/// `android.app.Activity` or `Activity`.
pub(crate) fn type_name<'a>(f: &KtFile<'a>, typeref: u32) -> Option<&'a [u8]> {
    let mut n = typeref;
    loop {
        match f.tree.k(n) {
            K::TypeReference | K::NullableType => n = f.tree.first_child(n)?,
            K::UserType => break,
            _ => return None,
        }
    }
    // A user type nests its qualifier; its type arguments are a trailing child.
    let (start, _) = f.span(n);
    let end = f.tree.children(n).filter(|&c| f.tree.k(c) == K::NameRef).last().map(|c| f.span(c).1)?;
    let text = &f.src[start as usize..end as usize];
    if text.iter().any(|b| b.is_ascii_whitespace()) {
        return None;
    }
    Some(text)
}

/// Whether a written type names one of these classes: fully qualified, or by a simple name the
/// file's imports (or package) make that class.
pub(crate) fn type_is_one_of(f: &KtFile, typeref: u32, classes: &[&str]) -> bool {
    let Some(name) = type_name(f, typeref) else { return false };
    names_one_of(f, name, classes)
}

pub(crate) fn names_one_of(f: &KtFile, name: &[u8], classes: &[&str]) -> bool {
    if name.contains(&b'.') {
        return classes.iter().any(|c| c.as_bytes() == name);
    }
    // `refers_to` also follows an alias.
    classes.iter().any(|c| refers_to(f, name, c))
}

/// Whether a class or object lists one of these classes among its direct supertypes.
pub(crate) fn extends_one_of(f: &KtFile, class: u32, classes: &[&str]) -> bool {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| match f.tree.child(e, K::TypeReference) {
        Some(t) => type_is_one_of(f, t, classes),
        None => false,
    })
}

/// Whether UAST's `resolvedName` of an argument is one of `names`, as far as the source says
/// (see the module comment): `None`-like answers (not a reference, not decidable) are `false`.
fn resolved_name_in(f: &KtFile, arg: u32, names: &[&[u8]], class: &str) -> bool {
    match f.tree.k(arg) {
        K::NameRef => {
            let t = f.text(arg);
            match resolve_local(f, arg, t) {
                Some(d) => {
                    if !names.contains(&t) {
                        return false;
                    }
                    match f.tree.k(d) {
                        // A class's property: a field only when `const`; otherwise UAST resolves
                        // to its getter, whose name is not the property's.
                        K::Property if !is_local(f, d) => f.has_modifier(d, Soft::Const),
                        // A primary-constructor `val`/`var` is a property, not `const`.
                        K::ValueParameter if f.tree.parent_of(f.tree.parent_of(d).unwrap_or(d)).map(|g| f.tree.k(g)) == Some(K::PrimaryConstructor) => {
                            f.own_token(d, T::Val).is_none() && f.own_token(d, T::Var).is_none()
                        }
                        _ => true,
                    }
                }
                None => {
                    // An explicit import (an alias resolves to the original name).
                    for i in imports(f) {
                        if !i.star && i.local_name() == t {
                            let last = i.last();
                            return names.contains(&last) && i.path.len() == class.len() + 1 + last.len() && i.path.starts_with(class.as_bytes());
                        }
                    }
                    names.contains(&t) && imports(f).any(|i| i.star && i.path == class.as_bytes())
                }
            }
        }
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, arg) else { return false };
            if f.tree.k(sel) != K::NameRef || !names.contains(&f.text(sel)) {
                return false;
            }
            match f.tree.k(recv) {
                K::NameRef => {
                    let r = f.text(recv);
                    if resolve_local(f, recv, r).is_some() {
                        return false;
                    }
                    if names_one_of(f, r, &[class]) {
                        return true;
                    }
                    // An object declared at the top of this file (unless an import names another):
                    // its `const` members are fields; any other property resolves to a getter.
                    if imported(f, r).is_some() {
                        return false;
                    }
                    let sel_name = f.text(sel);
                    f.tree.children(0).any(|d| {
                        f.tree.k(d) == K::ObjectDeclaration
                            && f.name(d) == Some(r)
                            && f.tree.child(d, K::ClassBody).map_or(false, |b| {
                                f.tree.children(b).any(|m| f.tree.k(m) == K::Property && f.name(m) == Some(sel_name) && f.has_modifier(m, Soft::Const))
                            })
                    })
                }
                K::DotQualified => f.text(recv) == class.as_bytes(),
                _ => false,
            }
        }
        _ => false,
    }
}

/// How many times lint's UAST visitors meet a node: twice for each enclosing assignment `a.b = …`
/// to a Java bean property (UAST adds a synthetic setter call that holds the same expressions,
/// so everything in the assignment is visited twice), once otherwise. `None` when some enclosing
/// assignment's target cannot be told from the source (a property of a class from elsewhere).
/// lint measured: plain `=` only (not `+=`); a Kotlin property, local variable or `a[i]` target
/// is visited once.
pub(crate) fn visit_count(f: &KtFile, n: u32) -> Option<u32> {
    let mut count = 1;
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        if f.tree.k(p) == K::Binary && f.op_kind(p) == T::Eq {
            count *= setter_count(f, p)?;
        }
        cur = p;
    }
    Some(count)
}

/// 2 when an assignment's target is a Java bean property, 1 when it is not, `None` when unknown.
fn setter_count(f: &KtFile, assignment: u32) -> Option<u32> {
    let left = f.tree.first_child(assignment)?;
    match f.tree.k(left) {
        K::ArrayAccess => Some(1),
        K::NameRef => {
            let name = f.text(left);
            if let Some(d) = resolve_local(f, left, name) {
                return match f.tree.k(d) {
                    K::Property | K::ValueParameter | K::DestructuringEntry => Some(1),
                    _ => None,
                };
            }
            if name == b"requestedOrientation" && implicit_receiver_is(f, assignment, ACTIVITY_CLASSES) {
                return Some(2);
            }
            // A top-level property of this file, where no implicit receiver can have one.
            let in_scope_of_receiver = f.tree.ancestor(left, &[K::ClassBody, K::FunctionLiteral]).is_some()
                || f.tree.ancestor(left, &[K::Fun]).map_or(false, |fun| receiver_type(f, fun).is_some());
            if !in_scope_of_receiver && f.tree.children(0).any(|d| f.tree.k(d) == K::Property && f.name(d) == Some(name)) {
                return Some(1);
            }
            None
        }
        K::DotQualified | K::SafeQualified => {
            let (recv, sel) = qualified_parts(f, left)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let name = f.text(sel);
            if name == b"requestedOrientation" && expression_is(f, recv, assignment, ACTIVITY_CLASSES) {
                return Some(2);
            }
            // `this.x` for a property of the enclosing class.
            if f.tree.k(recv) == K::This && f.tree.first_child(recv).is_none() {
                let mut c = assignment;
                while let Some(p) = f.tree.parent_of(c) {
                    match f.tree.k(p) {
                        K::FunctionLiteral => return None,
                        K::Fun if receiver_type(f, p).is_some() => return None,
                        K::ClassBody => {
                            let class = f.tree.parent_of(p)?;
                            let member = f.tree.children(p).any(|m| f.tree.k(m) == K::Property && f.name(m) == Some(name))
                                || f.tree.child(class, K::PrimaryConstructor).map_or(false, |ctor| {
                                    value_params(f, ctor).any(|prm| f.name(prm) == Some(name) && (f.own_token(prm, T::Val).is_some() || f.own_token(prm, T::Var).is_some()))
                                });
                            return if member { Some(1) } else { None };
                        }
                        _ => {}
                    }
                    c = p;
                }
            }
            None
        }
        _ => None,
    }
}
