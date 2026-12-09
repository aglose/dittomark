//! lint's `CredentialManagerMisuseDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerMisuseDetector.kt`.
//! Issues:
//! - CredentialManagerMisuse: Misuse of Credential Manager API (kotlin-syntactic)
//!
//! lint notes every call of `getCredential` / `getCredentialAsync` that resolves to a member of
//! `androidx.credentials.CredentialManager`, and whether any type reference or catch clause of the
//! project names `androidx.credentials.exceptions.NoCredentialException`. At the end, for a project
//! that is not a library, if none did, it reports each call (at the call expression, its
//! qualified receiver included) with one message.
//!
//! What greenlight decides from source:
//! - the call's receiver is a `CredentialManager` when it is `CredentialManager.create(…)`, or a
//!   name (or `this.name`, `name!!`) that resolves in the file to a parameter, local variable or
//!   property declared with the type `CredentialManager` (the imports decide which), or
//!   initialized with `CredentialManager.create(…)` and no type. Calls with an implicit receiver
//!   (`with(cm) { getCredential(…) }`), and names whose declaration the file does not settle, are
//!   not reported.
//! - "named anywhere": any reference to the simple name `NoCredentialException` in the project's
//!   Kotlin code counts (a superset of lint's type references, so greenlight can only say less).
//!   Java sources are not read: a project with Java sources gets no finding, since it may handle
//!   the exception there.
//! - the project: lint reports from the app module, for the calls of the app and of the
//!   libraries it depends on, and nothing for a library. greenlight knows neither which Gradle module
//!   is an app nor which depends on which, so in a Gradle build it reports nothing; in a project
//!   without Gradle (an app, unless `project.properties` says otherwise, which greenlight does not read)
//!   it reports as lint does.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CREDENTIAL_MANAGER_MISUSE: RuleMeta = RuleMeta {
    id: "CredentialManagerMisuse",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_MANAGER_MISUSE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MANAGER: &str = "androidx.credentials.CredentialManager";
const MESSAGE: &str = "Call to `CredentialManager.getCredential` without use of `NoCredentialException`";

// Facts.
/// A call of `getCredential` on a `CredentialManager`.
const CALL: u16 = 1;
/// A mention of `NoCredentialException`.
const SAW: u16 = 2;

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
            if f.text(n) == b"NoCredentialException" {
                out.fact(SAW, n, f.span(n).0, b"", b"", b"", 0);
            }
            return;
        }
        if !matches!(callee_name(f, n), Some(b"getCredential" | b"getCredentialAsync")) {
            return;
        }
        let Some(q) = f.tree.parent_of(n) else { return };
        if !matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) || f.tree.last_child(q) != Some(n) {
            return;
        }
        let Some(recv) = f.tree.first_child(q) else { return };
        if is_manager(f, recv) {
            out.fact(CALL, n, f.span(q).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // greenlight does not read Java: the exception may be handled in Java code.
        if !p.modules.is_empty() || !p.own(SAW).is_empty() || p.has_java() {
            return;
        }
        for c in p.own(CALL) {
            out.report(&CREDENTIAL_MANAGER_MISUSE, c, MESSAGE);
        }
    }
}

/// Whether an expression is certainly a `CredentialManager`.
fn is_manager(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::Parenthesized => f.tree.first_child(e).is_some_and(|c| is_manager(f, c)),
        K::Postfix => f.op_kind(e) == T::ExclExcl && f.tree.first_child(e).is_some_and(|c| is_manager(f, c)),
        K::DotQualified => {
            if is_create(f, e) {
                return true;
            }
            // `this.name`
            let Some((recv, sel)) = qualified_parts(f, e) else { return false };
            if f.tree.k(recv) != K::This || f.tree.child(recv, K::LabelQualifier).is_some() || f.tree.k(sel) != K::NameRef {
                return false;
            }
            let Some(class) = f.tree.ancestor(e, &[K::Class, K::ObjectDeclaration]) else { return false };
            member(f, class, f.text(sel)).is_some_and(|d| typed_manager(f, d))
        }
        K::NameRef => resolve(f, e).is_some_and(|d| typed_manager(f, d)),
        _ => false,
    }
}

