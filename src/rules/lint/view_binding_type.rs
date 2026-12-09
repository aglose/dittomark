//! lint's `ViewBindingTypeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewBindingTypeDetector.kt`.
//! Issues:
//! - ViewBindingType: `tools:viewBindingType` issues (xml + kotlin-semantic / classpath)
//!
//! Validates `tools:viewBindingType` attributes in `res/layout*/*.xml`:
//! 1. Not allowed in `<layout>` (data binding) files.
//! 2. Not allowed on `<include>` tags.
//! 3. Value must resolve to a class inheriting from `android.view.View` (via `android.widget.`,
//!    `android.view.`, `android.webkit.` for simple names, or exact FQN).
//! 4. Tag must also declare `android:id`.
//! 5. Value must be the same class as or a superclass of the tag's view class.
//! 6. Effective binding type for an ID must be consistent across alternate layouts of the same name.

use super::types::Typed;
use crate::classpath::Classpath;
use crate::rules::android;
use crate::rules::prelude::*;
use crate::sem::stub::DeclKind;
use crate::sem::ty;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static VIEW_BINDING_TYPE: RuleMeta = RuleMeta {
    id: "ViewBindingType",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VIEW_BINDING_TYPE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `tools:viewBindingType` attribute on a layout element (post data-binding & `<include>` checks):
/// - `a`: `tools:viewBindingType` value
/// - `b`: tag-or-class (`<view class="...">` -> class else `android.view.View`; else tag name)
/// - `c`: stripped local `android:id` name (empty if non-local / invalid)
/// - `n`: packed `(elem_start_offset << 1) | has_id_attr`
const VBT_ATTR: u16 = 1;

/// Effective binding type for every element with an `android:id` in a layout file:
/// - `a`: layout resource name (`resource_name(filename)`)
/// - `b`: stripped id name (`Lint.stripIdPrefix`)
/// - `c`: effective type (`tools:viewBindingType` if present, else `toTagOrClass`)
const ID_BINDING: u16 = 2;

/// Project class hierarchy from `Sem::lin`:
/// - `a`: class FQ
/// - `b`: comma-separated supertype FQs
/// - `n`: 1 if `lin.complete`
const PROJ_SUPER: u16 = 3;

const VIEW_PACKAGES: &[&str] = &["android.widget.", "android.view.", "android.webkit."];

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
    lib_cache: Option<PathBuf>,
}

fn to_tag_or_class(f: &XmlFile, e: u32) -> String {
    let tag = f.name_str(e);
    if tag == "view" {
        if let Some(a) = f.attr(e, b"class") {
            let v = f.value(a);
            if !v.is_empty() {
                return String::from_utf8_lossy(&v).into_owned();
            }
        }
        "android.view.View".to_string()
    } else {
        tag.to_string()
    }
}

fn strip_id_prefix(raw: &str) -> &str {
    if let Some(rest) = raw.strip_prefix("@+id/") {
        rest
    } else if let Some(rest) = raw.strip_prefix("@id/") {
        rest
    } else if let Some(rest) = raw.strip_prefix("@android:id/") {
        rest
    } else {
        raw
    }
}

fn find_view_fq(
    tag: &str,
    cp: &Classpath,
    proj: &HashMap<String, (Vec<String>, bool)>,
) -> Option<String> {
    if !tag.contains('.') {
        for pkg in VIEW_PACKAGES {
            let cand = format!("{pkg}{tag}");
            if proj.contains_key(&cand) || cp.class(&cand).is_some() {
                return Some(cand);
            }
        }
        None
    } else if proj.contains_key(tag) || cp.class(tag).is_some() {
        Some(tag.to_string())
    } else {
        None
    }
}

