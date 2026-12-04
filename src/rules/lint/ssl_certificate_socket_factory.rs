//! lint's `SslCertificateSocketFactoryDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SslCertificateSocketFactoryDetector.java`.
//! Issues:
//! - SSLCertificateSocketFactoryCreateSocket: Insecure call to SSLCertificateSocketFactory.createSocket() (kotlin-semantic)
//! - SSLCertificateSocketFactoryGetInsecure: Call to SSLCertificateSocketFactory.getInsecure() (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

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

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
