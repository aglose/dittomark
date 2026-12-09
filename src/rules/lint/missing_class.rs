//! lint's `MissingClassDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingClassDetector.kt`.
//! Issues:
//! - MissingClass: Missing registered class (xml-semantic)
//! - Instantiatable: Registered class is not instantiatable (xml-semantic + classpath)
//! - InnerclassSeparator: Inner classes should use `$` rather than `.` (xml-semantic + classpath)
//!
//! `MissingClass` runs both with and without a classpath: without one it stays silent on
//! packages where the project declares no classes (or where Java sources live), so libraries are
//! never false-positived. When a classpath is provided (`!p.classpath.is_empty()`), `Instantiatable`
//! and `InnerclassSeparator` also check resolved project and library classes on the first XML
//! reference to each class (`fqcn`), matching `MissingClassDetector`'s `checkedClasses` cache:
//! visibility, staticness of inner classes, default/no-arg/`@javax.inject.Inject` constructors,
//! `$` vs `.` inner class separator, and expected parent class (`Activity`, `Service`,
//! `BroadcastReceiver`, `ContentProvider`, `Application`, `Fragment`/`androidx`/`v4`, `View`,
//! `Drawable`, `Transition`, `PathMotion`).

use super::types::Typed;
use crate::classpath::{callable_flags, class_flags as cp_class_flags, ClassKind, Classpath};
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind, NONE};
use crate::sem::ty;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static MISSING: RuleMeta = RuleMeta {
    id: "MissingClass",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["MissingRegistered"],
};

