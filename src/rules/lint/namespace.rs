//! lint's `NamespaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NamespaceDetector.kt`.
//! Issues: NamespaceTypo, ResAuto, UnusedNamespace, RedundantNamespace, LibraryCustomView.
//!
//! Everything is decided from the `xmlns:` declarations: those on the document element (typos,
//! suspicious URIs, custom namespaces that nothing uses) and those repeated further in. Values
//! are the DOM's (references decoded), strings are compared as Java compares them (UTF-16 units;
//! `equalsIgnoreCase` folds `ſ`, `ı` and the Kelvin sign to ASCII letters), and the files are
//! those lint parses: every resource folder but `raw`, and manifests.
//!
//! Three things here are lint's quirks or its project model, kept because they are what lint
//! reports:
//!
//! - **Unused namespaces leak from file to file.** The detector keeps its map of custom
//!   namespaces not yet seen in use in a field and never clears it. A prefix left unused in one
//!   file is reported there, and then again in every later file of the project that declares a
//!   custom namespace of its own (until some such file uses the prefix or declares it anew): in
//!   the later file, at the line and column the stale declaration had in *its* file. "Later" is
//!   the order lint visits files in: manifests, then each `res` folder's directories by name and
//!   their files by name. So the declarations are noted as facts and the walk is replayed in
//!   `finish`.
//! - **A namespace declared again on an inner element of a layout** is reported twice: as
//!   `RedundantNamespace` by this detector, and as `UnusedNamespace` ("already declared on the
//!   root element") by `MissingPrefixDetector`, which leaves out custom views and `<fragment>`.
//!   That second finding is here because the issue is. lint makes it only while `MissingPrefix`
//!   is enabled too (the detector that makes it runs for that issue), and so does greenlight.
//! - **A custom namespace URI in a library** (`http://schemas.android.com/apk/res/<package>`) is
//!   `ResAuto` in a Gradle module and `LibraryCustomView` in a library of lint's command-line
//!   layout (`project.properties` says `android.library=true`); in an application of that layout
//!   it is neither.
//!
//! Only attributes count as uses of a prefix (an element `<foo:bar>` does not), as in lint.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static REDUNDANT_NAMESPACE: RuleMeta = RuleMeta {
    id: "RedundantNamespace",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RES_AUTO: RuleMeta = RuleMeta {
    id: "ResAuto",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static NAMESPACE_TYPO: RuleMeta = RuleMeta {
    id: "NamespaceTypo",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_NAMESPACE: RuleMeta = RuleMeta {
    id: "UnusedNamespace",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LIBRARY_CUSTOM_VIEW: RuleMeta = RuleMeta {
    id: "LibraryCustomView",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REDUNDANT_NAMESPACE, &RES_AUTO, &NAMESPACE_TYPO, &UNUSED_NAMESPACE, &LIBRARY_CUSTOM_VIEW];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// What the namespace of an application's own attributes used to start with.
const URI_PREFIX: &[u8] = b"http://schemas.android.com/apk/res/";

/// A custom namespace declared on a document element, at the declaration: `a` is the prefix.
const DECLARED: u16 = 1;
/// The same declaration, at its value.
const DECLARED_VALUE: u16 = 2;
/// One per file that has a `DECLARED`: `a` is every prefix the file's attributes use (as an
/// attribute's own prefix or as the package of a resource reference), each followed by a comma.
const USED: u16 = 3;

#[derive(Default)]
pub struct Check {
    /// Whether `MissingPrefix` is on, without which lint does not run the detector that makes the
    /// "already declared on the root element" findings.
    missing_prefix: bool,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.missing_prefix = cfg.is_id_enabled("MissingPrefix");
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // Every folder type lint parses (not `raw`, whose files lint does not read as XML, nor
        // folders of no known type), and manifests.
        &[
            XmlKind::Manifest,
            XmlKind::Layout,
            XmlKind::Values,
            XmlKind::Drawable,
            XmlKind::Mipmap,
            XmlKind::Menu,
            XmlKind::Xml,
            XmlKind::Navigation,
            XmlKind::Color,
            XmlKind::Anim,
            XmlKind::Animator,
            XmlKind::Transition,
            XmlKind::Font,
            XmlKind::Interpolator,
        ]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        let root_attrs = f.attrs(root);
        let mut custom = false;
        for a in root_attrs {
            let name = f.attr_name(a);
            if !name.starts_with(b"xmlns:") {
                continue;
            }
            let value = f.value(a);
            let value: &[u8] = &value;
            if value == ANDROID_URI {
                if name == b"xmlns:tools" || name == b"xmlns:app" {
                    out.report_value(&NAMESPACE_TYPO, root, a, "Suspicious namespace and prefix combination");
                }
                continue;
            }
            if value.starts_with(URI_PREFIX) {
                custom = true;
                out.fact(DECLARED, root, a.name_start, &name[6..], b"", b"", 0);
                out.fact(DECLARED_VALUE, root, a.value_start, b"", b"", b"", 0);
            } else if value.starts_with(b"urn:") {
                continue;
            } else if !value.starts_with(b"http://") {
                // A file in `xml` may be any document, with any schema.
                if f.kind != XmlKind::Xml {
                    out.report_value(&NAMESPACE_TYPO, root, a, "Suspicious namespace: should start with `http://`");
                }
                continue;
            } else if value != AUTO_URI && value.starts_with(b"http://schemas.android.com/") && value.windows(4).any(|w| w == b"auto") {
                out.report_value(&RES_AUTO, root, a, "Suspicious namespace: Did you mean `http://schemas.android.com/apk/res-auto`?");
            } else if value == TOOLS_URI && (name == b"xmlns:android" || name == b"xmlns:app") {
                out.report_value(&NAMESPACE_TYPO, root, a, "Suspicious namespace and prefix combination");
            }
            typo(root, a, name, value, out);
        }

        // Declarations on inner elements. Attributes are one array in document order, the
        // document element's first: one pass over the rest of it, and the element is looked up
        // only for a declaration.
        let all = &f.doc.attrs;
        let first_inner = f.elem(root).attr_end as usize;
        for (i, a) in all.iter().enumerate().skip(first_inner) {
            let name = f.attr_name(a);
            if !name.starts_with(b"xmlns:") {
                continue;
            }
            // Redundant: the document element says the same (`root.getAttribute(name)`, which
            // is empty when the root has no such attribute).
            let on_root = f.value_of(root, name);
            if *on_root.as_deref().unwrap_or(b"") != *f.value(a) {
                continue;
            }
            let e = f.doc.elems.partition_point(|el| el.attr_end as usize <= i) as u32;
            out.report_attr(&REDUNDANT_NAMESPACE, e, a, "This namespace declaration is redundant");
            // What `MissingPrefixDetector` adds, in layouts (see the head of this file).
            if self.missing_prefix && on_root.is_some() && f.kind == XmlKind::Layout {
                let tag = f.name(e);
                if !is_custom_view(tag) && tag != b"fragment" && !name[6..].starts_with(b"layout_") {
                    out.report_attr(
                        &UNUSED_NAMESPACE,
                        e,
                        a,
                        format!("Unused namespace declaration {}; already declared on the root element", String::from_utf8_lossy(name)),
                    );
                }
            }
        }

        if custom {
            // What the file uses, for `finish`: each attribute's prefix, and the package of a
            // resource reference in its value.
            let mut used: Vec<u8> = Vec::new();
            let mut add = |prefix: &[u8]| {
                if !prefix.is_empty() && !used.split(|&b| b == b',').any(|u| u == prefix) {
                    used.extend_from_slice(prefix);
                    used.push(b',');
                }
            };
            for a in all.iter() {
                add(f.prefix(a));
                // `ResourceUrl.parse(nodeValue)?.namespace`.
                let value = f.value(a);
                if let Some(r) = parse_ref(&value) {
                    add(r.package);
                }
            }
            out.fact(USED, u32::MAX, 0, &used, b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let declared = p.own(DECLARED);
        if declared.is_empty() {
            return;
        }
        // In a Gradle project the package in such a URI is not the one the build ends up with;
        // in a library of the command-line layout, it is not the app's.
        for at in p.own(DECLARED_VALUE) {
            if p.module(at.file) != u32::MAX {
                out.report(&RES_AUTO, at, "In Gradle projects, always use `http://schemas.android.com/apk/res-auto` for custom attributes");
            } else if p.android_library {
                out.report(
                    &LIBRARY_CUSTOM_VIEW,
                    at,
                    "When using a custom namespace attribute in a library project, use the namespace `\"http://schemas.android.com/apk/res-auto\"` instead",
                );
            }
        }

        // The files that declare custom namespaces, in the order lint visits them.
        let used = p.own(USED);
        let mut files: Vec<(VisitKey, &[Fact])> = Vec::new();
        let mut i = 0;
        while i < declared.len() {
            let file = declared[i].file;
            let n = declared[i..].iter().take_while(|d| d.file == file).count();
            files.push((visit_key(p, file), &declared[i..i + n]));
            i += n;
        }
        files.sort_by(|a, b| a.0.cmp(&b.0));

        // lint's map from prefix to the declaration not yet seen in use: never cleared, so what
        // one file leaves in it the next file with a custom namespace reports again.
        let mut pending: Vec<&Fact> = Vec::new();
        let mut module = u32::MAX;
        for (n, (key, decls)) in files.iter().enumerate() {
            if n == 0 || key.module != module {
                // Another project, another run of the detector.
                module = key.module;
                pending.clear();
            }
            let file = decls[0].file;
            for d in decls.iter() {
                match pending.iter_mut().find(|q| p.s(q.a) == p.s(d.a)) {
                    Some(q) => *q = d,
                    None => pending.push(d),
                }
            }
            if let Ok(u) = used.binary_search_by_key(&file, |u| u.file) {
                let prefixes = p.s(used[u].a);
                pending.retain(|q| !prefixes.split(|&b| b == b',').any(|x| x == p.s(q.a)));
            }
            for q in &pending {
                // Where the declaration was in its own file, in the file being visited.
                let mut at = **q;
                at.file = file;
                out.report(&UNUSED_NAMESPACE, &at, format!("Unused namespace `{}`", p.str(q.a)));
            }
        }
    }
}

/// The checks for misspellings, after lint's: a custom prefix bound to something close to the
/// custom-namespace prefix; `android` (or `a`, if close) bound to something else than the
/// Android namespace.
fn typo(root: u32, a: &Attr, name: &[u8], value: &[u8], out: &mut Sink) {
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    if name != b"xmlns:android" && name != b"xmlns:a" {
        let Some(res) = value.windows(5).position(|w| w == b"/res/") else { return };
        let url_prefix = &value[..res + 5];
        if url_prefix != URI_PREFIX && is_editable_to(URI_PREFIX, url_prefix, 3) {
            out.report_value(
                &NAMESPACE_TYPO,
                root,
                a,
                format!("Possible typo in URL: was `\"{}\"`, should probably be `\"{}{}\"`", text(value), text(URI_PREFIX), text(&value[res + 5..])),
            );
        }
        return;
    }
    // `android` is always expected to be the Android namespace; `a` only when what it is bound
    // to is close to it.
    if name == b"xmlns:a" && !is_editable_to(ANDROID_URI, value, 4) {
        return;
    }
    if java_equals_ignore_case(&text(value), &text(ANDROID_URI)) {
        out.report_value(&NAMESPACE_TYPO, root, a, format!("URI is case sensitive: was `\"{}\"`, expected `\"{}\"`", text(value), text(ANDROID_URI)));
    } else {
        out.report_value(
            &NAMESPACE_TYPO,
            root,
            a,
            format!("Unexpected namespace URI bound to the `\"android\"` prefix, was `{}`, expected `{}`", text(value), text(ANDROID_URI)),
        );
    }
}

/// lint's `isEditableTo(s, t, max)`: `editDistance(s, t, max) <= max`, over UTF-16 units.
fn is_editable_to(s: &[u8], t: &[u8], max: usize) -> bool {
    let units = |b: &[u8]| String::from_utf8_lossy(b).encode_utf16().collect::<Vec<u16>>();
    edit_distance(&units(s), &units(t), max) <= max
}

/// Java's `String.equalsIgnoreCase`: the same length in UTF-16 units, and each pair of characters
/// equal, equal in upper case, or equal in the lower case of their upper case (so `ſ` is `s`,
/// `ı` is `i` and the Kelvin sign is `k`).
fn java_equals_ignore_case(a: &str, b: &str) -> bool {
    fn one(mut it: impl Iterator<Item = char>, c: char) -> char {
        match (it.next(), it.next()) {
            (Some(x), None) => x,
            _ => c,
        }
    }
    let upper = |c: char| one(c.to_uppercase(), c);
    let lower = |c: char| one(c.to_lowercase(), c);
    java::utf16_len(a) == java::utf16_len(b)
        && a.chars().count() == b.chars().count()
        && a.chars().zip(b.chars()).all(|(x, y)| x == y || upper(x) == upper(y) || lower(upper(x)) == lower(upper(y)))
}

/// lint's `editDistance(s, t, max)`: the Levenshtein distance, or something larger than `max`
/// when the lengths alone differ by more than `max`.
fn edit_distance(s: &[u16], t: &[u16], max: usize) -> usize {
    if s == t {
        return 0;
    }
    if s.len().abs_diff(t.len()) > max {
        return usize::MAX;
    }
    let mut prev: Vec<usize> = (0..=s.len()).collect();
    let mut cur = vec![0usize; s.len() + 1];
    for j in 1..=t.len() {
        cur[0] = j;
        for i in 1..=s.len() {
            cur[i] = if s[i - 1] == t[j - 1] { prev[i - 1] } else { 1 + prev[i].min(cur[i - 1]).min(prev[i - 1]) };
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[s.len()]
}

/// As `MissingPrefixDetector.isCustomView`: `<view class="…">`, or a tag with a package that is
/// not the framework's (the support libraries and androidx are custom; ConstraintLayout and its
/// Guideline are not).
fn is_custom_view(tag: &[u8]) -> bool {
    if tag == b"view" {
        return true;
    }
    if !tag.contains(&b'.') {
        return false;
    }
    if matches!(
        tag,
        b"android.support.constraint.ConstraintLayout"
            | b"androidx.constraintlayout.widget.ConstraintLayout"
            | b"android.support.constraint.Guideline"
            | b"androidx.constraintlayout.widget.Guideline"
    ) {
        return false;
    }
    !tag.starts_with(b"android.") || tag.starts_with(b"android.support.")
}

/// Where a file comes in lint's walk of a project: manifests first, then the directories of a
/// `res` folder by name, and each one's files by name.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct VisitKey<'a> {
    module: u32,
    resource: bool,
    res_dir: &'a str,
    folder: &'a str,
    name: &'a str,
}

fn visit_key<'a>(p: &'a Project, file: u32) -> VisitKey<'a> {
    let path = p.path(file);
    let module = p.module(file);
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    if name == "AndroidManifest.xml" {
        return VisitKey { module, resource: false, res_dir: dir, folder: "", name };
    }
    let (res_dir, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
    VisitKey { module, resource: true, res_dir, folder, name }
}
