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
//! dittomark sees the project's Kotlin classes but not the libraries, so it reports a name only when
//! no library can declare it: the name is not one of the project's classes visible from the file's
//! module (the module itself and the modules it depends on, directly or not; test sources not
//! counted; a project path that names no module directory is placed by its last part, see
//! `module_closure`; where the build scripts may still hide a dependency, such as a Groovy
//! script, any module's), and its package is
//! a package in which the project's own Kotlin code declares classes
//! (a library does not put classes into the app's packages). A typo in a library class name, or a
//! name in a package the project does not use, is therefore not reported. dittomark does not read
//! Java: a class in a package (or nested under one) where the project has Java sources is not
//! reported, since Java code may declare it (`Project::java_may_declare`). A relative name
//! (`.Main`) needs the manifest's `package` attribute; with a Gradle namespace instead, dittomark does
//! not know the package and does not report it. Names with manifest placeholders (`${…}`) are
//! skipped (lint resolves them from the build). Besides the classes, dittomark counts each Kotlin
//! file's facade class (`UtilsKt`, or its `@file:JvmName`) and takes `Outer$Companion` to be
//! there when `Outer` is the project's.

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

/// Issues of this detector that dittomark does not report, with the reason for each.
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

/// A Kotlin file's facade class (its top-level functions and properties): `a` the fully
/// qualified name, `FileKt` or the `@file:JvmName` one.
const FACADE: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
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
                    // A relative name and the Gradle namespace: not known to dittomark.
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
        for c in p.own(FACADE) {
            if gradle && p.in_test_sources(c.file) {
                continue;
            }
            let m = (p.module(c.file) as usize).min(n - 1);
            by_module[m].insert(p.s(c.a));
        }
        for r in refs {
            let lookup = p.s(r.b);
            // `Outer$Companion`: an unnamed companion object, which the project's classes do not
            // list; taken to be there when the outer class is the project's.
            if let Some(outer) = lookup.strip_suffix(b".Companion") {
                if by_module.iter().any(|classes| classes.contains(outer)) {
                    continue;
                }
            }
            let module = (p.module(r.file) as usize).min(n - 1);
            let (visible, unsure) = if gradle { visible_modules(p, module, n) } else { (vec![true; n], false) };
            // Where the build may hide a dependency, a class of any module may be the one found.
            if by_module.iter().enumerate().any(|(m, classes)| (unsure || visible[m]) && classes.contains(lookup)) {
                continue;
            }
            // Under a package of the project's own: no library declares it.
            if !packages.contains(package_of(lookup)) {
                continue;
            }
            // dittomark does not read Java: where Java code may declare the class, say nothing.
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
/// not; and whether that set may be incomplete (see `module_closure`).
fn visible_modules(p: &Project, module: usize, n: usize) -> (Vec<bool>, bool) {
    let (mut seen, unsure) = module_closure(p, module);
    seen.resize(n.max(seen.len()), false);
    (seen, unsure)
}

/// A module and the modules it depends on, directly or not, as far as the build scripts dittomark
/// reads say; and whether the scripts may hide some (`true`): a module of the set has no
/// `build.gradle.kts` (a Groovy script dittomark does not read), or depends on a project path that
/// dittomark cannot place. A path that names no module directory (`settings.gradle.kts` can move a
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