/// `CredentialManager.create(…)`.
fn is_create(f: &KtFile, e: u32) -> bool {
    let Some((recv, sel)) = qualified_parts(f, e) else { return false };
    if f.tree.k(sel) != K::Call || callee_name(f, sel) != Some(b"create") {
        return false;
    }
    match f.tree.k(recv) {
        K::NameRef => refers_to(f, f.text(recv), MANAGER),
        K::DotQualified => f.text(recv) == MANAGER.as_bytes(),
        _ => false,
    }
}

/// A declaration (parameter or property) whose type is `CredentialManager`, as written or as its
/// initializer `CredentialManager.create(…)` makes it.
fn typed_manager(f: &KtFile, d: u32) -> bool {
    if let Some(ty) = f.tree.child(d, K::TypeReference) {
        let mut t = ty;
        if let Some(nn) = f.tree.child(t, K::NullableType) {
            t = nn;
        }
        let Some(user) = f.tree.child(t, K::UserType) else { return false };
        return names_type(f, user, MANAGER);
    }
    if f.tree.k(d) != K::Property || f.tree.child(d, K::PropertyDelegate).is_some() {
        return false;
    }
    initializer(f, d).map(|i| deparenthesize(f, i)).is_some_and(|i| f.tree.k(i) == K::DotQualified && is_create(f, i))
}

/// The declaration a simple name resolves to, when the file settles it: a parameter or local
/// variable of the enclosing functions and lambdas, a property (or constructor property) of an
/// enclosing class, or a top-level property of the file.
fn resolve(f: &KtFile, e: u32) -> Option<u32> {
    let name = f.text(e);
    let mut child = e;
    let mut receiver_lambda = false;
    let mut inherits = false;
    let mut p = f.tree.parent_of(e);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(a) {
                    if s == child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(Some(s)),
                        K::DestructuringDeclaration => {
                            if f.tree.children(s).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                                found = Some(None);
                            }
                        }
                        K::Fun | K::Class | K::ObjectDeclaration if f.name(s) == Some(name) => found = Some(None),
                        _ => {}
                    }
                }
                if let Some(local) = found {
                    return local;
                }
            }
            K::Fun | K::SecondaryConstructor | K::PropertyAccessor | K::Catch | K::FunctionLiteral => {
                let list = f.tree.child(a, K::ValueParameterList);
                if let Some(l) = list {
                    for x in f.tree.descendants(l) {
                        match f.tree.k(x) {
                            K::ValueParameter if f.name(x) == Some(name) => return Some(x),
                            K::DestructuringEntry if f.name(x) == Some(name) => return None,
                            _ => {}
                        }
                    }
                }
                if f.tree.k(a) == K::FunctionLiteral {
                    if name == b"it" {
                        return None;
                    }
                    receiver_lambda = true;
                }
            }
            K::For => {
                if f.tree.children(a).take_while(|&x| x != child).any(|x| f.tree.descendants(x).any(|y| matches!(f.tree.k(y), K::ValueParameter | K::DestructuringEntry) && f.name(y) == Some(name))) {
                    return None;
                }
            }
            K::Class | K::ObjectDeclaration => {
                if let Some(d) = member(f, a, name) {
                    return if receiver_lambda { None } else { Some(d) };
                }
                if f.tree.child(a, K::SuperTypeList).is_some() || f.tree.parent_of(a).is_some_and(|x| f.tree.k(x) == K::ObjectLiteral) {
                    inherits = true;
                }
            }
            K::File => {
                if receiver_lambda || inherits || imported(f, name).is_some() {
                    return None;
                }
                return f.tree.children(a).find(|&d| f.tree.k(d) == K::Property && f.name(d) == Some(name));
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    None
}

/// A property of a class or object, or a `val`/`var` parameter of its primary constructor. (A
/// plain parameter is in scope only in initializers: not followed.)
fn member(f: &KtFile, class: u32, name: &[u8]) -> Option<u32> {
    if let Some(m) = members(f, class).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name)) {
        return Some(m);
    }
    let list = f.tree.child(class, K::PrimaryConstructor).and_then(|p| f.tree.child(p, K::ValueParameterList))?;
    f.tree.children(list).find(|&x| f.name(x) == Some(name) && (f.own_token(x, T::Val).is_some() || f.own_token(x, T::Var).is_some()))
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
