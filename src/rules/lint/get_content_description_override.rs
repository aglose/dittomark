//! lint's `GetContentDescriptionOverrideDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GetContentDescriptionOverrideDetector.java`.
//! Issues:
//! - GetContentDescriptionOverride: Overriding getContentDescription() on a View (kotlin-syntactic)
//!
//! Not ported. lint reports a parameterless `getContentDescription()` declared in any subclass of
//! `android.view.View` (`applicableSuperClasses`), which it decides through the whole class
//! hierarchy: custom views extend framework and library views (`TextView`, `FrameLayout`,
//! `AppCompatImageView`, …), whose ancestry is not in the source.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("GetContentDescriptionOverride", "needs the class hierarchy through framework and library classes (any subclass of android.view.View)"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
