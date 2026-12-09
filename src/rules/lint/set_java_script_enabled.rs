//! lint's `SetJavaScriptEnabledDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SetJavaScriptEnabledDetector.java`.
//! Issues:
//! - SetJavaScriptEnabled: Using setJavaScriptEnabled (kotlin-syntactic)
//!
//! lint reports every resolved call of a method named `setJavaScriptEnabled` (of any class) with
//! one argument whose constant value (lint's `ConstantEvaluator`) is known and is not `false`.
//! Ported for Kotlin; Java sources are not parsed by greenlight.
//!
//! - The call form `x.setJavaScriptEnabled(v)` / `setJavaScriptEnabled(v)`: lint needs no class,
//!   only a call that resolves; code that compiles resolves, so every such call is a candidate
//!   (except where the name is a local of function type, which is an `invoke`).
//! - The property form `x.javaScriptEnabled = v`: Kotlin UAST visits an assignment to a Java
//!   setter's synthetic property as a call of the setter, but not an assignment to a Kotlin
//!   property of that name. greenlight reports it only where the source says the receiver is an
//!   `android.webkit.WebSettings`: a receiver whose declared type or cast says so (also through
//!   an untyped property's initializer, or the parameter of `x.let { }` / `x.also { }`);
//!   `w.settings` / `w.getSettings()` of a `WebView` said so the same way, or of `WebView(…)`;
//!   and, for a bare `javaScriptEnabled` / `settings` / `this`, an implicit receiver of such a
//!   type from `x.apply { }`, `x.run { }`, `with(x) { }`, an extension function's receiver or a
//!   class that extends `WebView` directly (with no local of that name, which would come first).
//! - The value, as `ConstantEvaluator` computes it, for what the file spells out: literals,
//!   parentheses, `!`, unary `-`/`+`, `&&`, `||`, `==`/`!=` of literals, `+`, `as` (`as?` gives
//!   nothing), `if` with a constant condition, string templates of constants, and simple names
//!   declared in the file: a local `val` with an initializer; a `var` or a `val` assigned later,
//!   by lint's `LastAssignmentFinder` (its quirks included, see [`last_value`]); neither where an
//!   enclosing `if` condition mentions it (`surroundedByVariableCheck`); a function parameter's
//!   default value; a top-level or member `val` with an initializer and no accessor or
//!   delegate, and `this.name` of such a member.
//!
//! Not decided (lint reports, greenlight does not): receivers of the property form whose type only
//! resolution knows (an inferred type from a call's return value, `it` of `forEach`, a scope
//! function other than those above, a class extending `WebView` indirectly), and values lint
//! follows further: names declared in other files or in companion objects and supertypes,
//! compound assignments, calls the compiler folds (`1.5f.toInt()`), infix `and`/`or`.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_args, call_start, receiver, resolve, selector_parent, surrounding_method, type_is};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SET_JAVA_SCRIPT_ENABLED: RuleMeta = RuleMeta {
    id: "SetJavaScriptEnabled",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SET_JAVA_SCRIPT_ENABLED];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MESSAGE: &str = "Using `setJavaScriptEnabled` can introduce XSS vulnerabilities into your application, review carefully";
const WEB_SETTINGS: &str = "android.webkit.WebSettings";
const WEB_VIEW: &str = "android.webkit.WebView";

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
        let (value, at) = if f.tree.k(n) == K::Call {
            if callee_name(f, n) != Some(b"setJavaScriptEnabled".as_slice()) {
                return;
            }
            // A local of function type called by this name is an `invoke`.
            let callee = f.tree.first_child(n).unwrap();
            if receiver(f, n).is_none() && local_decl(f, callee, f.text(callee)).is_some() {
                return;
            }
            let args = call_args(f, n);
            if args.len() != 1 {
                return;
            }
            (args[0], call_start(f, n))
        } else {
            if f.op_kind(n) != T::Eq {
                return;
            }
            let (Some(left), Some(right)) = (f.tree.first_child(n), f.tree.last_child(n)) else { return };
            if !is_web_settings_property(f, left) {
                return;
            }
            (right, f.span(n).0)
        };
        match eval(f, value, 0) {
            Some(Val::Bool(false)) | None => {}
            Some(_) => {
                for _ in 0..uast_visits(f, n) {
                    out.report(&SET_JAVA_SCRIPT_ENABLED, n, at, MESSAGE);
                }
            }
        }
    }
}

