//! lint's `HardwareIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HardwareIdDetector.java`.
//! Issues:
//! - HardwareIds: Hardware Id Usage (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java). lint resolves each call; greenlight decides the
//! cases the source spells out:
//! - `Settings.Secure.getString(resolver, Settings.Secure.ANDROID_ID)`: a static call, its class
//!   named by the imports; the key a literal (or literals joined by `+` or templates), or the
//!   SDK's `ANDROID_ID` constant named through `Settings.Secure` / `Settings.System`.
//! - `Build.SERIAL` (a reference to the SDK field, by import).
//! - `getDeviceId()`, `getLine1Number()`, `getSimSerialNumber()`, `getSubscriberId()`
//!   (`TelephonyManager`), `getMacAddress()` (`WifiInfo`), `getAddress()` (`BluetoothAdapter`), and
//!   their property forms (`tm.deviceId`; Kotlin UAST visits a synthetic Java property as a call
//!   of its getter): only where the receiver's type is written in the source, as a cast
//!   (`(x as TelephonyManager)`) or as the declared type of the parameter, property or local
//!   variable the receiver names.
//! - The reflective `Class.forName("android.os.SystemProperties")` / `getMethod("get", …)` /
//!   `invoke(…, "ro.serialno")` chain in one function, and calls of that function passing
//!   `"ro.serialno"` when the key is its parameter.
//!
//! Not decided (lint reports, greenlight does not): receivers whose type only resolution knows (a
//! call's return type such as `BluetoothAdapter.getDefaultAdapter()`, an inferred local, an
//! implicit `this`), keys held in constants other than the SDK's `ANDROID_ID`, and
//! `ClassLoader.loadClass(…)` (its receiver is a `ClassLoader` instance).

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static HARDWARE_IDS: RuleMeta = RuleMeta {
    id: "HardwareIds",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HARDWARE_IDS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION: &str = "com.google.android.gms.common.GooglePlayServicesNotAvailableException";
const TELEPHONY_MANAGER: &str = "android.telephony.TelephonyManager";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::NameRef {
            self.name_ref(f, n, out);
            return;
        }
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"getString" => check_secure_get_string(f, n, out),
            b"forName" => check_reflection(f, n, out),
            _ => {
                let Some(class) = getter_class(name) else { return };
                let Some(recv) = receiver(f, n) else { return };
                if receiver_has_type(f, recv, class) && !in_catch_of(f, n, PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION) {
                    report_n(out, f, n, call_start(f, n), format!("Using `{}` to get device identifiers is not recommended", String::from_utf8_lossy(name)));
                }
            }
        }
    }
}

impl Check {
    fn name_ref(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let text = f.text(n);
        // A synthetic property: `tm.deviceId` is a call of `getDeviceId()`.
        let getter: Option<&str> = match text {
            b"address" => Some("getAddress"),
            b"macAddress" => Some("getMacAddress"),
            b"deviceId" => Some("getDeviceId"),
            b"line1Number" => Some("getLine1Number"),
            b"simSerialNumber" => Some("getSimSerialNumber"),
            b"subscriberId" => Some("getSubscriberId"),
            _ => None,
        };
        if let Some(getter) = getter {
            let Some(q) = selector_parent(f, n) else { return };
            let Some(class) = getter_class(getter.as_bytes()) else { return };
            let recv = f.tree.first_child(q).unwrap();
            if receiver_has_type(f, recv, class) && !in_catch_of(f, n, PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION) {
                report_n(out, f, n, f.span(q).0, format!("Using `{getter}` to get device identifiers is not recommended"));
            }
            return;
        }
        // `Build.SERIAL`, `android.os.Build.SERIAL`, or `SERIAL` / an alias imported from there.
        let is_serial = if let Some(q) = selector_parent(f, n) {
            let recv = f.tree.first_child(q).unwrap();
            let recv_shadowed = f.tree.k(recv) == K::NameRef && resolve(f, recv).is_some();
            text == b"SERIAL" && !recv_shadowed && names_class(f, recv, "android.os.Build")
        } else if is_receiver_part(f, n) {
            false
        } else {
            // Only an import can make a bare name the field; look at the imports only for the
            // names one could bring in. Ignore locals/parameters/members shadowing the import.
            (text == b"SERIAL" || has_alias_imports(f))
                && imported(f, text) == Some(b"android.os.Build.SERIAL".as_slice())
                && resolve(f, n).is_none()
        };
        if is_serial {
            report_n(out, f, n, f.span(n).0, "Using `SERIAL` to get device identifiers is not recommended".to_string());
        }
    }
}

