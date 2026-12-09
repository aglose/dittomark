//! lint's `RequiredFeatureDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RequiredFeatureDetector.kt`.
//! Issues:
//! - UnnecessaryRequiredFeature: Potentially unnecessary required feature (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNNECESSARY_REQUIRED_FEATURE: RuleMeta = RuleMeta {
    id: "UnnecessaryRequiredFeature",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNNECESSARY_REQUIRED_FEATURE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-feature"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // Required unless `android:required` (by namespace) is exactly "false": "False" or a
        // `@bool/…` reference still counts as required.
        if f.attr_uri(e, ANDROID_URI, b"required").is_some_and(|a| f.value(a).as_ref() == b"false") {
            return;
        }
        let Some(name) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        let feature = f.value(name);
        if !matches!(
            feature.as_ref(),
            b"android.hardware.camera.autofocus"
                | b"android.hardware.camera.flash"
                | b"android.hardware.location.gps"
                | b"android.hardware.nfc"
                | b"android.hardware.nfc.hce"
                | b"android.hardware.screen.portrait"
                | b"android.hardware.telephony"
                | b"android.hardware.touchscreen"
                | b"android.hardware.touchscreen.multitouch"
        ) {
            return;
        }
        let (line, col) = f.value_line_col(name);
        out.report_line_col(
            &UNNECESSARY_REQUIRED_FEATURE,
            e,
            line,
            col,
            format!(
                "Consider whether this feature (`{}`) really is required for the app to function; you can set `android:required=\"false\"` to indicate that the feature is used but not required",
                String::from_utf8_lossy(&feature)
            ),
        );
    }
}