/// Whether the left side of an assignment is `javaScriptEnabled` of a `WebSettings`.
fn is_web_settings_property(f: &KtFile, left: u32) -> bool {
    match f.tree.k(left) {
        K::NameRef => {
            f.text(left) == b"javaScriptEnabled"
                && local_decl(f, left, b"javaScriptEnabled").is_none()
                && implicit_is(f, left, &[WEB_SETTINGS], b"javaScriptEnabled", &|e| is_web_settings(f, e, 0))
        }
        K::DotQualified | K::SafeQualified => {
            let (Some(r), Some(s)) = (f.tree.first_child(left), f.tree.last_child(left)) else { return false };
            f.tree.k(s) == K::NameRef && f.text(s) == b"javaScriptEnabled" && is_web_settings(f, r, 0)
        }
        _ => false,
    }
}

/// Whether the source says an expression is an `android.webkit.WebSettings`.
fn is_web_settings(f: &KtFile, e: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let e = deparenthesize(f, e);
    if typed_as(f, e, &[WEB_SETTINGS]) {
        return true;
    }
    if let Some(init) = type_source(f, e) {
        return is_web_settings(f, init, depth + 1);
    }
    match f.tree.k(e) {
        // `w.settings`, `w.getSettings()`.
        K::DotQualified | K::SafeQualified => {
            let (Some(r), Some(s)) = (f.tree.first_child(e), f.tree.last_child(e)) else { return false };
            is_getter(f, s, b"settings", b"getSettings") && is_web_view(f, r, depth + 1)
        }
        // `settings`, `getSettings()` of the implicit receiver.
        K::NameRef | K::Call => {
            let name: &[u8] = if f.tree.k(e) == K::Call { b"getSettings" } else { b"settings" };
            is_getter(f, e, b"settings", b"getSettings")
                && local_decl(f, e, name).is_none()
                && implicit_is(f, e, &[WEB_VIEW], name, &|x| is_web_view(f, x, depth + 1))
        }
        K::This => this_is(f, e, &[WEB_SETTINGS], &|x| is_web_settings(f, x, depth + 1)),
        _ => false,
    }
}

/// Whether the source says an expression is an `android.webkit.WebView`.
fn is_web_view(f: &KtFile, e: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let e = deparenthesize(f, e);
    if typed_as(f, e, &[WEB_VIEW]) {
        return true;
    }
    if let Some(init) = type_source(f, e) {
        return is_web_view(f, init, depth + 1);
    }
    match f.tree.k(e) {
        // `WebView(context)`.
        K::Call => {
            selector_parent(f, e).is_none()
                && callee_name(f, e).is_some_and(|c| c == b"WebView" && refers_to(f, c, WEB_VIEW))
                && local_decl(f, e, b"WebView").is_none()
        }
        K::This => this_is(f, e, &[WEB_VIEW], &|x| is_web_view(f, x, depth + 1)),
        _ => false,
    }
}

/// Whether `n` is the property `prop` (a `NameRef`) or a call of the getter `getter()` with no
/// arguments.
fn is_getter(f: &KtFile, n: u32, prop: &[u8], getter: &[u8]) -> bool {
    match f.tree.k(n) {
        K::NameRef => f.text(n) == prop,
        K::Call => callee_name(f, n) == Some(getter) && call_args(f, n).is_empty() && f.tree.child(n, K::TypeArgumentList).is_none(),
        _ => false,
    }
}

// --- the implicit receiver; shared with package_manager.rs -----------------------------------

