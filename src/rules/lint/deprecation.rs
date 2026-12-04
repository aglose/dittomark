//! lint's `DeprecationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DeprecationDetector.kt`.
//! Issues:
//! - Deprecated: Using deprecated resources (kotlin-syntactic)
//!
//! XML (manifest, `layout` and `xml` resource folders):
//! - the elements `AbsoluteLayout` and `uses-permission-sdk-m`, at the tag name;
//! - `android:` attributes: `sharedUserId` without `sharedUserMaxSdkVersion` beside it,
//!   `autoRevokePermissions`, `permission="android.permission.BIND_CHOOSER_TARGET_SERVICE"` on a
//!   `<service>`, `editable`, and `inputMethod`, `autoText`, `capitalize`, `numeric`,
//!   `phoneNumber`, `password` (these only when the minimum SDK is at least 3), at the attribute;
//! - the root of an `xml` resource whose tag starts with `android.preference.`, at its name.
//!
//! Kotlin: `FirebaseJobDispatcher` constructor calls (also as a superclass constructor call),
//! `GcmNetworkManager.getInstance(…)`, at the called name; classes that inherit from
//! `ChooserTargetService` or from either `WatchFaceService`, at their name (through the project's
//! own classes, resolved by name as in `firebase_messaging.rs`; an anonymous object is reported at
//! `object` and named `null` in the message, as lint does).
//!
//! Not decided here (see `known_gaps` in the report): `<meta-data android:name=
//! "com.google.android.actions">`, which lint reports only when the target SDK is at least 21
//! (lintel is not told the target SDK); an `xml` resource root that is a project class inheriting
//! from `android.preference.Preference` (lint looks the class up on the classpath); and library
//! subclasses of the watch face services (`CanvasWatchFaceService`, …), which need the classpath.

use super::firebase_messaging::types;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DEPRECATED: RuleMeta = RuleMeta {
    id: "Deprecated",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEPRECATED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SHARE_API_URL: &str = "https://developer.android.com/training/sharing/receive.html?source=studio#providing-direct-share-targets";
const CHOOSER_TARGET_SERVICE: &[u8] = b"android.service.chooser.ChooserTargetService";
const WATCHFACE_ANDROIDX: &[u8] = b"androidx.wear.watchface.WatchFaceService";
const WATCHFACE_WSL: &[u8] = b"android.support.wearable.watchface.WatchFaceService";

const CLASS: u16 = 0;
const ALIAS: u16 = 1;

pub struct Check {
    min_sdk: u32,
}

impl Default for Check {
    fn default() -> Check {
        Check { min_sdk: 1 }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    // --- XML ----------------------------------------------------------------------------------

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Layout, XmlKind::Xml]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["AbsoluteLayout", "uses-permission-sdk-m"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name_str(e);
        // The missing closing backtick is lint's.
        let msg = if tag == "uses-permission-sdk-m" {
            format!("`{tag}` is deprecated: Use `uses-permission-sdk-23 instead")
        } else {
            format!("`{tag}` is deprecated")
        };
        out.report(&DEPRECATED, e, f.elem(e).name_start, msg);
    }

    fn attributes(&self) -> &'static [&'static str] {
        &[
            "sharedUserId",
            "editable",
            "inputMethod",
            "autoText",
            "capitalize",
            "name",
            "numeric",
            "phoneNumber",
            "password",
            "permission",
            "autoRevokePermissions",
        ]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if !f.is_android(a) {
            return;
        }
        let fix = match f.local(a) {
            b"sharedUserId" => {
                if f.android(e, b"sharedUserMaxSdkVersion").is_none() {
                    out.report_attr(&DEPRECATED, e, a, "Consider removing `sharedUserId` for new users by adding `android:sharedUserMaxSdkVersion=\"32\"` to your manifest. See https://developer.android.com/guide/topics/manifest/manifest-element for details.");
                }
                return;
            }
            b"autoRevokePermissions" => {
                out.report_attr(&DEPRECATED, e, a, "autoRevokePermissions has no effect; this flag was only used in preview versions of Android 11");
                return;
            }
            b"permission" => {
                if f.name(e) == b"service" && f.attr_value(a) == b"android.permission.BIND_CHOOSER_TARGET_SERVICE" {
                    // The missing opening backtick is lint's.
                    out.report_attr(&DEPRECATED, e, a, format!("ChooserTargetService` is deprecated: Please see {SHARE_API_URL}"));
                }
                return;
            }
            // `<meta-data android:name="com.google.android.actions">` is reported only with a
            // target SDK of 21 or more, which lintel is not told: left out.
            b"name" => return,
            b"editable" => {
                if f.name(e) != b"EditText" {
                    "Use an `<EditText>` to make it editable"
                } else if f.attr_value(a) == b"true" {
                    "`<EditText>` is already editable"
                } else {
                    "Use `inputType` instead"
                }
            }
            _ => {
                // `minSdkAtLeast(3)`: inputType came in API 3.
                if self.min_sdk < 3 {
                    return;
                }
                "Use `inputType` instead"
            }
        };
        let name = String::from_utf8_lossy(f.attr_name(a));
        out.report_attr(&DEPRECATED, e, a, format!("`{name}` is deprecated: {fix}"));
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.kind != XmlKind::Xml {
            return;
        }
        let Some(root) = f.root() else { return };
        if f.name(root).starts_with(b"android.preference.") {
            out.report(
                &DEPRECATED,
                root,
                f.elem(root).name_start,
                "The `android.preference` library is deprecated, it is recommended that you migrate to the AndroidX Preference library instead.",
            );
        }
    }

    // --- Kotlin -------------------------------------------------------------------------------

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::SuperTypeCallEntry, K::Class, K::ObjectDeclaration, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Call => call(f, n, out),
            K::SuperTypeCallEntry => {
                // `class X : FirebaseJobDispatcher(…)`: a constructor call too.
                let Some(ut) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return };
                let Some(last) = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last() else { return };
                if f.text(last) != b"FirebaseJobDispatcher" {
                    return;
                }
                let ok = match f.tree.child(ut, K::UserType) {
                    None => names(f, b"FirebaseJobDispatcher", "com.firebase.jobdispatcher.FirebaseJobDispatcher"),
                    Some(q) => f.text(q) == b"com.firebase.jobdispatcher",
                };
                if ok {
                    out.report(&DEPRECATED, n, f.span(last).0, JOB_DISPATCHER);
                }
            }
            _ => types::record(f, n, out, CLASS, ALIAS, |_, _| 0),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let classes = p.own(CLASS);
        if classes.is_empty() {
            return;
        }
        let h = types::Hierarchy::new(p, classes, p.own(ALIAS));
        for c in classes {
            let name = if c.c.len == 0 { "null" } else { p.str(c.c) };
            if p.s(c.a) == CHOOSER_TARGET_SERVICE || h.inherits(c, CHOOSER_TARGET_SERVICE) {
                out.report(&DEPRECATED, c, format!("`{name}` extends the deprecated `ChooserTargetService`: Use the Share API instead"));
            } else if h.inherits(c, WATCHFACE_ANDROIDX) || h.inherits(c, WATCHFACE_WSL) {
                out.report(&DEPRECATED, c, format!("`{name}` extends the deprecated `WatchFaceService`: Use Watch Face Format instead"));
            }
        }
    }
}

