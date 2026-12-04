//! lint's `SdkIntDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdkIntDetector.kt`.
//! Issues: none ported. AnnotateVersionCheck is in `UNPORTED`.
//!
//! The detector looks at references to `Build.VERSION.SDK_INT` / `SDK_INT_FULL` and calls of
//! `getBuildSdkInt` / `SdkExtensions.getExtensionVersion`, and asks for `@ChecksSdkIntAtLeast` on
//! a public method or field that only wraps such a check. Its first test is
//! `project.isLibrary && project.isAndroidProject`: in an app module it reports nothing. dittomark
//! cannot tell a library module (the build model, or `android.library=true` in a non-Gradle
//! project's `project.properties`, neither of which dittomark reads). Past that gate it resolves
//! the reference to the `android.os.Build.VERSION` field, evaluates the compared API level with
//! `ConstantEvaluator` (constants such as `Build.VERSION_CODES.R`), resolves a compared operand to
//! a parameter and checks the parameter's type for a functional type (`isLambdaType`, through
//! supertypes and `@FunctionalInterface`), reads existing `@ChecksSdkIntAtLeast` annotations
//! with their `api` values, and names SDK extensions through the API database
//! (`ApiLookup.getSdkExtensionField`).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "AnnotateVersionCheck",
    "reported only in Android library modules, which dittomark cannot tell (no build model, no project.properties); also needs resolved SDK_INT fields, constant evaluation of API levels, parameter types and the API database for SDK extensions",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
