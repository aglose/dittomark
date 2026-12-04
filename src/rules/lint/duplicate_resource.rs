//! lint's `DuplicateResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DuplicateResourceDetector.java`.
//! Issues: DuplicateDefinition, ReferenceType.
//!
//! lint keeps the names it has seen while it walks the files of one `values` folder, and reports
//! the second definition of a name where it meets it. lintel's threads meet files in no fixed
//! order, so each definition is noted as a fact and the duplicates are found at the end, among the
//! facts of one folder taken in file order: the same findings, in the same places.
//!
//! Not ported: the hint appended when the file's own name looks like a folder configuration
//! (`strings-de.xml`), which needs lint's table of configuration qualifiers.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DUPLICATE: RuleMeta = RuleMeta {
    id: "DuplicateDefinition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPE_MISMATCH: RuleMeta = RuleMeta {
    id: "ReferenceType",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE, &TYPE_MISMATCH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A definition: `a` the resource type, `b` the name as a field of `R`, `c` the name as written.
const DEFINITION: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["name"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if !f.prefix(a).is_empty() || f.attr(e, b"product").is_some() {
            return;
        }
        let tag = f.name(e);
        let parent_tag = f.parent(e).map(|p| f.name(p)).unwrap_or(b"");
        let is_first_child = || f.parent(e).and_then(|p| f.children(p).next()) == Some(e);
        if tag == b"item" && f.attr_str(e, b"type").unwrap_or(b"").is_empty() {
            if parent_tag == b"style" && is_first_child() {
                unique_names(f, f.parent(e).unwrap(), out);
            }
            return;
        }
        // `public` declares nothing of its own; other unknown tags define no resource.
        let Some(ty) = value_type(f, e) else { return };
        if ty == b"attr" && parent_tag == b"declare-styleable" {
            if is_first_child() {
                unique_names(f, f.parent(e).unwrap(), out);
            }
            return;
        }
        if parent_tag != b"resources" {
            // Runtime resource overlays.
            return;
        }
        // The first text of the element: an alias must point at a resource of its own type.
        let el = f.elem(e);
        let content = f.content(e);
        let text_end = content.iter().position(|&b| b == b'<').unwrap_or(content.len());
        let text = if content.starts_with(b"<![CDATA[") { &content[9..] } else { &content[..text_end] };
        if let Some(at) = text.iter().position(|b| !b.is_ascii_whitespace()) {
            // lint compares against the tag for everything but `<item type="…">`.
            let type_string = if tag == b"item" { ty } else { tag };
            if text[at] == b'@' && !text[at + 1..].starts_with(type_string) {
                let trimmed = f.text(e);
                if let Some(url) = parse_ref(trimmed) {
                    let ok = url.theme
                        || url.ty == ty
                        || (ty == b"drawable" && (url.ty == b"color" || url.ty == b"mipmap"))
                        || ty == b"macro"
                        || url.ty == b"macro";
                    if !ok {
                        let ty = String::from_utf8_lossy(ty);
                        out.report(&TYPE_MISMATCH, e, el.open_end, format!("Unexpected resource reference type; expected value of type `@{ty}/`"));
                    }
                }
            }
        }
        let name = f.attr_value(a);
        out.fact(DEFINITION, e, a.name_start, ty, &field_name(name), name, 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // Facts come ordered by file, and files by path: one folder's definitions are together,
        // in the order lint visits them.
        let facts = p.own(DEFINITION);
        let mut seen: std::collections::HashSet<(&[u8], &[u8])> = std::collections::HashSet::new();
        let mut folder = "";
        for fact in facts {
            let path = p.path(fact.file);
            let dir = &path[..path.rfind('/').unwrap_or(0)];
            if dir != folder {
                folder = dir;
                seen.clear();
            }
            let (ty, name, original) = (p.s(fact.a), p.s(fact.b), p.s(fact.c));
            if !seen.insert((ty, name)) {
                let name = String::from_utf8_lossy(name);
                let mut message = format!("`{name}` has already been defined in this folder");
                if original != name.as_bytes() {
                    message.push_str(&format!(" (`{name}` is equivalent to `{}`)", String::from_utf8_lossy(original)));
                }
                out.report(&DUPLICATE, fact, message);
            }
        }
    }
}

/// The items of a `<style>` or the attributes of a `<declare-styleable>` must have distinct names.
fn unique_names(f: &XmlFile, parent: u32, out: &mut Sink) {
    let mut names: Vec<&[u8]> = Vec::new();
    for item in f.children(parent) {
        let Some(a) = f.attr(item, b"name") else { continue };
        let name = f.attr_value(a);
        if names.contains(&name) {
            out.report_attr(&DUPLICATE, item, a, format!("`{}` has already been defined in this `<{}>`", String::from_utf8_lossy(name), f.name_str(parent)));
        }
        names.push(name);
    }
}