pub static INSTANTIATABLE: RuleMeta = RuleMeta {
    id: "Instantiatable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static INNERCLASS: RuleMeta = RuleMeta {
    id: "InnerclassSeparator",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING, &INSTANTIATABLE, &INNERCLASS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A class named by an XML file, at the reference:
/// - `a`: the fully qualified name as lint reports it (`test.pkg.Outer$Inner` or `test.pkg.Outer.Inner`)
/// - `b`: the lookup name (`$` replaced with `.`)
/// - `c`: the raw attribute/tag text as written in XML (e.g. `.Outer.Inner` or `test.pkg.Outer.Inner`)
/// - `n`: packed `(target_kind) | (check_instantiatable << 4) | (expected_parent << 8)`
const REF: u16 = 1;

/// A Kotlin file's facade class (its top-level functions and properties): `a` the fully
/// qualified name, `FileKt` or the `@file:JvmName` one.
const FACADE: u16 = 2;

/// Resolved Kotlin classifier info from `Sem` for `Instantiatable` / `InnerclassSeparator`:
/// - `a`: lookup FQ name (`test.pkg.Outer.Inner`)
/// - `b`: internal FQ name with `$` for nested classes (`test.pkg.Outer$Inner`)
/// - `c`: comma-separated supertype FQs from `Sem::lin`
/// - `n`: packed `CLASS_INFO_*` flags
const PROJ_CLASS: u16 = 3;

const CI_PRIVATE: u64 = 1 << 0;
const CI_NESTED: u64 = 1 << 1;
const CI_STATIC: u64 = 1 << 2;
const CI_ANNOTATION: u64 = 1 << 3;
const CI_HAS_IMPLICIT_CTOR: u64 = 1 << 4;
const CI_HAS_INJECT_CTOR: u64 = 1 << 5;
const CI_HAS_PUBLIC_ZERO_CTOR: u64 = 1 << 6;
const CI_HAS_PRIVATE_ZERO_CTOR: u64 = 1 << 7;
const CI_SUPERS_COMPLETE: u64 = 1 << 8;

const TARGET_SHIFT: u64 = 0;
const TARGET_MASK: u64 = 0xF;
const CHECK_INST_BIT: u64 = 1 << 4;
const PARENT_SHIFT: u64 = 8;
const PARENT_MASK: u64 = 0xF;

const TARGETS: &[&str] = &[
    "manifest",
    "layout file",
    "preference header file",
    "analytics file",
    "drawable file",
    "menu file",
    "transition file",
];

const PARENT_NONE: u64 = 0;
const PARENT_APPLICATION: u64 = 1;
const PARENT_ACTIVITY: u64 = 2;
const PARENT_SERVICE: u64 = 3;
const PARENT_RECEIVER: u64 = 4;
const PARENT_PROVIDER: u64 = 5;
const PARENT_FRAGMENT: u64 = 6;
const PARENT_VIEW: u64 = 7;
const PARENT_DRAWABLE: u64 = 8;
const PARENT_TRANSITION: u64 = 9;
const PARENT_PATH_MOTION: u64 = 10;

fn expected_parent_fq(code: u64) -> Option<&'static str> {
    Some(match code {
        PARENT_APPLICATION => "android.app.Application",
        PARENT_ACTIVITY => "android.app.Activity",
        PARENT_SERVICE => "android.app.Service",
        PARENT_RECEIVER => "android.content.BroadcastReceiver",
        PARENT_PROVIDER => "android.content.ContentProvider",
        PARENT_FRAGMENT => "android.app.Fragment",
        PARENT_VIEW => "android.view.View",
        PARENT_DRAWABLE => "android.graphics.drawable.Drawable",
        PARENT_TRANSITION => "android.transition.Transition",
        PARENT_PATH_MOTION => "android.transition.PathMotion",
        _ => return None,
    })
}

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
    lib_cache: Option<PathBuf>,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
        self.lib_cache = cfg.lib_cache.map(PathBuf::from);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::File]
    }

    /// A file with top-level functions or properties compiles to a facade class that
    /// `findClass` finds (`UtilsKt`, or the name `@file:JvmName` gives it).
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if f.script || !tree.children(n).any(|c| matches!(tree.k(c), K::Fun | K::Property)) {
            return;
        }
        let jvm_name = tree.child(n, K::FileAnnotationList).and_then(|l| {
            tree.children(l).filter(|&a| tree.k(a) == K::AnnotationEntry).find_map(|a| {
                let ty = tree.child(a, K::TypeReference)?;
                if !matches!(f.text(ty), b"JvmName" | b"kotlin.jvm.JvmName") {
                    return None;
                }
                let arg = tree.descendants(a).find(|&d| tree.k(d) == K::LiteralStringEntry)?;
                Some(f.text(arg))
            })
        });
        let mut fq = super::super::android::package_name(f).to_vec();
        if !fq.is_empty() {
            fq.push(b'.');
        }
        match jvm_name {
            Some(name) => fq.extend_from_slice(name),
            None => {
                let file = f.path.rsplit('/').next().unwrap_or(f.path);
                let stem = file.strip_suffix(".kt").unwrap_or(file);
                let mut chars = stem.chars();
                if let Some(c) = chars.next() {
                    fq.extend(c.to_uppercase().to_string().bytes());
                }
                fq.extend_from_slice(chars.as_str().as_bytes());
                fq.extend_from_slice(b"Kt");
            }
        }
        out.fact(FACADE, n, 0, &fq, b"", b"", 0);
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || (!out.is_enabled(&INSTANTIATABLE) && !out.is_enabled(&INNERCLASS)) {
            return;
        }
        let fs = cx.sem.fs;
        let pkg = &*fs.package;
        let f = cx.f;
        let tree = f.tree;

        for (idx, d) in fs.decls.iter().enumerate() {
            if !matches!(
                d.kind,
                DeclKind::Class
                    | DeclKind::Object
                    | DeclKind::Companion
                    | DeclKind::Interface
                    | DeclKind::EnumClass
                    | DeclKind::AnnotationClass
            ) || d.fq.is_empty()
            {
                continue;
            }
            let is_nested = d.parent != NONE;
            // Top-level Kotlin `private class` compiles to package-private in JVM (`isPrivate` = false).
            let is_private = is_nested && (d.flags & flag::PRIVATE != 0);
            let is_static = !is_nested || d.kind != DeclKind::Class || (d.flags & flag::INNER == 0);
            let is_annotation = d.kind == DeclKind::AnnotationClass;

            let mut flags = 0u64;
            if is_private {
                flags |= CI_PRIVATE;
            }
            if is_nested {
                flags |= CI_NESTED;
            }
            if is_static {
                flags |= CI_STATIC;
            }
            if is_annotation {
                flags |= CI_ANNOTATION;
            }

            match d.kind {
                DeclKind::Object | DeclKind::Companion | DeclKind::EnumClass => {
                    flags |= CI_HAS_PRIVATE_ZERO_CTOR;
                }
                DeclKind::Interface | DeclKind::AnnotationClass => {}
                DeclKind::Class => {
                    let mut any_ctor = false;
                    for &c_idx in &d.children {
                        let cd = &fs.decls[c_idx as usize];
                        if cd.kind != DeclKind::Ctor {
                            continue;
                        }
                        any_ctor = true;
                        let ctor_node = cd.node;
                        if ctor_node < tree.len() && has_javax_inject(cx, idx, ctor_node) {
                            flags |= CI_HAS_INJECT_CTOR;
                        }
                        let is_primary = ctor_node < tree.len() && tree.k(ctor_node) == K::PrimaryConstructor;
                        let has_jvm_overloads = ctor_node < tree.len() && has_jvm_overloads(cx, idx, ctor_node);
                        let zero_arg = cd.params.is_empty()
                            || ((is_primary || has_jvm_overloads) && cd.params.iter().all(|p| p.has_default));
                        if zero_arg {
                            if cd.flags & flag::PRIVATE != 0 {
                                flags |= CI_HAS_PRIVATE_ZERO_CTOR;
                            } else {
                                flags |= CI_HAS_PUBLIC_ZERO_CTOR;
                            }
                        }
                    }
                    if !any_ctor {
                        flags |= CI_HAS_IMPLICIT_CTOR;
                    }
                }
                _ => {}
            }

            let lin = cx.sem.lin(&d.fq);
            if lin.complete {
                flags |= CI_SUPERS_COMPLETE;
            }
            let mut supers = Vec::new();
            for t in lin.items.iter() {
                if let Some(fq) = ty::fq_of(t) {
                    if !supers.is_empty() {
                        supers.push(b',');
                    }
                    supers.extend_from_slice(fq.as_bytes());
                }
            }

            let internal = if is_nested {
                let rel = if pkg.is_empty() {
                    &*d.fq
                } else {
                    d.fq.strip_prefix(pkg).unwrap_or(&d.fq).trim_start_matches('.')
                };
                let dollar = rel.replace('.', "$");
                if pkg.is_empty() {
                    dollar
                } else {
                    format!("{pkg}.{dollar}")
                }
            } else {
                d.fq.to_string()
            };

            out.fact(PROJ_CLASS, d.node, 0, d.fq.as_bytes(), internal.as_bytes(), &supers, flags);
        }
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Values, XmlKind::Layout, XmlKind::Xml, XmlKind::Drawable, XmlKind::Menu, XmlKind::Transition]
    }

    fn elements(&self) -> &'static [&'static str] {
        ALL
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name(e);
        match f.kind {
            XmlKind::Manifest => {
                let expected = match tag {
                    b"application" => PARENT_APPLICATION,
                    b"activity" => PARENT_ACTIVITY,
                    b"service" => PARENT_SERVICE,
                    b"receiver" => PARENT_RECEIVER,
                    b"provider" => PARENT_PROVIDER,
                    _ => return,
                };
                let Some(a) = attr_ns(f, e, ANDROID_URI, b"name") else { return };
                let pkg = f.root().and_then(|r| f.attr(r, b"package")).map(|p| f.value(p).into_owned());
                let value = f.value(a);
                if value.windows(2).any(|w| w == b"${") {
                    // A manifest placeholder: lint resolves it from the build.
                    return;
                }
                if pkg.is_none() && value.iter().position(|&b| b == b'.').is_none_or(|i| i == 0) {
                    // A relative name and the Gradle namespace: not known to greenlight.
                    return;
                }
                note(f, e, Some(a), pkg.as_deref(), &value, true, expected, out);
            }
            XmlKind::Values => {
                if tag == b"string" && f.path.ends_with("analytics.xml") {
                    if let Some(a) = f.attr(e, b"name") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, false, PARENT_NONE, out);
                    }
                }
            }
            XmlKind::Layout => {
                if tag.iter().position(|&b| b == b'.').is_some_and(|i| i > 0) {
                    note(f, e, None, None, tag, false, PARENT_VIEW, out);
                } else if tag == b"view" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, false, PARENT_VIEW, out);
                    }
                } else if tag == b"fragment" {
                    if let Some(a) = attr_ns(f, e, ANDROID_URI, b"name").or_else(|| f.attr(e, b"class")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, true, PARENT_FRAGMENT, out);
                    }
                }
            }
            XmlKind::Drawable => {
                if tag.iter().position(|&b| b == b'.').is_some_and(|i| i > 0) {
                    note(f, e, None, None, tag, false, PARENT_NONE, out);
                } else if tag == b"drawable" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, false, PARENT_DRAWABLE, out);
                    }
                }
            }
            XmlKind::Transition => {
                if tag == b"transition" || tag == b"pathMotion" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        let expected = if tag == b"transition" { PARENT_TRANSITION } else { PARENT_PATH_MOTION };
                        note(f, e, Some(a), None, &v, false, expected, out);
                    }
                }
            }
            XmlKind::Xml => {
                if tag == b"header" {
                    if let Some(a) = attr_ns(f, e, ANDROID_URI, b"fragment") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, true, PARENT_FRAGMENT, out);
                    }
                }
            }
            XmlKind::Menu => {
                if tag == b"item" {
                    if let Some(a) = attr_ns(f, e, AUTO_URI, b"actionViewClass").or_else(|| attr_ns(f, e, ANDROID_URI, b"actionViewClass")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, false, PARENT_VIEW, out);
                    }
                    if let Some(a) = attr_ns(f, e, AUTO_URI, b"actionProviderClass").or_else(|| attr_ns(f, e, ANDROID_URI, b"actionProviderClass")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, false, PARENT_NONE, out);
                    }
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let refs_raw = p.own(REF);
        if refs_raw.is_empty() {
            return;
        }
        // Order references by lint's file visiting order (`AndroidManifest.xml`, then `res/`),
        // then offset, so first-reference deduplication matches `MissingClassDetector`.
        let mut refs: Vec<&Fact> = refs_raw.iter().collect();
        refs.sort_by_key(|r| (p.lint_rank(r.file), r.off));

        // The project's classes per module, and the packages its Kotlin code declares classes in.
        let n = p.module_info.len().max(p.modules.len()).max(1);
        let mut by_module: Vec<HashSet<&[u8]>> = vec![Default::default(); n];
        let mut packages: HashSet<&[u8]> = Default::default();
        // In lint's command-line layout (no Gradle build) nothing is a test source.
        let gradle = !p.modules.is_empty();
        for c in p.core(core::CLASS) {
            if gradle && p.in_test_sources(c.file) {
                continue;
            }
            let fq = p.s(c.a);
            let simple = p.s(c.b);
            let pkg_len = if c.n & class_flags::NESTED != 0 { package_of(fq).len() } else { fq.len().saturating_sub(simple.len() + 1) };
            packages.insert(&fq[..pkg_len.min(fq.len())]);
            let m = (p.module(c.file) as usize).min(n - 1);
            by_module[m].insert(fq);
        }
        for c in p.own(FACADE) {
            if gradle && p.in_test_sources(c.file) {
                continue;
            }
            let m = (p.module(c.file) as usize).min(n - 1);
            by_module[m].insert(p.s(c.a));
        }

        let has_cp = !self.classpath.is_empty();
        let mut proj_info: Vec<HashMap<&str, ProjClassInfo<'_>>> = vec![Default::default(); n];
        if has_cp {
            for c in p.own(PROJ_CLASS) {
                if gradle && p.in_test_sources(c.file) {
                    continue;
                }
                let m = (p.module(c.file) as usize).min(n - 1);
                let supers: Vec<&str> = p.str(c.c).split(',').filter(|s| !s.is_empty()).collect();
                proj_info[m].insert(
                    p.str(c.a),
                    ProjClassInfo {
                        internal: p.str(c.b),
                        supers,
                        flags: c.n,
                    },
                );
            }
            for c in p.own(FACADE) {
                if gradle && p.in_test_sources(c.file) {
                    continue;
                }
                let m = (p.module(c.file) as usize).min(n - 1);
                let fq = p.str(c.a);
                proj_info[m].entry(fq).or_insert(ProjClassInfo {
                    internal: fq,
                    supers: Vec::new(),
                    flags: CI_STATIC | CI_SUPERS_COMPLETE,
                });
            }
        }

        let mut cp: Option<Classpath> = None;
        let mut checked: HashMap<&str, bool> = HashMap::new();

        for r in refs {
            let fqcn = p.str(r.a);
            let lookup_bytes = p.s(r.b);
            let lookup = p.str(r.b);
            let raw_name = p.str(r.c);
            let target_idx = ((r.n >> TARGET_SHIFT) & TARGET_MASK) as usize;
            let target = TARGETS.get(target_idx).copied().unwrap_or("manifest");
            let check_inst = (r.n & CHECK_INST_BIT) != 0;
            let expected_parent = expected_parent_fq((r.n >> PARENT_SHIFT) & PARENT_MASK);

            if let Some(&exists) = checked.get(fqcn) {
                if !exists {
                    report_missing(p, &packages, r, fqcn, lookup_bytes, target, out);
                }
                continue;
            }

            let module = (p.module(r.file) as usize).min(n - 1);
            let (visible, unsure) = if gradle { visible_modules(p, module, n) } else { (vec![true; n], false) };

            // First look up in project Kotlin classes (including Companion / facades).
            let mut found_proj: Option<&ProjClassInfo<'_>> = None;
            if has_cp {
                for (m, map) in proj_info.iter().enumerate() {
                    if (unsure || visible[m]) && map.contains_key(lookup) {
                        found_proj = map.get(lookup);
                        break;
                    }
                }
            }

            if let Some(info) = found_proj {
                checked.insert(fqcn, true);
                if check_inst && out.is_enabled(&INSTANTIATABLE) {
                    check_proj_instantiatable(r, fqcn, info, out);
                }
                if out.is_enabled(&INNERCLASS) {
                    check_inner_separator(r, lookup, raw_name, info.internal, (info.flags & CI_NESTED) != 0, out);
                }
                if let Some(exp) = expected_parent {
                    if out.is_enabled(&INSTANTIATABLE) {
                        check_proj_expected_parent(r, lookup, info, exp, out);
                    }
                }
                continue;
            }

            if !has_cp {
                let found_basic = by_module.iter().enumerate().any(|(m, classes)| (unsure || visible[m]) && classes.contains(lookup_bytes))
                    || lookup_bytes.strip_suffix(b".Companion").is_some_and(|outer| by_module.iter().any(|classes| classes.contains(outer)));
                if found_basic {
                    checked.insert(fqcn, true);
                    continue;
                }
            }

            // Not in project Kotlin classes: if classpath is available, try library classes.
            if has_cp {
                let cp_ref = cp.get_or_insert_with(|| Classpath::open_cached(&self.classpath, self.lib_cache.as_deref()));
                if let Some(lib_cls) = cp_ref.class(lookup) {
                    checked.insert(fqcn, true);
                    let (is_nested, internal) = lib_nested_info(cp_ref, lookup);
                    if check_inst && out.is_enabled(&INSTANTIATABLE) {
                        check_lib_instantiatable(cp_ref, r, fqcn, lookup, &lib_cls, is_nested, out);
                    }
                    if out.is_enabled(&INNERCLASS) {
                        check_inner_separator(r, lookup, raw_name, &internal, is_nested, out);
                    }
                    if let Some(exp) = expected_parent {
                        if out.is_enabled(&INSTANTIATABLE) {
                            check_lib_expected_parent(cp_ref, r, lookup, &lib_cls, exp, out);
                        }
                    }
                    continue;
                }
            }

            // Not found anywhere: either missing or skipped because of unknown package / Java source.
            if !packages.contains(package_of(lookup_bytes)) || p.java_may_declare(lookup_bytes) {
                checked.insert(fqcn, true);
                continue;
            }
            checked.insert(fqcn, false);
            let msg = format!("Class referenced in the {target}, `{fqcn}`, was not found in the project or the libraries");
            out.report(&MISSING, r, msg);
        }

        if let Some(cp) = cp {
            let _ = cp.save();
        }
    }
}

