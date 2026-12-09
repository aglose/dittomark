//! lint's `AllowAllHostnameVerifierDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AllowAllHostnameVerifierDetector.java`.
//! Issues:
//! - AllowAllHostnameVerifier: Insecure HostnameVerifier (kotlin-syntactic)
//!
//! lint reports two things:
//! - every constructor call of `org.apache.http.conn.ssl.AllowAllHostnameVerifier`, at the call
//!   (a qualified name included). In Kotlin that is `AllowAllHostnameVerifier()` (or an import
//!   alias of it) and also the superclass call of a class or object literal
//!   (`: AllowAllHostnameVerifier()`), which UAST visits once per constructor of the class;
//! - a call of `setHostnameVerifier` / `setDefaultHostnameVerifier` that resolves to a method
//!   whose one parameter is a `javax.net.ssl.HostnameVerifier`, when its first argument resolves
//!   to a field named `ALLOW_ALL_HOSTNAME_VERIFIER`; at the argument. Kotlin's property syntax
//!   (`conn.hostnameVerifier = …`) is such a call too.
//!
//! Ported for Kotlin (greenlight does not parse Java). The class goes by the file's imports or its
//! qualified name. The setters: in the platform only `javax.net.ssl.HttpsURLConnection` has them
//! with that parameter (Apache's `SSLSocketFactory.setHostnameVerifier` takes an
//! `X509HostnameVerifier` and is not reported), so greenlight takes `setDefaultHostnameVerifier`
//! called on the class `HttpsURLConnection`, and `setHostnameVerifier` / `hostnameVerifier =` on
//! a receiver whose type the source writes as `HttpsURLConnection` (a cast, or the declared type
//! of the parameter, property or variable it names). The field is Apache's
//! `SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER`, named through the class or imported; a
//! parenthesized argument does not resolve in lint and is not reported.
//!
//! Not decided (lint reports, greenlight does not): receivers whose type only resolution knows, other
//! classes' setters with a `HostnameVerifier` parameter, and fields of that name declared
//! elsewhere.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_args, call_start, names_class, names_field, receiver, receiver_has_type, type_is};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ALLOW_ALL_HOSTNAME_VERIFIER: RuleMeta = RuleMeta {
    id: "AllowAllHostnameVerifier",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ALLOW_ALL_HOSTNAME_VERIFIER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const VERIFIER: &str = "org.apache.http.conn.ssl.AllowAllHostnameVerifier";
const HTTPS: &str = "javax.net.ssl.HttpsURLConnection";
const SOCKET_FACTORY: &str = "org.apache.http.conn.ssl.SSLSocketFactory";

const CONSTRUCTOR_MSG: &str = "Using the `AllowAllHostnameVerifier` HostnameVerifier is unsafe because it always returns true, which could cause insecure network traffic due to trusting TLS/SSL server certificates for wrong hostnames";
const FIELD_MSG: &str = "Using the `ALLOW_ALL_HOSTNAME_VERIFIER` HostnameVerifier is unsafe because it always returns true, which could cause insecure network traffic due to trusting TLS/SSL server certificates for wrong hostnames";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::SuperTypeCallEntry, K::Binary]
    }

    /// Constructor calls through an import alias (`import …AllowAllHostnameVerifier as A`).
    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            if i.path != VERIFIER.as_bytes() || alias == b"AllowAllHostnameVerifier" {
                continue;
            }
            for n in 0..f.tree.len() as u32 {
                if f.tree.k(n) == K::Call && callee_name(f, n) == Some(alias) && receiver(f, n).is_none() {
                    report(f, n, call_start(f, n), CONSTRUCTOR_MSG, out);
                }
            }
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Call => {
                let Some(name) = callee_name(f, n) else { return };
                match name {
                    b"AllowAllHostnameVerifier" => {
                        let is_ctor = match receiver(f, n) {
                            None => refers_to(f, name, VERIFIER),
                            Some(r) => f.tree.k(r) == K::DotQualified && f.text(r) == b"org.apache.http.conn.ssl",
                        };
                        if is_ctor {
                            report(f, n, call_start(f, n), CONSTRUCTOR_MSG, out);
                        }
                    }
                    b"setHostnameVerifier" | b"setDefaultHostnameVerifier" => {
                        let Some(recv) = receiver(f, n) else { return };
                        let on_https = if name == b"setHostnameVerifier" { receiver_has_type(f, recv, HTTPS) } else { names_class(f, recv, HTTPS) };
                        if !on_https {
                            return;
                        }
                        if let Some(&arg) = call_args(f, n).first() {
                            if is_allow_all_field(f, arg) {
                                report(f, n, f.span(arg).0, FIELD_MSG, out);
                            }
                        }
                    }
                    _ => {}
                }
            }
            K::SuperTypeCallEntry => {
                if f.tree.child(n, K::TypeReference).is_some_and(|t| type_is(f, t, VERIFIER)) {
                    // A class's superclass call is in each of its constructors: twice when the
                    // primary one has only default values (`uast_visits` counts that for the
                    // call's arguments); an object literal's once.
                    let in_class = f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).is_some_and(|d| f.tree.k(d) == K::Class);
                    let args = f.tree.child(n, K::ValueArgumentList).filter(|_| in_class).unwrap_or(n);
                    for _ in 0..uast_visits(f, args) {
                        out.report(&ALLOW_ALL_HOSTNAME_VERIFIER, n, f.span(n).0, CONSTRUCTOR_MSG);
                    }
                }
            }
            _ => {
                // `conn.hostnameVerifier = …`: the synthetic setter.
                if f.op_kind(n) != T::Eq {
                    return;
                }
                let (Some(lhs), Some(rhs)) = (f.tree.first_child(n), f.tree.last_child(n)) else { return };
                if !matches!(f.tree.k(lhs), K::DotQualified | K::SafeQualified) {
                    return;
                }
                let Some((recv, sel)) = qualified_parts(f, lhs) else { return };
                if f.tree.k(sel) == K::NameRef && f.text(sel) == b"hostnameVerifier" && receiver_has_type(f, recv, HTTPS) && is_allow_all_field(f, rhs) {
                    report(f, n, f.span(rhs).0, FIELD_MSG, out);
                }
            }
        }
    }
}

fn report(f: &KtFile, n: u32, off: u32, msg: &str, out: &mut Sink) {
    for _ in 0..uast_visits(f, n) {
        out.report(&ALLOW_ALL_HOSTNAME_VERIFIER, n, off, msg);
    }
}

/// Whether an argument resolves to `SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER` (as written:
/// lint's `tryResolve` does not look inside parentheses).
fn is_allow_all_field(f: &KtFile, e: u32) -> bool {
    matches!(f.tree.k(e), K::NameRef | K::DotQualified) && names_field(f, e, SOCKET_FACTORY, b"ALLOW_ALL_HOSTNAME_VERIFIER")
}
