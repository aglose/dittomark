//! lint's `TooManyViewsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TooManyViewsDetector.java`.
//! Issues:
//! - TooDeepLayout: Layout hierarchy is too deep (xml-local)
//! - TooManyViews: Layout has too many views (xml-local)
//!
//! lint counts every element of a layout file as it visits them, markers such as `<include>`,
//! `<requestFocus>` and data binding's `<layout>`, `<data>` and `<variable>` included, and warns
//! once at the element that is the 80th, and once at the first element ten levels deep. Both are
//! read off the flat element array: the 80th element is index 79, the level is `depth + 1`.
//!
//! The limits are 80 views and 10 levels unless the environment variables
//! `ANDROID_LINT_MAX_VIEW_COUNT` and `ANDROID_LINT_MAX_DEPTH` say otherwise, as in lint (where a
//! value that is not a number, or is 0, means the default).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TOO_DEEP_LAYOUT: RuleMeta = RuleMeta {
    id: "TooDeepLayout",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TOO_MANY_VIEWS: RuleMeta = RuleMeta {
    id: "TooManyViews",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TOO_DEEP_LAYOUT, &TOO_MANY_VIEWS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

pub struct Check {
    max_views: i64,
    max_depth: i64,
}

/// A limit from the environment, as lint reads it: Java's `Integer.parseInt`, with anything it
/// rejects, and 0, standing for the default.
fn limit(var: &str, default: i64) -> i64 {
    match std::env::var(var).ok().and_then(|v| v.parse::<i32>().ok()) {
        Some(n) if n != 0 => n as i64,
        _ => default,
    }
}

impl Default for Check {
    fn default() -> Check {
        Check { max_views: limit("ANDROID_LINT_MAX_VIEW_COUNT", 80), max_depth: limit("ANDROID_LINT_MAX_DEPTH", 10) }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let elems = &f.doc.elems;
        let (max_views, max_depth) = (self.max_views, self.max_depth);
        // A file with fewer elements than the limit on levels has fewer levels than that too.
        if (elems.len() as i64) < max_depth.min(max_views) {
            return;
        }
        // The first element that deep; lint warns once however many there are.
        if let Some(e) = elems.iter().position(|el| el.depth as i64 + 1 == max_depth) {
            let e = e as u32;
            out.report(&TOO_DEEP_LAYOUT, e, element_location(f, e), format!("`{}` has more than {max_depth} levels, bad for performance", file_name(f)));
        }
        if max_views > 0 && elems.len() as i64 >= max_views {
            let e = (max_views - 1) as u32;
            out.report(&TOO_MANY_VIEWS, e, element_location(f, e), format!("`{}` has more than {max_views} views, bad for performance", file_name(f)));
        }
    }
}

fn file_name<'a>(f: &XmlFile<'a>) -> &'a str {
    f.path.rsplit('/').next().unwrap_or(f.path)
}

/// lint's `getElementLocation(element)`: the element itself (its `<`) when all of it, end tag
/// included, is on one line; otherwise only its tag name.
fn element_location(f: &XmlFile, e: u32) -> u32 {
    let el = f.elem(e);
    if f.line_of(el.start) == f.line_of(el.close_end) {
        el.start
    } else {
        el.name_start
    }
}
