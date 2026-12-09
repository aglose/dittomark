//! lint's `SslCertificateSocketFactoryDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SslCertificateSocketFactoryDetector.java`.
//! Issues:
//! - SSLCertificateSocketFactoryCreateSocket: Insecure call to SSLCertificateSocketFactory.createSocket() (kotlin-semantic, ported where the types are written)
//! - SSLCertificateSocketFactoryGetInsecure: Call to SSLCertificateSocketFactory.getInsecure() (kotlin-syntactic)
//!
//! lint takes calls of `createSocket` and `getInsecure` that resolve to methods of
//! `android.net.SSLCertificateSocketFactory` or a subclass, and reports, at the call including its
//! receiver, `getInsecure(…)`, and `createSocket(…)` whose first argument's type is
//! `java.net.InetAddress` or a subclass.
//!
//! greenlight decides it from what the source spells out:
//!
//! - `getInsecure` is static: `SSLCertificateSocketFactory.getInsecure(…)` (imported or fully
//!   qualified), the method imported by name, or called without receiver in a class whose
//!   supertype is `SSLCertificateSocketFactory`;
//! - `createSocket`'s receiver is a name whose declared type is `SSLCertificateSocketFactory`
//!   (see `wrong_call::declared_type`), an `as` cast to it, or none (or `this`) in a class whose
//!   supertype is it; its first argument is a name declared as `InetAddress`, `Inet4Address` or
//!   `Inet6Address`, a cast to one, or `InetAddress.getByName/getByAddress/getLocalHost/
//!   getLoopbackAddress(…)`.
//!
//! Not decided (known gaps): subclasses of the factory declared in another file or through
//! another class, receivers and arguments whose type is inferred.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::lint::wrong_call::{cast_type, declared_type, is_type};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SSL_CERTIFICATE_SOCKET_FACTORY_CREATE_SOCKET: RuleMeta = RuleMeta {
    id: "SSLCertificateSocketFactoryCreateSocket",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SSL_CERTIFICATE_SOCKET_FACTORY_GET_INSECURE: RuleMeta = RuleMeta {
    id: "SSLCertificateSocketFactoryGetInsecure",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SSL_CERTIFICATE_SOCKET_FACTORY_CREATE_SOCKET, &SSL_CERTIFICATE_SOCKET_FACTORY_GET_INSECURE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const FACTORY: &str = "android.net.SSLCertificateSocketFactory";
const INET_ADDRESSES: &[&str] = &["java.net.InetAddress", "java.net.Inet4Address", "java.net.Inet6Address"];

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
        let Some(name) = callee_name(f, n) else { return };
        if name != b"createSocket" && name != b"getInsecure" {
            return;
        }
        let parent = f.tree.parent_of(n).filter(|&p| {
            matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && qualified_parts(f, p).map(|(_, s)| s) == Some(n)
        });
        let receiver = parent.and_then(|p| qualified_parts(f, p)).map(|(r, _)| deparenthesize(f, r));
        let at = f.span(parent.unwrap_or(n)).0;
        if name == b"getInsecure" {
            let ok = match receiver {
                Some(r) => match f.tree.k(r) {
                    K::NameRef => f.text(r) == b"SSLCertificateSocketFactory" && refers_to(f, b"SSLCertificateSocketFactory", FACTORY),
                    K::DotQualified => f.text(r) == FACTORY.as_bytes(),
                    _ => false,
                },
                None => {
                    imported(f, name).is_some_and(|p| p == b"android.net.SSLCertificateSocketFactory.getInsecure") || in_subclass(f, n)
                }
            };
            if ok {
                out.report(
                    &SSL_CERTIFICATE_SOCKET_FACTORY_GET_INSECURE,
                    n,
                    at,
                    "Use of `SSLCertificateSocketFactory.getInsecure()` can cause insecure network traffic due to trusting arbitrary TLS/SSL certificates presented by peers",
                );
            }
            return;
        }
        let Some(first) = value_args(f, n).next().and_then(|a| arg_expression(f, a)) else { return };
        let on_factory = match receiver {
            None => in_subclass(f, n),
            Some(r) => match f.tree.k(r) {
                K::This if f.tree.child(r, K::LabelQualifier).is_none() => in_subclass(f, n),
                _ => typed(f, r, &[FACTORY]),
            },
        };
        if on_factory && is_inet_address(f, first) {
            out.report(
                &SSL_CERTIFICATE_SOCKET_FACTORY_CREATE_SOCKET,
                n,
                at,
                "Use of `SSLCertificateSocketFactory.createSocket()` with an InetAddress parameter can cause insecure network traffic due to trusting arbitrary hostnames in TLS/SSL certificates presented by peers",
            );
        }
    }
}

/// Inside the body of a class one of whose supertypes is the factory.
fn in_subclass(f: &KtFile, n: u32) -> bool {
    let Some(body) = strict_parent(f, n, K::ClassBody) else { return false };
    let Some(c) = f.tree.parent_of(body) else { return false };
    let Some(list) = f.tree.child(c, K::SuperTypeList) else { return false };
    f.tree.children(list).filter_map(|e| f.tree.child(e, K::TypeReference)).any(|t| is_type(f, t, FACTORY))
}

/// A name declared with one of these types, or a cast to one (behind `!!` too).
fn typed(f: &KtFile, e: u32, types: &[&str]) -> bool {
    let mut e = deparenthesize(f, e);
    while f.tree.k(e) == K::Postfix && f.op_kind(e) == T::ExclExcl {
        let Some(c) = f.tree.first_child(e) else { return false };
        e = deparenthesize(f, c);
    }
    let t = match f.tree.k(e) {
        K::NameRef => declared_type(f, e),
        K::BinaryWithType => cast_type(f, e),
        _ => None,
    };
    t.is_some_and(|t| types.iter().any(|fq| is_type(f, t, fq)))
}

fn is_inet_address(f: &KtFile, e: u32) -> bool {
    if typed(f, e, INET_ADDRESSES) {
        return true;
    }
    // InetAddress.getByName(…) and the other static factories that return an InetAddress.
    let e = deparenthesize(f, e);
    if f.tree.k(e) != K::DotQualified {
        return false;
    }
    let Some((r, s)) = qualified_parts(f, e) else { return false };
    let class = match f.tree.k(r) {
        K::NameRef => f.text(r) == b"InetAddress" && refers_to(f, b"InetAddress", "java.net.InetAddress"),
        K::DotQualified => f.text(r) == b"java.net.InetAddress",
        _ => false,
    };
    class
        && f.tree.k(s) == K::Call
        && matches!(callee_name(f, s), Some(b"getByName" | b"getByAddress" | b"getLocalHost" | b"getLoopbackAddress"))
}
