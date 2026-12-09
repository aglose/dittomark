//! lint's `HighSensorSamplingRateDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HighSensorSamplingRateDetector.kt`.
//! Issues:
//! - HighSamplingRate: High sensor sampling rate (xml-local)
//!
//! A `<uses-permission android:name="android.permission.HIGH_SAMPLING_RATE_SENSORS">`, anywhere in
//! a manifest, reported at the name's value under lint's `targetSdkAtLeast(31)` constraint: the
//! main project's target level decides, so the permissions are noted as facts and reported in
//! `finish`, where that level is known (`foreground_service_permission::target_of`).

use crate::rules::prelude::*;

use super::foreground_service_permission::{mains, target_of};

pub const IMPLEMENTED: bool = true;

pub static HIGH_SAMPLING_RATE: RuleMeta = RuleMeta {
    id: "HighSamplingRate",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HIGH_SAMPLING_RATE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The permission's `android:name` value; `n`: lint's line and column for it (`line << 32 | col`).
const PERMISSION: u16 = 1;

/// Android 12.
const S: u32 = 31;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    // lint dispatches an element by its local name (a prefixed `<x:uses-permission>` too).
    fn elements(&self) -> &'static [&'static str] {
        ALL
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name(e);
        if !(tag == b"uses-permission" || tag.ends_with(b":uses-permission")) {
            return;
        }
        let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        if f.value(a).as_ref() == b"android.permission.HIGH_SAMPLING_RATE_SENSORS" {
            // `getValueLocation`: the value's column, on the line of the attribute's name.
            let (line, col) = f.value_line_col(a);
            out.fact(PERMISSION, e, a.value_start, b"", b"", b"", (line as u64) << 32 | col as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(PERMISSION) {
            // `targetSdkAtLeast(S)`: the main project's level (`-1`, unknown, is below).
            if mains(p, fact.file).into_iter().any(|main| target_of(p, main).is_some_and(|t| t >= S)) {
                if !out.suppressed_at(&HIGH_SAMPLING_RATE, fact) {
                    let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                    out.report_at(&HIGH_SAMPLING_RATE, fact.file, line, col, "Most apps don't need access to high sensor sampling rate.");
                }
            }
        }
    }
}
