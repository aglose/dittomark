//! lint's `LeanbackWifiUsageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LeanbackWifiUsageDetector.kt`.
//! Issues:
//! - LeanbackUsesWifi: Using android.hardware.wifi on TV (xml-local)
//!
//! `checkMergedProject`: in the main project's merged manifest, with a `<uses-feature
//! android:name="android.software.leanback">` among the root's children, the last
//! `android.hardware.wifi` feature is reported unless its `android:required` is exactly `false`;
//! without one, the last Wi-Fi state permission is.
//!
//! The merged manifest is what lint's manifest merger makes, and a finding's place is where the
//! merger's records say the merged element came from. Outside Gradle (lint's command line) the
//! merged manifest is the root manifest's, and greenlight models the merger as measured with lint 9.6:
//! when the merge succeeds its records send an element to the *first* element with its key (an
//! identical duplicate is reported at the first); when it fails (two elements with one key that
//! differ, anywhere in the manifest) lint finds the source element by its place among its
//! siblings, which is the element itself. A manifest whose merge greenlight cannot tell (`tools:`
//! merge instructions, keyed elements without a key or with children duplicated) is reported only
//! where the answer does not depend on it. In a Gradle build the merged manifest takes in the
//! manifests of every module an application depends on; greenlight reports only when one manifest
//! holds all the elements that matter, none duplicated.

use super::foreground_service_permission::depends_on;
use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static LEANBACK_USES_WIFI: RuleMeta = RuleMeta {
    id: "LeanbackUsesWifi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LEANBACK_USES_WIFI];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Root children that matter, at the place lint would report them; `n` the bits below, and the
/// element's place among the root's children above `SEQ_SHIFT`.
const LEANBACK: u16 = 1;
const WIFI_FEATURE: u16 = 2;
const WIFI_PERMISSION: u16 = 3;

/// The feature's `android:required` is not exactly `false`.
const REQUIRED: u64 = 1;
/// An earlier sibling has the same key (tag and `android:name`).
const DUPLICATE: u64 = 2;
/// The element has a `tools:` merge instruction: the merged manifest may not have it as written.
const MERGE_RULE: u64 = 4;
/// Duplicated, and greenlight cannot tell whether lint's merge of this manifest succeeds, which
/// decides where the finding goes.
const UNSURE_PLACE: u64 = 8;
const SEQ_SHIFT: u32 = 8;

#[derive(Default)]
pub struct Check;

fn is_wifi_state_permission(name: &[u8]) -> bool {
    matches!(name, b"android.permission.ACCESS_WIFI_STATE" | b"android.permission.CHANGE_WIFI_STATE" | b"android.permission.CHANGE_WIFI_MULTICAST_STATE")
}

/// `getAttributeNS(ANDROID_URI, local)`: the value, or "" when there is none.
fn android_value<'a>(f: &XmlFile<'a>, e: u32, local: &[u8]) -> Cow<'a, [u8]> {
    f.attr_uri(e, ANDROID_URI, local).map_or(Cow::Borrowed(&b""[..]), |a| f.value(a))
}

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
        let mut merge: Option<Option<bool>> = None;
        for (seq, e) in f.children(root).enumerate() {
            let tag = f.name(e);
            let is_feature = tag == b"uses-feature";
            if !is_feature && tag != b"uses-permission" {
                continue;
            }
            let name = android_value(f, e, b"name");
            let fact = match &*name {
                b"android.software.leanback" if is_feature => LEANBACK,
                b"android.hardware.wifi" if is_feature => WIFI_FEATURE,
                n if !is_feature && is_wifi_state_permission(n) => WIFI_PERMISSION,
                _ => continue,
            };
            let mut bits = (seq as u64) << SEQ_SHIFT;
            if is_feature && &*android_value(f, e, b"required") != b"false" {
                bits |= REQUIRED;
            }
            if f.attrs(e).iter().any(|a| f.attr_ns_uri(e, a) == Some(TOOLS_URI) && !matches!(f.local(a), b"ignore" | b"targetApi")) {
                bits |= MERGE_RULE;
            }
            let first = f.children(root).take_while(|&s| s != e).find(|&s| f.name(s) == tag && android_value(f, s, b"name") == name);
            let mut at = e;
            if let Some(first) = first {
                bits |= DUPLICATE;
                match *merge.get_or_insert_with(|| merge_succeeds(f, root)) {
                    Some(true) => at = first,
                    Some(false) => {}
                    None => bits |= UNSURE_PLACE,
                }
            }
            // `getLocation(element)` outside an XmlContext: the element's range if it fits on
            // one line, else its name.
            out.fact(fact, at, f.element_location(at), b"", b"", b"", bits);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let (leanback, features, permissions) = (p.own(LEANBACK), p.own(WIFI_FEATURE), p.own(WIFI_PERMISSION));
        if leanback.is_empty() {
            return;
        }
        // lint's command line: the project's manifest is the root one.
        let cli = |fact: &&Fact| p.module_info(fact.file).is_none() && p.path(fact.file) == "AndroidManifest.xml";
        decide(out, leanback.iter().filter(cli), features.iter().filter(cli), permissions.iter().filter(cli));
        // Gradle: each main project, with the modules an application merges.
        for (m, info) in p.module_info.iter().enumerate() {
            let m = m as u32;
            let main = match info.kind {
                ModuleKind::Application => true,
                // A library linted by itself: its own manifests only.
                ModuleKind::Library => !p.module_info.iter().enumerate().any(|(a, i)| i.kind == ModuleKind::Application && depends_on(p, a as u32, m)),
                ModuleKind::Unknown => false,
            };
            if !main {
                continue;
            }
            let app = info.kind == ModuleKind::Application;
            let member = |fact: &&Fact| {
                let n = p.module(fact.file);
                n != u32::MAX && !p.in_test_sources(fact.file) && (n == m || (app && depends_on(p, m, n)))
            };
            let all: Vec<&Fact> = leanback.iter().chain(features).chain(permissions).filter(member).collect();
            let Some(one) = all.first() else { continue };
            // One manifest only, nothing duplicated: the merged manifest has these as written.
            if all.iter().any(|f| f.file != one.file || f.n & DUPLICATE != 0) {
                continue;
            }
            decide(out, leanback.iter().filter(member), features.iter().filter(member), permissions.iter().filter(member));
        }
    }
}

