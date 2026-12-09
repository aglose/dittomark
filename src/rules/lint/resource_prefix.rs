//! lint's `ResourcePrefixDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ResourcePrefixDetector.java`.
//! Issues:
//! - ResourceName: Resource with Wrong Prefix (gradle)
//!
//! A module's `resourcePrefix` (the Gradle model's `LintModelModule.resourcePrefix`) is read from
//! its `build.gradle.kts`: `android { resourcePrefix = "…" }` or `android.resourcePrefix = "…"`,
//! with a string literal (the last one written wins). A prefix set any other way (a convention
//! plugin, `extensions.configure`, a variable) is not seen, and the module is not checked.
//!
//! With a prefix (`mPrefix`; its underscore form and camel-case form as lint derives them):
//! - in values files, every child element of `<resources>` and of `<declare-styleable>` with a
//!   `name` attribute whose (decoded) value has no `:` and starts with neither form (exactly,
//!   ignoring case, or the underscore form without its trailing `_`, ignoring case) is reported
//!   at the attribute;
//! - every other XML resource file whose base name (up to the first `.`) does not start with
//!   the underscore form so is reported at its root element (`getElementLocation`);
//! - every bitmap, and every file of a `raw` or `font` folder that is not XML, whose base name
//!   does not start with the underscore form (case-sensitively; a `raw/*.bc` is left alone), is
//!   reported on the file, without a line.
//!
//! The message suggests `Lint.computeResourceName(prefix, name, folderType)`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static RESOURCE_NAME: RuleMeta = RuleMeta {
    id: "ResourceName",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RESOURCE_NAME];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `resourcePrefix = "…"` in a build script: `a` the prefix.
const PREFIX: u16 = 1;
/// A `name` in a values file, at the attribute: `a` the name.
const VALUE_NAME: u16 = 2;
/// An XML resource file other than a values file, at its root element: `a` its base name.
const XML_FILE: u16 = 3;

