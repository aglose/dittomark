//! lint's `AndroidAutoDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AndroidAutoDetector.java`.
//! Issues:
//! - InvalidUsesTagAttribute: Invalid name attribute for uses element (xml-local)
//! - MissingIntentFilterForMediaSearch: Missing MEDIA_PLAY_FROM_SEARCH intent-filter (xml-cross)
//! - MissingMediaBrowserServiceIntentFilter: Missing MediaBrowserService intent-filter (xml-cross)
//! - MissingOnPlayFromSearch: Missing onPlayFromSearch (Kotlin; in `UNPORTED`)
//!
//! InvalidUsesTagAttribute: each `<uses>` child of an `<automotiveApp>` (in a manifest or a
//! `res/xml` file) whose unprefixed `name` is not `media`, `notification`, `sms` or `template`.
//!
//! The other two follow the detector's state as it walks a project's files: its manifests first,
//! then the `res/xml*` folders in lint's order. The first `<meta-data>` named
//! `com.google.android.gms.car.application` with an `@xml/` resource turns the check on and names
//! the descriptor file (by file name: any `xml*` folder's file of that name matches). An
//! `<automotiveApp>` in that file with a `<uses name="media">` makes it a media app, for the rest of
//! the walk. At each `<automotiveApp>` met after that (the same place is reported once per such
//! element), an application project whose files so far had a `<service>` with an action
//! `android.media.browse.MediaBrowserService`, and an `<intent-filter>` with an action
//! `android.media.action.MEDIA_PLAY_FROM_SEARCH`, is fine; else each missing one is reported at the
//! last `<application>` element met. The elements are looked for in `res/xml` files too, as lint
//! does. lint's state is per lint run: one Gradle module, or lint's command-line project.
//!
//! Known gap: a Gradle module whose kind dittomark cannot tell (convention plugins) is taken to be a
//! library: nothing is reported there.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_USES_TAG_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidUsesTagAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH: RuleMeta = RuleMeta {
    id: "MissingIntentFilterForMediaSearch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER: RuleMeta = RuleMeta {
    id: "MissingMediaBrowserServiceIntentFilter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_USES_TAG_ATTRIBUTE, &MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH, &MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "MissingOnPlayFromSearch",
    "needs resolved supertypes (classes extending android.media.session.MediaSession.Callback or MediaSessionCompat.Callback, directly or through library classes) and resolved parameter types (String, android.os.Bundle) of onPlayFromSearch overrides",
)];

/// An element the detector's state follows, in `n`: `META` (`a` the descriptor's file name),
/// `AUTO_APP` (`a` the file's name; `MEDIA` if it has a `<uses name="media">`), `APPLICATION`,
/// `SERVICE` (with the browser action), `SEARCH` (an `<intent-filter>` with the search action).
const EVENT: u16 = 1;
const META: u64 = 1;
const AUTO_APP: u64 = 2;
const APPLICATION: u64 = 3;
const SERVICE: u64 = 4;
const SEARCH: u64 = 5;
const MEDIA: u64 = 8;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Xml]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["automotiveApp", "meta-data", "service", "intent-filter", "application"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let at = f.elem(e).start;
        let android_name = |c: u32| f.attr_uri(c, ANDROID_URI, b"name").map(|a| f.value(a)).unwrap_or_default();
        let has_action = |filter: u32, action: &[u8]| f.children(filter).any(|c| f.name(c) == b"action" && &*android_name(c) == action);
        match f.name(e) {
            b"automotiveApp" => {
                let mut media = false;
                for child in f.children(e).filter(|&c| f.name(c) == b"uses") {
                    // `getAttribute("name")`: the attribute written `name`, no prefix.
                    let Some(a) = f.attr(child, b"name") else { continue };
                    match &*f.value(a) {
                        b"media" => media = true,
                        b"template" | b"notification" | b"sms" => {}
                        _ => out.report_attr(
                            &INVALID_USES_TAG_ATTRIBUTE,
                            child,
                            a,
                            "Expecting one of `media`, `notification`, `sms`, or `template` for the name attribute in uses tag",
                        ),
                    }
                }
                let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
                out.fact(EVENT, e, at, file_name.as_bytes(), b"", b"", AUTO_APP | if media { MEDIA } else { 0 });
            }
            b"meta-data" => {
                if &*android_name(e) == b"com.google.android.gms.car.application" {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, b"resource") {
                        let v = f.value(a);
                        if let Some(name) = v.strip_prefix(b"@xml/") {
                            let mut file = name.to_vec();
                            file.extend_from_slice(b".xml");
                            out.fact(EVENT, e, at, &file, b"", b"", META);
                        }
                    }
                }
            }
            b"service" => {
                if f.children(e).any(|c| f.name(c) == b"intent-filter" && has_action(c, b"android.media.browse.MediaBrowserService")) {
                    out.fact(EVENT, e, at, b"", b"", b"", SERVICE);
                }
            }
            b"intent-filter" => {
                if has_action(e, b"android.media.action.MEDIA_PLAY_FROM_SEARCH") {
                    out.fact(EVENT, e, at, b"", b"", b"", SEARCH);
                }
            }
            _ => out.fact(EVENT, e, at, b"", b"", b"", APPLICATION),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let events = p.own(EVENT);
        if !events.iter().any(|f| f.n & MEDIA != 0) {
            return;
        }
        // One lint run per module (lint's command line: the whole project): its manifests,
        // then its resource files in lint's order; within a file, document order.
        let mut ordered: Vec<&Fact> = events.iter().filter(|f| !p.in_test_sources(f.file)).collect();
        let is_manifest = |f: &Fact| p.path(f.file).ends_with("AndroidManifest.xml");
        ordered.sort_by_key(|f| (p.module(f.file), !is_manifest(f), p.lint_rank(f.file), f.off));
        for run in ordered.chunk_by(|a, b| p.module(a.file) == p.module(b.file)) {
            let module = p.module(run[0].file);
            let library = if module == u32::MAX {
                p.android_library
            } else {
                p.module_info.get(module as usize).is_none_or(|i| i.kind != ModuleKind::Application)
            };
            let mut descriptor: Option<&[u8]> = None;
            let (mut media, mut browser, mut search) = (false, false, false);
            let mut application: Option<&Fact> = None;
            for &f in run {
                match f.n & 7 {
                    META if descriptor.is_none() => descriptor = Some(p.s(f.a)),
                    AUTO_APP => {
                        media |= f.n & MEDIA != 0 && descriptor == Some(p.s(f.a));
                        if media && !library && descriptor.is_some() {
                            if let Some(app) = application {
                                if !browser {
                                    out.report(
                                        &MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER,
                                        app,
                                        "Missing `intent-filter` for action `android.media.browse.MediaBrowserService` that is required for android auto support",
                                    );
                                }
                                if !search {
                                    out.report(&MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH, app, "Missing `intent-filter` for action `android.media.action.MEDIA_PLAY_FROM_SEARCH`.");
                                }
                            }
                        }
                    }
                    APPLICATION if !library => application = Some(f),
                    SERVICE => browser = true,
                    SEARCH => search = true,
                    _ => {}
                }
            }
        }
    }
}