fn getter_class(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"getAddress" => "android.bluetooth.BluetoothAdapter",
        b"getMacAddress" => "android.net.wifi.WifiInfo",
        b"getDeviceId" | b"getLine1Number" | b"getSimSerialNumber" | b"getSubscriberId" => TELEPHONY_MANAGER,
        _ => return None,
    })
}

fn report_n(out: &mut Sink, f: &KtFile, n: u32, off: u32, msg: String) {
    for _ in 1..uast_visits(f, n) {
        out.report(&HARDWARE_IDS, n, off, msg.clone());
    }
    out.report(&HARDWARE_IDS, n, off, msg);
}

/// `Settings.Secure.getString(resolver, ANDROID_ID)`.
fn check_secure_get_string(f: &KtFile, call: u32, out: &mut Sink) {
    let on_secure = match receiver(f, call) {
        Some(r) => names_class(f, r, "android.provider.Settings.Secure"),
        None => imported(f, b"getString") == Some(b"android.provider.Settings.Secure.getString".as_slice()),
    };
    if !on_secure {
        return;
    }
    let args: Vec<u32> = call_args(f, call);
    if args.len() != 2 {
        return;
    }
    let key = args[1];
    let android_id = const_string(f, key).as_deref() == Some("android_id")
        || ["android.provider.Settings.Secure", "android.provider.Settings.System"].iter().any(|c| names_field(f, key, c, b"ANDROID_ID"));
    if !android_id || in_catch_of(f, call, PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION) {
        return;
    }
    report_n(out, f, call, call_start(f, call), "Using `getString` to get device identifiers is not recommended".to_string());
}

/// `Class.forName("android.os.SystemProperties")` followed, in the same function, by
/// `<that>.getMethod("get", …)` and `<method>.invoke(…, "ro.serialno")` (lint's
/// `findReflectionUsage` with its `InvokeCallVisitor` and `FindMethodCallVisitor`).
fn check_reflection(f: &KtFile, call: u32, out: &mut Sink) {
    match receiver(f, call) {
        Some(r) => {
            // `Class` is `java.lang.Class` unless an import says otherwise.
            let ok = match f.tree.k(r) {
                K::NameRef => f.text(r) == b"Class" && imported(f, b"Class").is_none_or(|p| p == b"java.lang.Class"),
                _ => f.text(r) == b"java.lang.Class",
            };
            if !ok {
                return;
            }
        }
        None => return,
    }
    let args = call_args(f, call);
    let Some(&first) = args.first() else { return };
    if const_string(f, first).as_deref() != Some("android.os.SystemProperties") {
        return;
    }
    let Some(method) = surrounding_method(f, call) else { return };
    let times = uast_visits(f, call);
    // InvokeCallVisitor: the calls of the method in visiting order, until `invoke` is met.
    let mut load_var: Option<&[u8]> = None;
    let mut method_var: Option<&[u8]> = None;
    let mut param: Option<u32> = None;
    for c in f.tree.descendants(method) {
        if f.tree.k(c) != K::Call {
            continue;
        }
        if c == call {
            load_var = variable_of(f, c, true);
        } else if load_var.is_some_and(|v| is_call_on(f, c, v, b"getMethod", 0)) {
            if call_args(f, c).first().and_then(|&a| const_string(f, a)).as_deref() == Some("get") {
                method_var = variable_of(f, c, false);
            }
        } else if method_var.is_some_and(|v| is_call_on(f, c, v, b"invoke", 1)) {
            let arg = deparenthesize(f, call_args(f, c)[1]);
            if const_string(f, arg).as_deref() == Some("ro.serialno") {
                if !in_catch_of(f, c, PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION) {
                    for _ in 0..times {
                        out.report(&HARDWARE_IDS, arg, f.span(arg).0, "Using `ro.serialno` to get device identifiers is not recommended");
                    }
                }
            } else if f.tree.k(arg) == K::NameRef {
                if let Some(p) = resolve(f, arg) {
                    if f.tree.k(p) == K::ValueParameter {
                        param = Some(p);
                    }
                }
            }
            break;
        }
    }
    let Some(param) = param else { return };
    // The key is a parameter of the method: find the calls of the method that pass "ro.serialno".
    let Some(list) = f.tree.child(method, K::ValueParameterList) else { return };
    let Some(index) = f.tree.children(list).filter(|&p| f.tree.k(p) == K::ValueParameter).position(|p| p == param) else { return };
    let Some(fun_name) = f.name(method) else { return };
    // Which calls resolve to the method is decided by name: only when no other function of the
    // file has that name, and for calls with no receiver or `this`, and not for an extension.
    if is_extension(f, method)
        || (0..f.tree.len() as u32).filter(|&d| f.tree.k(d) == K::Fun && f.name(d) == Some(fun_name)).count() != 1
    {
        return;
    }
    let scope: Vec<u32> = match f.tree.ancestor(method, &[K::Class, K::ObjectDeclaration]) {
        Some(class) if f.tree.parent_of(method).is_some_and(|b| f.tree.k(b) == K::ClassBody) => vec![class],
        // A top-level function: its facade class holds the file's top-level functions and
        // properties, not its classes.
        _ => f.tree.children(0).filter(|&d| matches!(f.tree.k(d), K::Fun | K::Property)).collect(),
    };
    for root in scope {
        for c in std::iter::once(root).chain(f.tree.descendants(root)) {
            if f.tree.k(c) != K::Call || callee_name(f, c) != Some(fun_name) {
                continue;
            }
            if let Some(r) = receiver(f, c) {
                if f.tree.k(r) != K::This {
                    continue;
                }
            }
            let args = call_args(f, c);
            let Some(&arg) = args.get(index) else { continue };
            if const_string(f, arg).as_deref() == Some("ro.serialno") && !in_catch_of(f, c, PLAY_SERVICES_NOT_AVAILABLE_EXCEPTION) {
                for _ in 0..times * uast_visits(f, c) {
                    out.report(&HARDWARE_IDS, arg, f.span(arg).0, "Using `ro.serialno` to get device identifiers is not recommended");
                }
            }
        }
    }
}

