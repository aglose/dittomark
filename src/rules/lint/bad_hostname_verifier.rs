//! lint's `BadHostnameVerifierDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BadHostnameVerifierDetector.java`.
//! Issues:
//! - BadHostnameVerifier: Insecure HostnameVerifier (kotlin-syntactic)
//!
//! lint visits each class that is a `javax.net.ssl.HostnameVerifier` and looks among its own
//! methods for the first `verify(String, SSLSession)`. It then walks the *whole class* with a
//! visitor whose flag `complex` starts false: a call (any `UCallExpression`: calls, constructor
//! calls, object literals, collection literals, delegation calls, the accessor calls of Java
//! synthetic properties) or a `throw` sets it and hides its children; a `return` with a value
//! sets it to "not the literal `true`" and its value is then visited. If the flag ends false,
//! lint reports at the method's name. So the verdict is the last such event in UAST's order.
//!
//! The order, measured with lint: the class's annotations, then property initializers and
//! delegates, then the methods (functions and property accessors) in source order, then what UAST
//! puts in the constructor (default values of the primary constructor's parameters, the
//! superclass call, `init` blocks). An expression body is an implicit `return`.
//!
//! What greenlight decides from source:
//! - a supertype named `HostnameVerifier` by the file's imports (or written in full), or a class
//!   of the same file that is one (a superclass from another file is not followed);
//! - the method's parameter types as written (`String`, `kotlin.String`, `java.lang.String`, and
//!   `SSLSession` by the imports), nullable or not;
//! - the events, in the order above. Where the source cannot settle the verdict, nothing is
//!   reported: a property reference that may be a Java getter (a selector `a.b`, or a bare name
//!   that is not a parameter, local or property of the class) after the last event that made the
//!   flag false; a lambda, local function, local class or destructuring declaration (implicit
//!   returns and component calls); annotations with arguments other than one plain string
//!   (vararg and nested ones are calls); nested classes or objects with any expression in them,
//!   secondary constructors, enum entries and delegated supertypes, whose place in the order was
//!   not measured.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BAD_HOSTNAME_VERIFIER: RuleMeta = RuleMeta {
    id: "BadHostnameVerifier",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BAD_HOSTNAME_VERIFIER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const VERIFIER: &str = "javax.net.ssl.HostnameVerifier";
const SESSION: &str = "javax.net.ssl.SSLSession";
const MESSAGE: &str = "`verify` always returns `true`, which could cause insecure network traffic due to trusting TLS/SSL server certificates for wrong hostnames";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.child(n, K::SuperTypeList).is_none() || !is_verifier(f, n, 0) {
            return;
        }
        let Some(verify) = members(f, n).find(|&m| is_verify(f, m)) else { return };
        if complex(f, n) == Some(false) {
            let at = f.name_node(verify).unwrap_or(verify);
            out.report(&BAD_HOSTNAME_VERIFIER, verify, f.span(at).0, MESSAGE);
        }
    }
}

/// Whether a class is a `HostnameVerifier`: by a supertype named so, or a class of this file
/// that is one.
fn is_verifier(f: &KtFile, class: u32, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    for e in f.tree.children(list) {
        let Some(user) = f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { continue };
        if names_type(f, user, VERIFIER) {
            return true;
        }
        if f.tree.child(user, K::UserType).is_some() {
            continue;
        }
        let Some(name) = f.tree.child(user, K::NameRef).map(|x| f.text(x)) else { continue };
        if imported(f, name).is_some() {
            continue;
        }
        if let Some(c) = f.tree.children(0).find(|&d| f.tree.k(d) == K::Class && f.name(d) == Some(name)) {
            if c != class && is_verifier(f, c, depth + 1) {
                return true;
            }
        }
    }
    false
}

/// `evaluator.methodMatches(method, null, false, "java.lang.String", "javax.net.ssl.SSLSession")`.
fn is_verify(f: &KtFile, m: u32) -> bool {
    if f.tree.k(m) != K::Fun || f.name(m) != Some(b"verify") || receiver_type(f, m).is_some() {
        return false;
    }
    let params: Vec<u32> = value_params(f, m).collect();
    if params.len() != 2 || params.iter().any(|&p| f.has_modifier(p, Soft::Vararg)) {
        return false;
    }
    let ty = |p: u32| -> Option<u32> {
        let mut t = f.tree.child(p, K::TypeReference)?;
        if let Some(nn) = f.tree.child(t, K::NullableType) {
            t = nn;
        }
        f.tree.child(t, K::UserType)
    };
    let (Some(a), Some(b)) = (ty(params[0]), ty(params[1])) else { return false };
    let a_text = f.text(a);
    let string = match a_text {
        b"String" => imported(f, b"String").is_none_or(|p| p == b"kotlin.String" || p == b"java.lang.String"),
        b"kotlin.String" | b"java.lang.String" => true,
        _ => false,
    };
    string && f.tree.child(b, K::TypeArgumentList).is_none() && names_type(f, b, SESSION)
}

