//! lint's `ExportedFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ExportedFlagDetector.kt`.
//! Issues:
//! - IntentFilterExportedReceiver: Unspecified android:exported in manifest (xml-local)
//!
//! The missing-flag finding is an error from a main project's target level 31 on and a warning
//! below (lint's `filterIncident`), so it is reported in `finish`; a launchable activity that is
//! not exported is always an error.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INTENT_FILTER_EXPORTED_RECEIVER: RuleMeta = RuleMeta {
    id: "IntentFilterExportedReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INTENT_FILTER_EXPORTED_RECEIVER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MAIN_ACTION: &[u8] = b"android.intent.action.MAIN";
const CATEGORY_LAUNCHER: &[u8] = b"android.intent.category.LAUNCHER";

use super::foreground_service_permission::{mains, target_of};

/// A component with an intent filter and no `android:exported`, at its name: `n` 1 if the filter
/// is a launcher's (the longer message). Reported in `finish`, where lint's `filterIncident`
/// knows the main project's target level: from Android 12 (`S`) on it is an error.
const MISSING: u16 = 1;

const MESSAGE: &str = "As of Android 12, `android:exported` must be set; use `true` to make the activity available to other apps, and `false` otherwise.";

#[derive(Default)]
pub struct Check;

/// lint's `subtag` (`XmlUtils.getFirstSubTagByName`): the first child element whose DOM local
/// name (the tag after its prefix) is `tag`.
fn subtag(f: &XmlFile, e: u32, tag: &[u8]) -> Option<u32> {
    f.children(e).find(|&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
}

/// `getAttributeNS(ANDROID_URI, "name") == value` on that element (the DOM's decoded value).
fn android_name_is(f: &XmlFile, e: Option<u32>, value: &[u8]) -> bool {
    e.and_then(|e| f.attr_uri(e, ANDROID_URI, b"name")).is_some_and(|a| f.value(a).as_ref() == value)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["activity", "activity-alias", "service", "receiver"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // Only the first `<intent-filter>`, and in it only the first `<action>` and the first
        // `<category>`, are ever looked at.
        let filter = subtag(f, e, b"intent-filter");
        let nav_graph = subtag(f, e, b"nav-graph").is_some();
        let main_action = || android_name_is(f, filter.and_then(|i| subtag(f, i, b"action")), MAIN_ACTION);
        match f.attr_uri(e, ANDROID_URI, b"exported") {
            None if filter.is_some() || nav_graph => {
                out.fact(MISSING, e, f.elem(e).name_start, b"", b"", b"", main_action() as u64);
            }
            Some(exported)
                if f.value(exported).as_ref() == b"false"
                    && main_action()
                    && android_name_is(f, filter.and_then(|i| subtag(f, i, b"category")), CATEGORY_LAUNCHER) =>
            {
                out.report_with(
                    &INTENT_FILTER_EXPORTED_RECEIVER,
                    e,
                    exported.name_start,
                    Some(Severity::Error),
                    "A launchable activity must be exported as of Android 12, which also makes it available to other apps.",
                );
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(MISSING) {
            let severity = if target_of(p, mains(p, fact.file)[0]).is_some_and(|t| t >= 31) { Severity::Error } else { Severity::Warning };
            // The message says "activity" for services and receivers too.
            let message = if fact.n == 1 { format!("{MESSAGE} For launcher activities, this should be set to `true`.") } else { MESSAGE.to_string() };
            out.report_with(&INTENT_FILTER_EXPORTED_RECEIVER, fact, Some(severity), message);
        }
    }
}