fn report_missing(p: &Project, packages: &HashSet<&[u8]>, r: &Fact, fqcn: &str, lookup: &[u8], target: &str, out: &mut ProjectSink) {
    if !packages.contains(package_of(lookup)) || p.java_may_declare(lookup) {
        return;
    }
    let msg = format!("Class referenced in the {target}, `{fqcn}`, was not found in the project or the libraries");
    out.report(&MISSING, r, msg);
}

#[derive(Clone)]
struct ProjClassInfo<'a> {
    internal: &'a str,
    supers: Vec<&'a str>,
    flags: u64,
}

fn has_javax_inject(cx: &mut Typed, decl_idx: usize, ctor_node: u32) -> bool {
    let ctx = cx.sem.decl_ctx((cx.sem.w.file_index(cx.sem.fs.file).unwrap_or(0), decl_idx as u32), false);
    for a in cx.f.annotations(ctor_node) {
        if let Some(tr) = cx.f.tree.child(a, K::TypeReference) {
            let name = cx.f.text_str(tr).split('<').next().unwrap_or("").trim();
            if name == "javax.inject.Inject" || ty::fq_of(&cx.sem.resolve_text(name, &ctx)) == Some("javax.inject.Inject") {
                return true;
            }
        }
    }
    false
}

fn has_jvm_overloads(cx: &mut Typed, decl_idx: usize, ctor_node: u32) -> bool {
    let ctx = cx.sem.decl_ctx((cx.sem.w.file_index(cx.sem.fs.file).unwrap_or(0), decl_idx as u32), false);
    for a in cx.f.annotations(ctor_node) {
        if let Some(tr) = cx.f.tree.child(a, K::TypeReference) {
            let name = cx.f.text_str(tr).split('<').next().unwrap_or("").trim();
            if name == "JvmOverloads"
                || name == "kotlin.jvm.JvmOverloads"
                || ty::fq_of(&cx.sem.resolve_text(name, &ctx)) == Some("kotlin.jvm.JvmOverloads")
            {
                return true;
            }
        }
    }
    false
}