/// The innermost implicit receiver (`this`) at a place in the code, as far as the source says.
pub(super) enum Implicit {
    /// The receiver of `x.apply { }` / `x.run { }`, or `with(x) { }`.
    Expr(u32),
    /// An extension function's or property's receiver type.
    Type(u32),
    /// The class or object whose body the code is in.
    Class(u32),
    /// Something the source does not say (another lambda that may have a receiver, an object
    /// literal's supertypes …), or none at all.
    Unknown,
}

/// Lambdas of these functions have no receiver: code in them sees the enclosing one.
const NO_RECEIVER: &[&[u8]] = &[b"let", b"also", b"takeIf", b"takeUnless", b"forEach", b"forEachIndexed", b"map", b"mapNotNull", b"filter", b"onEach"];

/// The innermost implicit receiver at `n`.
pub(super) fn implicit_receiver(f: &KtFile, n: u32) -> Implicit {
    let mut child = n;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::FunctionLiteral => match lambda_call(f, a) {
                Some((call, last)) => {
                    let name = callee_name(f, call).unwrap_or(b"");
                    let recv = receiver(f, call);
                    match name {
                        b"apply" | b"run" if last => {
                            if let Some(r) = recv {
                                return Implicit::Expr(r);
                            }
                            // `apply { }`: `this.apply`; `run { }`: no receiver.
                        }
                        b"with" if last && recv.is_none() => {
                            let args = call_args(f, call);
                            return if args.len() == 2 { Implicit::Expr(args[0]) } else { Implicit::Unknown };
                        }
                        _ if NO_RECEIVER.contains(&name) => {}
                        _ => return Implicit::Unknown,
                    }
                }
                None => return Implicit::Unknown,
            },
            K::Fun | K::PropertyAccessor => {
                let decl = if f.tree.k(a) == K::Fun { a } else { f.tree.parent_of(a).unwrap_or(a) };
                // Not from the parameters' default values (the receiver is in scope there too,
                // but keep to bodies).
                if f.tree.k(child) == K::ValueParameterList {
                    return Implicit::Unknown;
                }
                if let Some(t) = receiver_type(f, decl) {
                    return Implicit::Type(t);
                }
                if f.tree.k(decl) == K::Property && f.tree.children(decl).any(|c| f.tree.k(c) == K::TypeReference && Some(c) < f.name_node(decl)) {
                    return Implicit::Unknown;
                }
            }
            K::ClassBody => {
                return match f.tree.parent_of(a) {
                    Some(c) if matches!(f.tree.k(c), K::Class | K::ObjectDeclaration) => Implicit::Class(c),
                    _ => Implicit::Unknown,
                };
            }
            K::Class | K::ObjectDeclaration | K::File | K::SuperTypeList | K::PrimaryConstructor => return Implicit::Unknown,
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    Implicit::Unknown
}

/// The call a function literal is the last argument of (trailing or in parentheses), and
/// whether it is the last.
fn lambda_call(f: &KtFile, lit: u32) -> Option<(u32, bool)> {
    let lambda = f.tree.parent_of(lit).filter(|&l| f.tree.k(l) == K::Lambda)?;
    let holder = f.tree.parent_of(lambda)?;
    let call = match f.tree.k(holder) {
        K::LambdaArgument => f.tree.parent_of(holder)?,
        K::ValueArgument => f.tree.parent_of(holder).and_then(|l| f.tree.parent_of(l))?,
        _ => return None,
    };
    if f.tree.k(call) != K::Call {
        return None;
    }
    let last = call_args(f, call).last() == Some(&lambda);
    Some((call, last))
}

