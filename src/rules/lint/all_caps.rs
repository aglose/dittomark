//! lint's `AllCapsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AllCapsDetector.kt`.
//! Issues:
//! - AllCaps: Combining textAllCaps and markup (xml-cross)
//!
//! `android:textAllCaps="true"` on a view whose `android:text` is a string resource that has
//! markup in it. The view is in a layout and the string in a values file, so each is noted as a
//! fact and they are matched at the end.
//!
//! lint asks its resource repository for the string and looks at the first definition it gets,
//! whatever the configuration: the one in the folder that sorts first by name (`values` before
//! `values-es`), then the file that sorts first. A string that is plain there and has markup
//! only in a translation is not reported, and the other way round it is.
//!
//! "Markup" is a `<` in the string's raw XML value: a child element (`<b>`, `<xliff:g>`), a
//! CDATA section (even one around plain text: its `<![CDATA[` counts), or an escaped `&lt;`.
//! A comment inside the string is not part of the value.
//!
//! A string of another module is found too (it has to be a dependency for the reference to
//! build); the layout's own module's definitions come first.

use crate::rules::prelude::*;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static ALL_CAPS: RuleMeta = RuleMeta {
    id: "AllCaps",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ALL_CAPS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `textAllCaps="true"` next to a `text` that refers to a string: `a` the string's name.
const USE: u16 = 1;
/// A string whose value has markup: `a` its name. Noted where the shared `RES_DEF` fact of the
/// same definition is, so that the two can be told to be the same.
const MARKUP: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Values]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["textAllCaps"]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["string", "item"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.kind != XmlKind::Layout || !f.is_android(a) || !super::hardcoded_values::value_is(f, a, b"true") {
            return;
        }
        let Some(text) = f.android_str(e, b"text") else { return };
        let Some(url) = super::text_field::parse_url(text) else { return };
        // Only strings carry markup: an array's or a plural's items are not looked at.
        if url.is_framework() || url.ty != b"string" {
            return;
        }
        out.fact(USE, e, a.name_start, url.name, b"", b"", 0);
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let el = f.elem(e);
        if f.kind != XmlKind::Values || el.depth != 1 || el.content_end == el.open_end {
            return;
        }
        if f.name(e) == b"item" && f.attr_str(e, b"type") != Some(b"string") {
            return;
        }
        if !has_markup(f.content(e)) {
            return;
        }
        if let Some(name) = f.attr(e, b"name") {
            out.fact(MARKUP, e, name.name_start, f.attr_value(name), b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let uses = p.own(USE);
        if uses.is_empty() {
            return;
        }
        let mut markup: HashMap<&[u8], Vec<&Fact>> = HashMap::new();
        for m in p.own(MARKUP) {
            markup.entry(p.s(m.a)).or_default().push(m);
        }
        if markup.is_empty() {
            return;
        }
        // Per module and name: whether the definition lint looks at has markup.
        let mut decided: HashMap<(u32, &[u8]), bool> = HashMap::new();
        for u in uses {
            let name = p.s(u.a);
            let Some(with_markup) = markup.get(name) else { continue };
            let module = p.module(u.file);
            let reported = *decided.entry((module, name)).or_insert_with(|| {
                // The first definition of the string, in lint's order.
                let first = p
                    .core(core::RES_DEF)
                    .iter()
                    // (An `@+string/x` in a layout is noted as a definition too; it is not one.)
                    .filter(|d| d.n & (res_flags::INLINE_ID | res_flags::FILE) == 0 && p.s(d.b) == name && p.s(d.a) == b"string")
                    .min_by_key(|d| (p.module(d.file) != module, super::text_field::lint_order(p, d)));
                first.is_some_and(|d| with_markup.iter().any(|m| m.file == d.file && m.off == d.off))
            });
            if reported {
                out.report(
                    &ALL_CAPS,
                    u,
                    format!("Using `textAllCaps` with a string (`{}`) that contains markup; the markup will be dropped by the caps conversion", String::from_utf8_lossy(name)),
                );
            }
        }
    }
}

/// Whether a string's raw XML value has a `<` in it: an element or a CDATA section (but not a
/// comment, which is not part of the value), or a `<` written as a reference.
fn has_markup(content: &[u8]) -> bool {
    let mut i = 0;
    while i < content.len() {
        match content[i] {
            b'<' => {
                if !content[i..].starts_with(b"<!--") {
                    return true;
                }
                match content[i + 4..].windows(3).position(|w| w == b"-->") {
                    Some(end) => i += 4 + end + 3,
                    None => return false,
                }
            }
            b'&' => {
                // `&lt;`, or `<` as a character reference (`&#60;`, `&#x3C;`).
                let rest = &content[i + 1..];
                let name = &rest[..rest.iter().take(12).position(|&b| b == b';').unwrap_or(0)];
                let is_lt = match name {
                    b"lt" => true,
                    [b'#', b'x', hex @ ..] => std::str::from_utf8(hex).ok().and_then(|h| u32::from_str_radix(h, 16).ok()) == Some(0x3C),
                    [b'#', dec @ ..] => std::str::from_utf8(dec).ok().and_then(|d| d.parse::<u32>().ok()) == Some(60),
                    _ => false,
                };
                if is_lt {
                    return true;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    false
}