/// `isDesiredMethodCall`: `<variable>.<name>(…)` with more than `index` arguments.
fn is_call_on(f: &KtFile, call: u32, variable: &[u8], name: &[u8], index: usize) -> bool {
    if callee_name(f, call) != Some(name) {
        return false;
    }
    let Some(r) = receiver(f, call) else { return false };
    let r = deparenthesize(f, r);
    f.tree.k(r) == K::NameRef && f.text(r) == variable && call_args(f, call).len() > index
}

/// `DataFlowAnalyzer.getVariableElement`: the local variable (or parameter) a call's value is
/// stored in, by declaration or assignment; not a property of a class or file.
fn variable_of<'a>(f: &KtFile<'a>, call: u32, allow_chained: bool) -> Option<&'a [u8]> {
    let mut parent = up(f, qualified_parent_or_this(f, call));
    if allow_chained {
        while let Some(p) = parent.filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)) {
            let pp = up(f, p);
            match pp.map(|q| f.tree.k(q)) {
                Some(K::DotQualified | K::SafeQualified) => parent = up(f, pp.unwrap()),
                Some(K::Property | K::Binary) => {
                    parent = pp;
                    break;
                }
                _ => break,
            }
        }
    }
    if let Some(p) = parent.filter(|&p| f.tree.k(p) == K::BinaryWithType) {
        parent = up(f, p);
    }
    let p = parent?;
    match f.tree.k(p) {
        K::Binary if f.op_kind(p) == T::Eq => {
            let lhs = f.tree.first_child(p)?;
            if f.tree.k(lhs) != K::NameRef {
                return None;
            }
            let d = resolve(f, lhs)?;
            match f.tree.k(d) {
                K::ValueParameter => Some(f.text(lhs)),
                K::Property if is_local(f, d) => Some(f.text(lhs)),
                _ => None,
            }
        }
        K::Property if is_local(f, p) => f.name(p),
        _ => None,
    }
}

/// `skipParenthesizedExprUp(n.uastParent)`.
fn up(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = f.tree.parent_of(n)?;
    while f.tree.k(p) == K::Parenthesized {
        p = f.tree.parent_of(p)?;
    }
    Some(p)
}

