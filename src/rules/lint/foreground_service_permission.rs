//! lint's `ForegroundServicePermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ForegroundServicePermissionDetector.kt`.
//! Issues:
//! - ForegroundServicePermission: Missing permissions required by foregroundServiceType (xml-local)
//!
//! The permissions are those of the service's own manifest; the target level (lint's
//! `targetSdkAtLeast(34)`) is the main project's: see `mains` and `target_of`, which the other
//! manifest checks of this batch share.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static FOREGROUND_SERVICE_PERMISSION: RuleMeta = RuleMeta {
    id: "ForegroundServicePermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FOREGROUND_SERVICE_PERMISSION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// What a `foregroundServiceType` needs: all of `all`, and one of `any` unless it is empty.
struct Needs {
    ty: &'static str,
    all: &'static [&'static str],
    any: &'static [&'static str],
}

/// lint's table. `shortService` and `mediaProcessing` are not in it; `phoneCall` and
/// `connectedDevice` have no "any" list because the alternatives can be had at run time.
static TYPES: &[Needs] = &[
    Needs { ty: "dataSync", all: &["android.permission.FOREGROUND_SERVICE_DATA_SYNC"], any: &[] },
    Needs { ty: "mediaPlayback", all: &["android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK"], any: &[] },
    Needs { ty: "phoneCall", all: &["android.permission.FOREGROUND_SERVICE_PHONE_CALL"], any: &[] },
    Needs {
        ty: "location",
        all: &["android.permission.FOREGROUND_SERVICE_LOCATION"],
        any: &["android.permission.ACCESS_COARSE_LOCATION", "android.permission.ACCESS_FINE_LOCATION"],
    },
    Needs { ty: "connectedDevice", all: &["android.permission.FOREGROUND_SERVICE_CONNECTED_DEVICE"], any: &[] },
    Needs { ty: "mediaProjection", all: &["android.permission.FOREGROUND_SERVICE_MEDIA_PROJECTION"], any: &[] },
    Needs { ty: "camera", all: &["android.permission.FOREGROUND_SERVICE_CAMERA"], any: &["android.permission.CAMERA", "android.permission.SYSTEM_CAMERA"] },
    Needs {
        ty: "microphone",
        all: &["android.permission.FOREGROUND_SERVICE_MICROPHONE"],
        any: &[
            "android.permission.CAPTURE_AUDIO_HOTWORD",
            "android.permission.CAPTURE_AUDIO_OUTPUT",
            "android.permission.CAPTURE_MEDIA_OUTPUT",
            "android.permission.CAPTURE_TUNER_AUDIO_INPUT",
            "android.permission.CAPTURE_VOICE_COMMUNICATION_OUTPUT",
            "android.permission.RECORD_AUDIO",
        ],
    },
    Needs {
        ty: "health",
        all: &["android.permission.FOREGROUND_SERVICE_HEALTH"],
        any: &["android.permission.ACTIVITY_RECOGNITION", "android.permission.BODY_SENSORS", "android.permission.HIGH_SAMPLING_RATE_SENSORS"],
    },
    Needs { ty: "remoteMessaging", all: &["android.permission.FOREGROUND_SERVICE_REMOTE_MESSAGING"], any: &[] },
    Needs {
        ty: "systemExempted",
        all: &["android.permission.FOREGROUND_SERVICE_SYSTEM_EXEMPTED"],
        any: &["android.permission.SCHEDULE_EXACT_ALARM", "android.permission.USE_EXACT_ALARM"],
    },
    Needs { ty: "fileManagement", all: &["android.permission.FOREGROUND_SERVICE_FILE_MANAGEMENT"], any: &[] },
    Needs { ty: "specialUse", all: &["android.permission.FOREGROUND_SERVICE_SPECIAL_USE"], any: &[] },
];

/// lint's command-line layout (no Gradle module): one project, whose manifest is the root's
/// `AndroidManifest.xml`. See `mains`.
pub(super) const CLI: u32 = u32::MAX;

