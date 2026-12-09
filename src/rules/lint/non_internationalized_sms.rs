//! lint's `NonInternationalizedSmsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NonInternationalizedSmsDetector.java`.
//! Issues:
//! - UnlocalizedSms: SMS phone number missing country code (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java), where lint never reports it. The detector
//! looks at `sendTextMessage` / `sendMultipartTextMessage` calls with a receiver and five
//! arguments, and reports only when the first argument is a `ULiteralExpression` whose value is
//! a `String`. Kotlin UAST makes every string template, a plain `"123"`, `""` and `"""123"""`
//! included, a `KotlinStringTemplateUPolyadicExpression` (a `UInjectionHost`), never a
//! `ULiteralExpression`, and no other Kotlin literal has a `String` value. Measured with lint 9.6
//! (fixture `kotlin_literals`): no Kotlin call is reported. So this check has no hooks.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNLOCALIZED_SMS: RuleMeta = RuleMeta {
    id: "UnlocalizedSms",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNLOCALIZED_SMS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