/// Whether the implicit receiver at `n` is one of `classes`: an expression for which `expr`
/// holds, an extension receiver of that type, or a class extending one of them directly that
/// does not itself declare `member`.
pub(super) fn implicit_is(f: &KtFile, n: u32, classes: &[&str], member: &[u8], expr: &dyn Fn(u32) -> bool) -> bool {
    match implicit_receiver(f, n) {
        Implicit::Expr(e) => expr(e),
        Implicit::Type(t) => classes.iter().any(|c| type_is(f, t, c)),
        Implicit::Class(c) => extends_directly(f, c, classes) && !declares(f, c, member),
        Implicit::Unknown => false,
    }
}

/// Whether an unlabeled `this` is one of `classes` (see [`implicit_is`]).
pub(super) fn this_is(f: &KtFile, this: u32, classes: &[&str], expr: &dyn Fn(u32) -> bool) -> bool {
    f.tree.first_child(this).is_none() && implicit_is(f, this, classes, b"", expr)
}

/// Whether a class's superclass (the supertype it calls a constructor of) is one of `classes`.
fn extends_directly(f: &KtFile, class: u32, classes: &[&str]) -> bool {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| {
        f.tree.k(e) == K::SuperTypeCallEntry && f.tree.child(e, K::TypeReference).is_some_and(|t| classes.iter().any(|c| type_is(f, t, c)))
    })
}

/// Whether a class body declares a property or function of this name.
fn declares(f: &KtFile, class: u32, name: &[u8]) -> bool {
    let Some(body) = f.tree.child(class, K::ClassBody) else { return false };
    f.tree.children(body).any(|m| matches!(f.tree.k(m), K::Property | K::Fun) && f.name(m) == Some(name))
}

/// A local declaration (local variable or function, parameter of an enclosing function, lambda,
/// loop or `catch`, a lambda's `it`, a constructor parameter in an initializer) that a simple
/// name at `n` would mean. Locals come before any implicit receiver's members in Kotlin.
pub(super) fn local_decl(f: &KtFile, n: u32, name: &[u8]) -> Option<u32> {
    let named = |list: u32| {
        f.tree.descendants(list).find(|&d| matches!(f.tree.k(d), K::ValueParameter | K::DestructuringEntry) && f.name(d) == Some(name))
    };
    let mut child = n;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                for s in f.tree.children(a) {
                    if s == child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property | K::Fun | K::Class | K::ObjectDeclaration if f.name(s) == Some(name) => return Some(s),
                        K::DestructuringDeclaration => {
                            if let Some(e) = f.tree.children(s).find(|&e| f.tree.k(e) == K::DestructuringEntry && f.name(e) == Some(name)) {
                                return Some(e);
                            }
                        }
                        _ => {}
                    }
                }
            }
            K::FunctionLiteral => match f.tree.child(a, K::ValueParameterList) {
                Some(list) => {
                    if let Some(d) = named(list) {
                        return Some(d);
                    }
                }
                None if name == b"it" => return Some(a),
                None => {}
            },
            K::For | K::Catch | K::Fun | K::SecondaryConstructor | K::PropertyAccessor => {
                for c in f.tree.children(a) {
                    if c == child {
                        break;
                    }
                    if matches!(f.tree.k(c), K::ValueParameterList | K::ValueParameter | K::DestructuringDeclaration) {
                        if f.tree.k(c) == K::ValueParameter && f.name(c) == Some(name) {
                            return Some(c);
                        }
                        if let Some(d) = named(c) {
                            return Some(d);
                        }
                    }
                }
                if matches!(f.tree.k(a), K::Fun | K::PropertyAccessor | K::SecondaryConstructor) {
                    // The parameters are in scope in the body, after the list.
                    if let Some(list) = f.tree.child(a, K::ValueParameterList).filter(|&l| l != child && l < child) {
                        if let Some(d) = named(list) {
                            return Some(d);
                        }
                    }
                }
            }
            K::When => {
                if let Some(s) = f.tree.first_child(a).filter(|&s| f.tree.k(s) == K::Property && s != child) {
                    if f.name(s) == Some(name) {
                        return Some(s);
                    }
                }
            }
            K::ClassBody => {
                // Constructor parameters are in scope in initializers.
                if matches!(f.tree.k(child), K::Property | K::ClassInitializer) {
                    let class = f.tree.parent_of(a)?;
                    if let Some(list) = f.tree.child(class, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList)) {
                        if let Some(d) = named(list) {
                            return Some(d);
                        }
                    }
                }
            }
            K::PrimaryConstructor => {
                if let Some(list) = f.tree.child(a, K::ValueParameterList) {
                    if let Some(d) = named(list) {
                        return Some(d);
                    }
                }
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    None
}

