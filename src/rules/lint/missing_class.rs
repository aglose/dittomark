//! lint's `MissingClassDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingClassDetector.kt`.
//! Issues:
//! - MissingClass: Missing registered class (xml-semantic)
//!
//! lint looks up every class an XML file names (manifest components, custom view tags and
//! `<view class>`, `<fragment>`, drawable classes, transitions, preference headers, menu action
//! views and providers, analytics strings) with `evaluator.findClass`, which sees the module's
//! sources and everything on its classpath, and reports the names it cannot find.
//!
//! lintel sees the project's Kotlin classes but not the libraries, so it reports a name only when
//! no library can declare it: the name is not one of the project's classes visible from the file's
//! module (the module itself and the modules it depends on, directly or not; test sources not
//! counted), and its package is a package in which the project's own Kotlin code declares classes
//! (a library does not put classes into the app's packages). A typo in a library class name, or a
//! name in a package the project does not use, is therefore not reported. lintel does not read
//! Java: a class in a package (or nested under one) where the project has Java sources is not
//! reported, since Java code may declare it (`Project::java_may_declare`). A relative name
//! (`.Main`) needs the manifest's `package` attribute; with a Gradle namespace instead, lintel does
//! not know the package and does not report it. Names with manifest placeholders (`${…}`) are
//! skipped (lint resolves them from the build).

use crate::rules::prelude::*;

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

pub static ISSUES: &[&RuleMeta] = &[&MISSING];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "Instantiatable",
        "needs the referenced class's supertypes up to the platform class (through libraries) and the JVM constructors Kotlin generates",
    ),
    (
        "InnerclassSeparator",
        "needs to know the referenced class is nested also when a library declares it, and lint reports it only at the first reference per run (a cache)",
    ),
];

