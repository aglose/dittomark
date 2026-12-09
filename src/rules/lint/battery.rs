//! lint's `BatteryDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BatteryDetector.kt`.
//! Issues:
//! - BatteryLife: Battery Life Issues (kotlin-syntactic)
//!
//! In the manifest, lint looks at each `<action android:name>` and reports at its value:
//! `android.net.conn.CONNECTIVITY_CHANGE` in a `<receiver>`'s intent filter when the project's
//! `targetSdkVersion` is at least 24; `android.settings.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` when it
//! is at least 23; `android.hardware.action.NEW_PICTURE`, `…NEW_VIDEO` and
//! `com.android.camera.NEW_PICTURE` always. In Kotlin it reports a reference to the field
//! `ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` of `android.provider.Settings` (at its name) when
//! the target is at least 23.
//!
//! What greenlight decides from source:
//! - the field by the receiver `Settings` (the file's imports, or written in full) or by an
//!   import of the field itself (explicit or `Settings.*`); a callable reference
//!   (`Settings::ACTION_…`) is not reported, as in lint;
//! - the target: greenlight's configuration has no `targetSdkVersion` (a known shared gap), so the
//!   findings that depend on it are made only where the source settles it: a project without
//!   Gradle build files, whose manifest gives `targetSdkVersion` or, failing that,
//!   `minSdkVersion` (lint's fallback; 1 when neither is given). In a Gradle build the target
//!   comes from the build model (and, through the incident's `targetSdkAtLeast` constraint, from
//!   the app module that consumes a library), so those findings are not made there.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BATTERY_LIFE: RuleMeta = RuleMeta {
    id: "BatteryLife",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BATTERY_LIFE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const FIELD: &[u8] = b"ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS";
const CONNECTIVITY_MESSAGE: &str = "Declaring a broadcastreceiver for `android.net.conn.CONNECTIVITY_CHANGE` is deprecated for apps targeting N and higher. In general, apps should not rely on this broadcast and instead use `WorkManager`.";
const IGNORE_MESSAGE: &str = "Use of `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` violates the Play Store Content Policy regarding acceptable use cases, as described in https://developer.android.com/training/monitoring-device-state/doze-standby.html";

// Facts.
/// A finding that needs a target of at least `n`: a = its message.
const GATED: u16 = 1;
/// A manifest's `<uses-sdk>`: n = targetSdkVersion + 1 (0 if not given) in bits 0..16,
/// minSdkVersion + 1 in bits 16..32.
const USES_SDK: u16 = 2;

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
        &["action", "uses-sdk"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"uses-sdk" {
            let num = |name: &[u8]| -> u64 {
                f.android_str(e, name).and_then(|v| std::str::from_utf8(v).ok()).and_then(|v| v.trim().parse::<u64>().ok()).map(|v| (v + 1).min(0xffff)).unwrap_or(0)
            };
            let n = num(b"targetSdkVersion") | (num(b"minSdkVersion") << 16);
            out.fact(USES_SDK, e, f.elem(e).start, b"", b"", b"", n);
            return;
        }
        let Some(a) = f.android(e, b"name") else { return };
        let name = f.attr_value(a);
        match name {
            b"android.net.conn.CONNECTIVITY_CHANGE" => {
                let in_receiver = f.parent(e).and_then(|p| f.parent(p)).is_some_and(|g| f.name(g) == b"receiver");
                if in_receiver {
                    out.fact(GATED, e, a.value_start, CONNECTIVITY_MESSAGE.as_bytes(), b"", b"", 24);
                }
            }
            b"android.settings.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS" => {
                out.fact(GATED, e, a.value_start, IGNORE_MESSAGE.as_bytes(), b"", b"", 23);
            }
            b"android.hardware.action.NEW_PICTURE" | b"android.hardware.action.NEW_VIDEO" | b"com.android.camera.NEW_PICTURE" => {
                let msg = format!(
                    "Use of `{}` is deprecated for all apps starting with the N release independent of the target SDK. Apps should not rely on these broadcasts and instead use `WorkManager`",
                    String::from_utf8_lossy(name)
                );
                out.report_value(&BATTERY_LIFE, e, a, msg);
            }
            _ => {}
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.text(n) != FIELD {
            return;
        }
        let parent = f.tree.parent_of(n);
        let is_field = match parent.map(|p| (p, f.tree.k(p))) {
            Some((p, K::DotQualified | K::SafeQualified)) if f.tree.first_child(p) != Some(n) => {
                let recv = f.tree.first_child(p).unwrap();
                match f.tree.k(recv) {
                    K::NameRef => refers_to(f, f.text(recv), "android.provider.Settings"),
                    K::DotQualified => f.text(recv) == b"android.provider.Settings",
                    _ => false,
                }
            }
            Some((_, K::CallableRef | K::ImportDirective | K::PackageDirective)) => false,
            _ => {
                imported(f, FIELD) == Some(b"android.provider.Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS")
                    || (imported(f, FIELD).is_none() && imports(f).any(|i| i.star && i.path == b"android.provider.Settings"))
            }
        };
        if is_field && f.tree.ancestor(n, &[K::ImportList, K::PackageDirective]).is_none() {
            out.fact(GATED, n, f.span(n).0, IGNORE_MESSAGE.as_bytes(), b"", b"", 23);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let gated = p.own(GATED);
        if gated.is_empty() || !p.modules.is_empty() {
            return;
        }
        // Without Gradle, lint's project is the directory with the manifest at its root.
        let Some(sdk) = p.own(USES_SDK).iter().find(|s| p.path(s.file) == "AndroidManifest.xml") else {
            // No <uses-sdk>: the target is 1.
            return;
        };
        let target = match sdk.n & 0xffff {
            0 => (sdk.n >> 16) & 0xffff,
            t => t,
        }
        .saturating_sub(1);
        if target == 0 && sdk.n & 0xffff == 0 && (sdk.n >> 16) == 0 {
            return;
        }
        for g in gated {
            if target >= g.n {
                out.report(&BATTERY_LIFE, g, p.str(g.a).to_string());
            }
        }
    }
}
