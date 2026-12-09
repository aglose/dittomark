//! lint's `ChromeOsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChromeOsDetector.java`.
//! Issues:
//! - NonResizeableActivity: Activity is set to be non-resizeable (xml-local)
//! - PermissionImpliesUnsupportedChromeOsHardware: Permission Implies Unsupported Chrome OS Hardware (xml-local)
//! - LockedOrientationActivity: Incompatible screenOrientation value (xml-local)
//! - UnsupportedChromeOsHardware: Unsupported Chrome OS Hardware Feature (xml-local, off by default)
//!
//! lint collects names while it visits a manifest's `<uses-feature>`, `<uses-permission>` and
//! `<activity>` elements (anywhere in the document), then, after the file, reports the elements
//! *by those names*: features and permissions among the root's children, activities among the
//! last `<application>`'s. So an element that did not qualify is reported too when one that did
//! has its name. Every finding carries lint's `notLibraryProject()` constraint, which asks about
//! the main project (the app the manifest is linted with), so the findings are noted as facts
//! and reported in `finish`.

use super::foreground_service_permission::{mains, CLI};
use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static NON_RESIZEABLE_ACTIVITY: RuleMeta = RuleMeta {
    id: "NonResizeableActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PERMISSION_IMPLIES_UNSUPPORTED_CHROME_OS_HARDWARE: RuleMeta = RuleMeta {
    id: "PermissionImpliesUnsupportedChromeOsHardware",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCKED_ORIENTATION_ACTIVITY: RuleMeta = RuleMeta {
    id: "LockedOrientationActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_CHROME_OS_HARDWARE: RuleMeta = RuleMeta {
    id: "UnsupportedChromeOsHardware",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NON_RESIZEABLE_ACTIVITY, &PERMISSION_IMPLIES_UNSUPPORTED_CHROME_OS_HARDWARE, &LOCKED_ORIENTATION_ACTIVITY, &UNSUPPORTED_CHROME_OS_HARDWARE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A finding waiting for the main project's kind: `a` the hardware feature a permission implies.
const UNSUPPORTED: u16 = 1;
const PERMISSION: u16 = 2;
const NON_RESIZEABLE: u16 = 3;
const LOCKED: u16 = 4;

const CAMERA: &[u8] = b"android.hardware.camera";
const CAMERA_ANY: &[u8] = b"android.hardware.camera.any";

/// Features a `<uses-feature>` name may start with to be unsupported on Chrome OS.
const UNSUPPORTED_HARDWARE_FEATURES: &[&[u8]] = &[
    CAMERA,
    b"android.hardware.camera.autofocus",
    b"android.hardware.camera.capability.manual_post_processing",
    b"android.hardware.camera.capability.manual_sensor",
    b"android.hardware.camera.capability.raw",
    b"android.hardware.camera.flash",
    b"android.hardware.camera.level.full",
    b"android.hardware.consumerir",
    b"android.hardware.location.gps",
    b"android.hardware.nfc",
    b"android.hardware.nfc.hce",
    b"android.hardware.sensor.barometer",
    b"android.hardware.telephony",
    b"android.hardware.telephony.cdma",
    b"android.hardware.telephony.gsm",
    b"android.hardware.touchscreen",
    b"android.hardware.type.automotive",
    b"android.hardware.type.television",
    b"android.hardware.usb.accessory",
    b"android.hardware.usb.host",
    b"android.hardware.sensor.accelerometer",
    b"android.hardware.sensor.compass",
    b"android.hardware.sensor.gyroscope",
    b"android.hardware.sensor.light",
    b"android.hardware.sensor.proximity",
    b"android.hardware.sensor.stepcounter",
    b"android.hardware.sensor.stepdetector",
    b"android.software.app_widgets",
    b"android.software.device_admin",
    b"android.software.home_screen",
    b"android.software.input_methods",
    b"android.software.leanback",
    b"android.software.live_wallpaper",
    b"android.software.live_tv",
    b"android.software.managed_users",
    b"android.software.midi",
    b"android.software.sip",
    b"android.software.sip.voip",
];

/// `getImpliedUnsupportedHardware`.
fn implied_hardware(permission: &[u8]) -> Option<&'static [u8]> {
    match permission {
        b"android.permission.CAMERA" => Some(CAMERA),
        b"android.permission.CALL_PHONE"
        | b"android.permission.CALL_PRIVILEGED"
        | b"android.permission.MODIFY_PHONE_STATE"
        | b"android.permission.PROCESS_OUTGOING_CALLS"
        | b"android.permission.READ_SMS"
        | b"android.permission.RECEIVE_SMS"
        | b"android.permission.RECEIVE_MMS"
        | b"android.permission.WRITE_SMS"
        | b"android.permission.WRITE_APN_SETTINGS"
        | b"android.permission.SEND_SMS"
        | b"android.permission.RECEIVE_WAP_PUSH" => Some(b"android.hardware.telephony"),
        _ => None,
    }
}

/// `Boolean.parseBoolean`.
fn parse_boolean(v: &[u8]) -> bool {
    v.eq_ignore_ascii_case(b"true")
}

/// lint's `NotLibraryProject` constraint: the main project the file is linted with is not a
/// library. A module whose kind greenlight cannot tell (a convention plugin) is not reported.
pub(super) fn main_is_app(p: &Project, file: u32) -> bool {
    match mains(p, file)[0] {
        CLI => !p.android_library,
        m => p.module_info[m as usize].kind == ModuleKind::Application,
    }
}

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
        let android = |e: u32, name: &[u8]| f.attr_uri(e, ANDROID_URI, name);
        // `getAttributeNS`: the value, or "" when absent.
        let android_value = |e: u32, name: &[u8]| android(e, name).map_or(Cow::Borrowed(&b""[..]), |a| f.value(a));

        // visitElement, in document order. lint dispatches by local name, and the detector then
        // compares the tag name: only unprefixed elements count.
        let mut all_features: Vec<Cow<[u8]>> = Vec::new();
        let mut required_features: Vec<Cow<[u8]>> = Vec::new();
        let mut permissions: Vec<Cow<[u8]>> = Vec::new();
        let mut non_resizeable: Vec<Cow<[u8]>> = Vec::new();
        let mut locked: Vec<Cow<[u8]>> = Vec::new();
        for e in f.elems() {
            match f.name(e) {
                b"uses-feature" => {
                    let Some(name) = android(e, b"name") else { continue };
                    let feature = f.value(name);
                    if UNSUPPORTED_HARDWARE_FEATURES.iter().any(|p| feature.starts_with(p)) {
                        if android(e, b"required").is_none_or(|r| parse_boolean(&f.value(r))) {
                            required_features.push(feature.clone());
                        }
                        all_features.push(feature);
                    }
                }
                b"uses-permission" => {
                    let name = android_value(e, b"name");
                    if implied_hardware(&name).is_some() {
                        permissions.push(name);
                    }
                }
                b"activity" => {
                    if android(e, b"resizeableActivity").is_some_and(|a| !parse_boolean(&f.value(a))) {
                        non_resizeable.push(android_value(e, b"name"));
                    }
                    const UNSUPPORTED_ORIENTATIONS: &[&[u8]] = &[b"portrait", b"reversePortrait", b"sensorPortrait", b"userPortrait"];
                    if android(e, b"screenOrientation").is_some_and(|a| UNSUPPORTED_ORIENTATIONS.contains(&&*f.value(a))) {
                        locked.push(android_value(e, b"name"));
                    }
                }
                _ => {}
            }
        }

        // afterCheckFile.
        if !required_features.is_empty() {
            for e in f.children(root).filter(|&c| f.name(c) == b"uses-feature") {
                if required_features.contains(&android_value(e, b"name")) {
                    let at = android(e, b"required").map_or(f.elem(e).name_start, |a| a.name_start);
                    out.fact(UNSUPPORTED, e, at, b"", b"", b"", 0);
                }
            }
        }
        if !permissions.is_empty() {
            // Permissions whose implied feature is not declared at all.
            let filtered: Vec<&[u8]> =
                permissions.iter().map(|p| &**p).filter(|p| implied_hardware(p).is_some_and(|h| !all_features.iter().any(|f| &**f == h))).collect();
            for e in f.children(root).filter(|&c| f.name(c) == b"uses-permission") {
                let name = android_value(e, b"name");
                if !filtered.contains(&&*name) {
                    continue;
                }
                let Some(hardware) = implied_hardware(&name) else { continue };
                if hardware == CAMERA && all_features.iter().any(|f| &**f == CAMERA_ANY || &**f == CAMERA) {
                    continue;
                }
                out.fact(PERMISSION, e, f.elem(e).name_start, hardware, b"", b"", 0);
            }
        }
        if non_resizeable.is_empty() && locked.is_empty() {
            return;
        }
        // `findActivityElements`: the activities of the root's last `<application>`.
        let Some(application) = f.children(root).filter(|&c| f.name(c) == b"application").last() else { return };
        for e in f.children(application).filter(|&c| f.name(c) == b"activity") {
            let name = android_value(e, b"name");
            for (names, tag, attr) in [(&non_resizeable, NON_RESIZEABLE, &b"resizeableActivity"[..]), (&locked, LOCKED, b"screenOrientation")] {
                if names.contains(&name) {
                    let at = android(e, attr).map_or(f.elem(e).name_start, |a| a.name_start);
                    out.fact(tag, e, at, b"", b"", b"", 0);
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(UNSUPPORTED) {
            if main_is_app(p, fact.file) {
                out.report(
                    &UNSUPPORTED_CHROME_OS_HARDWARE,
                    fact,
                    "Expecting `android:required=\"false\"` for this hardware feature that may not be supported by all Chrome OS devices",
                );
            }
        }
        for fact in p.own(PERMISSION) {
            if main_is_app(p, fact.file) {
                out.report(
                    &PERMISSION_IMPLIES_UNSUPPORTED_CHROME_OS_HARDWARE,
                    fact,
                    format!("Permission exists without corresponding hardware `<uses-feature android:name=\"{}\" android:required=\"false\" />` tag", p.str(fact.a)),
                );
            }
        }
        for fact in p.own(NON_RESIZEABLE) {
            if main_is_app(p, fact.file) {
                out.report(
                    &NON_RESIZEABLE_ACTIVITY,
                    fact,
                    "Expecting `android:resizeableActivity=\"true\"` for this activity so the user can take advantage of the multi-window environment on all devices. NOTE: beginning with Android 12, all apps run in multi-window mode on large screen devices.",
                );
            }
        }
        for fact in p.own(LOCKED) {
            if main_is_app(p, fact.file) {
                out.report(
                    &LOCKED_ORIENTATION_ACTIVITY,
                    fact,
                    "Expecting `android:screenOrientation=\"unspecified\"` or `\"fullSensor\"` for this activity so the user can use the application in any orientation and provide a great experience on Chrome OS devices",
                );
            }
        }
    }
}
