//! lint's `AppCompatResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatResourceDetector.java`.
//! Issues:
//! - AppCompatResource: Menu namespace (gradle)
//!
//! Not ported. Which namespace a menu's `showAsAction`, `actionViewClass` or `actionProviderClass`
//! should be in depends on `project.dependsOn(APPCOMPAT_LIB_ARTIFACT)`, which lint answers from the
//! classpath (does `androidx.appcompat.app.AppCompatActivity` or the support library's resolve?) or
//! the resolved dependency graph, including transitive dependencies (Material pulls appcompat in).
//! A build script's declared dependencies do not say it.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("AppCompatResource", "needs the classpath or the resolved dependency graph: whether the project depends on appcompat, transitively included"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