/// `getQualifiedParentOrThis`: the qualified expressions a call is the selector of.
pub(super) fn qualified_parent_or_this(f: &KtFile, n: u32) -> u32 {
    let mut cur = n;
    while let Some(q) = selector_parent(f, cur) {
        cur = q;
    }
    cur
}

/// The function UAST would call the surrounding method: the nearest enclosing named function
/// or property accessor (a local function is a lambda in UAST).
pub(super) fn surrounding_method(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Fun if !is_local(f, a) => return Some(a),
            K::PropertyAccessor => return Some(a),
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    None
}

// --- shared with service_cast.rs and firebase_analytics.rs ----------------------------------

/// The qualified expression (`a.b`, `a?.b`) whose selector `n` is.
pub(super) fn selector_parent(f: &KtFile, n: u32) -> Option<u32> {
    let p = f.tree.parent_of(n)?;
    if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(n) && f.tree.first_child(p) != Some(n) {
        Some(p)
    } else {
        None
    }
}

/// Whether `n` is the receiver of a qualified expression, or part of a type, import or package
/// name: not a name used on its own.
fn is_receiver_part(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return false };
    match f.tree.k(p) {
        K::DotQualified | K::SafeQualified => f.tree.first_child(p) == Some(n),
        K::UserType | K::PackageDirective | K::ImportDirective => true,
        _ => false,
    }
}

/// Whether a function declares a receiver type (`fun Context.foo()`).
pub(super) fn is_extension(f: &KtFile, fun: u32) -> bool {
    f.name_node(fun).is_some_and(|nm| f.tree.children(fun).take_while(|&c| c != nm).any(|c| f.tree.k(c) == K::TypeReference))
}

fn has_alias_imports(f: &KtFile) -> bool {
    imports(f).any(|i| i.alias.is_some())
}

/// The receiver of a call (the other side of the `.` whose selector it is), if written.
pub(super) fn receiver(f: &KtFile, call: u32) -> Option<u32> {
    selector_parent(f, call).and_then(|q| f.tree.first_child(q))
}

/// Where lint's `getLocation(call)` starts: at the receiver, if there is one.
pub(super) fn call_start(f: &KtFile, call: u32) -> u32 {
    match selector_parent(f, call) {
        Some(q) => f.span(q).0,
        None => f.span(call).0,
    }
}

/// A call's value arguments in source order, trailing lambdas included (UAST's
/// `valueArguments`): the expressions.
pub(super) fn call_args(f: &KtFile, call: u32) -> Vec<u32> {
    let mut v = Vec::new();
    for c in f.tree.children(call) {
        match f.tree.k(c) {
            K::ValueArgumentList => {
                for a in f.tree.children(c) {
                    if f.tree.k(a) == K::ValueArgument {
                        if let Some(e) = arg_expression(f, a) {
                            v.push(e);
                        }
                    }
                }
            }
            K::LambdaArgument => {
                if let Some(e) = f.tree.first_child(c) {
                    v.push(e);
                }
            }
            _ => {}
        }
    }
    v
}

/// Whether an expression names the class `fq` (`Settings.Secure` with `Settings` imported,
/// `Secure` imported, or written out in full).
pub(super) fn names_class(f: &KtFile, e: u32, fq: &str) -> bool {
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::NameRef => refers_to(f, f.text(e), fq),
        K::DotQualified => {
            if f.text(e) == fq.as_bytes() {
                return true;
            }
            let (r, s) = qualified_parts(f, e).unwrap();
            if f.tree.k(s) != K::NameRef {
                return false;
            }
            let Some((outer, last)) = fq.rsplit_once('.') else { return false };
            f.text(s) == last.as_bytes() && outer.contains('.') && names_class(f, r, outer) && !outer.rsplit('.').next().unwrap().starts_with(char::is_lowercase)
        }
        _ => false,
    }
}

/// Whether an expression is a reference to the static field `name` of class `fq`.
pub(super) fn names_field(f: &KtFile, e: u32, fq: &str, name: &[u8]) -> bool {
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::NameRef => {
            let full = format!("{fq}.{}", String::from_utf8_lossy(name));
            imported(f, f.text(e)) == Some(full.as_bytes())
        }
        K::DotQualified => {
            let (r, s) = qualified_parts(f, e).unwrap();
            f.tree.k(s) == K::NameRef && f.text(s) == name && names_class(f, r, fq)
        }
        _ => false,
    }
}

