//! lint's `LayoutConsistencyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LayoutConsistencyDetector.java`.
//! Issues:
//! - InconsistentLayout: Inconsistent Layouts (xml-cross)
//!
//! A layout that exists in several folders (`layout`, `layout-land`, …) should define the same
//! ids in each, as far as code looks them up: an id that some `R.id.name` in the module's
//! sources names, and that some variant of the layout has and another has not, is reported, once
//! per layout and id, at its occurrence in the folder that sorts first.
//!
//! lint does this in two passes over the files and with state between them; here every layout
//! file and every `android:id` in one is a fact, and `finish` replays both passes: the first to
//! find the inconsistent ids of each layout, the second, in the order lint visits the files, to
//! collect their occurrences. The second pass has a quirk that is kept: an occurrence that is
//! suppressed (`tools:ignore`) withdraws its id from the layout altogether, wherever else it
//! occurs, and lint then does not look inside that element at all.
//!
//! Which ids code refers to comes from the shared resource-reference facts of Kotlin files
//! (`R.id.name`; `android.R.id.name` does not count), outside test source sets, which lint does
//! not run this detector on. References in Java sources are not seen: greenlight does not read Java.
//! (lint also takes every unresolved name in a file that imports `kotlinx.android.synthetic.…`
//! for an id; that is not reproduced.)

