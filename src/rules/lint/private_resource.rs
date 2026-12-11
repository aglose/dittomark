//! lint's `PrivateResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PrivateResourceDetector.java` and
//! `sdk-common` `com/android/ide/common/repository/ResourceVisibilityLookup.java`.
//! Issues:
//! - PrivateResource: Using private resources (kotlin + xml + files + project model)
//!
//! Flags references to (`@string/x`, `?attr/x`, `R.string.x`) and overrides of (`<string name="x">`
//! without `tools:override="true"`, or unqualified `res/<folder>/<name>.xml`/bitmap files)
//! resources marked private by an external AAR library in `.greenlight/model`. A library resource
//! is private when the AAR ships a `public.txt` (even empty), declares the resource in `R.txt`,
//! and omits it from `public.txt` (and no other dependency exposes it as public).
//! Stays silent when `.greenlight/model` is absent (matching CLI lint's `ResourceVisibilityLookup.NONE`).

use crate::classpath::inflate::inflate;
use crate::engine::FileKind;
use crate::project::core;
use crate::rules::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const IMPLEMENTED: bool = true;

pub static PRIVATE_RESOURCE: RuleMeta = RuleMeta {
    id: "PrivateResource",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PRIVATE_RESOURCE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A Kotlin `R.<type>.<name>` reference (`a` = type, `b` = name, `c` = explicit/imported R package if foreign-candidate).
const KT_REF: u16 = 1;
/// An XML attribute resource reference (`a` = type, `b` = name, `n` = line << 32 | col).
const XML_ATTR_REF: u16 = 2;
/// An XML `<resources>` direct-child declaration (`a` = type, `b` = field_name, `c` = "1" if `tools:override="true"`, `n` = line << 32 | col).
const XML_VALUE_OVERRIDE: u16 = 3;
/// An XML `<style>`/`<array>`/`<plurals>` item text reference (`a` = type, `b` = name, `n` = line << 32 | col).
const XML_TEXT_REF: u16 = 4;
/// A manifest `package` attribute (`a` = package name).
const MANIFEST_PKG: u16 = 5;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !out.is_enabled(&PRIVATE_RESOURCE) {
            return;
        }
        // Match `<recv>.<type>.<name>` where `<recv>` is `R` or `<pkg>.R`.
        let tree = f.tree;
        let Some((lhs, name_node)) = qualified_parts(f, n) else { return };
        if tree.k(name_node) != K::NameRef || tree.k(lhs) != K::DotQualified {
            return;
        }
        let Some((r_node, ty_node)) = qualified_parts(f, lhs) else { return };
        if tree.k(ty_node) != K::NameRef {
            return;
        }
        let ty = f.text(ty_node);
        if ty == b"id" || !is_r_class_type(ty) {
            return;
        }
        let name = f.text(name_node);
        if name.is_empty() {
            return;
        }
        let file_pkg = package_name(f);
        let foreign_pkg: &[u8] = if tree.k(r_node) == K::NameRef && f.text(r_node) == b"R" {
            // Unqualified `R`: skip if `android.R` is imported; otherwise check imported `*.R`.
            if let Some(imp) = imported(f, b"R") {
                if imp == b"android.R" {
                    return;
                }
                let imp_pkg = imp.strip_suffix(b".R").unwrap_or(b"");
                if !imp_pkg.is_empty() && !same_or_prefix_pkg(imp_pkg, file_pkg) {
                    imp_pkg
                } else {
                    b""
                }
            } else {
                b""
            }
        } else if tree.k(r_node) == K::DotQualified {
            let Some((pkg_node, r_sel)) = qualified_parts(f, r_node) else { return };
            if tree.k(r_sel) != K::NameRef || f.text(r_sel) != b"R" {
                return;
            }
            let pkg = f.text(pkg_node);
            if pkg == b"android" {
                return;
            }
            if !same_or_prefix_pkg(pkg, file_pkg) {
                pkg
            } else {
                b""
            }
        } else {
            return;
        };
        // lint's location is the whole reference (`R.string.name`, `pkg.R.string.name`).
        out.fact(KT_REF, n, f.span(n).0, ty, name, foreign_pkg, 0);
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if !out.is_enabled(&PRIVATE_RESOURCE) {
            return;
        }
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Manifest {
            if let Some(a) = f.attr(root, b"package") {
                let pkg = f.value(a);
                if !pkg.is_empty() {
                    out.fact(MANIFEST_PKG, root, a.name_start, &pkg, b"", b"", 0);
                }
            }
            return;
        }
        for e in f.elems() {
            for a in f.attrs(e) {
                let val = f.value(a);
                if let Some(r) = parse_ref(&val) {
                    if !r.is_framework() && r.ty != b"id" && is_resource_type(r.ty) {
                        let (line, col) = f.value_line_col(a);
                        out.fact(XML_ATTR_REF, e, a.value_start, r.ty, r.name, b"", (line as u64) << 32 | col as u64);
                    }
                }
            }
            let tag = f.name(e);
            if tag == b"resources" {
                for child in f.children(e) {
                    let Some(name_attr) = f.attr(child, b"name") else { continue };
                    let Some(ty) = value_type(f, child) else { continue };
                    if ty == b"id" || !is_resource_type(ty) {
                        continue;
                    }
                    let raw_name = f.value(name_attr);
                    let fname = field_name(&raw_name);
                    let tools_override = f.tools_attr(child, b"override").is_some_and(|a| f.value(a).as_ref() == b"true");
                    let (line, col) = f.value_line_col(name_attr);
                    let flag_bytes: &[u8] = if tools_override { b"1" } else { b"" };
                    out.fact(
                        XML_VALUE_OVERRIDE,
                        child,
                        name_attr.value_start,
                        ty,
                        &fname,
                        flag_bytes,
                        (line as u64) << 32 | col as u64,
                    );
                }
            } else if matches!(tag, b"style" | b"array" | b"string-array" | b"integer-array" | b"plurals") {
                for child in f.children(e) {
                    for tn in f.text_nodes(child) {
                        let val = f.node_value(&tn);
                        if let Some(idx) = val.windows(6).position(|w| w == b"?attr/") {
                            let attr_name = java_trim(&val[idx + 6..]);
                            if !attr_name.is_empty() {
                                let pos = f.text_location(&tn);
                                out.fact(XML_TEXT_REF, child, pos.off, b"attr", attr_name, b"", (pos.line as u64) << 32 | pos.col as u64);
                            }
                        } else if let Some(first) = val.iter().find(|b| !b.is_ascii_whitespace()) {
                            if *first == b'@' {
                                let trimmed = java_trim(&val);
                                if let Some(r) = parse_ref(trimmed) {
                                    if !r.is_framework() && r.ty != b"id" && is_resource_type(r.ty) {
                                        let pos = f.text_location(&tn);
                                        out.fact(XML_TEXT_REF, child, pos.off, r.ty, r.name, b"", (pos.line as u64) << 32 | pos.col as u64);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&PRIVATE_RESOURCE) {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        if p.modules.is_empty() {
            return;
        }

        // Build per-module resource visibility lookups from AAR `public.txt` / `R.txt`.
        let mut vis_by_module: Vec<Option<ModuleVisibility>> = Vec::with_capacity(p.modules.len());
        let mut any_private = false;
        let mut loads = Loads::default();
        for dir in p.modules {
            let v = model.find_module(dir).and_then(|mm| ModuleVisibility::load(model, mm, &mut loads));
            if v.as_ref().is_some_and(|mv| !mv.is_empty()) {
                any_private = true;
            }
            vis_by_module.push(v);
        }
        if !any_private {
            return;
        }

        // Per-module manifest package names (to avoid classifying own-module `import pkg.R` as foreign).
        let mut mod_pkgs: HashMap<u32, HashSet<Vec<u8>>> = HashMap::new();
        for fact in p.own(MANIFEST_PKG) {
            if !p.in_test_sources(fact.file) {
                mod_pkgs.entry(p.module(fact.file)).or_default().insert(p.s(fact.a).to_vec());
            }
        }

        // Resources defined in each module (local RES_DEF + value overrides) to match `referencedInMain`.
        let mut local_defs: HashMap<u32, HashSet<(String, String)>> = HashMap::new();
        for def in p.core(core::RES_DEF) {
            if p.in_test_sources(def.file) {
                continue;
            }
            let m = p.module(def.file);
            if m == u32::MAX {
                continue;
            }
            let ty = p.str(def.a).to_string();
            let name = String::from_utf8_lossy(&field_name(p.s(def.b))).into_owned();
            local_defs.entry(m).or_default().insert((ty, name));
        }

        // Whether module `m` (with `itself`), or a module it depends on, directly or through
        // others, defines the resource.
        let defined_in = |m: u32, itself: bool, ty: &str, name: &str| -> bool {
            let key = (ty.to_string(), name.to_string());
            let mut stack: Vec<u32> = if itself { vec![m] } else { p.module_info.get(m as usize).map(|mi| mi.dependencies.clone()).unwrap_or_default() };
            let mut seen = HashSet::new();
            while let Some(cur) = stack.pop() {
                if !seen.insert(cur) {
                    continue;
                }
                if local_defs.get(&cur).is_some_and(|s| s.contains(&key)) {
                    return true;
                }
                if let Some(mi) = p.module_info.get(cur as usize) {
                    stack.extend(mi.dependencies.iter().copied());
                }
            }
            false
        };
        let defined_in_module_or_deps = |m: u32, ty: &str, name: &str| defined_in(m, true, ty, name);
        // `Project.getResourceVisibility`: the module's lookup is made of every library it depends
        // on, and the Android library modules it depends on are among them, with every resource
        // they define public (they declare none private). So what such a module defines is no
        // module's private resource (measured with AGP 9.3.2: a layout's reference to a library's
        // private resource that a dependency module also defines is not reported).
        let public_in_deps = |m: u32, ty: &str, name: &str| defined_in(m, false, ty, name);

        // Deliberate `tools:override="true"` value declarations in each module.
        let mut deliberate_overrides: HashMap<u32, HashSet<(String, String)>> = HashMap::new();
        for fact in p.own(XML_VALUE_OVERRIDE) {
            if !p.in_test_sources(fact.file) && !p.s(fact.c).is_empty() {
                let m = p.module(fact.file);
                if m != u32::MAX {
                    deliberate_overrides
                        .entry(m)
                        .or_default()
                        .insert((p.str(fact.a).to_string(), p.str(fact.b).to_string()));
                }
            }
        }
        let is_deliberate_override = |m: u32, ty: &str, name: &str| -> bool {
            let mut stack = vec![m];
            let mut seen = HashSet::new();
            while let Some(cur) = stack.pop() {
                if !seen.insert(cur) {
                    continue;
                }
                if deliberate_overrides.get(&cur).is_some_and(|s| s.contains(&(ty.to_string(), name.to_string()))) {
                    return true;
                }
                if let Some(mi) = p.module_info.get(cur as usize) {
                    stack.extend(mi.dependencies.iter().copied());
                }
            }
            false
        };

        // 1. XML attribute references.
        for fact in p.own(XML_ATTR_REF) {
            if p.in_test_sources(fact.file) || out.suppressed_at(&PRIVATE_RESOURCE, fact) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(Some(vis)) = vis_by_module.get(m as usize) else { continue };
            let (ty, raw_name) = (p.str(fact.a), p.str(fact.b));
            let fname = String::from_utf8_lossy(&field_name(raw_name.as_bytes())).into_owned();
            if let Some(lib) = vis.private_in(ty, &fname) {
                if is_deliberate_override(m, ty, &fname) || public_in_deps(m, ty, &fname) {
                    continue;
                }
                let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                out.report_at(&PRIVATE_RESOURCE, fact.file, line, col, usage_msg(ty, raw_name, lib));
            }
        }

        // 2. XML `<resources>` value overrides.
        for fact in p.own(XML_VALUE_OVERRIDE) {
            if p.in_test_sources(fact.file) || !p.s(fact.c).is_empty() || out.suppressed_at(&PRIVATE_RESOURCE, fact) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(Some(vis)) = vis_by_module.get(m as usize) else { continue };
            let (ty, name) = (p.str(fact.a), p.str(fact.b));
            if let Some(lib) = vis.private_in(ty, name).filter(|_| !public_in_deps(m, ty, name)) {
                let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                out.report_at(&PRIVATE_RESOURCE, fact.file, line, col, override_msg(ty, name, lib));
            }
        }

        // 3. XML `<style>`/`<array>`/`<plurals>` item text references.
        for fact in p.own(XML_TEXT_REF) {
            if p.in_test_sources(fact.file) || out.suppressed_at(&PRIVATE_RESOURCE, fact) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(Some(vis)) = vis_by_module.get(m as usize) else { continue };
            let (ty, raw_name) = (p.str(fact.a), p.str(fact.b));
            let fname = String::from_utf8_lossy(&field_name(raw_name.as_bytes())).into_owned();
            if let Some(lib) = vis.private_in(ty, &fname) {
                if is_deliberate_override(m, ty, &fname) || public_in_deps(m, ty, &fname) {
                    continue;
                }
                let (line, col) = ((fact.n >> 32) as u32, fact.n as u32);
                out.report_at(&PRIVATE_RESOURCE, fact.file, line, col, usage_msg(ty, raw_name, lib));
            }
        }

        // 4. Kotlin `R.<type>.<name>` references.
        for fact in p.own(KT_REF) {
            if p.in_test_sources(fact.file) || out.suppressed_at(&PRIVATE_RESOURCE, fact) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(Some(vis)) = vis_by_module.get(m as usize) else { continue };
            let (ty, name) = (p.str(fact.a), p.str(fact.b));
            let Some(lib) = vis.private_in(ty, name) else { continue };
            let r_pkg = p.s(fact.c);
            let is_foreign = !r_pkg.is_empty()
                && !mod_pkgs.values().any(|pkgs| pkgs.contains(r_pkg));
            if !is_foreign && defined_in_module_or_deps(m, ty, name) {
                continue;
            }
            // `filterIncident` (lint run by the Android Gradle plugin, module by module): the main
            // project, or one of the modules it depends on, defining the resource drops it
            // (`referencedInMain`, `LOCAL_DEPENDENCIES`). The main project is the module, or each
            // one that checks it as a dependency (`checkDependencies`): reported if one would.
            if p.main_modules(fact.file).into_iter().all(|main| defined_in_module_or_deps(main, ty, name)) {
                continue;
            }
            out.report(&PRIVATE_RESOURCE, fact, usage_msg(ty, name, lib));
        }

        // 5. File-based resource overrides (`beforeCheckFile`): unqualified `res/<folder>/<name>.xml` or bitmap.
        for (idx, sf) in p.files.iter().enumerate() {
            let file_idx = idx as u32;
            if p.in_test_sources(file_idx) {
                continue;
            }
            let eligible = match sf.kind {
                FileKind::Xml(k) => !matches!(k, XmlKind::Manifest | XmlKind::Values),
                FileKind::Asset => is_bitmap_file(&sf.rel),
                _ => false,
            };
            if !eligible {
                continue;
            }
            let m = p.module(file_idx);
            let Some(Some(vis)) = vis_by_module.get(m as usize) else { continue };
            let Some((folder, file_name)) = res_folder_and_name(&sf.rel) else { continue };
            if folder.contains('-') || folder == "values" {
                continue;
            }
            let Some(ty) = folder_resource_type(folder) else { continue };
            let base = lint_base_name(file_name);
            let fname = String::from_utf8_lossy(&field_name(base.as_bytes())).into_owned();
            if let Some(lib) = vis.private_in(ty, &fname).filter(|_| !public_in_deps(m, ty, &fname)) {
                if !out.ignored_at_file(&PRIVATE_RESOURCE, file_idx) {
                    out.report_file(&PRIVATE_RESOURCE, file_idx, override_msg(ty, &fname, lib));
                }
            }
        }
    }
}

fn usage_msg(ty: &str, name: &str, lib: &str) -> String {
    format!("The resource `@{ty}/{name}` is marked as private in {lib}")
}

fn override_msg(ty: &str, name: &str, lib: &str) -> String {
    format!("Overriding `@{ty}/{name}` which is marked as private in {lib}. If deliberate, use tools:override=\"true\", otherwise pick a different name.")
}

fn same_or_prefix_pkg(pkg: &[u8], file_pkg: &[u8]) -> bool {
    pkg == file_pkg || file_pkg.strip_prefix(pkg).is_some_and(|rest| rest.starts_with(b"."))
}

fn is_bitmap_file(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".webp") || lower.ends_with(".gif") || lower.ends_with(".bmp")
}

fn res_folder_and_name(rel: &str) -> Option<(&str, &str)> {
    let (parent, name) = rel.rsplit_once('/')?;
    let (_, folder) = parent.rsplit_once('/').unwrap_or(("", parent));
    Some((folder, name))
}

fn lint_base_name(file_name: &str) -> &str {
    match file_name.find('.') {
        Some(0) | None => file_name,
        Some(i) => &file_name[..i],
    }
}

fn folder_resource_type(folder: &str) -> Option<&'static str> {
    Some(match folder {
        "anim" => "anim",
        "animator" => "animator",
        "color" => "color",
        "drawable" => "drawable",
        "font" => "font",
        "interpolator" => "interpolator",
        "layout" => "layout",
        "menu" => "menu",
        "mipmap" => "mipmap",
        "navigation" => "navigation",
        "raw" => "raw",
        "transition" => "transition",
        "xml" => "xml",
        _ => return None,
    })
}

fn is_resource_type(t: &[u8]) -> bool {
    matches!(
        t,
        b"anim"
            | b"animator"
            | b"array"
            | b"attr"
            | b"bool"
            | b"color"
            | b"dimen"
            | b"drawable"
            | b"font"
            | b"fraction"
            | b"id"
            | b"integer"
            | b"interpolator"
            | b"layout"
            | b"menu"
            | b"mipmap"
            | b"navigation"
            | b"plurals"
            | b"raw"
            | b"string"
            | b"style"
            | b"styleable"
            | b"transition"
            | b"xml"
    )
}

fn is_r_class_type(t: &[u8]) -> bool {
    is_resource_type(t)
}

// --- AAR ResourceVisibilityLookup (public.txt + R.txt) ----------------------------------------

/// `(type, name)` pairs as a two-level map so lookups borrow `&str` instead of allocating a
/// `(String, String)` key per probe.
type ResSet = HashMap<String, HashSet<String>>;

fn res_has(set: &ResSet, ty: &str, name: &str) -> bool {
    set.get(ty).is_some_and(|names| names.contains(name))
}

fn res_insert(set: &mut ResSet, ty: &str, name: String) {
    match set.get_mut(ty) {
        Some(names) => {
            names.insert(name);
        }
        None => {
            set.insert(ty.to_string(), HashSet::from([name]));
        }
    }
}

#[derive(Clone)]
struct LibVisibility {
    coordinates: String,
    /// `None` if `public.txt` does not exist (all library resources are public).
    public: Option<ResSet>,
    /// `None` if `R.txt` does not exist.
    all: Option<ResSet>,
}

impl LibVisibility {
    fn is_empty(&self) -> bool {
        self.public.is_none()
    }

    fn is_known(&self, ty: &str, name: &str) -> bool {
        self.all.as_ref().is_some_and(|a| res_has(a, ty, name))
    }

    fn is_public(&self, ty: &str, name: &str) -> bool {
        self.is_known(ty, name)
            && self
                .public
                .as_ref()
                .is_none_or(|p| res_has(p, ty, name))
    }

    fn is_private(&self, ty: &str, name: &str) -> bool {
        let Some(public) = &self.public else {
            return false;
        };
        // Without `R.txt` we cannot know which resources belong to this library; never claim
        // arbitrary resources are private to it.
        let Some(all) = &self.all else {
            return false;
        };
        if !res_has(all, ty, name) {
            return false;
        }
        !res_has(public, ty, name)
    }
}

struct ModuleVisibility {
    libs: Vec<Rc<LibVisibility>>,
}

/// What `load_lib_visibility` and `load_dir_visibility` found, by what they were asked: most
/// libraries are on many modules' classpaths, and each archive or folder is read once.
#[derive(Default)]
struct Loads {
    libs: HashMap<(String, PathBuf), Option<Rc<LibVisibility>>>,
    dirs: HashMap<(String, PathBuf), Option<Rc<LibVisibility>>>,
}

impl Loads {
    fn lib(&mut self, coords: &str, path: &Path) -> Option<Rc<LibVisibility>> {
        self.libs.entry((coords.to_string(), path.to_path_buf())).or_insert_with(|| load_lib_visibility(coords, path).map(Rc::new)).clone()
    }

    fn dir(&mut self, coords: &str, dir: &Path) -> Option<Rc<LibVisibility>> {
        self.dirs.entry((coords.to_string(), dir.to_path_buf())).or_insert_with(|| load_dir_visibility(coords, dir).map(Rc::new)).clone()
    }
}

impl ModuleVisibility {
    fn load(model: &crate::model::Model, mm: &crate::model::Module, loads: &mut Loads) -> Option<ModuleVisibility> {
        let mut libs = Vec::new();
        let mut seen_coords: HashSet<&str> = HashSet::new();

        // 1. Check artifacts on main compile classpaths (`.aar` zip archives or unpacked `classes.jar`).
        for (cfg, ids) in &mm.classpaths {
            if cfg.to_ascii_lowercase().contains("test") {
                continue;
            }
            for &idx in ids {
                let Some(art) = model.artifacts.get(idx) else { continue };
                if !art.coordinates.is_empty() && !seen_coords.insert(art.coordinates.as_str()) {
                    continue;
                }
                if let Some(lv) = loads.lib(&art.coordinates, &art.path) {
                    libs.push(lv);
                }
            }
        }

        // 2. Also check unpacked AAR manifest directories in `lib_manifests` (where Gradle unpacks
        //    `public.txt` and `R.txt` beside `AndroidManifest.xml`).
        for (cfg, ids) in &mm.manifests {
            if cfg.to_ascii_lowercase().contains("test") {
                continue;
            }
            for &idx in ids {
                let Some(art) = model.lib_manifests.get(idx) else { continue };
                if let Some(dir) = art.path.parent() {
                    if let Some(lv) = loads.dir(&art.coordinates, dir) {
                        if let Some(existing) = libs.iter_mut().find(|l| l.coordinates == art.coordinates) {
                            if existing.public.is_none() && lv.public.is_some() {
                                Rc::make_mut(existing).public = lv.public.clone();
                            }
                            if existing.all.is_none() && lv.all.is_some() {
                                Rc::make_mut(existing).all = lv.all.clone();
                            }
                        } else {
                            libs.push(lv);
                        }
                    }
                }
            }
        }

        (!libs.is_empty()).then_some(ModuleVisibility { libs })
    }

    fn is_empty(&self) -> bool {
        self.libs.iter().all(|l| l.is_empty())
    }

    /// Mirrors `ResourceVisibilityLookup.create(List)` (`LibraryResourceVisibility` for 1 lib,
    /// `MultipleLibraryResourceVisibility` for >1 libs).
    fn private_in(&self, ty: &str, name: &str) -> Option<&str> {
        if ty == "id" || self.libs.is_empty() {
            return None;
        }
        if self.libs.len() == 1 {
            let l = &self.libs[0];
            if l.is_private(ty, name) {
                return Some(if l.coordinates.is_empty() { "the library" } else { l.coordinates.as_str() });
            }
            return None;
        }
        // MultipleLibraryResourceVisibility: if any library marks it public, it is NOT private.
        if self.libs.iter().any(|l| l.is_public(ty, name)) {
            return None;
        }
        if !self.libs.iter().any(|l| l.is_known(ty, name)) {
            return None;
        }
        for l in &self.libs {
            if l.is_private(ty, name) {
                return Some(if l.coordinates.is_empty() { "the library" } else { l.coordinates.as_str() });
            }
        }
        None
    }
}

fn load_lib_visibility(coords: &str, path: &Path) -> Option<LibVisibility> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("aar")) && path.is_file() {
        let (public_bytes, r_bytes) = read_aar_visibility_entries(path)?;
        let public = public_bytes.as_deref().map(parse_public_txt);
        let all = r_bytes.as_deref().map(parse_r_txt);
        if public.is_none() && all.is_none() {
            return None;
        }
        return Some(LibVisibility { coordinates: coords.to_string(), public, all });
    }
    // Unpacked Gradle AAR transform (`.../transformed/<aar>/jars/classes.jar` or `.../classes.jar`).
    for ancestor in path.ancestors().skip(1).take(2) {
        if let Some(lv) = load_dir_visibility(coords, ancestor) {
            return Some(lv);
        }
    }
    None
}

fn load_dir_visibility(coords: &str, dir: &Path) -> Option<LibVisibility> {
    let pub_path = dir.join("public.txt");
    let r_path = dir.join("R.txt");
    let public = if pub_path.is_file() { std::fs::read(&pub_path).ok().map(|b| parse_public_txt(&b)) } else { None };
    let all = if r_path.is_file() { std::fs::read(&r_path).ok().map(|b| parse_r_txt(&b)) } else { None };
    if public.is_none() && all.is_none() {
        return None;
    }
    Some(LibVisibility { coordinates: coords.to_string(), public, all })
}

/// Parse `public.txt` (`ResourceVisibilityLookup$LibraryResourceVisibility.computeVisibilityMap`):
/// each line is `<type> <name>` (with `.` replaced by `_`).
fn parse_public_txt(bytes: &[u8]) -> ResSet {
    let mut set = ResSet::new();
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        let Some((ty, rest)) = line.split_once(' ') else { continue };
        if ty.is_empty() || !is_resource_type(ty.as_bytes()) {
            continue;
        }
        let name = rest.trim_end_matches('\r').replace('.', "_");
        if !name.is_empty() {
            res_insert(&mut set, ty, name);
        }
    }
    set
}

/// Parse `R.txt` (`ResourceVisibilityLookup.readSymbolFile`):
/// lines starting with `int <type> <name> ...` (skipping `int[] styleable ...`).
fn parse_r_txt(bytes: &[u8]) -> ResSet {
    let mut set = ResSet::new();
    let text = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("int ") else { continue };
        let Some((ty, rest)) = rest.split_once(' ') else { continue };
        if !is_resource_type(ty.as_bytes()) {
            continue;
        }
        let name = rest.split(' ').next().unwrap_or("").trim_end_matches('\r');
        if !name.is_empty() {
            res_insert(&mut set, ty, name.to_string());
        }
    }
    set
}

/// Minimal zero-dependency ZIP reader for `public.txt` and `R.txt` inside an `.aar` archive,
/// reusing `crate::classpath::inflate::inflate` for deflated entries.
fn read_aar_visibility_entries(path: &Path) -> Option<(Option<Vec<u8>>, Option<Vec<u8>>)> {
    let data = std::fs::read(path).ok()?;
    let eocd = find_eocd(&data)?;
    let cd_size = u32::from_le_bytes(data[eocd + 12..eocd + 16].try_into().ok()?) as usize;
    let cd_off = u32::from_le_bytes(data[eocd + 16..eocd + 20].try_into().ok()?) as usize;
    if cd_off.checked_add(cd_size)? > data.len() {
        return None;
    }
    let mut public_txt = None;
    let mut r_txt = None;
    let mut at = cd_off;
    let cd_end = cd_off + cd_size;
    while at + 46 <= cd_end && &data[at..at + 4] == b"PK\x01\x02" {
        let method = u16::from_le_bytes(data[at + 10..at + 12].try_into().ok()?);
        let comp_size = u32::from_le_bytes(data[at + 20..at + 24].try_into().ok()?) as usize;
        let uncomp_size = u32::from_le_bytes(data[at + 24..at + 28].try_into().ok()?) as usize;
        let name_len = u16::from_le_bytes(data[at + 28..at + 30].try_into().ok()?) as usize;
        let extra_len = u16::from_le_bytes(data[at + 30..at + 32].try_into().ok()?) as usize;
        let comment_len = u16::from_le_bytes(data[at + 32..at + 34].try_into().ok()?) as usize;
        let local_off = u32::from_le_bytes(data[at + 42..at + 46].try_into().ok()?) as usize;
        let name_end = at + 46 + name_len;
        if name_end > cd_end {
            break;
        }
        let name = &data[at + 46..name_end];
        if name == b"public.txt" || name == b"R.txt" {
            if let Some(content) = extract_zip_entry(&data, local_off, method, comp_size, uncomp_size) {
                if name == b"public.txt" {
                    public_txt = Some(content);
                } else {
                    r_txt = Some(content);
                }
                if public_txt.is_some() && r_txt.is_some() {
                    break;
                }
            }
        }
        at = name_end + extra_len + comment_len;
    }
    Some((public_txt, r_txt))
}

fn find_eocd(data: &[u8]) -> Option<usize> {
    if data.len() < 22 {
        return None;
    }
    let min_pos = data.len().saturating_sub(22 + 65_535);
    for i in (min_pos..=data.len() - 22).rev() {
        if &data[i..i + 4] == b"PK\x05\x06" {
            let comment_len = u16::from_le_bytes([data[i + 20], data[i + 21]]) as usize;
            if i + 22 + comment_len == data.len() {
                return Some(i);
            }
        }
    }
    None
}

fn extract_zip_entry(data: &[u8], local_off: usize, method: u16, comp_size: usize, uncomp_size: usize) -> Option<Vec<u8>> {
    if local_off + 30 > data.len() || &data[local_off..local_off + 4] != b"PK\x03\x04" {
        return None;
    }
    let name_len = u16::from_le_bytes([data[local_off + 26], data[local_off + 27]]) as usize;
    let extra_len = u16::from_le_bytes([data[local_off + 28], data[local_off + 29]]) as usize;
    let start = local_off + 30 + name_len + extra_len;
    let end = start.checked_add(comp_size)?;
    let raw = data.get(start..end)?;
    match method {
        0 => Some(raw.to_vec()),
        8 => {
            let mut out = vec![0u8; uncomp_size];
            if inflate(raw, &mut out).ok()? == uncomp_size {
                Some(out)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal ZIP archive with DEFLATE (method 8) non-compressed deflate blocks so
    /// `extract_zip_entry` exercises `crate::classpath::inflate::inflate` deterministically.
    fn write_deflated_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut out = Vec::new();
        let mut cd = Vec::new();
        for &(name, data) in entries {
            let mut defl = Vec::with_capacity(5 + data.len());
            let len = data.len() as u16;
            defl.push(0x01); // BFINAL=1, BTYPE=00 (stored deflate block)
            defl.extend_from_slice(&len.to_le_bytes());
            defl.extend_from_slice(&(!len).to_le_bytes());
            defl.extend_from_slice(data);

            let local_off = out.len() as u32;
            let name_b = name.as_bytes();
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&8u16.to_le_bytes()); // method = deflate
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&(defl.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name_b);
            out.extend_from_slice(&defl);

            cd.extend_from_slice(b"PK\x01\x02");
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&8u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&(defl.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(data.len() as u32).to_le_bytes());
            cd.extend_from_slice(&(name_b.len() as u16).to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&local_off.to_le_bytes());
            cd.extend_from_slice(name_b);
        }
        let cd_off = out.len() as u32;
        let cd_size = cd.len() as u32;
        out.extend_from_slice(&cd);
        out.extend_from_slice(b"PK\x05\x06");
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_off.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        std::fs::write(path, out).unwrap();
    }

    #[test]
    fn reads_deflated_aar_public_and_r_txt() {
        let path = std::env::temp_dir().join(format!("greenlight-deflated-aar-{}.aar", std::process::id()));
        write_deflated_zip(
            &path,
            &[
                ("public.txt", b"string pub_one\nstyle Theme.App\n"),
                ("R.txt", b"int string pub_one 0x1\nint string priv_one 0x2\nint style Theme_App 0x3\nint[] styleable Foo { 0x1 }\n"),
            ],
        );
        let lv = load_lib_visibility("com.ex:lib:1.0.0", &path).unwrap();
        assert!(!lv.is_private("string", "pub_one"));
        assert!(lv.is_private("string", "priv_one"));
        assert!(!lv.is_private("style", "Theme_App"));
        assert!(!lv.is_private("styleable", "Foo"));
        let _ = std::fs::remove_file(&path);

        // If the CI lint classpath is present, also verify real Huffman-deflated `appcompat-*.aar`.
        if let Ok(cp) = std::env::var("GREENLIGHT_TEST_LINT_CLASSPATH") {
            if let Ok(text) = std::fs::read_to_string(cp) {
                if let Some(line) = text.lines().find(|l| l.contains("appcompat-") && l.ends_with(".aar")) {
                    let lv = load_lib_visibility("androidx.appcompat:appcompat:1.7.1", Path::new(line.trim())).unwrap();
                    assert!(!lv.is_empty());
                    assert!(!lv.is_private("attr", "colorPrimary"));
                    assert!(lv.is_private("bool", "abc_action_bar_embed_tabs"));
                }
            }
        }
    }
}
