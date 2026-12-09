//! lint's `EllipsizeMaxLinesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/EllipsizeMaxLinesDetector.java`.
//! Issues:
//! - EllipsizeMaxLines: Combining Ellipsize and Maxlines (xml-local)
//!
//! Called for every attribute whose local name is `ellipsize`, whatever its namespace; `lines`,
//! `maxLines` and the `ellipsize` quoted in the message are read from the android namespace, so
//! an `app:ellipsize` alone is reported with an empty value in the message, as lint reports it.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ELLIPSIZE_MAX_LINES: RuleMeta = RuleMeta {
    id: "EllipsizeMaxLines",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ELLIPSIZE_MAX_LINES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

pub struct Check {
    min_sdk: u32,
}

impl Default for Check {
    fn default() -> Check {
        Check { min_sdk: 1 }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // The platform bug was fixed in Android 6.0.
        if self.min_sdk < 23 {
            &[XmlKind::Layout]
        } else {
            &[]
        }
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["ellipsize"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        use super::hardcoded_values::{attr_text, value_is};
        // The crash does not happen with ellipsize="end".
        if value_is(f, a, b"end") {
            return;
        }
        let lines = f.android(e, b"lines");
        let max_lines = f.android(e, b"maxLines");
        let is_one = |x: Option<&Attr>| x.is_some_and(|x| value_is(f, x, b"1"));
        if !is_one(lines) && !is_one(max_lines) {
            return;
        }
        // lint's quirk: when both are there it points at `lines` and quotes it, even if it is
        // `maxLines` that is 1 (`lines="2" maxLines="1"` says "`lines=2`").
        let Some(other) = lines.or(max_lines) else { return };
        let ellipsize = f.android_str(e, b"ellipsize").unwrap_or(b"");
        out.report_attr(
            &ELLIPSIZE_MAX_LINES,
            e,
            other,
            format!(
                "Combining `ellipsize={}` and `{}={}` can lead to crashes. Use `singleLine=true` instead.",
                String::from_utf8_lossy(&attr_text(ellipsize)),
                String::from_utf8_lossy(f.local(other)),
                String::from_utf8_lossy(&attr_text(f.attr_value(other))),
            ),
        );
    }
}