use crate::rules::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static INCONSISTENT_LAYOUT: RuleMeta = RuleMeta {
    id: "InconsistentLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCONSISTENT_LAYOUT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A layout file (one that has a root element).
const LAYOUT: u16 = 1;
/// An `android:id` in a layout file, at the attribute: `a` is the id without its `@+id/` or
/// `@id/`, `n` the offset where the element it is on ends.
const ID: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.root().is_some() {
            out.fact(LAYOUT, u32::MAX, 0, b"", b"", b"", 0);
        }
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["id"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // `getAttributeNS(ANDROID_URI, "id")`, as the DOM decodes it.
        if f.dom_local_name(a).is_none() || f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        // `getId`: any value but an empty one or a framework id, its prefix stripped.
        let value = f.value(a);
        if value.is_empty() || value.starts_with(b"@android:") {
            return;
        }
        out.fact(ID, e, a.name_start, strip_id_prefix(&value), b"", b"", f.elem(e).close_end as u64);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // The variants of each layout, per module: lint's state is one project's.
        let mut layouts: BTreeMap<(u32, &str), Vec<&Fact>> = BTreeMap::new();
        for file in p.own(LAYOUT) {
            let path = p.path(file.file);
            layouts.entry((p.module(file.file), layout_name(path))).or_default().push(file);
        }
        // "No consistency problems for files that don't have resource variations."
        layouts.retain(|_, files| files.len() >= 2);
        if layouts.is_empty() {
            return;
        }
        let ids = p.own(ID);
        if ids.is_empty() {
            return;
        }

        // The ids code refers to, per module. Without any, nothing is inconsistent.
        let mut relevant: HashMap<u32, HashSet<&[u8]>> = HashMap::new();
        for r in p.core(core::RES_REF) {
            if r.n != 0 || p.s(r.a) != b"id" {
                continue;
            }
            // References in code (`visitResourceReference`), not in resources; test sources are
            // not analysed.
            if !p.path(r.file).ends_with(".kt") || p.in_test_sources(r.file) {
                continue;
            }
            relevant.entry(p.module(r.file)).or_default().insert(p.s(r.b));
        }

        for ((module, layout), mut files) in layouts {
            let Some(relevant) = relevant.get(&module) else { continue };
            // The order lint visits them in: `res` directory by `res` directory in source-set
            // order, the folders of each sorted by name (`layout` before `layout-land`), then the
            // files.
            files.sort_by_key(|f| p.lint_rank(f.file));

            // First pass: the relevant ids of each file.
            let file_ids: Vec<&[Fact]> = files.iter().map(|f| ids_of(ids, f.file)).collect();
            let mut present: BTreeMap<&[u8], Vec<&str>> = BTreeMap::new();
            for (file, facts) in files.iter().zip(&file_ids) {
                let folder = folder_of(p.path(file.file));
                let mut seen: Vec<&[u8]> = Vec::new();
                for fact in facts.iter() {
                    // `addIds` strips the prefix of what `getId` already stripped.
                    let id = strip_id_prefix(p.s(fact.a));
                    if relevant.contains(id) && !seen.contains(&id) {
                        seen.push(id);
                        // One entry per file that has the id.
                        present.entry(id).or_default().push(folder);
                    }
                }
            }
            // An id is inconsistent when some file lacks it.
            let layout_count = files.len();
            present.retain(|_, folders| folders.len() < layout_count);
            if present.is_empty() {
                continue;
            }

            // Second pass: the occurrences of those ids, file by file, element by element.
            let mut locations: HashMap<&[u8], Vec<&Fact>> = present.keys().map(|&id| (id, Vec::new())).collect();
            for facts in &file_ids {
                // Elements before this offset are inside one lint did not descend into.
                let mut skip_until = 0u64;
                for fact in facts.iter() {
                    if (fact.off as u64) < skip_until {
                        continue;
                    }
                    let id = p.s(fact.a);
                    if !locations.contains_key(id) {
                        continue;
                    }
                    if out.suppressed_at(&INCONSISTENT_LAYOUT, fact) {
                        // The id is no longer looked for in any file, and what was found of it
                        // is dropped; lint returns here without visiting the element's children.
                        locations.remove(id);
                        skip_until = fact.n;
                    } else if let Some(list) = locations.get_mut(id) {
                        list.push(fact);
                    }
                }
            }

            let mut all_folders: Vec<&str> = files.iter().map(|f| folder_of(p.path(f.file))).collect();
            all_folders.sort_unstable();
            all_folders.dedup();
            for (id, mut folders) in present {
                let Some(found) = locations.get(id) else { continue };
                // Reported at the occurrence in the folder that sorts first; among occurrences
                // in folders of one name, at the first visited.
                let Some(first) = found.iter().copied().min_by_key(|f| folder_of(p.path(f.file))) else { continue };
                folders.sort_unstable();
                // Folders as a set: one that has the id in any of its files is not missing it.
                let missing: Vec<&str> = all_folders.iter().copied().filter(|f| !folders.contains(f)).collect();
                let id = String::from_utf8_lossy(id);
                let message = if folders.len() < layout_count / 2 {
                    format!(
                        "The id \"{id}\" in layout \"{layout}\" is only present in the following layout configurations: {} (missing from {})",
                        folders.join(", "),
                        missing.join(", ")
                    )
                } else {
                    format!(
                        "The id \"{id}\" in layout \"{layout}\" is missing from the following layout configurations: {} (present in {})",
                        missing.join(", "),
                        folders.join(", ")
                    )
                };
                out.report(&INCONSISTENT_LAYOUT, first, message);
            }
        }
    }
}

/// `SdkUtils.getLayoutName`: the file's name up to its first dot.
fn layout_name(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split('.').next().unwrap_or(name)
}

/// The name of the folder a file is in.
fn folder_of(path: &str) -> &str {
    let mut parts = path.rsplit('/');
    parts.next();
    parts.next().unwrap_or("")
}

/// The id facts of one file: facts come sorted by file, then offset.
fn ids_of(ids: &[Fact], file: u32) -> &[Fact] {
    let lo = ids.partition_point(|f| f.file < file);
    let hi = ids.partition_point(|f| f.file <= file);
    &ids[lo..hi]
}

/// `stripIdPrefix`: without a leading `@+id/` or `@id/`.
fn strip_id_prefix(id: &[u8]) -> &[u8] {
    id.strip_prefix(b"@+id/").or_else(|| id.strip_prefix(b"@id/")).unwrap_or(id)
}