/// Whether the source says an expression's type is one of `classes`: a cast to it (`x as T`,
/// `x!!` of such), or a simple name for a local, parameter or property declared with that type
/// (a member or top-level property only where no implicit receiver of a lambda or extension
/// could hold a member of that name).
pub(super) fn typed_as(f: &KtFile, e: u32, classes: &[&str]) -> bool {
    let mut r = deparenthesize(f, e);
    while f.tree.k(r) == K::Postfix && f.op_kind(r) == T::ExclExcl {
        match f.tree.first_child(r) {
            Some(c) => r = deparenthesize(f, c),
            None => return false,
        }
    }
    let ty = match f.tree.k(r) {
        K::BinaryWithType if f.op_kind(r) == T::As => f.tree.child(r, K::TypeReference),
        K::NameRef if selector_parent(f, r).is_none() => {
            let decl = match local_decl(f, r, f.text(r)) {
                Some(d) => Some(d),
                None => resolve(f, r).filter(|&d| !is_local_kind(f, d) && no_receiver_between(f, r, d)),
            };
            decl.and_then(|d| crate::rules::psi::declared_type(f, d).filter(|_| matches!(f.tree.k(d), K::ValueParameter | K::Property)))
        }
        _ => None,
    };
    ty.is_some_and(|t| classes.iter().any(|c| type_is(f, t, c)))
}

/// For a simple name of a property declared in the file without a type (and without accessors
/// or a delegate), its initializer, which gives it its type; for the parameter of `x.let { }`,
/// `x.also { }`, `x.takeIf { }` or `x.takeUnless { }`, `x`.
pub(super) fn type_source(f: &KtFile, e: u32) -> Option<u32> {
    if f.tree.k(e) != K::NameRef || selector_parent(f, e).is_some() {
        return None;
    }
    let d = match local_decl(f, e, f.text(e)) {
        Some(d) => d,
        None => resolve(f, e).filter(|&d| !is_local_kind(f, d) && no_receiver_between(f, e, d))?,
    };
    // `x.let { it… }`, `x.also { v -> v… }`: the lambda's parameter is `x`.
    let lit = match f.tree.k(d) {
        K::FunctionLiteral => Some(d),
        K::ValueParameter if crate::rules::psi::declared_type(f, d).is_none() => f
            .tree
            .parent_of(d)
            .filter(|&l| f.tree.k(l) == K::ValueParameterList && f.tree.children(l).filter(|&c| f.tree.k(c) == K::ValueParameter).count() == 1)
            .and_then(|l| f.tree.parent_of(l))
            .filter(|&p| f.tree.k(p) == K::FunctionLiteral),
        _ => None,
    };
    if let Some(lit) = lit {
        let (call, last) = lambda_call(f, lit)?;
        let name = callee_name(f, call)?;
        if !last || !matches!(name, b"let" | b"also" | b"takeIf" | b"takeUnless") || call_args(f, call).len() != 1 {
            return None;
        }
        return receiver(f, call);
    }
    if f.tree.k(d) != K::Property
        || crate::rules::psi::declared_type(f, d).is_some()
        || f.tree.child(d, K::PropertyAccessor).is_some()
        || f.tree.child(d, K::PropertyDelegate).is_some()
    {
        return None;
    }
    initializer(f, d)
}

/// Whether a declaration is a local one (in a function body or a parameter).
fn is_local_kind(f: &KtFile, d: u32) -> bool {
    match f.tree.k(d) {
        K::Property => is_local(f, d),
        _ => true,
    }
}