/// `checkMergedProject` on one merged manifest's facts.
fn decide<'f>(out: &mut ProjectSink, mut leanback: impl Iterator<Item = &'f Fact>, features: impl Iterator<Item = &'f Fact>, permissions: impl Iterator<Item = &'f Fact>) {
    let Some(first_leanback) = leanback.next() else { return };
    let features: Vec<&Fact> = features.collect();
    let permissions: Vec<&Fact> = permissions.collect();
    let rules = |v: &[&Fact]| v.iter().any(|f| f.n & MERGE_RULE != 0);
    if first_leanback.n & MERGE_RULE != 0 || leanback.any(|l| l.n & MERGE_RULE != 0) || rules(&features) || rules(&permissions) {
        // `tools:node` and friends change what the merged manifest holds.
        return;
    }
    let last = |v: &[&'f Fact]| v.iter().copied().max_by_key(|f| (f.file, f.n >> SEQ_SHIFT));
    if let Some(feature) = last(&features) {
        if feature.n & REQUIRED != 0 && feature.n & UNSURE_PLACE == 0 {
            out.report(&LEANBACK_USES_WIFI, feature, "Requiring `android.hardware.wifi` limits app availability on TVs that support only Ethernet");
        }
    } else if let Some(permission) = last(&permissions) {
        if permission.n & UNSURE_PLACE == 0 {
            out.report(&LEANBACK_USES_WIFI, permission, "Requiring Wifi permissions limits app availability on TVs that support only Ethernet");
        }
    }
}

/// Whether lint's own merge of a manifest (outside Gradle) succeeds, keeping the records that
/// send a merged element to its source: `Some(false)` when two sibling elements with one key
/// differ (a merge error), `None` where greenlight cannot tell (`tools:` merge instructions, a keyed
/// element without its key, duplicates with children, more than one `<application>` or
/// `<uses-sdk>`).
pub(super) fn merge_succeeds(f: &XmlFile, root: u32) -> Option<bool> {
    let mut unsure = false;
    let (mut applications, mut uses_sdks) = (0, 0);
    let mut failed = false;
    for e in f.elems() {
        if f.attrs(e).iter().any(|a| f.attr_ns_uri(e, a) == Some(TOOLS_URI) && !matches!(f.local(a), b"ignore" | b"targetApi")) {
            unsure = true;
        }
        if e == root {
            continue;
        }
        let tag = f.name(e);
        let key: &[&[u8]] = match tag {
            b"application" => {
                applications += 1;
                continue;
            }
            b"uses-sdk" => {
                uses_sdks += 1;
                continue;
            }
            b"uses-feature" => &[b"name", b"glEsVersion"],
            b"activity" | b"activity-alias" | b"service" | b"receiver" | b"provider" | b"uses-permission" | b"uses-permission-sdk-23" | b"permission"
            | b"permission-group" | b"permission-tree" | b"meta-data" | b"uses-library" | b"property" => &[b"name"],
            _ => continue,
        };
        let key_of = |el: u32| key.iter().find_map(|k| f.attr_uri(el, ANDROID_URI, k).map(|a| f.value(a)).filter(|v| !v.is_empty()));
        let Some(k) = key_of(e) else {
            unsure = true;
            continue;
        };
        let Some(parent) = f.parent(e) else { continue };
        for s in f.children(parent).take_while(|&s| s != e) {
            if f.name(s) != tag || key_of(s).as_deref() != Some(k.as_ref()) {
                continue;
            }
            if f.elem(s).has_child_elems || f.elem(e).has_child_elems {
                unsure = true;
            } else if !same_attributes(f, s, e) {
                failed = true;
            }
        }
    }
    if unsure || applications > 1 || uses_sdks > 1 {
        None
    } else {
        Some(!failed)
    }
}

/// The same attributes with the same values, in any order.
fn same_attributes(f: &XmlFile, a: u32, b: u32) -> bool {
    let (x, y) = (f.attrs(a), f.attrs(b));
    x.len() == y.len() && x.iter().all(|p| y.iter().any(|q| f.attr_name(q) == f.attr_name(p) && f.value(q) == f.value(p)))
}