/// Whether the receiver expression's type is written in the source as `fq`: a cast to it, or a
/// name whose declaration (parameter, property, local variable) declares that type.
pub(super) fn receiver_has_type(f: &KtFile, recv: u32, fq: &str) -> bool {
    let mut r = deparenthesize(f, recv);
    // `x!!` has x's type.
    while f.tree.k(r) == K::Postfix && f.op_kind(r) == T::ExclExcl {
        match f.tree.first_child(r) {
            Some(c) => r = deparenthesize(f, c),
            None => return false,
        }
    }
    match f.tree.k(r) {
        K::BinaryWithType => matches!(f.op_kind(r), T::As | T::AsSafe) && f.tree.child(r, K::TypeReference).is_some_and(|t| type_is(f, t, fq)),
        K::NameRef => resolve(f, r).and_then(|d| declared_type(f, d)).is_some_and(|t| type_is(f, t, fq)),
        _ => false,
    }
}

/// Whether a type reference names the class `fq` (nullable or not, without type arguments).
pub(super) fn type_is(f: &KtFile, t: u32, fq: &str) -> bool {
    match type_name(f, t) {
        Some((name, true)) => refers_to(f, name, fq),
        Some((name, false)) => name == fq.as_bytes(),
        None => false,
    }
}

/// The name a type reference writes, if it is a plain class type: (text, is it a simple name).
pub(super) fn type_name<'a>(f: &KtFile<'a>, t: u32) -> Option<(&'a [u8], bool)> {
    let mut n = f.tree.first_child(t)?;
    if f.tree.k(n) == K::NullableType {
        n = f.tree.first_child(n)?;
    }
    if f.tree.k(n) != K::UserType || f.tree.descendants(n).any(|d| f.tree.k(d) == K::TypeArgumentList) {
        return None;
    }
    // The tree's own `UserType` ends at the name; a modifier list (annotations on the type) would
    // come first.
    if f.tree.descendants(t).any(|d| f.tree.k(d) == K::ModifierList) {
        return None;
    }
    let text = f.text(n);
    let simple = f.tree.child(n, K::UserType).is_none();
    Some((text, simple))
}

/// The declared type of a parameter, property or destructuring entry, if written.
pub(super) fn declared_type(f: &KtFile, d: u32) -> Option<u32> {
    match f.tree.k(d) {
        K::ValueParameter | K::Property | K::DestructuringEntry => {
            // The type follows the name (a property's receiver type comes before it).
            let name = f.name_node(d)?;
            f.tree.children(d).skip_while(|&c| c != name).find(|&c| f.tree.k(c) == K::TypeReference)
        }
        _ => None,
    }
}

