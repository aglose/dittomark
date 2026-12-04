//! lint's `NamespaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NamespaceDetector.kt`.
//! Issues: NamespaceTypo, ResAuto, UnusedNamespace, RedundantNamespace (ported);
//! LibraryCustomView (not ported).
//!
//! Everything is decided from the `xmlns:` declarations: those on the document element (typos,
//! suspicious URIs, custom namespaces that nothing uses) and those repeated further in.
//!
//! Two things here are lint's quirks, kept because they are what lint reports:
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
//!   is enabled too (the detector that makes it runs for that issue); a lintel check cannot ask
//!   whether another issue is on, so lintel makes it whenever `UnusedNamespace` is on. With
//!   lint's defaults both are.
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

pub static ISSUES: &[&RuleMeta] = &[&REDUNDANT_NAMESPACE, &RES_AUTO, &NAMESPACE_TYPO, &UNUSED_NAMESPACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "LibraryCustomView",
    "reported only in library projects that are not Gradle projects, which lint knows from project.properties (android.library=true); in a Gradle project the same declaration is ResAuto",
)];

const ANDROID_URI: &[u8] = b"http://schemas.android.com/apk/res/android";
/// What the namespace of an application's own attributes used to start with.
const URI_PREFIX: &[u8] = b"http://schemas.android.com/apk/res/";
const AUTO_URI: &[u8] = b"http://schemas.android.com/apk/res-auto";
const TOOLS_URI: &[u8] = b"http://schemas.android.com/tools";

/// A custom namespace declared on a document element, at the declaration: `a` is the prefix.
const DECLARED: u16 = 1;
/// The same declaration, at its value.
const DECLARED_VALUE: u16 = 2;
/// One per file that has a `DECLARED`: `a` is every prefix the file's attributes use (as an
/// attribute's own prefix or as the package of a resource reference), each followed by a comma.
const USED: u16 = 3;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Other && split_folder(f.folder()).0 != "interpolator" {
            // Not a resource folder lint knows.
            return;
        }
        let root_attrs = f.attrs(root);
        let mut custom = false;
        for a in root_attrs {
            let name = f.attr_name(a);
            if !name.starts_with(b"xmlns:") {
                continue;
            }
            let value = f.attr_value(a);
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
            // Redundant: the document element says the same.
            if f.attr_str(root, name) != Some(f.attr_value(a)) {
                continue;
            }
            let e = f.doc.elems.partition_point(|el| el.attr_end as usize <= i) as u32;
            out.report_attr(&REDUNDANT_NAMESPACE, e, a, "This namespace declaration is redundant");
            // What `MissingPrefixDetector` adds, in layouts (see the head of this file).
            if f.kind == XmlKind::Layout {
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
                if let Some(ns) = url_namespace(f.attr_value(a)) {
                    add(ns);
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
        // In a Gradle project the package in such a URI is not the one the build ends up with.
        for at in p.own(DECLARED_VALUE) {
            if p.module(at.file) != u32::MAX {
                out.report(&RES_AUTO, at, "In Gradle projects, always use `http://schemas.android.com/apk/res-auto` for custom attributes");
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
        if url_prefix != URI_PREFIX && edit_distance(URI_PREFIX, url_prefix, 3) <= 3 {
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
    if name == b"xmlns:a" && edit_distance(ANDROID_URI, value, 4) > 4 {
        return;
    }
    if value.eq_ignore_ascii_case(ANDROID_URI) {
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

/// lint's `editDistance(s, t, max)`: the Levenshtein distance, or something larger than `max`
/// when the lengths alone differ by more than `max`.
fn edit_distance(s: &[u8], t: &[u8], max: usize) -> usize {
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

/// The namespace of a resource reference, as `ResourceUrl.parse(value).namespace`: `foo` of
/// `@foo:string/name`, `@+foo:id/name`, `@*foo:string/name`, `?foo:attr/name`, `?foo:name`, and
/// of the older spelling with the package after the type, `@string/foo:name`. `None` where
/// `ResourceUrl` does not parse the value: an unknown resource type, an empty name, a reference
/// without a type that is not a theme attribute.
fn url_namespace(v: &[u8]) -> Option<&[u8]> {
    let theme = match v.first()? {
        b'@' => false,
        b'?' => true,
        _ => return None,
    };
    let mut i = 1;
    if !theme && v.get(i) == Some(&b'+') {
        i += 1;
    }
    if v.get(i) == Some(&b'*') {
        i += 1;
    }
    let rest = &v[i..];
    let colon = rest.iter().position(|&b| b == b':')?;
    let (ns, ty, name) = match rest.iter().position(|&b| b == b'/') {
        // `?foo:name` is `?foo:attr/name`.
        None if theme => (&rest[..colon], &b"attr"[..], &rest[colon + 1..]),
        None => return None,
        Some(slash) if colon < slash => (&rest[..colon], &rest[colon + 1..slash], &rest[slash + 1..]),
        Some(slash) => (&rest[slash + 1..colon], &rest[..slash], &rest[colon + 1..]),
    };
    if ns.is_empty() || name.is_empty() || !is_resource_type(ty) {
        return None;
    }
    Some(ns)
}

/// The types a resource reference can name (`ResourceType.fromXmlValue`).
fn is_resource_type(ty: &[u8]) -> bool {
    matches!(
        ty,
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
            | b"transition"
            | b"xml"
            | b"sample"
            | b"macro"
            | b"overlayable"
            | b"_aapt"
    )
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
