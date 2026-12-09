//! lint's `SelectedPhotoAccessDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SelectedPhotoAccessDetector.kt`.
//! Issues:
//! - SelectedPhotoAccess: Behavior change when requesting photo library access (xml-local)
//!
//! `checkMergedProject`: in an application whose target level is 33 or more, each
//! `<uses-permission>` child of the merged manifest's root that asks for `READ_MEDIA_IMAGES` or
//! `READ_MEDIA_VIDEO` is reported, unless one asks for `READ_MEDIA_VISUAL_USER_SELECTED`.
//!
//! Where lint puts the finding depends on the merged manifest (`context.getLocation(attribute,
//! VALUE)` on a merged node):
//!
//! - lint's command-line layout: lint merges the one manifest itself. When the merger keeps its
//!   records, a node maps back through them to the first element with its key (the permission's
//!   name), and the finding is at that element's name value (as `getValueLocation`: the name's
//!   line, the value's column); a `tools:node="remove"` in the one manifest removes nothing
//!   (measured). When the records are lost (the merge fails, or the manifest has an
//!   `<intent-filter>`, a `tools:node="removeAll"`, two elements with one key that differ, …),
//!   lint finds the source element by `matchXmlElement`'s ordinal among same-named siblings and
//!   reports at its `<`. Which of the two happens is `merge_state` (as `manifest.rs` measured it);
//!   a manifest with constructs whose effect was not measured, or with a `tools:node` on a child
//!   of the root (which could change the ordinals), is not decided.
//! - a Gradle build: the build's merged manifest is the app's manifests, its modules' and its
//!   libraries'. greenlight takes the project's own (`merged_groups`) and reports at the attribute's
//!   value where the merger's choice cannot matter: a permission declared once, without `tools:`
//!   attributes. Not seen: libraries' (AARs') manifests; a module whose kind is unknown (a
//!   convention plugin) is not decided (lint skips libraries).

use crate::rules::prelude::*;

use super::fine_location::merged_groups;
use super::foreground_service_permission::{target_of, CLI};

pub const IMPLEMENTED: bool = true;

