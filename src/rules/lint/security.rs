//! lint's `SecurityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SecurityDetector.java`.
//! Issues:
//! - ExportedContentProvider: Content provider does not require permission (xml-local)
//! - ExportedReceiver: Receiver does not require permission (xml-local)
//! - ExportedService: Exported service does not require permission (xml-local)
//! - GrantAllUris: Content provider shares everything (xml-local)
//! - SetWorldReadable: File.setReadable() used to make file world-readable (not ported)
//! - SetWorldWritable: File.setWritable() used to make file world-writable (not ported)
//! - WorldReadableFiles: openFileOutput() with MODE_WORLD_READABLE (kotlin-syntactic)
//! - WorldWriteableFiles: openFileOutput() with MODE_WORLD_WRITEABLE (kotlin-syntactic)
//!
//! The manifest issues. A service or receiver that says `android:exported="true"` and has no
//! permission is reported where it stands. One that is exported only by having an
//! `<intent-filter>` is reported by lint only if the main project's `targetSdkVersion` is below
//! 31 (`targetSdkLessThan(31)`): such a finding is noted as a fact and `finish` decides with
//! `main_target_sdk` (below), which says how the level is found.
//!
//! The two `MODE_WORLD_…` issues are about the name alone, wherever it is referred to: lint
//! visits every simple name reference (`USimpleNameReferenceExpression`) and compares its
//! identifier. Which `NameRef` nodes are such references was measured with lint: a name
//! expression, the name in a `$name` template, the receiver of `Name::member` and of
//! `Name::class`; not the name of a call (`MODE_WORLD_READABLE()`), of a type, of a named
//! argument or the member of a callable reference (imports, packages and labels have no
//! `NameRef`). Known gap: where a *class* has one of the two names, lint also reports calls of
//! its constructor (`MODE_WORLD_READABLE()`, `: MODE_WORLD_READABLE()`), which it tells from
//! other calls by resolving them; lintel reports no call. Java sources are not read.