/// Whether, between a use and the member or top-level declaration `d` it resolves to in the file,
/// no implicit receiver of a lambda or an extension function comes first.
pub(super) fn no_receiver_between(f: &KtFile, n: u32, d: u32) -> bool {
    let scope = f.tree.parent_of(d);
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        if Some(a) == scope {
            return true;
        }
        match f.tree.k(a) {
            K::FunctionLiteral => match lambda_call(f, a) {
                Some((call, _)) => {
                    let name = callee_name(f, call).unwrap_or(b"");
                    let ok = NO_RECEIVER.contains(&name) || (receiver(f, call).is_none() && matches!(name, b"apply" | b"run"));
                    if !ok {
                        return false;
                    }
                }
                None => return false,
            },
            K::Fun if receiver_type(f, a).is_some() => return false,
            K::PropertyAccessor if f.tree.parent_of(a).is_some_and(|q| receiver_type_of_property(f, q)) => return false,
            K::ObjectDeclaration if f.tree.parent_of(a).is_some_and(|q| f.tree.k(q) == K::ObjectLiteral) => return false,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    true
}

fn receiver_type_of_property(f: &KtFile, prop: u32) -> bool {
    let name = f.name_node(prop);
    f.tree.children(prop).any(|c| f.tree.k(c) == K::TypeReference && Some(c) < name)
}

// --- ConstantEvaluator -------------------------------------------------------------------------

/// A constant value lint's `ConstantEvaluator` computes, as far as this check needs it.
#[derive(Clone, PartialEq)]
enum Val {
    Bool(bool),
    Int(i64),
    Str(String),
    /// Any other non-null constant (a floating-point number, a character, …).
    Other,
}

/// `ConstantEvaluator.evaluate` for what the file spells out; `None` when the value is `null` or
/// not known here.
fn eval(f: &KtFile, e: u32, depth: u32) -> Option<Val> {
    if depth > 16 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::BoolConst => Some(Val::Bool(f.text(e) == b"true")),
        K::IntConst => Some(int_value(f.text(e)).map_or(Val::Other, Val::Int)),
        K::FloatConst | K::CharConst => Some(Val::Other),
        K::StringTemplate => const_string(f, e).map(Val::Str),
        K::Prefix => {
            let v = eval(f, f.tree.last_child(e)?, depth + 1)?;
            match (f.op_kind(e), v) {
                (T::Excl, Val::Bool(b)) => Some(Val::Bool(!b)),
                (T::Minus, Val::Int(i)) => Some(Val::Int(i.checked_neg()?)),
                (T::Minus | T::Plus, Val::Other) => Some(Val::Other),
                (T::Plus, Val::Int(i)) => Some(Val::Int(i)),
                _ => None,
            }
        }
        K::Binary => {
            let (l, r) = (f.tree.first_child(e)?, f.tree.last_child(e)?);
            match f.op_kind(e) {
                // `logicalOr`: all Boolean, or any `true`.
                T::OrOr => match (eval(f, l, depth + 1), eval(f, r, depth + 1)) {
                    (Some(Val::Bool(a)), Some(Val::Bool(b))) => Some(Val::Bool(a || b)),
                    (Some(Val::Bool(true)), _) | (_, Some(Val::Bool(true))) => Some(Val::Bool(true)),
                    _ => None,
                },
                T::AndAnd => match (eval(f, l, depth + 1), eval(f, r, depth + 1)) {
                    (Some(Val::Bool(a)), Some(Val::Bool(b))) => Some(Val::Bool(a && b)),
                    (Some(Val::Bool(false)), _) | (_, Some(Val::Bool(false))) => Some(Val::Bool(false)),
                    _ => None,
                },
                op @ (T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq) => {
                    let (a, b) = (eval(f, l, depth + 1)?, eval(f, r, depth + 1)?);
                    let same = matches!((&a, &b), (Val::Bool(_), Val::Bool(_)) | (Val::Int(_), Val::Int(_)) | (Val::Str(_), Val::Str(_)));
                    if !same {
                        return None;
                    }
                    Some(Val::Bool((a == b) == matches!(op, T::EqEq | T::EqEqEq)))
                }
                T::Plus => match (eval(f, l, depth + 1)?, eval(f, r, depth + 1)?) {
                    (Val::Int(a), Val::Int(b)) => Some(Val::Int(a.checked_add(b)?)),
                    (Val::Str(a), Val::Str(b)) => Some(Val::Str(a + &b)),
                    _ => None,
                },
                _ => None,
            }
        }
        K::BinaryWithType => match f.op_kind(e) {
            T::As => eval(f, f.tree.first_child(e)?, depth + 1),
            _ => None,
        },
        K::If => {
            let cond = f.tree.child(e, K::Condition).and_then(|c| f.tree.children(c).find(|&x| is_expression(f.tree.k(x))))?;
            let branch = match eval(f, cond, depth + 1)? {
                Val::Bool(true) => f.tree.child(e, K::Then)?,
                Val::Bool(false) => f.tree.child(e, K::Else)?,
                _ => return None,
            };
            eval(f, f.tree.first_child(branch)?, depth + 1)
        }
        K::NameRef if selector_parent(f, e).is_none() => eval_name(f, e, depth),
        K::DotQualified => {
            // `this.name` of a member of the class the code is in.
            let (r, s) = qualified_parts(f, e)?;
            if f.tree.k(r) != K::This || f.tree.first_child(r).is_some() || f.tree.k(s) != K::NameRef {
                return None;
            }
            let Implicit::Class(class) = implicit_receiver(f, r) else { return None };
            let body = f.tree.child(class, K::ClassBody)?;
            let m = f.tree.children(body).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(f.text(s)))?;
            property_value(f, m, depth)
        }
        _ => None,
    }
}