fn check_proj_instantiatable(r: &Fact, fqcn: &str, info: &ProjClassInfo<'_>, out: &mut ProjectSink) {
    if info.flags & CI_PRIVATE != 0 {
        out.report(&INSTANTIATABLE, r, format!("This class should be public (`{fqcn}`)"));
    } else if (info.flags & CI_NESTED != 0) && (info.flags & CI_STATIC == 0) {
        out.report(&INSTANTIATABLE, r, format!("This inner class should be static (`{fqcn}`)"));
    } else if info.flags & (CI_HAS_IMPLICIT_CTOR | CI_HAS_INJECT_CTOR | CI_HAS_PUBLIC_ZERO_CTOR) != 0 {
    } else if info.flags & CI_HAS_PRIVATE_ZERO_CTOR != 0 {
        out.report(&INSTANTIATABLE, r, format!("The default constructor must be public in `{fqcn}`"));
    } else {
        out.report(
            &INSTANTIATABLE,
            r,
            format!("This class should provide a default constructor (a public constructor with no arguments) (`{fqcn}`)"),
        );
    }
}

fn check_proj_expected_parent(r: &Fact, lookup: &str, info: &ProjClassInfo<'_>, expected: &str, out: &mut ProjectSink) {
    if info.flags & CI_ANNOTATION != 0 || info.flags & CI_SUPERS_COMPLETE == 0 {
        return;
    }
    let inherits = if expected == "android.app.Fragment" {
        info.supers.iter().any(|s| {
            matches!(*s, "android.app.Fragment" | "android.support.v4.app.Fragment" | "androidx.fragment.app.Fragment")
        })
    } else {
        info.supers.iter().any(|s| *s == expected)
    };
    if inherits {
        return;
    }
    let simple = lookup.rsplit('.').next().unwrap_or(lookup);
    let msg = if expected.contains("Fragment") {
        format!("`{simple}` must be a fragment")
    } else {
        format!("`{simple}` must extend {expected}")
    };
    out.report(&INSTANTIATABLE, r, msg);
}

