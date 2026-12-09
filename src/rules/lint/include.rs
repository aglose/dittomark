//! lint's `IncludeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IncludeDetector.java`.
//! Issues:
//! - IncludeLayoutParam: Ignored layout params on include (xml-local)
//!
//! lint looks at the attributes of an `<include>` whose local name starts with `layout_`. A
//! `layout_width` or `layout_height` counts as present in whatever namespace it is written
//! (`tools:layout_width` too: the detector compares local names only), while any other layout
//! parameter counts, and is reported, only in the Android namespace. The attribute `layout`
//! itself has no namespace and no `layout_` prefix.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INCLUDE_LAYOUT_PARAM: RuleMeta = RuleMeta {
    id: "IncludeLayoutParam",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCLUDE_LAYOUT_PARAM];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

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
        &["include"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let (mut has_width, mut has_height, mut has_other) = (false, false, false);
        for a in f.attrs(e) {
            let Some(name) = layout_param(f, a) else { continue };
            match name {
                b"layout_width" => has_width = true,
                b"layout_height" => has_height = true,
                _ => has_other |= f.is_android(a),
            }
        }
        // With both sizes the parameters apply; with no parameter at all there is nothing to lose.
        if (has_width && has_height) || !(has_width || has_height || has_other) {
            return;
        }
        // A size on its own is flagged only when it is the only layout parameter.
        let flag_width = !has_other && has_width;
        let flag_height = !has_other && has_height;
        let condition = if !has_width && !has_height {
            "both `layout_width` and `layout_height` are also specified"
        } else if !has_width {
            "`layout_width` is also specified"
        } else {
            "`layout_height` is also specified"
        };
        for a in f.attrs(e) {
            let Some(name) = layout_param(f, a) else { continue };
            if !f.is_android(a) || (name == b"layout_width" && !flag_width) || (name == b"layout_height" && !flag_height) {
                continue;
            }
            out.report_attr(
                &INCLUDE_LAYOUT_PARAM,
                e,
                a,
                format!("Layout parameter `{}` ignored unless {condition} on `<include>` tag", String::from_utf8_lossy(name)),
            );
        }
    }
}

/// The local name of an attribute that is a layout parameter: `layout_…`, in some namespace
/// (lint's DOM gives an attribute without a namespace, and an `xmlns:` declaration, no local name).
fn layout_param<'a>(f: &XmlFile<'a>, a: &Attr) -> Option<&'a [u8]> {
    let prefix = f.prefix(a);
    if prefix.is_empty() || prefix == b"xmlns" {
        return None;
    }
    let name = f.local(a);
    name.starts_with(b"layout_").then_some(name)
}