use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static EXPORTED_CONTENT_PROVIDER: RuleMeta = RuleMeta {
    id: "ExportedContentProvider",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPORTED_RECEIVER: RuleMeta = RuleMeta {
    id: "ExportedReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPORTED_SERVICE: RuleMeta = RuleMeta {
    id: "ExportedService",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRANT_ALL_URIS: RuleMeta = RuleMeta {
    id: "GrantAllUris",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WORLD_READABLE_FILES: RuleMeta = RuleMeta {
    id: "WorldReadableFiles",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WORLD_WRITEABLE_FILES: RuleMeta = RuleMeta {
    id: "WorldWriteableFiles",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXPORTED_CONTENT_PROVIDER, &EXPORTED_RECEIVER, &EXPORTED_SERVICE, &GRANT_ALL_URIS, &WORLD_READABLE_FILES, &WORLD_WRITEABLE_FILES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("SetWorldReadable", "needs the type of the receiver of `setReadable(true, false)`: lint reports only members of java.io.File and its subclasses"),
    ("SetWorldWritable", "needs the type of the receiver of `setWritable(true, false)`: lint reports only members of java.io.File and its subclasses"),
];

/// A service (`n` = 0) or receiver (`n` = 1) exported only by its `<intent-filter>`, at its
/// name.
const IMPLICITLY_EXPORTED: u16 = 1;

const SERVICE_MESSAGE: &str = "Exported service does not require permission";
const RECEIVER_MESSAGE: &str = "Exported receiver does not require permission";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    // --- Kotlin: MODE_WORLD_READABLE, MODE_WORLD_WRITEABLE ---------------------------------

    fn kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Called for every name in every file: the length rules out nearly all of them.
        let (start, end) = f.span(n);
        if !(19..=22).contains(&(end - start)) {
            return;
        }
        let mut name = &f.src[start as usize..end as usize];
        if name[0] == b'`' {
            // The identifier is compared without its backticks, and reported with them.
            name = &name[1..name.len() - 1];
        }
        let (issue, message) = match name {
            b"MODE_WORLD_WRITEABLE" => (&WORLD_WRITEABLE_FILES, "Using `MODE_WORLD_WRITEABLE` when creating files can be risky, review carefully"),
            b"MODE_WORLD_READABLE" => (&WORLD_READABLE_FILES, "Using `MODE_WORLD_READABLE` when creating files can be risky, review carefully"),
            _ => return,
        };
        if let Some(parent) = f.tree.parent_of(n) {
            let skip = match f.tree.k(parent) {
                // A type's name is not an expression; nor is a named argument's name.
                K::UserType | K::ValueArgumentName => true,
                // A call's name is its method identifier, not a reference of its own.
                K::Call => f.tree.first_child(parent) == Some(n),
                // `receiver::member`: the member is not a simple reference, the receiver is.
                K::CallableRef => f.tree.last_child(parent) == Some(n),
                _ => false,
            };
            if skip {
                return;
            }
        }
        out.report(issue, n, start, message);
    }

    // --- the manifest -----------------------------------------------------------------------

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["service", "receiver", "provider", "grant-uri-permission"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        match f.name(e) {
            b"service" => {
                let Some(explicit) = exported_without_permission(f, e) else { return };
                if is_wearable_listener_service(f, e) {
                    return;
                }
                let at = f.elem(e).name_start;
                if explicit {
                    out.report(&EXPORTED_SERVICE, e, at, SERVICE_MESSAGE);
                } else {
                    out.fact(IMPLICITLY_EXPORTED, e, at, b"", b"", b"", 0);
                }
            }
            b"receiver" => {
                let Some(explicit) = exported_without_permission(f, e) else { return };
                if is_standard_receiver(f, e) {
                    return;
                }
                let at = f.elem(e).name_start;
                if explicit {
                    out.report(&EXPORTED_RECEIVER, e, at, RECEIVER_MESSAGE);
                } else {
                    out.fact(IMPLICITLY_EXPORTED, e, at, b"", b"", b"", 1);
                }
            }
            b"provider" => provider(f, e, out),
            _ => {
                // <grant-uri-permission>, wherever it is.
                for local in [&b"path"[..], b"pathPrefix", b"pathPattern"] {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, local) {
                        if *f.value(a) == *b"/" {
                            out.report_attr(&GRANT_ALL_URIS, e, a, "Content provider shares everything; this is potentially dangerous");
                        }
                    }
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(IMPLICITLY_EXPORTED) {
            // Implicitly exported: only an issue if targetSdkVersion < 31.
            if !main_target_sdk(p, fact.file).is_some_and(|target| target < 31) {
                continue;
            }
            if fact.n == 1 {
                out.report(&EXPORTED_RECEIVER, fact, RECEIVER_MESSAGE);
            } else {
                out.report(&EXPORTED_SERVICE, fact, SERVICE_MESSAGE);
            }
        }
    }
}

/// `element.getAttributeNS(ANDROID_URI, local)`: the decoded value, empty when absent.
fn android_value<'a>(f: &XmlFile<'a>, e: u32, local: &[u8]) -> Cow<'a, [u8]> {
    f.attr_uri(e, ANDROID_URI, local).map_or(Cow::Borrowed(&b""[..]), |a| f.value(a))
}

/// For a service or receiver: `None` if it is not exported or is protected by a permission;
/// otherwise whether it is exported explicitly (`android:exported="true"`) rather than by
/// having an `<intent-filter>`.
fn exported_without_permission(f: &XmlFile, e: u32) -> Option<bool> {
    // `getExplicitExported`: an empty value is no value; `Boolean.parseBoolean` of the rest.
    let exported = android_value(f, e, b"exported");
    let explicit = if !exported.is_empty() {
        if !exported.eq_ignore_ascii_case(b"true") {
            return None;
        }
        true
    } else {
        // `isImplicitlyExportedPreS`.
        if !f.children(e).any(|c| f.name(c) == b"intent-filter") {
            return None;
        }
        false
    };
    // `isUnprotectedByPermission`: `TODO` is what the quick fix leaves and counts as none; with
    // no permission of its own the element has the `<application>`'s. An element that is not
    // directly in `<application>` (one in `<queries>`, say) counts as protected.
    let permission = android_value(f, e, b"permission");
    let unprotected = if *permission == *b"TODO" {
        true
    } else if permission.is_empty() {
        match f.parent(e) {
            Some(app) if f.name(app) == b"application" => android_value(f, app, b"permission").is_empty(),
            _ => false,
        }
    } else {
        false
    };
    unprotected.then_some(explicit)
}

/// The `<action>`s of an element's `<intent-filter>`s.
fn actions<'f, 'a>(f: &'f XmlFile<'a>, e: u32) -> impl Iterator<Item = u32> + 'f {
    f.children(e).filter(move |&c| f.name(c) == b"intent-filter").flat_map(move |filter| f.children(filter)).filter(move |&c| f.name(c) == b"action")
}

/// A `WearableListenerService` checks its caller itself, so needs no permission.
fn is_wearable_listener_service(f: &XmlFile, e: u32) -> bool {
    actions(f, e).any(|action| {
        matches!(
            &*android_value(f, action, b"name"),
            b"com.google.android.gms.wearable.BIND_LISTENER"
                | b"com.google.android.gms.wearable.DATA_CHANGED"
                | b"com.google.android.gms.wearable.MESSAGE_RECEIVED"
                | b"com.google.android.gms.wearable.CAPABILITY_CHANGED"
                | b"com.google.android.gms.wearable.CHANNEL_EVENT"
        )
    })
}

/// A receiver of a standard Android action. Quirk: only the first `<action>` the receiver
/// declares is looked at (lint returns from inside its loop).
fn is_standard_receiver(f: &XmlFile, e: u32) -> bool {
    if *android_value(f, e, b"name") == *b"com.google.android.gms.tagmanager.InstallReferrerReceiver" {
        return true;
    }
    actions(f, e).next().is_some_and(|action| android_value(f, action, b"name").starts_with(b"android."))
}

/// `checkProvider`.
fn provider(f: &XmlFile, e: u32, out: &mut Sink) {
    // Content providers are exported by default.
    let exported = android_value(f, e, b"exported");
    if !exported.is_empty() && !exported.eq_ignore_ascii_case(b"true") {
        return;
    }
    // Any use of a permission will do; unlike services, `TODO` and the application's
    // permission are not looked at.
    if [&b"readPermission"[..], b"writePermission", b"permission"].iter().any(|local| !android_value(f, e, local).is_empty()) {
        return;
    }
    // `<provider>` in `<queries>` and other places that are not the application.
    if !f.parent(e).is_some_and(|parent| f.name(parent) == b"application") {
        return;
    }
    // `SliceDetector.isSliceProvider`.
    let is_slice_provider = f
        .children(e)
        .filter(|&c| f.name(c) == b"intent-filter")
        .any(|filter| f.children(filter).any(|c| f.name(c) == b"category" && *android_value(f, c, b"name") == *b"android.app.slice.category.SLICE"));
    if is_slice_provider {
        return;
    }
    // A provider that is there to remove one a library merges in.
    if f.tools_attr(e, b"node").is_some_and(|a| *f.value(a) == *b"remove") {
        return;
    }
    if f.children(e).any(|c| f.name(c) == b"path-permission") {
        return;
    }
    out.report(&EXPORTED_CONTENT_PROVIDER, e, f.elem(e).name_start, "Exported content providers can provide access to potentially sensitive data");
}

// --- the target SDK, for this check and `package_visibility` -------------------------------------

/// lint's `context.mainProject.targetSdk` for a finding in `file` (-1 where lint does not know
/// it), or `None` where lintel cannot tell what lint would.
///
/// - lint's command-line layout (no Gradle module): the configured target (`--target-sdk`, else
///   the root manifest's `<uses-sdk>`), else the configured minimum, else -1, as lint's
///   `Project.getTargetSdk` falls back from `targetSdkVersion` to `minSdkVersion`.
/// - a Gradle build: the main project is the application module that depends on the file's
///   module (lint checks a library as part of the app), else the module itself; its build
///   script's `targetSdk`, else its `minSdk` (the Android Gradle plugin's default), else the
///   configured `--target-sdk`. A module whose levels come from a convention plugin is `None`.
pub(super) fn main_target_sdk(p: &Project, file: u32) -> Option<i64> {
    let module = p.module(file);
    if p.module_info.get(module as usize).is_none() {
        let level = p.target_sdk.or(p.min_sdk_known.then_some(p.min_sdk));
        return Some(level.map_or(-1, i64::from));
    }
    let main = main_project(p, module);
    let info = &p.module_info[main as usize];
    info.target_sdk.or(info.min_sdk).or(p.target_sdk).map(i64::from)
}

/// The application module whose build includes `module` (itself, or the one application module
/// that depends on it, directly or not); else `module`.
fn main_project(p: &Project, module: u32) -> u32 {
    if p.module_info[module as usize].kind == ModuleKind::Application {
        return module;
    }
    let mut found = None;
    for (app, info) in p.module_info.iter().enumerate() {
        if info.kind != ModuleKind::Application || !depends_on(p, app as u32, module) {
            continue;
        }
        if found.is_some() {
            return module;
        }
        found = Some(app as u32);
    }
    found.unwrap_or(module)
}

/// Whether module `from` depends on module `to`, directly or through others.
fn depends_on(p: &Project, from: u32, to: u32) -> bool {
    let mut seen = vec![false; p.module_info.len()];
    let mut stack = vec![from];
    while let Some(m) = stack.pop() {
        for &d in &p.module_info[m as usize].dependencies {
            if d == to {
                return true;
            }
            if !std::mem::replace(&mut seen[d as usize], true) {
                stack.push(d);
            }
        }
    }
    false
}