/// The value of a simple name declared in this file.
fn eval_name(f: &KtFile, e: u32, depth: u32) -> Option<Val> {
    let name = f.text(e);
    let d = match local_decl(f, e, name) {
        Some(d) => d,
        None => resolve(f, e).filter(|&d| !is_local_kind(f, d) && no_receiver_between(f, e, d))?,
    };
    match f.tree.k(d) {
        K::Property if is_local(f, d) => {
            if f.tree.child(d, K::PropertyDelegate).is_some() {
                return None;
            }
            // `findLastValue`: a `val` with an initializer is final, and has its initializer's
            // value; a `var` or a `val` assigned later has its last assignment's.
            let init = initializer(f, d);
            let value = if f.own_token(d, T::Val).is_some() && init.is_some() {
                eval(f, init?, depth + 1)
            } else {
                last_value(f, e, d, init, depth)?
            };
            if surrounded_by_check(f, e, d) {
                return None;
            }
            value
        }
        // A member or top-level property: `valueFromProperty`.
        K::Property => property_value(f, d, depth),
        K::ValueParameter => {
            // A function's parameter is final: its value is its default value.
            let owner = f.tree.parent_of(d).and_then(|l| f.tree.parent_of(l))?;
            if !matches!(f.tree.k(owner), K::Fun | K::SecondaryConstructor) || surrounded_by_check(f, e, d) {
                return None;
            }
            f.own_token(d, T::Eq)?;
            let default = f.tree.children(d).filter(|&c| is_expression(f.tree.k(c))).last()?;
            eval(f, default, depth + 1)
        }
        _ => None,
    }
}