pub static SELECTED_PHOTO_ACCESS: RuleMeta = RuleMeta {
    id: "SelectedPhotoAccess",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SELECTED_PHOTO_ACCESS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `<uses-permission>` child of the root, noted at its `<`. `a`: the permission's name. `b`:
/// `K_*` flags. `n`: the line and column (`line << 32 | col`) of the name value of the first
/// `<uses-permission>` with this name in the file.
const PERMISSION: u16 = 1;

/// The permission is `READ_MEDIA_VISUAL_USER_SELECTED` (else an image or video one).
const K_VISUAL: u8 = 1;
/// The element has `tools:` attributes (instructions to the manifest merger).
const K_EDITED: u8 = 2;
/// lint's own merge keeps its records.
const K_KEPT: u8 = 4;
/// lint's own merge loses its records.
const K_LOST: u8 = 8;

/// Android 13.
const TIRAMISU: u32 = 33;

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
        let mut state: Option<u8> = None;
        for e in f.children(root) {
            // `node.tagName`: the whole name.
            if f.name(e) != b"uses-permission" {
                continue;
            }
            let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { continue };
            let name = f.value(a);
            let mut k = match name.as_ref() {
                b"android.permission.READ_MEDIA_IMAGES" | b"android.permission.READ_MEDIA_VIDEO" => 0,
                b"android.permission.READ_MEDIA_VISUAL_USER_SELECTED" => K_VISUAL,
                _ => continue,
            };
            if f.attrs(e).iter().any(|a| f.attr_ns_uri(e, a) == Some(TOOLS_URI)) {
                k |= K_EDITED;
            }
            k |= *state.get_or_insert_with(|| match merge_state(f, root) {
                Some(true) => K_KEPT,
                Some(false) => K_LOST,
                None => 0,
            });
            // The merger's records point to the first element with this key.
            let first = f
                .children(root)
                .filter(|&c| f.name(c) == b"uses-permission")
                .find_map(|c| f.attr_uri(c, ANDROID_URI, b"name").filter(|n| f.value(n) == name))
                .unwrap_or(a);
            let (line, col) = f.value_line_col(first);
            out.fact(PERMISSION, e, f.elem(e).start, &name, &[k], b"", (line as u64) << 32 | col as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(PERMISSION);
        if facts.is_empty() {
            return;
        }
        let message = "Your app is currently not handling Selected Photos Access introduced in Android 14+";
        let mut reported: Vec<&Fact> = Vec::new();
        for (main, group) in merged_groups(p, facts) {
            let library = if main == CLI { p.android_library } else { p.module_info[main as usize].kind != ModuleKind::Application };
            if library || target_of(p, main).is_none_or(|t| t < TIRAMISU) {
                continue;
            }
            let flags = |f: &Fact| p.s(f.b)[0];
            if group.iter().any(|f| flags(f) & K_VISUAL != 0) {
                continue;
            }
            for fact in &group {
                let k = flags(fact);
                if reported.iter().any(|r| std::ptr::eq(*r, *fact)) || out.suppressed_at(&SELECTED_PHOTO_ACCESS, fact) {
                    continue;
                }
                let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                if main == CLI {
                    if k & K_KEPT != 0 {
                        out.report_at(&SELECTED_PHOTO_ACCESS, fact.file, line, col, message);
                    } else if k & K_LOST != 0 {
                        out.report_at(&SELECTED_PHOTO_ACCESS, fact.file, fact.line, fact.col, message);
                    } else {
                        continue;
                    }
                } else {
                    let once = group.iter().filter(|g| p.s(g.a) == p.s(fact.a)).count() == 1;
                    if !once || k & K_EDITED != 0 {
                        continue;
                    }
                    out.report_at(&SELECTED_PHOTO_ACCESS, fact.file, line, col, message);
                }
                reported.push(fact);
            }
        }
    }
}

/// Whether lint's own manifest merge (outside Gradle) keeps the records that map merged nodes to
/// the source: `Some(true)` when it does, `Some(false)` when it loses them, `None` when the
/// manifest has something whose effect was not measured, or (where the records are lost) a
/// `tools:node` on a child of the root, which could move the ordinals `matchXmlElement` goes by.
///
/// `manifest.rs`'s `merge_state` (measured with lint 9.6 there), which is private to that check.
fn merge_state(f: &XmlFile, root: u32) -> Option<bool> {
    let android = |e: u32, local: &[u8]| f.attr_uri(e, ANDROID_URI, local);
    let mut unknown = false;
    let mut lost = false;
    let mut root_node = false;
    let (mut applications, mut uses_sdks) = (0, 0);
    'elems: for e in f.elems() {
        let tag = f.name(e);
        for a in f.attrs(e) {
            if f.attr_ns_uri(e, a) != Some(TOOLS_URI) {
                continue;
            }
            let value = f.value(a);
            match f.local(a) {
                b"ignore" | b"targetApi" => {}
                b"node" => {
                    if f.parent(e) == Some(root) {
                        root_node = true;
                    }
                    match value.as_ref() {
                        b"merge" | b"replace" | b"remove" => {}
                        _ => lost = true,
                    }
                }
                b"selector" => lost = true,
                b"replace" | b"remove" => {
                    let want = f.local(a) == b"replace";
                    for name in value.split(|&b| b == b',') {
                        if f.attr(e, java_trim(name)).is_some() != want {
                            lost = true;
                        }
                    }
                }
                _ => unknown = true,
            }
        }
        if e == root {
            continue;
        }
        let key: &[&[u8]] = match tag {
            b"intent-filter" => {
                lost = true;
                &[]
            }
            b"application" => {
                applications += 1;
                &[]
            }
            b"uses-sdk" => {
                uses_sdks += 1;
                &[]
            }
            b"supports-screens" | b"profileable" | b"queries" => &[],
            b"provider" => {
                if android(e, b"name").is_none() {
                    unknown = true;
                }
                &[]
            }
            b"uses-feature" => &[b"name", b"glEsVersion"],
            b"activity" | b"activity-alias" | b"service" | b"receiver" | b"uses-permission" | b"uses-permission-sdk-23" | b"permission" | b"permission-group"
            | b"permission-tree" | b"meta-data" | b"uses-library" | b"package" | b"property" => &[b"name"],
            b"manifest" | b"action" | b"category" | b"data" | b"intent" | b"compatible-screens" | b"screen" | b"grant-uri-permission" | b"path-permission" | b"instrumentation"
            | b"key-sets" | b"module" | b"original-package" | b"restrict-update" | b"protected-broadcast" | b"nav-graph" | b"processes" | b"sdk-library"
            | b"supports-gl-texture" | b"uses-configuration" | b"purpose" | b"general-purpose" | b"specific-purpose" | b"uses-sdk-library" | b"attribution"
            | b"allow-component-access" => {
                unknown = true;
                &[]
            }
            t if t.contains(&b':') => {
                unknown = true;
                &[]
            }
            _ => &[],
        };
        if key.is_empty() {
            continue;
        }
        let key_of = |el: u32| key.iter().find_map(|k| android(el, k).map(|a| f.value(a)).filter(|v| !v.is_empty()));
        let Some(k) = key_of(e) else {
            lost = true;
            continue 'elems;
        };
        let Some(parent) = f.parent(e) else { continue };
        for s in f.children(parent).take_while(|&s| s != e) {
            if f.name(s) != tag || key_of(s).as_deref() != Some(k.as_ref()) {
                continue;
            }
            if f.elem(s).has_child_elems || f.elem(e).has_child_elems {
                unknown = true;
            } else if !same_attributes(f, s, e) {
                lost = true;
            }
        }
    }
    if lost {
        // A construct that loses the records decides, whatever else the manifest has.
        return (!root_node).then_some(false);
    }
    if unknown || applications > 1 || uses_sdks > 1 {
        None
    } else {
        Some(true)
    }
}

/// The same attributes with the same values, in any order.
fn same_attributes(f: &XmlFile, a: u32, b: u32) -> bool {
    let (x, y) = (f.attrs(a), f.attrs(b));
    x.len() == y.len() && x.iter().all(|p| y.iter().any(|q| f.attr_name(q) == f.attr_name(p) && f.value(q) == f.value(p)))
}
