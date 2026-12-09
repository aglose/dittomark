//! lint's `DeprecationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DeprecationDetector.kt`.
//! Issues:
//! - Deprecated: Using deprecated resources (kotlin-syntactic)
//!
//! XML (manifest, `layout` and `xml` resource folders):
//! - the elements `AbsoluteLayout` and `uses-permission-sdk-m`, at the tag name;
//! - attributes in the Android namespace (whatever prefix binds it): `sharedUserId` without
//!   `sharedUserMaxSdkVersion` beside it, `autoRevokePermissions`,
//!   `permission="android.permission.BIND_CHOOSER_TARGET_SERVICE"` on a `<service>`,
//!   `name="com.google.android.actions"` on a `<meta-data>` (when lint's target SDK, the stated
//!   one else the minimum, is at least 21), `editable`, and `inputMethod`, `autoText`,
//!   `capitalize`, `numeric`, `phoneNumber`, `password` (these only when the minimum SDK is at
//!   least 3), at the attribute; values are compared decoded, as the DOM gives them;
//! - the root of an `xml` resource whose tag starts with `android.preference.`, at its name, or
//!   that names a project class inheriting from `android.preference.Preference` (directly or
//!   through the platform's subclasses of it), checked in `finish`.
//!
//! Kotlin: `FirebaseJobDispatcher` constructor calls (by any name an import gives the class, also
//! as a superclass constructor call and as `super(…)` in a subclass's secondary constructor),
//! `GcmNetworkManager.getInstance(…)` (also imported, aliased), at the called name, once per UAST
//! visit (`uast_visits`); names declared nearer than the imports shadow them; classes that
//! inherit from `ChooserTargetService` or from either `WatchFaceService`, at their name (through
//! the project's own classes, resolved by name as in `firebase_messaging.rs`; an anonymous object
//! is reported at `object` and named `null` in the message, a companion without a name
//! `Companion`, as lint does).
//!
//! Not decided here (missed only): an `xml` resource root that is a Java class or a library class
//! inheriting from `Preference`; library subclasses of the watch face services
//! (`CanvasWatchFaceService`, …), which need the classpath; a call in the right side of an
//! assignment to a Java bean property (UAST visits it twice; the target's type is not known).

use super::bidirectional_text::uast_visits;
use super::firebase_messaging::types;
use super::thread_priority::{ident, is_dotted, names_class, shadowed, user_type_names};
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

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SHARE_API_URL: &str = "https://developer.android.com/training/sharing/receive.html?source=studio#providing-direct-share-targets";
const CHOOSER_TARGET_SERVICE: &[u8] = b"android.service.chooser.ChooserTargetService";
const WATCHFACE_ANDROIDX: &[u8] = b"androidx.wear.watchface.WatchFaceService";
const WATCHFACE_WSL: &[u8] = b"android.support.wearable.watchface.WatchFaceService";

const CLASS: u16 = 0;
const ALIAS: u16 = 1;
/// The root tag of an `xml` resource that may name a project class (`a` = the tag).
const ROOT: u16 = 2;

/// `android.preference.Preference` and its subclasses in the platform (android-35's
/// `android.jar`): a project class inheriting from any of them inherits from `Preference`.
const PREFERENCES: &[&[u8]] = &[
    b"android.preference.Preference",
    b"android.preference.CheckBoxPreference",
    b"android.preference.DialogPreference",
    b"android.preference.EditTextPreference",
    b"android.preference.ListPreference",
    b"android.preference.MultiSelectListPreference",
    b"android.preference.PreferenceCategory",
    b"android.preference.PreferenceGroup",
    b"android.preference.PreferenceScreen",
    b"android.preference.RingtonePreference",
    b"android.preference.SwitchPreference",
    b"android.preference.TwoStatePreference",
];

pub struct Check {
    min_sdk: u32,
    /// lint's `targetSdk`: the stated one, else the minimum SDK (1 when neither is stated).
    target_sdk: u32,
}

