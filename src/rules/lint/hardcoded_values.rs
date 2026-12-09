//! lint's `HardcodedValuesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HardcodedValuesDetector.kt`.
//! Issues:
//! - HardcodedText: Hardcoded text (xml-local)
//!
//! The message quotes the attribute's value as lint's DOM holds it: entity and character
//! references replaced, and literal tabs and line breaks turned into spaces (XML's attribute
//! value normalisation). `attr_text` is that value.

use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static HARDCODED_TEXT: RuleMeta = RuleMeta {
    id: "HardcodedText",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HARDCODED_TEXT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Menu, XmlKind::Xml]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &[
            // Layouts
            "text",
            "contentDescription",
            "hint",
            "label",
            "prompt",
            "textOn",
            "textOff",
            // Menus
            "title",
            // App restrictions
            "description",
        ]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        let raw = f.attr_value(a);
        // A reference, or nothing. (A first character written as a character reference is never
        // `@` or `?` in practice, and is decoded below before it is compared.)
        let Some(&first) = raw.first() else { return };
        if first == b'@' || first == b'?' || !f.is_android(a) {
            return;
        }
        let value = attr_text(raw);
        let value: &[u8] = &value;
        if matches!(value.first(), Some(b'@') | Some(b'?')) {
            return;
        }
        // The text of new projects' templates, and what the layout editor puts on a widget
        // dropped on it ("New Button"): nobody leaves these in.
        if value == b"Hello World!" || value == b"Large Text" || value == b"Medium Text" || value == b"Small Text" {
            return;
        }
        if let Some(rest) = value.strip_prefix(b"New ") {
            if rest == b"Text" || rest == f.name(e) {
                return;
            }
        }
        // `res/xml` holds anything; only app restrictions files are looked at.
        if f.kind == XmlKind::Xml && f.root().map(|r| f.name(r)) != Some(b"restrictions") {
            return;
        }
        out.report_attr(&HARDCODED_TEXT, e, a, format!("Hardcoded string \"{}\", should use `@string` resource", String::from_utf8_lossy(value)));
    }
}

/// An attribute's value as lint's DOM gives it: the five predefined entities and character
/// references replaced, and each literal tab or line break (a `\r\n` pair counting once) turned
/// into a space. Borrowed when the raw text is already that, which it almost always is.
pub(super) fn attr_text(raw: &[u8]) -> Cow<'_, [u8]> {
    if !raw.iter().any(|&b| b == b'&' || b == b'\t' || b == b'\n' || b == b'\r') {
        return Cow::Borrowed(raw);
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        i += 1;
        match b {
            b'\r' => {
                out.push(b' ');
                if raw.get(i) == Some(&b'\n') {
                    i += 1;
                }
            }
            b'\t' | b'\n' => out.push(b' '),
            b'&' => {
                let end = raw[i..].iter().position(|&c| c == b';').map(|d| i + d);
                let decoded = end.and_then(|end| {
                    let name = &raw[i..end];
                    Some(match name {
                        b"lt" => '<',
                        b"gt" => '>',
                        b"amp" => '&',
                        b"quot" => '"',
                        b"apos" => '\'',
                        [b'#', b'x', hex @ ..] => char::from_u32(u32::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?)?,
                        [b'#', dec @ ..] => char::from_u32(std::str::from_utf8(dec).ok()?.parse().ok()?)?,
                        _ => return None,
                    })
                });
                match (decoded, end) {
                    (Some(c), Some(end)) => {
                        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                        i = end + 1;
                    }
                    // Not a reference lint's parser would accept; the file would not parse there.
                    _ => out.push(b'&'),
                }
            }
            _ => out.push(b),
        }
    }
    Cow::Owned(out)
}

/// Whether an attribute's value, as lint's DOM gives it, is exactly `expected`.
#[inline]
pub(super) fn value_is(f: &XmlFile, a: &Attr, expected: &[u8]) -> bool {
    let raw = f.attr_value(a);
    raw == expected || (raw.len() >= expected.len() && matches!(attr_text(raw), Cow::Owned(v) if v == expected))
}