const JOB_DISPATCHER: &str = "Job scheduling with `FirebaseJobDispatcher` is deprecated: Use AndroidX `WorkManager` instead";

fn call(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(name) = callee_name(f, n) else { return };
    let Some(callee) = f.tree.first_child(n) else { return };
    let q = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::DotQualified && f.tree.first_child(p) != Some(n));
    match name {
        b"FirebaseJobDispatcher" => {
            let ok = match q {
                None => names(f, name, "com.firebase.jobdispatcher.FirebaseJobDispatcher"),
                Some(q) => f.tree.first_child(q).is_some_and(|r| f.text(r) == b"com.firebase.jobdispatcher"),
            };
            if ok {
                // `getCallLocation(node, includeReceiver = false, includeArguments = false)`.
                out.report(&DEPRECATED, n, f.span(callee).0, JOB_DISPATCHER);
            }
        }
        b"getInstance" => {
            let ok = match q {
                None => names(f, name, "com.google.android.gms.gcm.GcmNetworkManager.getInstance"),
                Some(q) => f.tree.first_child(q).is_some_and(|r| match f.tree.k(r) {
                    K::NameRef => names(f, f.text(r), "com.google.android.gms.gcm.GcmNetworkManager"),
                    _ => f.text(r) == b"com.google.android.gms.gcm.GcmNetworkManager",
                }),
            };
            if ok {
                out.report(
                    &DEPRECATED,
                    n,
                    f.span(callee).0,
                    "Job scheduling with `GcmNetworkManager` is deprecated: Use AndroidX `WorkManager` instead",
                );
            }
        }
        _ => {}
    }
}

/// `refers_to`, except that a class imported under an alias is not also visible under its own
/// name through a `*` import or its package (the compiler hides it).
fn names(f: &KtFile, simple: &[u8], fq: &str) -> bool {
    if !refers_to(f, simple, fq) {
        return false;
    }
    if imported(f, simple).is_some() {
        return true;
    }
    !imports(f).any(|i| !i.star && i.alias.is_some() && i.path == fq.as_bytes())
}
