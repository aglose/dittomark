//! lint's `GridLayoutDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GridLayoutDetector.java`.
//! Issues:
//! - GridLayout: GridLayout validation (xml-local)
//!
//! Two things, both reported at the offending attribute:
//! - a child's `android:layout_column` / `android:layout_row` outside the grid's declared
//!   `android:columnCount` / `android:rowCount`. lint's comparison is `>=` for columns but `>` for
//!   rows, so a row equal to the count passes; a count of `-1` is lint's "not declared". Numbers
//!   are read the way Java's `Integer.decode` reads them (sign, `0x`/`#` hexadecimal, leading-zero
//!   octal); anything else, a resource reference for one, is "not declared". A child without the
//!   attribute counts as -1, which only a negative count can be at or below; lint then fails for
//!   want of an attribute to point at, and nothing is reported here.
//! - on the support library's GridLayout, grid attributes written in the `android:` namespace
//!   where the library reads them from the app namespace.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static GRID_LAYOUT: RuleMeta = RuleMeta {
    id: "GridLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GRID_LAYOUT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const AUTO_URI: &[u8] = b"http://schemas.android.com/apk/res-auto";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["GridLayout", "android.support.v7.widget.GridLayout", "androidx.gridlayout.widget.GridLayout"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let rows = int_attr(f, e, b"rowCount");
        let columns = int_attr(f, e, b"columnCount");
        if (columns != -1 || rows != -1) && f.elem(e).has_child_elems {
            for child in f.children(e) {
                for a in f.attrs(child) {
                    if !f.is_android(a) {
                        continue;
                    }
                    match f.local(a) {
                        b"layout_column" if columns != -1 => {
                            let column = decode(f.attr_value(a)).unwrap_or(-1);
                            if column >= columns {
                                out.report_attr(&GRID_LAYOUT, child, a, format!("Column attribute ({column}) exceeds declared grid column count ({columns})"));
                            }
                        }
                        b"layout_row" if rows != -1 => {
                            let row = decode(f.attr_value(a)).unwrap_or(-1);
                            if row > rows {
                                out.report_attr(&GRID_LAYOUT, child, a, format!("Row attribute ({row}) exceeds declared grid row count ({rows})"));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        if f.name(e) != b"GridLayout" {
            // The support library's GridLayout takes its own attributes from the app namespace.
            wrong_namespace(f, e, &["columnCount", "orientation", "rowCount", "useDefaultMargins", "alignmentMode", "columnOrderPreserved", "rowOrderPreserved"], out);
            for child in f.children(e) {
                wrong_namespace(
                    f,
                    child,
                    &["layout_column", "layout_columnSpan", "layout_gravity", "layout_row", "layout_rowSpan", "layout_rowWeight", "layout_columnWeight"],
                    out,
                );
            }
        }
    }
}

/// An `android:` attribute as a number, or -1 where lint takes its default: absent, empty, or
/// not a number.
fn int_attr(f: &XmlFile, e: u32, name: &[u8]) -> i32 {
    f.android_str(e, name).and_then(decode).unwrap_or(-1)
}

/// Java's `Integer.decode`: an optional sign, then `0x`, `0X` or `#` for hexadecimal, a leading
/// `0` (with more after it) for octal, else decimal; `None` where it throws.
fn decode(v: &[u8]) -> Option<i32> {
    let (negative, mut rest) = match v.first()? {
        b'-' => (true, &v[1..]),
        b'+' => (false, &v[1..]),
        _ => (false, v),
    };
    let radix: i64 = if rest.starts_with(b"0x") || rest.starts_with(b"0X") {
        rest = &rest[2..];
        16
    } else if rest.starts_with(b"#") {
        rest = &rest[1..];
        16
    } else if rest.starts_with(b"0") && rest.len() > 1 {
        rest = &rest[1..];
        8
    } else {
        10
    };
    if rest.is_empty() {
        return None;
    }
    let mut n: i64 = 0;
    for &b in rest {
        let digit = (b as char).to_digit(radix as u32)? as i64;
        n = n * radix + digit;
        if n > i32::MAX as i64 + 1 {
            return None;
        }
    }
    let n = if negative { -n } else { n };
    i32::try_from(n).ok()
}

fn wrong_namespace(f: &XmlFile, e: u32, names: &[&str], out: &mut Sink) {
    for a in f.attrs(e) {
        if !f.is_android(a) {
            continue;
        }
        let local = f.local(a);
        let Some(name) = names.iter().find(|n| n.as_bytes() == local) else { continue };
        let message = match app_prefix(f) {
            Some(prefix) => format!("Wrong namespace; with v7 `GridLayout` you should use {}:{name}", String::from_utf8_lossy(prefix)),
            None => format!(
                "Wrong namespace; with v7 `GridLayout` you should use app:{name} (and add `xmlns:app=\"http://schemas.android.com/apk/res-auto\"` to your root element)"
            ),
        };
        out.report_attr(&GRID_LAYOUT, e, a, message);
    }
}

/// The prefix the root element binds to the app namespace. lint takes the first such declaration
/// in the DOM's attribute order, which is by name and not as written: of two prefixes, the one
/// that sorts first.
fn app_prefix<'a>(f: &XmlFile<'a>) -> Option<&'a [u8]> {
    let root = f.root()?;
    f.attrs(root)
        .iter()
        .filter(|a| f.attr_value(a) == AUTO_URI)
        .filter_map(|a| f.attr_name(a).strip_prefix(b"xmlns:"))
        .min()
}