/// The projects lint analyses this file as part of, as lint's `mainProject`: Gradle module
/// indices, or `CLI`.
///
/// - lint's command-line layout (no Gradle module): `CLI`.
/// - A file of an application module: that module.
/// - A file of any other module: lint checks it as a dependency of each app it is linted with
///   (`checkDependencies`): the application modules that depend on it directly or through
///   other modules, in module order. A module no app depends on is its own main project.
pub(super) fn mains(p: &Project, file: u32) -> Vec<u32> {
    let Some(info) = p.module_info(file) else { return vec![CLI] };
    let m = p.module(file);
    if info.kind == ModuleKind::Application {
        return vec![m];
    }
    let mut apps = Vec::new();
    for (i, app) in p.module_info.iter().enumerate() {
        if app.kind == ModuleKind::Application && i as u32 != m && depends_on(p, i as u32, m) {
            apps.push(i as u32);
        }
    }
    if apps.is_empty() {
        apps.push(m);
    }
    apps
}

/// Whether module `from` depends on module `to`, directly or through other modules.
pub(super) fn depends_on(p: &Project, from: u32, to: u32) -> bool {
    let mut seen = vec![false; p.module_info.len()];
    let mut stack: Vec<u32> = p.module_info[from as usize].dependencies.clone();
    while let Some(d) = stack.pop() {
        if d == to {
            return true;
        }
        if let Some(dep) = p.module_info.get(d as usize).filter(|_| !std::mem::replace(&mut seen[d as usize], true)) {
            stack.extend_from_slice(&dep.dependencies);
        }
    }
    false
}

/// lint's `mainProject.targetSdk` (`None` for its -1, "unknown"), as constraints such as
/// `targetSdkAtLeast` and `filterIncident` read it. A Gradle module's build `targetSdk`, else its
/// `minSdk` (AGP's default); where the build does not say, or in the command-line layout, the
/// run's level, from the configuration or the root manifest's `<uses-sdk>` (without a
/// `targetSdkVersion` there it is the `minSdkVersion`).
pub(super) fn target_of(p: &Project, main: u32) -> Option<u32> {
    let run = p.target_sdk.or(if p.min_sdk_known { Some(p.min_sdk) } else { None });
    match p.module_info.get(main as usize) {
        Some(info) if main != CLI => info.target_sdk.or(info.min_sdk).or(run),
        _ => run,
    }
}

/// A service with a type whose permissions are missing: `a` is the message. Reported in `finish`,
/// where the main project's target level is known (lint's `targetSdkAtLeast(34)` constraint).
const MISSING: u16 = 1;

/// lint's `subtags(tag)` (`XmlUtils`): the child elements whose DOM local name (the tag after its
/// prefix) is `tag`.
fn subtags<'a>(f: &'a XmlFile, e: u32, tag: &'a [u8]) -> impl Iterator<Item = u32> + 'a {
    f.children(e).filter(move |&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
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

    fn elements(&self) -> &'static [&'static str] {
        &["service"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) != b"service" {
            return;
        }
        // The permissions are the `<uses-permission>` children of the service's grandparent,
        // whatever that element is: a service that is not a child of a child of an element finds
        // none, and so is never reported.
        let Some(manifest) = f.parent(e).and_then(|application| f.parent(application)) else { return };
        let has = |permission: &str| {
            subtags(f, manifest, b"uses-permission")
                .any(|c| f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == permission.as_bytes()))
        };
        // Without the overall permission no foreground service can run at all; lint leaves that
        // to another check and says nothing about the types.
        if !has("android.permission.FOREGROUND_SERVICE") {
            return;
        }
        let Some(types) = f.attr_uri(e, ANDROID_URI, b"foregroundServiceType") else { return };
        let types = f.value(types);
        // Each type of `a|b` is checked on its own, as written: not trimmed, and a type named
        // twice is reported twice.
        for ty in types.split(|&b| b == b'|') {
            let Some(needs) = TYPES.iter().find(|n| n.ty.as_bytes() == ty) else { continue };
            if needs.all.iter().all(|p| has(p)) && (needs.any.is_empty() || needs.any.iter().any(|p| has(p))) {
                continue;
            }
            // The lists are printed as Java prints a `List`.
            let mut message = format!("foregroundServiceType:{} requires permission:[{}]", needs.ty, needs.all.join(", "));
            if !needs.any.is_empty() {
                message.push_str(" AND any permission in list:[");
                message.push_str(&needs.any.join(", "));
                message.push(']');
            }
            out.fact(MISSING, e, f.elem(e).start, message.as_bytes(), b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(MISSING) {
            // lint reports only when the app targets 34 or later. A library linted with more than
            // one app goes by the first.
            if target_of(p, mains(p, fact.file)[0]).is_some_and(|t| t >= 34) {
                out.report(&FOREGROUND_SERVICE_PERMISSION, fact, p.str(fact.a));
            }
        }
    }
}
