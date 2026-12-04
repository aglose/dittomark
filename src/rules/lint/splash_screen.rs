//! lint's `SplashScreenDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SplashScreenDetector.kt`.
//! Issues:
//! - CustomSplashScreen: Application-defined Launch Screen (kotlin-syntactic)
//!
//! Not ported. lint reports a class whose name contains `SplashScreen`, `SplashActivity`,
//! `LaunchActivity` or `LaunchScreen` only if it extends `android.app.Activity`, a support or
//! AndroidX `Fragment`, or `android.view.View`, which it decides through the whole class
//! hierarchy (`AppCompatActivity`, `ComponentActivity`, … are library classes), and only when the
//! app's `targetSdkVersion` is at least 31 (`targetSdkAtLeast(S)`), which dittomark's configuration
//! does not carry.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("CustomSplashScreen", "needs the class hierarchy through library classes (extends Activity, Fragment or View) and the app's targetSdkVersion (at least 31)"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