fn extends_class(
    cls_fq: &str,
    target_fq: &str,
    cp: &Classpath,
    proj: &HashMap<String, (Vec<String>, bool)>,
) -> Option<bool> {
    if cls_fq == target_fq {
        return Some(true);
    }
    let mut visited: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = vec![cls_fq.to_string()];
    let mut complete = true;
    while let Some(cur) = stack.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        if cur == target_fq {
            return Some(true);
        }
        if let Some((supers, is_comp)) = proj.get(&cur) {
            if !is_comp {
                complete = false;
            }
            for s in supers {
                if s == target_fq {
                    return Some(true);
                }
                if !visited.contains(s) {
                    stack.push(s.clone());
                }
            }
        } else if let Some(c) = cp.class(&cur) {
            for s in &c.supertypes {
                if let crate::classpath::Ty::Class { fq, .. } = s {
                    if fq.as_ref() == target_fq {
                        return Some(true);
                    }
                    if !visited.contains(fq.as_ref()) {
                        stack.push(fq.to_string());
                    }
                }
            }
        } else {
            complete = false;
        }
    }
    if complete { Some(false) } else { None }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
        self.lib_cache = cfg.lib_cache.map(PathBuf::from);
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.kind != XmlKind::Layout {
            return;
        }
        let Some(root) = f.root() else { return };
        let is_data_binding = f.name(root) == b"layout";
        let layout_name = f.stem();

        for e in f.elems() {
            let vbt = f.attr_uri(e, TOOLS_URI, b"viewBindingType");
            let id_attr = f.attr_uri(e, ANDROID_URI, b"id");

            // Record every `(layout_name, id, effective_type)` for cross-layout consistency checks,
            // matching `addViewBindingTypesForId`.
            if let Some(ida) = id_attr {
                let raw_id_b = f.value(ida);
                let raw_id = String::from_utf8_lossy(&raw_id_b);
                let eff_ty = match vbt {
                    Some(va) => String::from_utf8_lossy(&f.value(va)).into_owned(),
                    None => to_tag_or_class(f, e),
                };
                if !raw_id.is_empty() && !eff_ty.is_empty() {
                    let stripped = strip_id_prefix(&raw_id);
                    out.fact(ID_BINDING, e, f.elem(e).start, layout_name.as_bytes(), stripped.as_bytes(), eff_ty.as_bytes(), 0);
                }
            }

            let Some(attr) = vbt else { continue };
            if is_data_binding {
                out.report_attr(
                    &VIEW_BINDING_TYPE,
                    e,
                    attr,
                    "`tools:viewBindingType` is not applicable in data binding layouts.",
                );
                continue;
            }
            let tag = f.name_str(e);
            if tag == "include" {
                out.report_attr(
                    &VIEW_BINDING_TYPE,
                    e,
                    attr,
                    "`tools:viewBindingType` is not applicable on `<include>` tags.",
                );
                continue;
            }
            let val = f.value(attr);
            let tag_or_class = to_tag_or_class(f, e);
            let mut local_id = String::new();
            let mut has_id = 0u64;
            if let Some(ida) = id_attr {
                has_id = 1;
                let id_val = f.value(ida);
                if let Some(res) = android::parse_ref(&id_val) {
                    if res.ty == b"id" && !res.is_framework() {
                        local_id = String::from_utf8_lossy(res.name).into_owned();
                    }
                }
            }
            let elem_pos = f.line_col(f.elem(e).start);
            // Pack (has_id | (elem_line << 1) | (elem_col << 33)) so consistency check can report
            // at the element `<` location while attribute checks report at `attr`.
            let packed = has_id | ((elem_pos.0 as u64) << 1) | ((elem_pos.1 as u64) << 33);
            out.fact(
                VBT_ATTR,
                e,
                attr.name_start,
                &val,
                tag_or_class.as_bytes(),
                local_id.as_bytes(),
                packed,
            );
        }
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&VIEW_BINDING_TYPE) {
            return;
        }
        let fs = cx.sem.fs;
        for d in &fs.decls {
            if matches!(d.kind, DeclKind::Class | DeclKind::Object | DeclKind::Interface | DeclKind::EnumClass | DeclKind::Companion)
                && !d.fq.is_empty()
            {
                let lin = cx.sem.lin(&d.fq);
                let mut supers = Vec::new();
                for t in lin.items.iter() {
                    if let Some(fq) = ty::fq_of(t) {
                        if !supers.is_empty() {
                            supers.push(b',');
                        }
                        supers.extend_from_slice(fq.as_bytes());
                    }
                }
                out.fact(PROJ_SUPER, d.node, 0, d.fq.as_bytes(), &supers, b"", u64::from(lin.complete));
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if self.classpath.is_empty() || !out.is_enabled(&VIEW_BINDING_TYPE) {
            return;
        }
        let attrs = p.own(VBT_ATTR);
        if attrs.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();

        let mut proj_supers: HashMap<String, (Vec<String>, bool)> = HashMap::new();
        for f in p.own(PROJ_SUPER) {
            let fq = p.str(f.a).to_string();
            let supers: Vec<String> = p.str(f.b).split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
            proj_supers.insert(fq, (supers, f.n != 0));
        }

        // Index `(module, layout_name, id)` -> distinct raw binding types across all layout variants,
        // plus `(module, id)` -> count of defining occurrences across files (mirroring ResourceRepository).
        let mut id_counts: HashMap<(u32, &str), usize> = HashMap::new();
        let mut layout_id_types: HashMap<(u32, &str, &str), Vec<&str>> = HashMap::new();
        for b in p.own(ID_BINDING) {
            if gradle && p.in_test_sources(b.file) {
                continue;
            }
            let m = if gradle { p.module(b.file) } else { 0 };
            let layout_name = p.str(b.a);
            let id_name = p.str(b.b);
            let eff_ty = p.str(b.c);
            *id_counts.entry((m, id_name)).or_insert(0) += 1;
            let list = layout_id_types.entry((m, layout_name, id_name)).or_default();
            if !list.contains(&eff_ty) {
                list.push(eff_ty);
            }
        }

        let cp = Classpath::open_cached(&self.classpath, self.lib_cache.as_deref());

        for a in attrs {
            if gradle && p.in_test_sources(a.file) {
                continue;
            }
            let val = p.str(a.a);
            let tag_or_class = p.str(a.b);
            let local_id = p.str(a.c);
            let has_id = (a.n & 1) != 0;
            let elem_line = ((a.n >> 1) & 0xFFFF_FFFF) as u32;
            let elem_col = (a.n >> 33) as u32;

            // Step 3: `tools:viewBindingType` must refer to a class inheriting from `android.view.View`.
            let vbt_fq = find_view_fq(val, &cp, &proj_supers);
            let is_view = vbt_fq
                .as_deref()
                .and_then(|fq| extends_class(fq, "android.view.View", &cp, &proj_supers));
            match is_view {
                Some(true) => {}
                Some(false) => {
                    out.report(
                        &VIEW_BINDING_TYPE,
                        a,
                        format!("`tools:viewBindingType` (`{val}`) must refer to a class that inherits from `android.view.View`"),
                    );
                    continue;
                }
                None if vbt_fq.is_none() => {
                    out.report(
                        &VIEW_BINDING_TYPE,
                        a,
                        format!("`tools:viewBindingType` (`{val}`) must refer to a class that inherits from `android.view.View`"),
                    );
                    continue;
                }
                None => {
                    // Supertype hierarchy incomplete: stay silent rather than over-report.
                    continue;
                }
            }

            // Step 4: must also define `android:id`.
            if !has_id {
                out.report(
                    &VIEW_BINDING_TYPE,
                    a,
                    "`tools:viewBindingType` should be defined on a tag that also defines an `android:id`. Otherwise, its value won't have any effect.",
                );
                continue;
            }

            // Step 5: `tools:viewBindingType` must be a match or superclass of its tag.
            let vbt_fq = vbt_fq.unwrap();
            if let Some(tag_fq) = find_view_fq(tag_or_class, &cp, &proj_supers) {
                if extends_class(&tag_fq, &vbt_fq, &cp, &proj_supers) == Some(false) {
                    out.report(
                        &VIEW_BINDING_TYPE,
                        a,
                        format!("`tools:viewBindingType` (`{val}`) is not compatible (i.e. a match or superclass) with its tag (`{tag_or_class}`)."),
                    );
                    continue;
                }
            }

            // Step 6: consistent across alternate layouts of the same layout name.
            if local_id.is_empty() {
                continue;
            }
            let m = if gradle { p.module(a.file) } else { 0 };
            if id_counts.get(&(m, local_id)).copied().unwrap_or(0) <= 1 {
                continue;
            }
            let file_path = p.path(a.file);
            let file_name = file_path.rsplit('/').next().unwrap_or(file_path);
            let layout_name = android::resource_name(file_name);
            let Some(raw_types) = layout_id_types.get(&(m, layout_name, local_id)) else {
                continue;
            };
            // Matches lint's exact order: check `raw_types.len() > 1` BEFORE resolving to FQNs and
            // deduplicating into a sorted set.
            if raw_types.len() > 1 && !out.suppressed_at(&VIEW_BINDING_TYPE, a) {
                let mut resolved: BTreeSet<String> = BTreeSet::new();
                for &rt in raw_types {
                    let fq = find_view_fq(rt, &cp, &proj_supers).unwrap_or_else(|| rt.to_string());
                    resolved.insert(fq);
                }
                let joined = resolved
                    .into_iter()
                    .map(|t| format!("`{t}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                out.report_at(
                    &VIEW_BINDING_TYPE,
                    a.file,
                    elem_line,
                    elem_col,
                    format!(
                        "`tools:viewBindingType` is not defined consistently, with the following types resolved across layouts: {joined}"
                    ),
                );
            }
        }

        let _ = cp.save();
    }
}