/// `LastAssignmentFinder`, run over the body of the function UAST says the use is in, up to the
/// use: the value of the variable's last assignment, `Some(None)` when it has none (and no
/// initializer), `None` when lint gives up (`LastAssignmentValueUnknown`).
///
/// lint counts nesting levels as it walks, and takes an assignment's value only at the level of
/// the function body's statements; deeper (in a branch, loop or lambda) the value is unknown.
/// Quirk reproduced: its `afterVisitBinaryExpression` returns early, skipping the level's
/// decrement, for every assignment to another variable (or property) and for an own assignment
/// at a deeper level, so each such assignment met before makes every later one look deeper.
fn last_value(f: &KtFile, use_: u32, d: u32, init: Option<u32>, depth: u32) -> Option<Option<Val>> {
    let method = surrounding_method(f, use_)?;
    let body = body_expression(f, method)?;
    if !f.tree.descendants(body).contains(&d) {
        return None;
    }
    let name = f.name(d)?;
    let use_start = f.span(use_).0;
    let mut assigned = init.is_some();
    let mut value = match init {
        Some(i) => eval(f, i, depth + 1),
        None => None,
    };
    // Assignments in the order lint finishes visiting them (by their end), those finished
    // before it reaches the use.
    let mut done: Vec<u32> = f
        .tree
        .descendants(body)
        .filter(|&b| f.tree.k(b) == K::Binary && matches!(f.op_kind(b), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq) && f.span(b).1 <= use_start)
        .collect();
    done.sort_by_key(|&b| f.span(b).1);
    let mut leaked = 0;
    for b in done {
        let left = f.tree.first_child(b)?;
        let own = f.tree.k(left) == K::NameRef && f.text(left) == name && local_decl(f, left, name) == Some(d);
        if !own {
            leaked += 1;
            continue;
        }
        assigned = true;
        if f.tree.parent_of(b) == Some(body) && f.tree.k(body) == K::Block && leaked == 0 && f.op_kind(b) == T::Eq {
            value = eval(f, f.tree.last_child(b)?, depth + 1);
        } else {
            // Compound assignments are not folded here: give up on them too.
            value = None;
            leaked += 1;
        }
    }
    if value.is_none() && assigned {
        return None;
    }
    Some(value)
}

/// `valueFromProperty`: a `val` with no accessor and no delegate has its initializer's value.
fn property_value(f: &KtFile, d: u32, depth: u32) -> Option<Val> {
    if f.own_token(d, T::Val).is_none() || f.tree.child(d, K::PropertyAccessor).is_some() || f.tree.child(d, K::PropertyDelegate).is_some() {
        return None;
    }
    eval(f, initializer(f, d)?, depth + 1)
}

/// `surroundedByVariableCheck`: the use is inside an `if` whose condition (not containing the
/// use) mentions the variable.
fn surrounded_by_check(f: &KtFile, use_: u32, d: u32) -> bool {
    let name = f.text(use_);
    let mut p = f.tree.parent_of(use_);
    while let Some(a) = p {
        if f.tree.k(a) == K::If {
            if let Some(cond) = f.tree.child(a, K::Condition) {
                let inside = f.tree.descendants(cond).contains(&use_);
                if !inside
                    && f.tree.descendants(cond).any(|x| {
                        f.tree.k(x) == K::NameRef && f.text(x) == name && selector_parent(f, x).is_none() && (local_decl(f, x, name) == Some(d) || resolve(f, x) == Some(d))
                    })
                {
                    return true;
                }
            }
        }
        p = f.tree.parent_of(a);
    }
    false
}

/// An integer literal's value (`1_000`, `0x1F`, `0b101`, `1L`); `None` for unsigned literals and
/// what does not fit.
fn int_value(t: &[u8]) -> Option<i64> {
    let t: Vec<u8> = t.iter().copied().filter(|&b| b != b'_').collect();
    let t = t.strip_suffix(b"L").or_else(|| t.strip_suffix(b"l")).unwrap_or(&t);
    if t.iter().any(|&b| b == b'u' || b == b'U') && !t.starts_with(b"0x") && !t.starts_with(b"0X") {
        return None;
    }
    let s = std::str::from_utf8(t).ok()?;
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()
    } else if let Some(b) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()
    } else {
        s.parse().ok()
    }
}

use crate::rules::lint::hardware_id::const_string;
