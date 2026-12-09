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
//! Known gap: a Gradle module whose kind greenlight cannot tell (convention plugins) is taken to be a
//! library: nothing is reported there.

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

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

pub static MISSING_ON_PLAY_FROM_SEARCH: RuleMeta = RuleMeta {
    id: "MissingOnPlayFromSearch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &INVALID_USES_TAG_ATTRIBUTE,
    &MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH,
    &MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER,
    &MISSING_ON_PLAY_FROM_SEARCH,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An element the detector's state follows, in `n`: `META` (`a` the descriptor's file name),
/// `AUTO_APP` (`a` the file's name; `MEDIA` if it has a `<uses name="media">`), `APPLICATION`,
/// `SERVICE` (with the browser action), `SEARCH` (an `<intent-filter>` with the search action).
const EVENT: u16 = 1;
/// Non-abstract `MediaSession.Callback` / `MediaSessionCompat.Callback` subclass without `onPlayFromSearch(String, Bundle)`.
const MISSING_CALLBACK: u16 = 2;
const META: u64 = 1;
const AUTO_APP: u64 = 2;
const APPLICATION: u64 = 3;
const SERVICE: u64 = 4;
const SEARCH: u64 = 5;
const MEDIA: u64 = 8;

const CALLBACK_SUPERS: &[&str] = &[
    "android.media.session.MediaSession.Callback",
    "android.support.v4.media.session.MediaSessionCompat.Callback",
];
const MSG_MISSING_PLAY_FROM_SEARCH: &str = "This class does not override `onPlayFromSearch` from `MediaSession.Callback` The method should be overridden and implemented to support Voice search on Android Auto.";

#[derive(Default)]
pub struct Check;

fn has_on_play_from_search(cx: &mut Typed, cls: u32) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    for node in tree.descendants(cls) {
        if tree.k(node) != K::Fun {
            continue;
        }
        let Some(name_node) = tree.child(node, K::Name) else { continue };
        if f.text_str(name_node).trim_matches('`') != "onPlayFromSearch" {
            continue;
        }
        let Some(plist) = tree.child(node, K::ValueParameterList) else { continue };
        let params: Vec<u32> = tree.children(plist).filter(|&c| tree.k(c) == K::ValueParameter).collect();
        if params.len() != 2 {
            continue;
        }
        let Some(t0) = tree.child(params[0], K::TypeReference) else { return None };
        let Some(t1) = tree.child(params[1], K::TypeReference) else { return None };
        let ty0 = cx.sem.type_of_ref(t0);
        let ty1 = cx.sem.type_of_ref(t1);
        let fq0 = ty::fq_of(&ty0)?;
        let fq1 = ty::fq_of(&ty1)?;
        if matches!(fq0, "kotlin.String" | "java.lang.String") && fq1 == "android.os.Bundle" {
            return Some(true);
        }
    }
    Some(false)
}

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

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Typed, cls: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        if f.has_modifier(cls, Soft::Abstract) {
            return;
        }
        let Some(name_node) = tree.child(cls, K::Name) else { return };
        let Some(fq) = cx.sem.fs.decls.iter().find(|d| d.node == cls).map(|d| d.fq.to_string()) else {
            return;
        };
        let extends_cb = cx
            .sem
            .lin(&fq)
            .items
            .iter()
            .any(|t| ty::fq_of(t).is_some_and(|s| CALLBACK_SUPERS.contains(&s)));
        if !extends_cb {
            return;
        }
        if has_on_play_from_search(cx, cls) == Some(false) {
            out.fact(MISSING_CALLBACK, cls, f.span(name_node).0, b"", b"", b"", 0);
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
        let gradle = !p.modules.is_empty();
        // One lint run per module (lint's command line: the whole project): its manifests,
        // then its resource files in lint's order; within a file, document order.
        let mut ordered: Vec<&Fact> = events.iter().filter(|f| !gradle || !p.in_test_sources(f.file)).collect();
        let is_manifest = |f: &Fact| p.path(f.file).ends_with("AndroidManifest.xml");
        ordered.sort_by_key(|f| (p.module(f.file), !is_manifest(f), p.lint_rank(f.file), f.off));
        let callbacks = p.own(MISSING_CALLBACK);
        let check_cb = out.is_enabled(&MISSING_ON_PLAY_FROM_SEARCH);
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
            if check_cb && media {
                for cb in callbacks {
                    if p.module(cb.file) == module && (!gradle || !p.in_test_sources(cb.file)) {
                        out.report(&MISSING_ON_PLAY_FROM_SEARCH, cb, MSG_MISSING_PLAY_FROM_SEARCH);
                    }
                }
            }
        }
    }
}
