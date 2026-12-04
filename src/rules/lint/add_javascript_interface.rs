//! lint's `AddJavascriptInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AddJavascriptInterfaceDetector.kt`.
//! Issues: none ported. AddJavascriptInterface is in `UNPORTED`.
//!
//! The detector reports `addJavascriptInterface(Object, String)` calls only below
//! `minSdkVersion` 17, when the method resolves to `android.webkit.WebView` or a subclass
//! (`methodMatches(…, allowInherit = true)`: the receiver's type, often implicit or inferred), and
//! when `ApiDetector.isSuppressed` does not hold: `@RequiresApi` / `@TargetApi` on an enclosing
//! declaration, and lint's `VersionChecks` (`isWithinVersionCheckConditional`,
//! `isPrecededByVersionCheckExit`), which evaluate `SDK_INT` comparisons, constants such as
//! `Build.VERSION_CODES.JELLY_BEAN_MR1`, and calls of methods annotated
//! `@ChecksSdkIntAtLeast` in other files and libraries. dittomark has none of these, and reporting
//! without them would flag calls lint suppresses.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "AddJavascriptInterface",
    "needs the receiver's resolved type (a WebView or subclass) and lint's VersionChecks (SDK_INT conditions and early exits, @RequiresApi/@TargetApi, @ChecksSdkIntAtLeast methods resolved across files and libraries) to know when the call is suppressed",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