/// A class named by an XML file, at the reference: `a` the fully qualified name as lint reports
/// it, `b` the name looked up (`$` as `.`), `c` what the file is ("manifest", "layout file", …).
const REF: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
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
                if !matches!(tag, b"application" | b"activity" | b"service" | b"receiver" | b"provider") {
                    return;
                }
                let Some(a) = attr_ns(f, e, ANDROID_URI, b"name") else { return };
                let pkg = f.root().and_then(|r| f.attr(r, b"package")).map(|p| f.value(p).into_owned());
                let value = f.value(a);
                if value.windows(2).any(|w| w == b"${") {
                    // A manifest placeholder: lint resolves it from the build.
                    return;
                }
                if pkg.is_none() && value.iter().position(|&b| b == b'.').is_none_or(|i| i == 0) {
                    // A relative name and the Gradle namespace: not known to lintel.
                    return;
                }
                note(f, e, Some(a), pkg.as_deref(), &value, out);
            }
            XmlKind::Values => {
                if tag == b"string" && f.path.ends_with("analytics.xml") {
                    if let Some(a) = f.attr(e, b"name") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                }
            }
            XmlKind::Layout => {
                if tag.iter().position(|&b| b == b'.').is_some_and(|i| i > 0) {
                    note(f, e, None, None, tag, out);
                } else if tag == b"view" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                } else if tag == b"fragment" {
                    if let Some(a) = attr_ns(f, e, ANDROID_URI, b"name").or_else(|| f.attr(e, b"class")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                }
            }
            XmlKind::Drawable => {
                if tag.iter().position(|&b| b == b'.').is_some_and(|i| i > 0) {
                    note(f, e, None, None, tag, out);
                } else if tag == b"drawable" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                }
            }
            XmlKind::Transition => {
                if tag == b"transition" || tag == b"pathMotion" {
                    if let Some(a) = f.attr(e, b"class") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                }
            }
            XmlKind::Xml => {
                if tag == b"header" {
                    if let Some(a) = attr_ns(f, e, ANDROID_URI, b"fragment") {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                }
            }
            XmlKind::Menu => {
                if tag == b"item" {
                    if let Some(a) = attr_ns(f, e, AUTO_URI, b"actionViewClass").or_else(|| attr_ns(f, e, ANDROID_URI, b"actionViewClass")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
                    }
                    if let Some(a) = attr_ns(f, e, AUTO_URI, b"actionProviderClass").or_else(|| attr_ns(f, e, ANDROID_URI, b"actionProviderClass")) {
                        let v = f.value(a).into_owned();
                        note(f, e, Some(a), None, &v, out);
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
        let refs = p.own(REF);
        if refs.is_empty() {
            return;
        }
        // The project's classes per module, and the packages its Kotlin code declares classes in.
        let n = p.module_info.len().max(p.modules.len()).max(1);
        let mut by_module: Vec<std::collections::HashSet<&[u8]>> = vec![Default::default(); n];
        let mut packages: std::collections::HashSet<&[u8]> = Default::default();
        // In lint's command-line layout (no Gradle build) nothing is a test source.
        let gradle = !p.modules.is_empty();
        for c in p.core(core::CLASS) {
            if gradle && p.in_test_sources(c.file) {
                continue;
            }
            let fq = p.s(c.a);
            let simple = p.s(c.b);
            // The package: the name without the class and the classes it is nested in.
            let pkg_len = if c.n & class_flags::NESTED != 0 { package_of(fq).len() } else { fq.len().saturating_sub(simple.len() + 1) };
            packages.insert(&fq[..pkg_len.min(fq.len())]);
            let m = (p.module(c.file) as usize).min(n - 1);
            by_module[m].insert(fq);
        }
        for r in refs {
            let lookup = p.s(r.b);
            let module = (p.module(r.file) as usize).min(n - 1);
            let visible = visible_modules(p, module, n);
            if visible.iter().enumerate().any(|(m, &v)| v && by_module[m].contains(lookup)) {
                continue;
            }
            // Under a package of the project's own: no library declares it.
            if !packages.contains(package_of(lookup)) {
                continue;
            }
            // lintel does not read Java: where Java code may declare the class, say nothing.
            if p.java_may_declare(lookup) {
                continue;
            }
            let msg = format!("Class referenced in the {}, `{}`, was not found in the project or the libraries", p.str(r.c), p.str(r.a));
            out.report(&MISSING, r, msg);
        }
    }
}

/// `getAttributeNodeNS(uri, name)`.
fn attr_ns<'a>(f: &'a XmlFile, e: u32, uri: &[u8], local: &[u8]) -> Option<&'a Attr> {
    f.attr_uri(e, uri, local)
}

/// `checkClassReference` up to the lookup: the name lint looks for, noted where it would report.
fn note(f: &XmlFile, e: u32, a: Option<&Attr>, pkg: Option<&[u8]>, class_name: &[u8], out: &mut Sink) {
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
    let target: &[u8] = match f.kind {
        XmlKind::Manifest => b"manifest",
        XmlKind::Layout => b"layout file",
        XmlKind::Xml => b"preference header file",
        XmlKind::Values => b"analytics file",
        XmlKind::Drawable => b"drawable file",
        XmlKind::Menu => b"menu file",
        XmlKind::Transition => b"transition file",
        _ => return,
    };
    let off = match a {
        // `getValueLocation(attr)`.
        Some(a) => a.value_start,
        // `getLocation(element)`.
        None => f.elem(e).start,
    };
    out.fact(REF, e, off, &fqcn, &lookup, target, 0);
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
/// not.
fn visible_modules(p: &Project, module: usize, n: usize) -> Vec<bool> {
    let mut seen = vec![false; n];
    let mut stack = vec![module];
    while let Some(m) = stack.pop() {
        if m >= n || seen[m] {
            continue;
        }
        seen[m] = true;
        if let Some(info) = p.module_info.get(m) {
            stack.extend(info.dependencies.iter().map(|&d| d as usize));
        }
    }
    seen
}
