//! lint's `C2dmDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/C2dmDetector.kt`.
//! Issues:
//! - UsingC2DM: Using C2DM (xml-local)
//!
//! A `<receiver>` whose `android:name` is the C2DM or GCM broadcast receiver, with an
//! `<intent-filter>` handling `RECEIVE` and one handling `REGISTRATION`, reported at the name's
//! value. lint finds `<receiver>`, `<intent-filter>` and `<action>` by their DOM local name (a
//! prefixed `<x:receiver>` counts) and the attributes by the Android namespace, whatever its prefix.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USING_C2_DM: RuleMeta = RuleMeta {
    id: "UsingC2DM",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USING_C2_DM];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

/// An element's DOM local name: its tag after the prefix.
fn local_name(tag: &[u8]) -> &[u8] {
    tag.iter().position(|&b| b == b':').map_or(tag, |i| &tag[i + 1..])
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    // lint's visitor dispatches on the local name, which `elements()` (the tag as written) does
    // not; a manifest is small, so the file is walked here.
    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        for e in f.elems() {
            if local_name(f.name(e)) != b"receiver" {
                continue;
            }
            let Some(attr) = f.attr_uri(e, ANDROID_URI, b"name") else { continue };
            let name = f.value(attr);
            if &*name != b"com.google.android.c2dm.C2DMBroadcastReceiver" && &*name != b"com.google.android.gcm.GCMBroadcastReceiver" {
                continue;
            }
            let (mut receive, mut registration) = (false, false);
            for filter in f.children(e).filter(|&c| local_name(f.name(c)) == b"intent-filter") {
                for action in f.children(filter).filter(|&c| local_name(f.name(c)) == b"action") {
                    match f.attr_uri(action, ANDROID_URI, b"name").map(|a| f.value(a)).as_deref() {
                        Some(b"com.google.android.c2dm.intent.RECEIVE") => receive = true,
                        Some(b"com.google.android.c2dm.intent.REGISTRATION") => registration = true,
                        _ => {}
                    }
                }
            }
            if receive && registration {
                // `getValueLocation(attribute)`: the name's line, the value's column.
                let (line, col) = f.value_line_col(attr);
                out.report_line_col(
                    &USING_C2_DM,
                    e,
                    line,
                    col,
                    "The C2DM library does not work on Android P or newer devices; you should migrate to Firebase Cloud Messaging to ensure reliable message delivery",
                );
            }
        }
    }
}