/// The declaration a simple name refers to, going by Kotlin's scopes as written in this file:
/// local variables declared before it, parameters of the enclosing lambdas, loops, catch
/// clauses, functions and constructors, then the members of the enclosing classes and the
/// file's top-level properties. `None` when it is not declared in the file, or may be a member
/// inherited from a supertype.
pub(super) fn resolve(f: &KtFile, name_ref: u32) -> Option<u32> {
    let name = f.text(name_ref);
    let mut child = name_ref;
    let mut p = f.tree.parent_of(name_ref);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(a) {
                    if s == child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(s),
                        K::DestructuringDeclaration => {
                            if let Some(e) = f.tree.children(s).find(|&e| f.tree.k(e) == K::DestructuringEntry && f.name(e) == Some(name)) {
                                found = Some(e);
                            }
                        }
                        _ => {}
                    }
                }
                if found.is_some() {
                    return found;
                }
            }
            K::FunctionLiteral => {
                if let Some(list) = f.tree.child(a, K::ValueParameterList) {
                    if let Some(p) = params_named(f, list, name) {
                        return Some(p);
                    }
                    // Destructured lambda parameters and the like: give up.
                    if f.tree.descendants(list).any(|d| f.tree.k(d) == K::DestructuringDeclaration) {
                        return None;
                    }
                } else if name == b"it" {
                    return None;
                }
            }
            K::For | K::Catch => {
                let decl_child = f.tree.first_child(a);
                if decl_child != Some(child) {
                    if let Some(c) = decl_child {
                        let found = if f.tree.k(c) == K::ValueParameterList {
                            params_named(f, c, name)
                        } else if f.tree.k(c) == K::ValueParameter && f.name(c) == Some(name) {
                            Some(c)
                        } else {
                            None
                        };
                        if found.is_some() {
                            return found;
                        }
                        if f.tree.descendants(c).any(|d| f.tree.k(d) == K::DestructuringDeclaration) {
                            return None;
                        }
                    }
                }
            }
            K::When => {
                // `when (val x = …)`.
                if let Some(s) = f.tree.first_child(a).filter(|&s| f.tree.k(s) == K::Property) {
                    if s != child && f.name(s) == Some(name) {
                        return Some(s);
                    }
                }
            }
            K::Fun | K::SecondaryConstructor | K::PropertyAccessor => {
                if let Some(list) = f.tree.child(a, K::ValueParameterList) {
                    if f.tree.child(a, K::ValueParameterList) != Some(child) {
                        if let Some(p) = params_named(f, list, name) {
                            return Some(p);
                        }
                    }
                }
                // An extension's receiver brings its members into scope: unknown.
                if f.tree.k(a) == K::Fun && is_extension(f, a) {
                    return None;
                }
            }
            K::ClassBody => {
                let class = f.tree.parent_of(a)?;
                // In property initializers and `init` blocks the primary constructor's
                // parameters come first.
                let in_init = matches!(f.tree.k(child), K::Property | K::ClassInitializer);
                if in_init {
                    if let Some(list) = f.tree.child(class, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList)) {
                        if let Some(p) = params_named(f, list, name) {
                            return Some(p);
                        }
                    }
                }
                for m in f.tree.children(a) {
                    if f.tree.k(m) == K::Property && f.name(m) == Some(name) {
                        return Some(m);
                    }
                }
                if let Some(list) = f.tree.child(class, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList)) {
                    if let Some(p) = params_named(f, list, name) {
                        if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                            return Some(p);
                        }
                    }
                }
                // A member a supertype declares, or one of a companion object: not known here.
                if f.tree.child(class, K::SuperTypeList).is_some() || f.tree.children(a).any(|m| f.tree.k(m) == K::ObjectDeclaration) {
                    return None;
                }
                if f.tree.k(class) == K::Class && f.has_modifier(class, Soft::Enum) {
                    return None;
                }
            }
            K::File => {
                for d in f.tree.children(a) {
                    if f.tree.k(d) == K::Property && f.name(d) == Some(name) {
                        return Some(d);
                    }
                }
                return None;
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    None
}

fn params_named(f: &KtFile, list: u32, name: &[u8]) -> Option<u32> {
    f.tree.children(list).find(|&p| f.tree.k(p) == K::ValueParameter && f.name(p) == Some(name))
}

/// `inCatchPlayServicesNotAvailableException`-style: whether the nearest enclosing `catch`
/// clause catches exactly `fq`.
pub(super) fn in_catch_of(f: &KtFile, n: u32, fq: &str) -> bool {
    let Some(c) = f.tree.ancestor(n, &[K::Catch]) else { return false };
    let Some(list) = f.tree.child(c, K::ValueParameterList) else { return false };
    let Some(p) = f.tree.child(list, K::ValueParameter) else { return false };
    declared_type(f, p).is_some_and(|t| type_is(f, t, fq))
}

/// `ConstantEvaluator.evaluateString` for what the source spells out: string literals (with
/// escapes and templates of constant strings) and `+` between them.
pub(super) fn const_string(f: &KtFile, e: u32) -> Option<String> {
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let mut s = String::new();
            for c in f.tree.children(e) {
                match f.tree.k(c) {
                    K::LiteralStringEntry => s.push_str(std::str::from_utf8(f.text(c)).ok()?),
                    K::EscapeStringEntry => s.push(unescape(f.text(c))?),
                    K::LongTemplateEntry => s.push_str(&const_string(f, f.tree.first_child(c)?)?),
                    _ => return None,
                }
            }
            Some(s)
        }
        K::Binary if f.op_kind(e) == T::Plus => {
            let l = f.tree.first_child(e)?;
            let r = f.tree.last_child(e)?;
            let mut s = const_string(f, l)?;
            s.push_str(&const_string(f, r)?);
            Some(s)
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
