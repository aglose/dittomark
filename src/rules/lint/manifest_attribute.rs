//! lint's `ManifestAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestAttributeDetector.kt`.
//! Issues: InvalidManifestAttribute.
//!
//! An `<activity-alias>` takes only a few of the attributes an `<activity>` does; the platform
//! ignores the others without a word. The detector reports those, from a fixed list.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_MANIFEST_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidManifestAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_MANIFEST_ATTRIBUTE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Attributes of `<activity>` that mean nothing on an `<activity-alias>` (the detector's own
/// list, from the platform's `attrs_manifest.xml` and `ParsedActivityUtils`).
fn invalid_on_alias(local: &[u8]) -> bool {
    matches!(
        local,
        b"allowEmbedded"
            | b"allowTaskReparenting"
            | b"alwaysFocusable"
            | b"alwaysRetainTaskState"
            | b"autoRemoveFromRecents"
            | b"canDisplayOnRemoteDevices"
            | b"clearTaskOnLaunch"
            | b"colorMode"
            | b"configChanges"
            | b"directBootAware"
            | b"documentLaunchMode"
            | b"enableOnBackInvokedCallback"
            | b"enableVrMode"
            | b"excludeFromRecents"
            | b"finishOnCloseSystemDialogs"
            | b"finishOnTaskLaunch"
            | b"forceQueryable"
            | b"hardwareAccelerated"
            | b"immersive"
            | b"inheritShowWhenLocked"
            | b"launchMode"
            | b"lockTaskMode"
            | b"maxAspectRatio"
            | b"maxRecents"
            | b"minAspectRatio"
            | b"multiprocess"
            | b"noHistory"
            | b"persistableMode"
            | b"playHomeTransitionSound"
            | b"preferMinimalPostProcessing"
            | b"process"
            | b"recreateOnConfigChanges"
            | b"relinquishTaskIdentity"
            | b"requireContentUriPermissionFromCaller"
            | b"requiredDisplayCategory"
            | b"resizeableActivity"
            | b"resumeWhilePausing"
            | b"rotationAnimation"
            | b"screenOrientation"
            | b"showForAllUsers"
            | b"showOnLockScreen"
            | b"showWhenLocked"
            | b"singleUser"
            | b"splitName"
            | b"stateNotNeeded"
            | b"supportsPictureInPicture"
            | b"systemUserOnly"
            | b"taskAffinity"
            | b"theme"
            | b"turnScreenOn"
            | b"uiOptions"
            | b"visibleToInstantApps"
            | b"windowSoftInputMode"
    )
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

    // lint finds an element's detectors by its local name (`<x:activity-alias>` too), so the
    // manifest is walked here rather than asked for by tag name.
    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        for e in f.elems() {
            let tag = f.name(e);
            let local = tag.iter().position(|&b| b == b':').map_or(tag, |i| &tag[i + 1..]);
            if local == b"activity-alias" {
                alias(f, e, out);
            }
        }
    }
}

fn alias(f: &XmlFile, e: u32, out: &mut Sink) {
    // `getAttributeNS(ANDROID_URI, "name")`: an alias without a name is not looked at.
    let Some(name) = f.attr_uri(e, ANDROID_URI, b"name").map(|a| f.value(a)).filter(|n| !n.is_empty()) else { return };
    for a in f.attrs(e) {
        // In the Android namespace, whatever its prefix; an attribute without one has none.
        if f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            continue;
        }
        let local = f.local(a);
        if invalid_on_alias(local) {
            out.report_attr(
                &INVALID_MANIFEST_ATTRIBUTE,
                e,
                a,
                format!(
                    "Attribute `{}` on `<activity-alias>` `{}` is invalid, and will be silently ignored. This attribute is always ignored on `<activity-alias>`.",
                    String::from_utf8_lossy(local),
                    String::from_utf8_lossy(&name)
                ),
            );
        }
    }
}
