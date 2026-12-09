//! lint's `AndroidTvDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AndroidTvDetector.java`.
//! Issues:
//! - ImpliedTouchscreenHardware: Touchscreen not optional (xml-local)
//! - MissingTvBanner: TV Missing Banner (xml-local)
//! - MissingLeanbackLauncher: Missing Leanback Launcher Intent Filter (xml-local)
//! - MissingLeanbackSupport: Missing Leanback Support (xml-local)
//! - PermissionImpliesUnsupportedHardware: Permission Implies Unsupported Hardware (xml-local)
//! - UnsupportedTvHardware: Unsupported TV Hardware Feature (xml-local)
//!
//! Each manifest on its own: lint gathers what the file's `<application>`, `<activity>`,
//! `<activity-alias>`, `<uses-feature>` and `<uses-permission>` elements say (anywhere in the file),
//! and after the file, if it is a TV app, reports what is missing. A TV app is one with the
//! `android.software.leanback` feature, an activity with a `LEANBACK_LAUNCHER` category, or (Gradle
//! only) `androidx.leanback:leanback` on the compile classpath.
//!
//! Known gap: the last of these needs the resolved dependencies (direct or transitive): in a
//! Gradle module whose manifest alone does not make it a TV app, greenlight reports nothing where lint
//! may. On lint's command line there is no such dependency, and greenlight is exact.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static IMPLIED_TOUCHSCREEN_HARDWARE: RuleMeta = RuleMeta {
    id: "ImpliedTouchscreenHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_TV_BANNER: RuleMeta = RuleMeta {
    id: "MissingTvBanner",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_LEANBACK_LAUNCHER: RuleMeta = RuleMeta {
    id: "MissingLeanbackLauncher",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_LEANBACK_SUPPORT: RuleMeta = RuleMeta {
    id: "MissingLeanbackSupport",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PERMISSION_IMPLIES_UNSUPPORTED_HARDWARE: RuleMeta = RuleMeta {
    id: "PermissionImpliesUnsupportedHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_TV_HARDWARE: RuleMeta = RuleMeta {
    id: "UnsupportedTvHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&IMPLIED_TOUCHSCREEN_HARDWARE, &MISSING_TV_BANNER, &MISSING_LEANBACK_LAUNCHER, &MISSING_LEANBACK_SUPPORT, &PERMISSION_IMPLIES_UNSUPPORTED_HARDWARE, &UNSUPPORTED_TV_HARDWARE];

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

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        let mut launcher = false;
        let mut leanback = false;
        let mut app_banner = false;
        let mut activities_without_banner = 0;
        let mut permissions = false;
        // Features named in the file (`mAllUnsupportedTvUsesFeatures`) and those required
        // (`mUnsupportedTvUsesFeatures`): few, so lists.
        let mut all: Vec<std::borrow::Cow<[u8]>> = Vec::new();
        let mut required: Vec<std::borrow::Cow<[u8]>> = Vec::new();
        let android = |e: u32, local: &[u8]| f.attr_uri(e, ANDROID_URI, local);
        let name_of = |e: u32| android(e, b"name").map(|a| f.value(a)).unwrap_or_default();
        for e in f.elems() {
            match f.name(e) {
                b"application" => app_banner = android(e, b"banner").is_some(),
                b"uses-feature" => {
                    if let Some(a) = android(e, b"name") {
                        let name = f.value(a);
                        if is_unsupported_hardware_feature(&name) {
                            let req = android(e, b"required").is_none_or(|r| f.value(r).eq_ignore_ascii_case(b"true"));
                            if req && !required.contains(&name) {
                                required.push(name.clone());
                            }
                            if !all.contains(&name) {
                                all.push(name);
                            }
                        }
                    }
                    if &*name_of(e) == b"android.software.leanback" {
                        leanback = true;
                    }
                }
                b"activity" | b"activity-alias" if has_leanback_intent_filter(f, e) => {
                    launcher = true;
                    if android(e, b"banner").is_none() {
                        activities_without_banner += 1;
                    }
                }
                b"uses-permission" => permissions |= implied_hardware(&name_of(e)).is_some(),
                _ => {}
            }
        }
        if !(leanback || launcher) {
            return;
        }
        let at_name = |e: u32| f.elem(e).name_start;
        if !launcher {
            out.report(&MISSING_LEANBACK_LAUNCHER, root, at_name(root), "Expecting an activity to have `android.intent.category.LEANBACK_LAUNCHER` intent filter");
        }
        if !leanback {
            out.report(&MISSING_LEANBACK_SUPPORT, root, at_name(root), "Expecting `<uses-feature android:name=\"android.software.leanback\" android:required=\"false\" />` tag");
        }
        if !app_banner && activities_without_banner > 0 {
            if let Some(app) = f.children(root).find(|&c| f.name(c) == b"application") {
                out.report(&MISSING_TV_BANNER, app, at_name(app), "Expecting `android:banner` with the `<application>` tag or each Leanback launcher activity");
            }
        }
        if !required.is_empty() {
            for c in f.children(root) {
                if f.name(c) != b"uses-feature" || !required.contains(&name_of(c)) {
                    continue;
                }
                let msg = "Expecting `android:required=\"false\"` for this hardware feature that may not be supported by all Android TVs";
                match android(c, b"required") {
                    Some(a) => out.report_attr(&UNSUPPORTED_TV_HARDWARE, c, a, msg),
                    None => out.report(&UNSUPPORTED_TV_HARDWARE, c, at_name(c), msg),
                }
            }
        }
        if !all.iter().any(|n| &**n == b"android.hardware.touchscreen") {
            out.report(&IMPLIED_TOUCHSCREEN_HARDWARE, root, at_name(root), "Hardware feature `android.hardware.touchscreen` not explicitly marked as optional ");
        }
        if permissions {
            // The root's `<uses-permission>` children whose permission implies hardware the file
            // does not name in a `<uses-feature>`.
            for c in f.children(root) {
                if f.name(c) != b"uses-permission" {
                    continue;
                }
                let name = name_of(c);
                let Some(hardware) = implied_hardware(&name) else { continue };
                if all.iter().any(|n| &**n == hardware.as_bytes()) {
                    continue;
                }
                out.report(
                    &PERMISSION_IMPLIES_UNSUPPORTED_HARDWARE,
                    c,
                    at_name(c),
                    format!("Permission exists without corresponding hardware `<uses-feature android:name=\"{hardware}\" required=\"false\">` tag"),
                );
            }
        }
    }
}

const UNSUPPORTED_HARDWARE_FEATURES: [&[u8]; 9] = [
    b"android.hardware.touchscreen",
    b"android.hardware.faketouch",
    b"android.hardware.telephony",
    b"android.hardware.camera",
    b"android.hardware.bluetooth",
    b"android.hardware.nfc",
    b"android.hardware.location.gps",
    b"android.hardware.microphone",
    b"android.hardware.sensors",
];

fn is_unsupported_hardware_feature(name: &[u8]) -> bool {
    UNSUPPORTED_HARDWARE_FEATURES.iter().any(|p| name.starts_with(p))
}

fn implied_hardware(permission: &[u8]) -> Option<&'static str> {
    Some(match permission {
        b"android.permission.BLUETOOTH" | b"android.permission.BLUETOOTH_ADMIN" => "android.hardware.bluetooth",
        b"android.permission.CAMERA" => "android.hardware.camera",
        b"android.permission.RECORD_AUDIO" => "android.hardware.microphone",
        b"android.permission.ACCESS_FINE_LOCATION" => "android.hardware.location.gps",
        b"android.permission.CALL_PHONE"
        | b"android.permission.CALL_PRIVILEGED"
        | b"android.permission.PROCESS_OUTGOING_CALLS"
        | b"android.permission.READ_SMS"
        | b"android.permission.RECEIVE_SMS"
        | b"android.permission.RECEIVE_MMS"
        | b"android.permission.RECEIVE_WAP_PUSH"
        | b"android.permission.SEND_SMS"
        | b"android.permission.WRITE_APN_SETTINGS"
        | b"android.permission.WRITE_SMS" => "android.hardware.telephony",
        _ => return None,
    })
}

/// An `<intent-filter>` child with a `<category android:name="…LEANBACK_LAUNCHER">` child.
fn has_leanback_intent_filter(f: &XmlFile, activity: u32) -> bool {
    f.children(activity).filter(|&c| f.name(c) == b"intent-filter").any(|filter| {
        f.children(filter).any(|c| {
            f.name(c) == b"category" && f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| &*f.value(a) == b"android.intent.category.LEANBACK_LAUNCHER")
        })
    })
}
