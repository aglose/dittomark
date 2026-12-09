//! lint's `RestrictionsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RestrictionsDetector.kt`.
//! Issues:
//! - ValidRestrictions: Invalid Restrictions Descriptor (xml-local)
//!
//! A `res/xml` file whose root tag is `<restrictions>`: its `<restriction>` elements, recursively,
//! must have `android:restrictionType`, `android:key` and `android:title`, unique literal keys,
//! the attributes their type needs, and children only where the type is a bundle.

use crate::rules::prelude::*;
use std::borrow::Cow;
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static VALID_RESTRICTIONS: RuleMeta = RuleMeta {
    id: "ValidRestrictions",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VALID_RESTRICTIONS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Copied by lint from Google Play's `AppRestrictionBuilder`.
const MAX_NESTING_DEPTH: usize = 20;
const MAX_NUMBER_OF_NESTED_RESTRICTIONS: usize = 1000;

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
        if f.name(root) != b"restrictions" {
            return;
        }
        let mut keys = HashSet::new();
        validate_nested(f, root, None, &mut keys, 0, out);
    }
}

/// `validateNestedRestrictions`: the `<restriction>` children of an element.
fn validate_nested<'a>(f: &XmlFile<'a>, e: u32, ty: Option<&[u8]>, keys: &mut HashSet<Cow<'a, [u8]>>, depth: usize, out: &mut Sink) {
    let count = f.children(e).count();
    if depth == 0 || ty == Some(b"bundle") || ty == Some(b"bundle_array") {
        if let Some(default) = f.attr_uri(e, ANDROID_URI, b"defaultValue") {
            // lint interpolates the root's type, which it does not have, as `null`.
            let ty = ty.map_or(Cow::Borrowed("null"), String::from_utf8_lossy);
            out.report_attr(&VALID_RESTRICTIONS, e, default, format!("Restriction type `{ty}` should not have a default value"));
        }
        for child in f.children(e) {
            if f.name(child) != b"restriction" {
                out.report(&VALID_RESTRICTIONS, child, f.elem(child).name_start, format!("Unexpected tag `<{}>`, expected `<restriction>`", f.name_str(child)));
                continue;
            }
            validate_restriction(f, child, depth + 1, keys, out);
        }
        if depth == 0 {
            // `<restrictions />` is fine.
        } else if ty == Some(b"bundle_array") {
            if count != 1 {
                out.report_element(&VALID_RESTRICTIONS, f, e, "Expected exactly one child for restriction of type `bundle_array`");
            }
        } else if count == 0 {
            out.report_element(&VALID_RESTRICTIONS, f, e, "Restriction type `bundle` should have at least one nested restriction");
        }
        if count > MAX_NUMBER_OF_NESTED_RESTRICTIONS {
            out.report_element(
                &VALID_RESTRICTIONS,
                f,
                e,
                format!("Invalid nested restriction: too many nested restrictions (was {count}, max {MAX_NUMBER_OF_NESTED_RESTRICTIONS})"),
            );
        } else if depth > MAX_NESTING_DEPTH {
            // lint's message lacks the closing parenthesis.
            out.report_element(&VALID_RESTRICTIONS, f, e, format!("Invalid nested restriction: nesting depth {depth} too large (max {MAX_NESTING_DEPTH}"));
        }
    } else if count > 0 {
        out.report(
            &VALID_RESTRICTIONS,
            e,
            f.elem(e).name_start,
            "Only restrictions of type `bundle` and `bundle_array` can have one or multiple nested restriction elements",
        );
    }
}

/// `validateRestriction`: one `<restriction>`, then its children.
fn validate_restriction<'a>(f: &XmlFile<'a>, e: u32, depth: usize, keys: &mut HashSet<Cow<'a, [u8]>>, out: &mut Sink) {
    let ty = required(f, e, b"restrictionType", out);
    let key = required(f, e, b"key", out);
    let title = required(f, e, b"title", out);
    let (Some(ty), Some(key), Some(_)) = (ty, key, title) else { return };

    if key.starts_with(b"@string/") {
        let a = f.attr_uri(e, ANDROID_URI, b"key").unwrap();
        let (line, col) = f.value_line_col(a);
        out.report_line_col(&VALID_RESTRICTIONS, e, line, col, "Keys cannot be localized, they should be specified with a string literal");
    } else if keys.contains(&key) {
        let a = f.attr_uri(e, ANDROID_URI, b"key").unwrap();
        let (line, col) = f.value_line_col(a);
        out.report_line_col(&VALID_RESTRICTIONS, e, line, col, format!("Duplicate key `{}`", String::from_utf8_lossy(&key)));
    } else {
        keys.insert(key);
    }

    match &*ty {
        // `entries` and `entryValues`; lint's `||` stops at the first present one, so a missing
        // `entryValues` is reported only when `entries` is missing too.
        b"choice" | b"multi-select" => {
            if required(f, e, b"entries", out).is_none() {
                required(f, e, b"entryValues", out);
            }
        }
        b"hidden" => {
            required(f, e, b"defaultValue", out);
        }
        b"integer" => {
            if let Some(a) = f.attr_uri(e, ANDROID_URI, b"defaultValue") {
                let value = f.value(a);
                if !value.starts_with(b"@") && !java_integer_decodes(&value) {
                    let (line, col) = f.value_line_col(a);
                    out.report_line_col(&VALID_RESTRICTIONS, e, line, col, "Invalid number");
                }
            }
        }
        _ => {}
    }
    validate_nested(f, e, Some(&ty), keys, depth, out);
}

