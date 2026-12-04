//! lint's `AppBundleLocaleChangesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppBundleLocaleChangesDetector.kt`.
//! Issues:
//! - AppBundleLocaleChanges: App Bundle handling of runtime locale changes (kotlin-syntactic)
//!
//! Not ported. The finding is a call to `setLocale`/`setLocales`, or an assignment to `locale`,
//! that resolves to a member of `android.content.res.Configuration` (the receiver's type, which
//! source does not spell out: `config.setLocale(l)`, `apply { setLocales(…) }`), and it is
//! dropped when a Play Core `SplitInstallRequest.Builder.addLanguage` or a suspend
//! `SplitInstallManager.requestInstall` (decided by resolved parameter types) is called anywhere.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("AppBundleLocaleChanges", "needs the receiver's type: setLocale/setLocales/locale must resolve to members of android.content.res.Configuration, and the Play Core calls that cancel it to SplitInstallRequest.Builder / SplitInstallManager"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
