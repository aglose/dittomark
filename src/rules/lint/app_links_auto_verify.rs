//! lint's `AppLinksAutoVerifyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppLinksAutoVerifyDetector.kt`.
//! Issues: none ported. AppLinksAutoVerify is in `UNPORTED`.
//!
//! For a manifest with an `android:autoVerify="true"` intent filter, the detector fetches
//! `<scheme>://<host>/.well-known/assetlinks.json` for every http(s) host of the VIEW + BROWSABLE
//! filters (following up to three redirects, 3 s timeout) and reports from the answer: the HTTP
//! status, a connection failure, an unknown host, malformed JSON, or a file that does not name
//! the app's package. Every finding is decided by that network response; the manifest alone
//! decides only which hosts are asked, never whether anything is reported. greenlight makes no network
//! requests, so the issue is not ported. (lint itself runs it only in batch mode, when the scope
//! includes all Java files, and it is off by default.)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "AppLinksAutoVerify",
    "every finding depends on fetching each host's /.well-known/assetlinks.json over the network (status, redirects, JSON contents vs the package name); greenlight makes no network requests",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