#[derive(Clone, Copy, PartialEq)]
enum St {
    True,
    False,
    Unknown,
}

struct Bail;

struct Walk<'f, 'a> {
    f: &'f KtFile<'a>,
    st: St,
    /// Names known not to be Java properties: the class's properties, and the current
    /// function's parameters and locals.
    members: Vec<&'a [u8]>,
    locals: Vec<&'a [u8]>,
}

impl<'f, 'a> Walk<'f, 'a> {
    fn set(&mut self, v: St) {
        self.st = v;
    }

    fn maybe_call(&mut self) {
        if self.st == St::False {
            self.st = St::Unknown;
        }
    }

    fn ret(&mut self, value: Option<u32>) {
        if let Some(v) = value {
            let f = self.f;
            let literal_true = f.tree.k(v) == K::BoolConst && f.text(v) == b"true";
            self.set(if literal_true { St::False } else { St::True });
        }
    }

    /// Walk a subtree in source order; `implicit` is an expression body (an implicit return).
    fn walk(&mut self, n: u32, implicit: Option<u32>) -> Result<(), Bail> {
        let f = self.f;
        let end = f.tree.end[n as usize];
        let mut i = n;
        while i < end {
            if Some(i) == implicit {
                self.ret(Some(i));
            }
            match f.tree.k(i) {
                K::Call | K::ObjectLiteral | K::Throw | K::CollectionLiteral | K::ConstructorDelegationCall | K::SuperTypeCallEntry => {
                    self.set(St::True);
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::Lambda | K::DestructuringDeclaration | K::Class | K::ObjectDeclaration | K::EnumEntry | K::SecondaryConstructor => return Err(Bail),
                K::Fun if i != n => return Err(Bail),
                K::Return => {
                    let value = f.tree.children(i).find(|&c| is_expression(f.tree.k(c)));
                    self.ret(value);
                }
                K::TypeReference | K::ValueArgumentName | K::LabelQualifier | K::OperationRef | K::Name => {
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::AnnotationEntry => {
                    let args: Vec<u32> = value_args(f, i).collect();
                    let plain = match args.as_slice() {
                        [] => true,
                        [a] => arg_expression(f, *a).is_some_and(|e| plain_string(f, e).is_some()),
                        _ => false,
                    };
                    if !plain || f.tree.child(i, K::LambdaArgument).is_some() {
                        return Err(Bail);
                    }
                    i = f.tree.end[i as usize];
                    continue;
                }
                K::NameRef => {
                    if !self.known(i) {
                        self.maybe_call();
                    }
                }
                K::ShortTemplateEntry => {
                    let name = &f.text(i)[1..];
                    if !self.locals.contains(&name) && !self.members.contains(&name) {
                        self.maybe_call();
                    }
                }
                _ => {}
            }
            i += 1;
        }
        Ok(())
    }

    /// Whether a name reference is certainly not a Java getter call.
    fn known(&self, r: u32) -> bool {
        let f = self.f;
        let name = f.text(r);
        let parent = f.tree.parent_of(r);
        if let Some(p) = parent {
            if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(r) {
                // A selector: only `this.prop` of the class's own properties is known.
                let recv = f.tree.first_child(p).unwrap();
                return f.tree.k(recv) == K::This && f.tree.child(recv, K::LabelQualifier).is_none() && self.members.contains(&name);
            }
        }
        self.locals.contains(&name) || self.members.contains(&name)
    }
}

/// The value of lint's `complex` flag after walking the class, if the source settles it.
fn complex(f: &KtFile, class: u32) -> Option<bool> {
    let body = f.tree.child(class, K::ClassBody);
    let items: Vec<u32> = body.map(|b| f.tree.children(b).collect()).unwrap_or_default();
    if let Some(list) = f.tree.child(class, K::SuperTypeList) {
        if f.tree.child(list, K::DelegatedSuperTypeEntry).is_some() {
            return None;
        }
    }

    let mut members: Vec<&[u8]> = Vec::new();
    for &m in &items {
        if f.tree.k(m) == K::Property {
            if let Some(name) = f.name(m) {
                members.push(name);
            }
        }
    }
    let primary = f.tree.child(class, K::PrimaryConstructor);
    let ctor_params: Vec<u32> = primary.and_then(|p| f.tree.child(p, K::ValueParameterList)).map(|l| f.tree.children(l).collect()).unwrap_or_default();
    for &p in &ctor_params {
        if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
            if let Some(name) = f.name(p) {
                members.push(name);
            }
        }
    }
    let mut w = Walk { f, st: St::False, members, locals: Vec::new() };

    // Nested declarations whose place in UAST's order is not known: only when inert.
    for &m in &items {
        match f.tree.k(m) {
            K::Class | K::ObjectDeclaration => {
                if !inert(f, m) {
                    return None;
                }
            }
            K::SecondaryConstructor | K::EnumEntry | K::TypeAlias => return None,
            _ => {}
        }
    }

    // The class's own annotations.
    if let Some(list) = f.tree.child(class, K::ModifierList) {
        w.walk(list, None).ok()?;
    }
    // Property initializers (the constructor's parameters are in scope).
    w.locals = ctor_params.iter().filter_map(|&p| f.name(p)).collect();
    for &m in &items {
        if f.tree.k(m) != K::Property {
            continue;
        }
        if let Some(list) = f.tree.child(m, K::ModifierList) {
            w.walk(list, None).ok()?;
        }
        if let Some(d) = f.tree.child(m, K::PropertyDelegate) {
            // Measured: a delegate (`by lazy { … }`) comes before the methods.
            w.walk(d, None).ok()?;
        } else if let Some(init) = initializer(f, m) {
            w.walk(init, None).ok()?;
        }
    }
    // Methods and accessors, in source order.
    for &m in &items {
        match f.tree.k(m) {
            K::Fun => {
                w.locals = locals_of(f, m);
                w.walk(m, body_expression(f, m).filter(|&b| f.tree.k(b) != K::Block)).ok()?;
            }
            K::Property => {
                for acc in f.tree.children(m).filter(|&c| f.tree.k(c) == K::PropertyAccessor) {
                    let expr = f.tree.children(acc).find(|&c| is_expression(f.tree.k(c)) && f.tree.k(c) != K::Block);
                    let setter = f.tok_range(acc).map(|t| f.tok(t).soft()).find(|s| *s == Soft::Get || *s == Soft::Set) == Some(Soft::Set);
                    if setter && expr.is_some() {
                        return None;
                    }
                    w.locals = locals_of(f, acc);
                    w.locals.push(b"field");
                    w.walk(acc, expr).ok()?;
                }
            }
            _ => {}
        }
    }
    // What UAST puts in the constructor: only calls and property references can be there, so
    // its order does not matter (a call makes the flag true for good).
    w.locals = ctor_params.iter().filter_map(|&p| f.name(p)).collect();
    for &p in &ctor_params {
        for c in f.tree.children(p) {
            if is_expression(f.tree.k(c)) {
                w.walk(c, None).ok()?;
            }
        }
    }
    if let Some(list) = f.tree.child(class, K::SuperTypeList) {
        for e in f.tree.children(list) {
            if f.tree.k(e) == K::SuperTypeCallEntry {
                w.walk(e, None).ok()?;
            }
        }
    }
    for &m in &items {
        if f.tree.k(m) == K::ClassInitializer {
            w.walk(m, None).ok()?;
        }
    }
    match w.st {
        St::True => Some(true),
        St::False => Some(false),
        St::Unknown => None,
    }
}

/// Whether a nested declaration holds nothing that could change the flag (so its place in the
/// order does not matter): no call, return, throw, reference, lambda, expression body or
/// annotation argument.
fn inert(f: &KtFile, decl: u32) -> bool {
    let end = f.tree.end[decl as usize];
    let mut i = decl;
    while i < end {
        match f.tree.k(i) {
            K::TypeReference => {
                i = f.tree.end[i as usize];
                continue;
            }
            K::Call | K::ObjectLiteral | K::Throw | K::Return | K::NameRef | K::ShortTemplateEntry | K::Lambda | K::CollectionLiteral
            | K::ConstructorDelegationCall | K::SuperTypeCallEntry | K::ValueArgumentList | K::DelegatedSuperTypeEntry => return false,
            K::Fun | K::PropertyAccessor => {
                if f.tree.children(i).any(|c| is_expression(f.tree.k(c)) && f.tree.k(c) != K::Block) {
                    return false;
                }
            }
            _ => {}
        }
        i += 1;
    }
    true
}

/// The parameters and local properties of a function or accessor.
fn locals_of<'a>(f: &KtFile<'a>, decl: u32) -> Vec<&'a [u8]> {
    let mut v = Vec::new();
    for x in f.tree.descendants(decl) {
        if matches!(f.tree.k(x), K::ValueParameter | K::Property) {
            if let Some(name) = f.name(x) {
                v.push(name);
            }
        }
    }
    v
}

/// Whether a user type names the class `fq`: by a simple name the imports resolve to it, or
/// spelled out in full.
fn names_type(f: &KtFile, user: u32, fq: &str) -> bool {
    match f.tree.child(user, K::UserType) {
        None => f.tree.child(user, K::NameRef).is_some_and(|n| refers_to(f, f.text(n), fq)),
        Some(_) => {
            let mut parts = fq.as_bytes().rsplit(|&b| b == b'.');
            let mut t = Some(user);
            while let Some(u) = t {
                let Some(n) = f.tree.child(u, K::NameRef) else { return false };
                if parts.next() != Some(f.text(n)) {
                    return false;
                }
                t = f.tree.child(u, K::UserType);
            }
            parts.next().is_none()
        }
    }
}