fn lib_nested_info(cp: &Classpath, lookup: &str) -> (bool, String) {
    let mut parts: Vec<&str> = lookup.split('.').collect();
    let mut split_idx = parts.len();
    while split_idx > 1 {
        let prefix = parts[..split_idx - 1].join(".");
        let last = parts[split_idx - 1];
        if let Some(outer) = cp.class(&prefix) {
            if outer.nested.iter().any(|n| &**n == last) {
                split_idx -= 1;
                continue;
            }
        }
        break;
    }
    if split_idx == parts.len() {
        return (false, lookup.to_string());
    }
    let pkg_part = parts[..split_idx - 1].join(".");
    let cls_part = parts.split_off(split_idx - 1).join("$");
    let internal = if pkg_part.is_empty() { cls_part } else { format!("{pkg_part}.{cls_part}") };
    (true, internal)
}

fn check_lib_instantiatable(
    cp: &Classpath,
    r: &Fact,
    fqcn: &str,
    lookup: &str,
    cls: &crate::classpath::Class,
    is_nested: bool,
    out: &mut ProjectSink,
) {
    let is_private = (cls.flags & cp_class_flags::PRIVATE) != 0;
    let is_static = !is_nested || cls.kind != ClassKind::Class || (cls.flags & cp_class_flags::INNER == 0);
    if is_private {
        out.report(&INSTANTIATABLE, r, format!("This class should be public (`{fqcn}`)"));
        return;
    }
    if is_nested && !is_static {
        out.report(&INSTANTIATABLE, r, format!("This inner class should be static (`{fqcn}`)"));
        return;
    }
    let ctors: Vec<(usize, &crate::classpath::Callable)> = cls
        .members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.kind == crate::classpath::CallableKind::Ctor)
        .collect();
    if ctors.is_empty() {
        if matches!(cls.kind, ClassKind::EnumClass | ClassKind::Object | ClassKind::CompanionObject) {
            out.report(&INSTANTIATABLE, r, format!("The default constructor must be public in `{fqcn}`"));
            return;
        }
        // Interfaces, annotation classes, or synthetic classes with no constructors cannot be instantiated.
        if !matches!(cls.kind, ClassKind::Interface | ClassKind::AnnotationClass)
            && (cls.flags & cp_class_flags::ABSTRACT == 0)
            && (cls.flags & cp_class_flags::PUBLIC != 0)
        {
            return;
        }
        out.report(
            &INSTANTIATABLE,
            r,
            format!("This class should provide a default constructor (a public constructor with no arguments) (`{fqcn}`)"),
        );
        return;
    }
    if let Some(anns) = cp.class_anns(lookup) {
        for (mi, _) in &ctors {
            if let Some(Some(ma)) = anns.members.get(*mi) {
                if ma.anns.iter().any(|a| &*a.fq == "javax.inject.Inject") {
                    return;
                }
            }
        }
    }
    for (_, c) in &ctors {
        if c.params.is_empty() {
            if (c.flags & callable_flags::PRIVATE) != 0 {
                out.report(&INSTANTIATABLE, r, format!("The default constructor must be public in `{fqcn}`"));
            }
            return;
        }
    }
    out.report(
        &INSTANTIATABLE,
        r,
        format!("This class should provide a default constructor (a public constructor with no arguments) (`{fqcn}`)"),
    );
}

