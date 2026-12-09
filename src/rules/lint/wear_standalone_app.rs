//! lint's `WearStandaloneAppDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearStandaloneAppDetector.java`.
//! Issues:
//! - InvalidWearFeatureAttribute: Invalid attribute for Wear uses-feature (xml-local)
//! - WearStandaloneAppFlag: Invalid or missing Wear standalone app flag (xml-local)
//!
//! A manifest with `<uses-feature android:name="android.hardware.type.watch">`: `required` must
//! not be false; the `com.google.android.wearable.standalone` `<meta-data>` of `<application>`
//! must have a boolean `android:value`, and must be there at all when the project targets 23 or
//! later. That last finding carries lint's `targetSdkAtLeast(23).and(notLibraryProject())`
//! constraint, about the main project: it is noted as a fact and reported in `finish`.

use super::chrome_os::main_is_app;
use super::foreground_service_permission::{mains, target_of, CLI};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_WEAR_FEATURE_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidWearFeatureAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WEAR_STANDALONE_APP_FLAG: RuleMeta = RuleMeta {
    id: "WearStandaloneAppFlag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_WEAR_FEATURE_ATTRIBUTE, &WEAR_STANDALONE_APP_FLAG];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The `<application>` of a watch app without the standalone `<meta-data>`, at its name.
const MISSING_METADATA: u16 = 1;

const STANDALONE: &[u8] = b"com.google.android.wearable.standalone";

#[derive(Default)]
pub struct Check;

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

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let (mut saw_wear_feature, mut saw_standalone) = (false, false);
        for e in f.elems() {
            // lint dispatches by local name; the detector compares the tag name.
            let tag = f.name(e);
            let is_feature = tag == b"uses-feature";
            if !is_feature && tag != b"meta-data" {
                continue;
            }
            let name = f.attr_uri(e, ANDROID_URI, b"name").map(|a| f.value(a));
            let name = name.as_deref().unwrap_or(b"");
            if is_feature {
                if name == b"android.hardware.type.watch" {
                    saw_wear_feature = true;
                    if let Some(required) = f.attr_uri(e, ANDROID_URI, b"required") {
                        if !f.value(required).eq_ignore_ascii_case(b"true") {
                            out.report_attr(&INVALID_WEAR_FEATURE_ATTRIBUTE, e, required, "`android:required=\"false\"` is not supported for this feature");
                        }
                    }
                }
            } else if name == STANDALONE && f.parent(e).is_some_and(|p| f.name(p) == b"application") {
                saw_standalone = true;
                match f.attr_uri(e, ANDROID_URI, b"value") {
                    None => out.report(&WEAR_STANDALONE_APP_FLAG, e, f.elem(e).name_start, "Missing `android:value` attribute"),
                    Some(a) => {
                        let v = f.value(a);
                        if !v.eq_ignore_ascii_case(b"true") && !v.eq_ignore_ascii_case(b"false") {
                            let (line, col) = f.value_line_col(a);
                            out.report_line_col(&WEAR_STANDALONE_APP_FLAG, e, line, col, "Expecting a boolean value for attribute `android:value`");
                        }
                    }
                }
            }
        }
        if saw_wear_feature && !saw_standalone {
            let Some(root) = f.root() else { return };
            // `getFirstSubTagByName`: by local name.
            if let Some(application) = f.children(root).find(|&c| local_name(f.name(c)) == b"application") {
                out.fact(MISSING_METADATA, application, f.elem(application).name_start, b"", b"", b"", 0);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(MISSING_METADATA) {
            // `context.getProject().getTargetSdk() >= 23`, then the constraint on the main project.
            let own = if p.module_info(fact.file).is_some() { p.module(fact.file) } else { CLI };
            let main = mains(p, fact.file)[0];
            let at_least = |m: u32| target_of(p, m).is_some_and(|t| t >= 23);
            if at_least(own) && at_least(main) && main_is_app(p, fact.file) {
                out.report(&WEAR_STANDALONE_APP_FLAG, fact, "Missing `<meta-data android:name=\"com.google.android.wearable.standalone\" ../>` element");
            }
        }
    }
}
