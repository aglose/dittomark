//! lint's `FullBackupContentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FullBackupContentDetector.kt`.
//! Issues:
//! - FullBackupContent: Valid Full Backup Content File (xml-local)
//!
//! Every file of an `xml` folder whose root is `<full-backup-content>` is one section of
//! `<include>`s and `<exclude>`s; under a `<data-extraction-rules>` root, each child element is
//! such a section, whatever its name. Attribute values are read as lint's DOM gives them
//! (references decoded).

use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static FULL_BACKUP_CONTENT: RuleMeta = RuleMeta {
    id: "FullBackupContent",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FULL_BACKUP_CONTENT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const VALID_DOMAINS: &str = "file, database, sharedpref, external, root, device_file, device_database, device_sharedpref, device_root";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Xml]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        match f.name(root) {
            b"full-backup-content" => section(f, root, out),
            b"data-extraction-rules" => {
                // <cloud-backup>, <device-transfer>, <cross-platform-transfer>, or anything else.
                for child in f.children(root) {
                    if f.name(child) == b"cross-platform-transfer" && f.value_of(child, b"platform").is_none_or(|v| v.is_empty()) {
                        out.report(&FULL_BACKUP_CONTENT, child, f.elem(child).name_start, "Missing required attribute `platform`");
                    }
                    section(f, child, out);
                }
            }
            _ => {}
        }
    }
}

/// An `<include>`'s domain and path.
type Include<'a> = (Cow<'a, [u8]>, Cow<'a, [u8]>);

/// `checkSection`.
fn section(f: &XmlFile, root: u32, out: &mut Sink) {
    let in_cross_platform = f.name(root) == b"cross-platform-transfer";
    let mut any_exclude = false;
    let mut any_include = false;
    for child in f.children(root) {
        match f.name(child) {
            b"include" => any_include = true,
            b"exclude" => any_exclude = true,
            b"platform-specific-params" if in_cross_platform => {}
            _ => out.report(&FULL_BACKUP_CONTENT, child, f.elem(child).name_start, format!("Unexpected element `<{}>`", f.name_str(child))),
        }
    }
    // (domain, path) of each `<include>` that has a domain, in order.
    let mut includes: Vec<Include> = Vec::new();
    if any_include {
        for include in f.children(root).filter(|&c| f.name(c) == b"include") {
            let domain = validate_domain(f, include, out);
            let path = validate_path(f, include, out);
            if let Some(domain) = domain {
                includes.push((domain, path));
            }
        }
    }
    if !any_exclude {
        return;
    }
    for exclude in f.children(root).filter(|&c| f.name(c) == b"exclude") {
        let path = validate_path(f, exclude, out);
        if path.is_empty() {
            // Without a path, the domain is not looked at either.
            continue;
        }
        let Some(domain) = validate_domain(f, exclude, out) else { continue };
        if includes.is_empty() {
            // No <include> anywhere: everything is included, and nothing can be outside of it.
            continue;
        }
        let Some(path_attr) = f.attr(exclude, b"path") else { continue };
        // The first include of the domain that the path starts with decides (`.` is a prefix
        // of everything).
        match includes.iter().find(|(d, include)| *d == domain && (path.starts_with(include) || **include == *b".")) {
            Some((_, include)) => {
                if *include == path {
                    at_value(f, exclude, path_attr, format!("Include `{}` is also excluded", String::from_utf8_lossy(&path)), out);
                }
            }
            None => at_value(f, exclude, path_attr, format!("`{}` is not in an included path", String::from_utf8_lossy(&path)), out),
        }
    }
}

/// `context.getValueLocation(attribute)`.
fn at_value(f: &XmlFile, e: u32, a: &Attr, msg: String, out: &mut Sink) {
    let (line, col) = f.value_line_col(a);
    out.report_line_col(&FULL_BACKUP_CONTENT, e, line, col, msg);
}

/// `validatePath`: the element's `path` (empty if it has none), reported if it is not one backup
/// accepts.
fn validate_path<'a>(f: &XmlFile<'a>, e: u32, out: &mut Sink) -> Cow<'a, [u8]> {
    let Some(a) = f.attr(e, b"path") else { return Cow::Borrowed(b"") };
    let value = f.value(a);
    if value.windows(2).any(|w| w == b"//") {
        at_value(f, e, a, "Paths are not allowed to contain `//`".into(), out);
    } else if value.windows(2).any(|w| w == b"..") {
        at_value(f, e, a, "Paths are not allowed to contain `..`".into(), out);
    } else if value.contains(&b'/') {
        if let Some(domain) = f.value_of(e, b"domain") {
            if *domain == *b"sharedpref" || *domain == *b"database" {
                at_value(f, e, a, format!("Subdirectories are not allowed for domain `{}`", String::from_utf8_lossy(&domain)), out);
            }
        }
    }
    value
}

/// `validateDomain`: the element's `domain`, reported if it is missing (`None`) or not one of the
/// known ones.
fn validate_domain<'a>(f: &XmlFile<'a>, e: u32, out: &mut Sink) -> Option<Cow<'a, [u8]>> {
    let Some(a) = f.attr(e, b"domain") else {
        out.report_element(&FULL_BACKUP_CONTENT, f, e, format!("Missing domain attribute, expected one of {VALID_DOMAINS}"));
        return None;
    };
    let domain = f.value(a);
    if !matches!(
        &*domain,
        b"file" | b"database" | b"sharedpref" | b"external" | b"root" | b"device_file" | b"device_database" | b"device_sharedpref" | b"device_root"
    ) {
        at_value(f, e, a, format!("Unexpected domain `{}`, expected one of {VALID_DOMAINS}", String::from_utf8_lossy(&domain)), out);
    }
    Some(domain)
}