fn lib_inherits_from(cp: &Classpath, start_fq: &str, expected: &str) -> Option<bool> {
    let mut visited: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = vec![start_fq.to_string()];
    while let Some(cur) = stack.pop() {
        if cur == expected {
            return Some(true);
        }
        if !visited.insert(cur.clone()) {
            continue;
        }
        let Some(cls) = cp.class(&cur) else {
            return None;
        };
        for sup in &cls.supertypes {
            if let Some(sfq) = ty::fq_of(sup) {
                if sfq != cur {
                    stack.push(sfq.to_string());
                }
            }
        }
    }
    Some(false)
}

fn check_lib_expected_parent(
    cp: &Classpath,
    r: &Fact,
    lookup: &str,
    cls: &crate::classpath::Class,
    expected: &str,
    out: &mut ProjectSink,
) {
    if cls.kind == ClassKind::AnnotationClass {
        return;
    }
    let inherits = if expected == "android.app.Fragment" {
        match (
            lib_inherits_from(cp, lookup, "android.app.Fragment"),
            lib_inherits_from(cp, lookup, "android.support.v4.app.Fragment"),
            lib_inherits_from(cp, lookup, "androidx.fragment.app.Fragment"),
        ) {
            (Some(true), _, _) | (_, Some(true), _) | (_, _, Some(true)) => Some(true),
            (Some(false), Some(false), Some(false)) => Some(false),
            _ => None,
        }
    } else {
        lib_inherits_from(cp, lookup, expected)
    };
    if inherits != Some(false) {
        return;
    }
    let simple = lookup.rsplit('.').next().unwrap_or(lookup);
    let msg = if expected.contains("Fragment") {
        format!("`{simple}` must be a fragment")
    } else {
        format!("`{simple}` must extend {expected}")
    };
    out.report(&INSTANTIATABLE, r, msg);
}

