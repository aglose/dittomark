//! lint's `AppCompatCustomViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatCustomViewDetector.kt`.
//! Issues: none ported. AppCompatCustomView is in `UNPORTED`.
//!
//! The detector reports a class extending an `android.widget` widget only when the project
//! depends on appcompat (`Project.dependsOn("androidx.appcompat:appcompat")`, which lint answers
//! from the build model's resolved, transitive dependency graph; without one it answers "unknown"
//! and the detector reports nothing). For widgets outside its fixed list it asks whether an
//! `AppCompat<Widget>` class exists on the classpath, and its message names the delegate class
//! it finds there (`android.support.v7.widget…` before `androidx.appcompat.widget…`). Neither the
//! dependency graph nor the classpath is in the project's sources.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "AppCompatCustomView",
    "needs the resolved dependency graph (does the module depend on appcompat, transitively) and the classpath (which AppCompat delegate class exists, for the message and for other widgets)",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
