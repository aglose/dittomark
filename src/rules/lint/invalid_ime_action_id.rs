//! lint's `InvalidImeActionIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InvalidImeActionIdDetector.java`.
//! Issues:
//! - InvalidImeActionId: Invalid imeActionId declaration (xml-local)
//!
//! Every `android:imeActionId` of a layout (by namespace, whatever the prefix): a value that is
//! not a resource reference (`ResourceUrl.parse`) must be what `Integer.parseInt` reads; a
//! reference must be to an `integer`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_IME_ACTION_ID: RuleMeta = RuleMeta {
    id: "InvalidImeActionId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_IME_ACTION_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // A `LayoutDetector`.
        &[XmlKind::Layout]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["imeActionId"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        let value = f.value(a);
        match parse_ref(&value) {
            None => {
                if !is_java_int(&value) {
                    out.report_attr(&INVALID_IME_ACTION_ID, e, a, format!("\"{}\" is not an integer", String::from_utf8_lossy(&value)));
                }
            }
            Some(url) if url.ty != b"integer" => {
                out.report_attr(&INVALID_IME_ACTION_ID, e, a, "Invalid resource type, expected integer value");
            }
            Some(_) => {}
        }
    }
}

/// `Integer.parseInt(s)` succeeds: an optional sign, then decimal digits as `Character.digit(c,
/// 10)` reads them (any script's), within `int`'s range.
fn is_java_int(s: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(s) else { return false };
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        Some(_) => (false, s),
        None => return false,
    };
    if digits.is_empty() {
        return false;
    }
    let mut v: i64 = 0;
    for c in digits.chars() {
        let Some(d) = java_digit(c) else { return false };
        v = v * 10 + d as i64;
        if v > i32::MAX as i64 + 1 {
            return false;
        }
    }
    negative || v <= i32::MAX as i64
}

/// `Character.digit(c, 10)`: Unicode lays each script's decimal digits out as runs of ten, zero
/// first.
fn java_digit(c: char) -> Option<u32> {
    if c.is_ascii() {
        return c.to_digit(10);
    }
    if !java::is_digit(c) {
        return None;
    }
    let mut start = c as u32;
    while start > 0 && char::from_u32(start - 1).is_some_and(java::is_digit) {
        start -= 1;
    }
    Some((c as u32 - start) % 10)
}