/// `checkRequiredAttribute`: the value of `android:<name>`, else a report naming the attribute
/// with the prefix the element would use for the Android namespace (`lookupPrefix`).
fn required<'a>(f: &XmlFile<'a>, e: u32, name: &[u8], out: &mut Sink) -> Option<Cow<'a, [u8]>> {
    if let Some(a) = f.attr_uri(e, ANDROID_URI, name) {
        return Some(f.value(a));
    }
    let name = String::from_utf8_lossy(name);
    let full = match lookup_prefix(f, e) {
        Some(prefix) => format!("{}:{name}", String::from_utf8_lossy(prefix)),
        None => name.into_owned(),
    };
    out.report_element(&VALID_RESTRICTIONS, f, e, format!("Missing required attribute `{full}`"));
    None
}

/// The DOM's `lookupPrefix(ANDROID_URI)` (Xerces) for an unprefixed element: from the element
/// up, the first `xmlns:p` declaration of the namespace (attributes in the DOM's order, sorted by
/// name) whose prefix is still bound to it at the element.
fn lookup_prefix<'a>(f: &XmlFile<'a>, e: u32) -> Option<&'a [u8]> {
    let mut cur = Some(e);
    while let Some(el) = cur {
        for a in f.attrs_lint_order(el) {
            let name = f.attr_name(a);
            if let Some(prefix) = name.strip_prefix(b"xmlns:") {
                if f.attr_value(a) == ANDROID_URI && f.ns_uri(e, prefix) == Some(ANDROID_URI) {
                    return Some(prefix);
                }
            }
        }
        cur = f.parent(el);
    }
    None
}

/// Whether `java.lang.Integer.decode` accepts the text: an optional sign, a radix prefix (`0x`,
/// `0X`, `#`, or a `0` before more digits for octal), then digits of that radix (as
/// `Character.digit` reads them: other scripts' decimal digits, and full-width letters, count)
/// whose value fits an `int`.
fn java_integer_decodes(text: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(text) else { return false };
    let units: Vec<u16> = s.encode_utf16().collect();
    if units.is_empty() {
        return false;
    }
    let mut i = 0;
    let negative = units[0] == b'-' as u16;
    if negative || units[0] == b'+' as u16 {
        i += 1;
    }
    let rest = &units[i..];
    let starts = |p: &str| rest.len() >= p.len() && rest.iter().zip(p.bytes()).all(|(&u, b)| u == b as u16);
    let radix: u32 = if starts("0x") || starts("0X") {
        i += 2;
        16
    } else if starts("#") {
        i += 1;
        16
    } else if starts("0") && units.len() > 1 + i {
        i += 1;
        8
    } else {
        10
    };
    let digits = &units[i..];
    if digits.is_empty() || digits[0] == b'-' as u16 || digits[0] == b'+' as u16 {
        return false;
    }
    let limit: u64 = if negative { 1 << 31 } else { (1 << 31) - 1 };
    let mut value: u64 = 0;
    for &u in digits {
        let Some(d) = java_digit(u, radix) else { return false };
        value = value * radix as u64 + d as u64;
        if value > limit {
            return false;
        }
    }
    true
}

/// `Character.digit(char, radix)`.
pub(super) fn java_digit(u: u16, radix: u32) -> Option<u32> {
    let value = match u {
        0x30..=0x39 => (u - 0x30) as u32,
        0x41..=0x5A => (u - 0x41) as u32 + 10,
        0x61..=0x7A => (u - 0x61) as u32 + 10,
        0xFF21..=0xFF3A => (u - 0xFF21) as u32 + 10,
        0xFF41..=0xFF5A => (u - 0xFF41) as u32 + 10,
        _ => {
            // A decimal digit of another script. Unicode encodes those in runs of ten, zero
            // first, so the value is the distance from the start of the run, modulo ten.
            let c = char::from_u32(u as u32)?;
            if !java::is_digit(c) {
                return None;
            }
            let mut start = u as u32;
            while start > 0 && char::from_u32(start - 1).is_some_and(java::is_digit) {
                start -= 1;
            }
            (u as u32 - start) % 10
        }
    };
    (value < radix).then_some(value)
}