fn check_inner_separator(r: &Fact, lookup: &str, raw_name: &str, internal: &str, is_nested: bool, out: &mut ProjectSink) {
    let simple = lookup.rsplit('.').next().unwrap_or("");
    if !is_nested || simple.is_empty() || raw_name.contains('$') {
        return;
    }
    if internal.len() < raw_name.len() {
        return;
    }
    let fixed = &internal[internal.len() - raw_name.len()..];
    out.report(
        &INNERCLASS,
        r,
        format!("Use '$' instead of '.' for inner classes; replace \"{raw_name}\" with \"{fixed}\""),
    );
}

/// `getAttributeNodeNS(uri, name)`.
fn attr_ns<'a>(f: &'a XmlFile, e: u32, uri: &[u8], local: &[u8]) -> Option<&'a Attr> {
    f.attr_uri(e, uri, local)
}

/// `checkClassReference` up to the lookup: the name lint looks for, noted where it would report.
#[allow(clippy::too_many_arguments)]
fn note(f: &XmlFile, e: u32, a: Option<&Attr>, pkg: Option<&[u8]>, class_name: &[u8], check_inst: bool, expected_parent: u64, out: &mut Sink) {
    if class_name.is_empty() {
        return;
    }
    let dot = class_name.iter().position(|&b| b == b'.');
    let mut fqcn: Vec<u8> = Vec::new();
    match dot {
        Some(i) if i > 0 => fqcn.extend_from_slice(class_name),
        _ => {
            let Some(pkg) = pkg else { return };
            fqcn.extend_from_slice(pkg);
            if dot != Some(0) {
                fqcn.push(b'.');
            }
            fqcn.extend_from_slice(class_name);
        }
    }
    if fqcn.starts_with(b"android.") || fqcn.starts_with(b"com.android.internal.") {
        return;
    }
    let lookup: Vec<u8> = fqcn.iter().map(|&b| if b == b'$' { b'.' } else { b }).collect();
    // `reportMissing`: what the file is, from its folder's resource type.
    let target_idx: u64 = match f.kind {
        XmlKind::Manifest => 0,
        XmlKind::Layout => 1,
        XmlKind::Xml => 2,
        XmlKind::Values => 3,
        XmlKind::Drawable => 4,
        XmlKind::Menu => 5,
        XmlKind::Transition => 6,
        _ => return,
    };
    let off = match a {
        // `getValueLocation(attr)`.
        Some(a) => a.value_start,
        // `getLocation(element)`.
        None => f.elem(e).start,
    };
    let packed = (target_idx << TARGET_SHIFT)
        | (if check_inst { CHECK_INST_BIT } else { 0 })
        | ((expected_parent & PARENT_MASK) << PARENT_SHIFT);
    out.fact(REF, e, off, &fqcn, &lookup, class_name, packed);
}