impl Default for Check {
    fn default() -> Check {
        Check { min_sdk: 1, target_sdk: 1 }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
        self.target_sdk = cfg.target_sdk().unwrap_or(1);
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
        // `ANDROID_URI != attribute.namespaceURI`: by the namespace, whatever the prefix.
        if f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        let fix = match f.local(a) {
            b"sharedUserId" => {
                if f.attr_uri(e, ANDROID_URI, b"sharedUserMaxSdkVersion").is_none() {
                    out.report_attr(&DEPRECATED, e, a, "Consider removing `sharedUserId` for new users by adding `android:sharedUserMaxSdkVersion=\"32\"` to your manifest. See https://developer.android.com/guide/topics/manifest/manifest-element for details.");
                }
                return;
            }
            b"autoRevokePermissions" => {
                out.report_attr(&DEPRECATED, e, a, "autoRevokePermissions has no effect; this flag was only used in preview versions of Android 11");
                return;
            }
            b"permission" => {
                if f.name(e) == b"service" && &*f.value(a) == b"android.permission.BIND_CHOOSER_TARGET_SERVICE" {
                    // The missing opening backtick is lint's.
                    out.report_attr(&DEPRECATED, e, a, format!("ChooserTargetService` is deprecated: Please see {SHARE_API_URL}"));
                }
                return;
            }
            b"name" => {
                // `targetSdkAtLeast(21)`; in any XML file the detector sees, not only the manifest.
                if f.name(e) == b"meta-data" && &*f.value(a) == b"com.google.android.actions" && self.target_sdk >= 21 {
                    out.report_attr(&DEPRECATED, e, a, "App actions via actions.xml is deprecated; Please migrate to shortcuts.xml. See https://developers.google.com/assistant/app/legacy/migration-guide.");
                }
                return;
            }
            b"editable" => {
                if f.name(e) != b"EditText" {
                    "Use an `<EditText>` to make it editable"
                } else if &*f.value(a) == b"true" {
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
        let tag = f.name(root);
        if tag.starts_with(b"android.preference.") {
            out.report(
                &DEPRECATED,
                root,
                f.elem(root).name_start,
                "The `android.preference` library is deprecated, it is recommended that you migrate to the AndroidX Preference library instead.",
            );
        } else if !tag.starts_with(b"androidx.preference.") {
            // `evaluator.findClass(tagName)`: a class of the project, looked up in `finish`.
            out.fact(ROOT, root, f.elem(root).name_start, tag, b"", b"", 0);
        }
    }

    // --- Kotlin -------------------------------------------------------------------------------

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::SuperTypeCallEntry, K::ConstructorDelegationCall, K::Class, K::ObjectDeclaration, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Call => call(f, n, out),
            K::SuperTypeCallEntry => {
                // `class X : FirebaseJobDispatcher(…)`: a constructor call too.
                let Some(ut) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return };
                let Some(last) = f.tree.child(ut, K::NameRef) else { return };
                if !user_type_names(f, ut, JOB_DISPATCHER_CLASS) {
                    return;
                }
                // A class's superclass call is in each of its constructors (`uast_visits` counts
                // the parameterless twin from the call's arguments); an object literal's call is
                // visited once (measured).
                let in_class = f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).is_some_and(|d| f.tree.k(d) == K::Class);
                let at = f.tree.child(n, K::ValueArgumentList).filter(|_| in_class).unwrap_or(n);
                for _ in 0..uast_visits(f, at) {
                    out.report(&DEPRECATED, n, f.span(last).0, JOB_DISPATCHER);
                }
            }
            K::ConstructorDelegationCall => {
                // `constructor(d: Driver) : super(d)` in a class whose superclass is the dispatcher;
                // reported at `super`.
                if f.tok(f.tok_range(n).start).kind != T::Super {
                    return;
                }
                let class = f.tree.parent_of(n).and_then(|c| f.tree.parent_of(c)).and_then(|b| f.tree.parent_of(b));
                let Some(list) = class.and_then(|c| f.tree.child(c, K::SuperTypeList)) else { return };
                let extends = f.tree.children(list).any(|e| {
                    f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)).is_some_and(|ut| user_type_names(f, ut, JOB_DISPATCHER_CLASS))
                });
                if extends {
                    out.report(&DEPRECATED, n, f.span(n).0, JOB_DISPATCHER);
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
        for root in p.own(ROOT) {
            let tag = p.s(root.a);
            if h.class(tag).is_some_and(|c| h.inherits_any(c, PREFERENCES)) {
                out.report(
                    &DEPRECATED,
                    root,
                    format!("`{}` inherits from `android.preference.Preference` which is now deprecated, it is recommended that you migrate to the AndroidX Preference library.", p.str(root.a)),
                );
            }
        }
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

const JOB_DISPATCHER_CLASS: &str = "com.firebase.jobdispatcher.FirebaseJobDispatcher";
const GCM_NETWORK_MANAGER: &str = "com.google.android.gms.gcm.GcmNetworkManager";

/// A constructor call of `FirebaseJobDispatcher` (by any name an import gives it, or qualified)
/// or a call of `GcmNetworkManager.getInstance` (qualified by the class, or imported, also under
/// an alias), reported at the called name (`getCallLocation(node, false, false)`) as many times
/// as UAST visits the call. Names are read without backticks, as the compiler resolves them.
fn call(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(callee) = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
    let name = ident(f, callee);
    let recv = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::DotQualified && f.tree.first_child(p) != Some(n)).and_then(|q| f.tree.first_child(q));
    let dispatcher = match recv {
        None => refers_to(f, name, JOB_DISPATCHER_CLASS) && !shadowed(f, callee, name),
        Some(r) => name == b"FirebaseJobDispatcher" && is_dotted(f, r, b"com.firebase.jobdispatcher"),
    };
    let msg = if dispatcher {
        JOB_DISPATCHER
    } else {
        let gcm = match recv {
            None => refers_to(f, name, "com.google.android.gms.gcm.GcmNetworkManager.getInstance") && !shadowed(f, callee, name),
            Some(r) => name == b"getInstance" && names_class(f, r, GCM_NETWORK_MANAGER),
        };
        if !gcm {
            return;
        }
        "Job scheduling with `GcmNetworkManager` is deprecated: Use AndroidX `WorkManager` instead"
    };
    for _ in 0..uast_visits(f, n) {
        out.report(&DEPRECATED, n, f.span(callee).0, msg);
    }
}