/// `ResourceFolderType` names: a folder of another name is not a resource folder to lint.
const FOLDER_TYPES: &[&str] =
    &["anim", "animator", "color", "drawable", "font", "interpolator", "layout", "menu", "mipmap", "navigation", "raw", "transition", "values", "xml"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !f.path.ends_with("build.gradle.kts") || dsl::assigned_name(f, n) != Some(b"resourcePrefix") {
            return;
        }
        let Some(a) = dsl::assignment(f, n) else { return };
        if a.property != b"resourcePrefix" || a.parent != b"android" {
            return;
        }
        if let Some(prefix) = plain_string(f, a.value_node) {
            out.fact(PREFIX, u32::MAX, f.span(n).0, prefix, b"", b"", 0);
        }
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_RESOURCES
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.kind == XmlKind::Values || !FOLDER_TYPES.contains(&split_folder(f.folder()).0) {
            return;
        }
        let Some(root) = f.root() else { return };
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        out.fact(XML_FILE, root, f.element_location(root), base_name(file_name).as_bytes(), b"", b"", 0);
    }

    fn elements(&self) -> &'static [&'static str] {
        &["resources", "declare-styleable"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.kind != XmlKind::Values {
            return;
        }
        for item in f.children(e) {
            let Some(a) = f.attr(item, b"name") else { continue };
            let name = f.value(a);
            // Names in other namespaces, such as `android:textColor`.
            if name.contains(&b':') {
                continue;
            }
            out.fact(VALUE_NAME, item, a.name_start, &name, b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // Each module's prefix: the last `resourcePrefix` its own build script sets.
        let mut prefixes: Vec<Option<Prefix>> = (0..p.modules.len()).map(|_| None).collect();
        for fact in p.own(PREFIX) {
            let m = p.module(fact.file);
            if m == u32::MAX || script_dir(p.path(fact.file)) != p.modules[m as usize] {
                continue;
            }
            prefixes[m as usize] = Some(Prefix::new(p.str(fact.a)));
        }
        if prefixes.iter().all(Option::is_none) {
            return;
        }
        let prefix_of = |file: u32| -> Option<&Prefix> {
            let m = p.module(file);
            if m == u32::MAX {
                return None;
            }
            prefixes[m as usize].as_ref()
        };
        for fact in p.own(VALUE_NAME) {
            let Some(pre) = prefix_of(fact.file) else { continue };
            let name = p.str(fact.a);
            if !library_prefix_matches(&pre.underline, name) && !library_prefix_matches(&pre.camel, name) {
                out.report(&RESOURCE_NAME, fact, pre.message(name, false));
            }
        }
        for fact in p.own(XML_FILE) {
            let Some(pre) = prefix_of(fact.file) else { continue };
            let name = p.str(fact.a);
            if !library_prefix_matches(&pre.underline, name) {
                out.report(&RESOURCE_NAME, fact, pre.message(name, true));
            }
        }
        // `checkBinaryResource`: the files of resource folders that are not XML.
        for (i, file) in p.files.iter().enumerate() {
            if file.kind != FileKind::Asset {
                continue;
            }
            let i = i as u32;
            let Some(pre) = prefix_of(i) else { continue };
            let mut parts = file.rel.rsplit('/');
            let file_name = parts.next().unwrap_or("");
            let folder = split_folder(parts.next().unwrap_or("")).0;
            if folder == "values" || !FOLDER_TYPES.contains(&folder) || ends_with_ignore_case(file_name, ".xml") {
                continue;
            }
            if !(is_bitmap(file_name) || folder == "raw" || folder == "font") {
                continue;
            }
            let name = base_name(file_name);
            if name.starts_with(pre.underline.as_str()) {
                continue;
            }
            // Raw files the Gradle plugin generates for renderscript.
            if folder == "raw" && file.rel.ends_with(".bc") {
                continue;
            }
            out.report_file(&RESOURCE_NAME, i, pre.message(name, true));
        }
    }
}

struct Prefix {
    prefix: String,
    underline: String,
    camel: String,
}

impl Prefix {
    /// `updatePrefix`: the prefix as written, and its two forms.
    fn new(prefix: &str) -> Prefix {
        let (underline, camel) = if prefix.contains('_') {
            (prefix.to_string(), underlines_to_camel_case(prefix))
        } else {
            (camel_case_to_underlines(prefix), prefix.to_string())
        };
        Prefix { prefix: prefix.to_string(), underline, camel }
    }

    /// `getErrorMessage(name, folderType)`; `file` for any folder type but `values`.
    fn message(&self, name: &str, file: bool) -> String {
        format!(
            "Resource named '`{name}`' does not start with the project's resource prefix '`{}`'; rename to '`{}`' ?",
            self.prefix,
            compute_resource_name(&self.prefix, name, file)
        )
    }
}

/// `libraryPrefixMatches(prefix, name)`.
fn library_prefix_matches(prefix: &str, name: &str) -> bool {
    if starts_with_ignore_case(name, prefix) {
        return true;
    }
    match prefix.strip_suffix('_') {
        Some(stem) => starts_with_ignore_case(name, stem),
        None => false,
    }
}

/// `String.regionMatches(true, 0, prefix, 0, prefix.length())`, char by char as Java compares
/// them ignoring case.
fn starts_with_ignore_case(name: &str, prefix: &str) -> bool {
    let mut n = name.chars();
    for pc in prefix.chars() {
        let Some(nc) = n.next() else { return false };
        if nc != pc && to_upper(nc) != to_upper(pc) && to_lower(to_upper(nc)) != to_lower(to_upper(pc)) {
            return false;
        }
    }
    true
}

fn ends_with_ignore_case(s: &str, suffix: &str) -> bool {
    s.len() >= suffix.len() && s.as_bytes()[s.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
}

/// `Character.toUpperCase(char)`: a one-character mapping (a character whose upper case is
/// longer maps to itself).
fn to_upper(c: char) -> char {
    let mut u = c.to_uppercase();
    match (u.next(), u.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

fn to_lower(c: char) -> char {
    let mut u = c.to_lowercase();
    match (u.next(), u.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// `SdkVersionInfo.camelCaseToUnderlines`.
fn camel_case_to_underlines(s: &str) -> String {
    let Some(first) = s.chars().next() else { return String::new() };
    let mut out = String::with_capacity(s.len() * 2);
    let mut prev_upper = java::is_upper_case(first);
    for c in s.chars() {
        let upper = java::is_upper_case(c);
        if upper && !prev_upper {
            out.push('_');
        }
        prev_upper = upper;
        out.push(to_lower(c));
    }
    out
}

/// `SdkVersionInfo.underlinesToCamelCase`: the first character is upper-cased too.
fn underlines_to_camel_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut upcase = true;
    for c in s.chars() {
        if c == '_' {
            upcase = true;
        } else {
            out.push(if upcase { to_upper(c) } else { c });
            upcase = false;
        }
    }
    out
}

/// `Lint.computeResourceName(prefix, name, folderType)`; `file` for a folder type other than
/// `values`.
fn compute_resource_name(prefix: &str, name: &str, file: bool) -> String {
    if prefix.is_empty() {
        return name.to_string();
    }
    let mut prefix = prefix.to_string();
    let mut name = name.to_string();
    if file {
        // `lowercase(Locale.ROOT)`
        name = name.to_lowercase();
        let mut underlined = camel_case_to_underlines(&prefix);
        if prefix != underlined {
            if !underlined.ends_with('_') {
                underlined.push('_');
            }
            prefix = underlined;
        }
    }
    let first = name.chars().next();
    if first.is_some_and(java::is_upper_case) {
        if prefix.contains('_') {
            prefix = underlines_to_camel_case(&prefix);
        }
        let mut chars = prefix.chars();
        let head = chars.next().map(to_upper).map(String::from).unwrap_or_default();
        prefix = head + chars.as_str();
        if prefix.ends_with('_') {
            prefix.pop();
        }
    }
    match first {
        None => prefix,
        Some(_) if prefix.ends_with('_') => prefix + &name,
        Some(c) => {
            let rest = &name[c.len_utf8()..];
            format!("{prefix}{}{rest}", to_upper(c))
        }
    }
}

/// `Lint.getBaseName`: the file name up to its first `.`, unless that is the first character.
fn base_name(file_name: &str) -> &str {
    match file_name.find('.') {
        Some(i) if i > 0 => &file_name[..i],
        _ => file_name,
    }
}

/// `SdkUtils.isBitmapFile`.
fn is_bitmap(file_name: &str) -> bool {
    [".png", ".gif", ".jpeg", ".jpg", ".bmp", ".webp", ".avif"].iter().any(|ext| ends_with_ignore_case(file_name, ext))
}

use super::vector_path::script_dir;
use super::wrong_gradle_method::dsl;