/// The package of a class name: up to the last `.` before the first segment that starts with an
/// upper-case letter (`a.b.Outer.Inner` → `a.b`), else up to the last `.`.
fn package_of(fq: &[u8]) -> &[u8] {
    let mut start = 0;
    for (i, seg) in fq.split(|&b| b == b'.').enumerate() {
        if i > 0 && seg.first().is_some_and(|c| c.is_ascii_uppercase()) {
            return &fq[..start.max(1) - 1];
        }
        start += seg.len() + 1;
    }
    match fq.iter().rposition(|&b| b == b'.') {
        Some(i) => &fq[..i],
        None => b"",
    }
}

/// The modules whose classes a module's lint run finds: itself and its dependencies, directly or
/// not; and whether that set may be incomplete (see `module_closure`).
fn visible_modules(p: &Project, module: usize, n: usize) -> (Vec<bool>, bool) {
    let (mut seen, unsure) = module_closure(p, module);
    seen.resize(n.max(seen.len()), false);
    (seen, unsure)
}

/// A module and the modules it depends on, directly or not, as far as the build scripts greenlight
/// reads say; and whether the scripts may hide some (`true`): a module of the set has no
/// `build.gradle.kts` (a Groovy script greenlight does not read), or depends on a project path that
/// greenlight cannot place. A path that names no module directory (`settings.gradle.kts` can move a
/// project with `projectDir`, and a type-safe accessor's name need not be the directory's) is
/// taken to be the one module whose directory's last part is the path's last part (compared
/// without case, `-` and `_`), if there is exactly one.
pub(super) fn module_closure(p: &Project, root: usize) -> (Vec<bool>, bool) {
    let n = p.module_info.len().max(p.modules.len());
    // Dependencies `Project::read_gradle_model` could not place, per module.
    let mut extra: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut unplaced = vec![false; n];
    let norm = |s: &str| -> String { s.chars().filter(|&c| c != '-' && c != '_').flat_map(|c| c.to_lowercase()).collect() };
    for f in p.core(core::GRADLE_DEPENDENCY) {
        let m = p.module(f.file) as usize;
        if m >= n {
            continue;
        }
        let dir = p.str(f.b).trim_start_matches(':').replace(':', "/");
        if p.modules.binary_search_by(|x| x.as_str().cmp(dir.as_str())).is_ok() {
            continue;
        }
        let last = norm(dir.rsplit('/').next().unwrap_or(""));
        let mut candidates = p.modules.iter().enumerate().filter(|(_, d)| !d.is_empty() && norm(d.rsplit('/').next().unwrap_or("")) == last);
        match (candidates.next(), candidates.next()) {
            (Some((c, _)), None) => extra[m].push(c),
            _ => unplaced[m] = true,
        }
    }
    let mut seen = vec![false; n];
    let mut unsure = false;
    let mut stack = vec![root];
    while let Some(m) = stack.pop() {
        if m >= seen.len() || seen[m] {
            continue;
        }
        seen[m] = true;
        if let Some(info) = p.module_info.get(m) {
            stack.extend(info.dependencies.iter().map(|&d| d as usize));
        }
        stack.extend(extra[m].iter().copied());
        unsure |= unplaced[m];
        if let Some(dir) = p.modules.get(m) {
            let script = if dir.is_empty() { "build.gradle.kts".to_string() } else { format!("{dir}/build.gradle.kts") };
            if p.files.binary_search_by(|f| f.rel.as_str().cmp(script.as_str())).is_err() {
                unsure = true;
            }
        }
    }
    (seen, unsure)
}
