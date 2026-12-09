//! lint's `VectorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/VectorDetector.java`.
//! Issues:
//! - VectorRaster: Vector Image Generation (gradle)
//!
//! Two parts, both on drawable files:
//! - `checkSize`, always: a root element (vector or not) with both `android:width` and
//!   `android:height` in `dp`/`dip` (digits first, an `int` after the unit is cut off), the width
//!   over 200, else the height over 200, is reported at that attribute's value.
//! - `checkSupported`, for a `<vector>` root outside a `-v24`+ folder: `<clip-path>` elements, the
//!   attributes `android:autoMirrored`/`trimPathStart`/`trimPathEnd`/`trimPathOffset`, and every
//!   attribute whose value is a resource reference, anywhere in the vector. These are reported
//!   only where AGP generates PNGs for the vector (`filterIncident`): in a Gradle module
//!   (lint's command line reports none of them) whose minSdk is below 24 and that does not set
//!   `vectorDrawables.useSupportLibrary = true`; and below 21 too (folder version included)
//!   unless the file has a `<gradient>` (or else an `android:fillType`), which AGP 3.1+ / 3.2+
//!   rasterizes up to 24. The message names the threshold, 21 or 24.
//!
//! The module's minSdk is the literal its build script states (`ModuleInfo::min_sdk`): a module
//! whose minSdk greenlight cannot read (a convention plugin, a catalog entry it cannot resolve) gets
//! none of the conditional findings. `useSupportLibrary` is read from `defaultConfig` (not from
//! product flavors). The main project is the module itself, as when each module's own lint task
//! reports.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VECTOR_RASTER: RuleMeta = RuleMeta {
    id: "VectorRaster",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VECTOR_RASTER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A conditional incident. `n`: bits 0-1 the message (0 tag, 1 attribute, 2 reference), bit 2
/// `containsGradient`, bit 3 `containsFillType` (only without a gradient), bits 8.. the folder
/// version plus one (0 for none); bits 32.. the line for an explicit position (value locations),
/// else 0.
const CONDITIONAL: u16 = 1;
/// A module's `build.gradle.kts`: `n` is 1 if it sets `vectorDrawables.useSupportLibrary = true`.
const BUILD_SCRIPT: u16 = 2;

const TAG_MESSAGE: &str = "This tag is not supported in images generated from this vector icon for API < {}; check generated icon to make sure it looks acceptable";
const ATTR_MESSAGE: &str = "This attribute is not supported in images generated from this vector icon for API < {}; check generated icon to make sure it looks acceptable";
const REF_MESSAGE: &str = "Resource references will not work correctly in images generated for this vector icon for API < {}; check generated icon to make sure it looks acceptable";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Drawable]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        check_size(f, root, out);
        if f.name(root) != b"vector" {
            return;
        }
        let version = folder_version(f.folder());
        if version >= 24 {
            return;
        }
        let mut gradient = false;
        let mut fill_type = false;
        for e in f.elems() {
            gradient |= f.name(e) == b"gradient";
            fill_type |= f.attr_uri(e, ANDROID_URI, b"fillType").is_some();
        }
        let base = (gradient as u64) << 2 | ((!gradient && fill_type) as u64) << 3 | ((version + 1) as u64) << 8;
        // `checkSupported`, element by element in document order.
        for e in f.elems() {
            if f.name(e) == b"clip-path" {
                // `context.getLocation(element)`
                out.fact(CONDITIONAL, e, f.elem(e).start, b"", b"", b"", base);
            }
            for a in f.attrs_lint_order(e) {
                let is_android = f.attr_ns_uri(e, a) == Some(ANDROID_URI);
                if is_android && matches!(f.dom_local_name(a), Some(b"autoMirrored" | b"trimPathStart" | b"trimPathEnd" | b"trimPathOffset")) {
                    // `context.getNameLocation(attr)`
                    out.fact(CONDITIONAL, e, a.name_start, b"", b"", b"", base | 1);
                }
                if parse_ref(&f.value(a)).is_some() {
                    // `context.getValueLocation(attr)`: the name's line when the value starts on
                    // a later one.
                    let (line, col) = f.value_line_col(a);
                    out.fact(CONDITIONAL, e, a.value_start, &col.to_le_bytes(), b"", b"", base | 2 | (line as u64) << 32);
                }
            }
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if is_build_script(f.path) {
            out.fact(BUILD_SCRIPT, u32::MAX, 0, b"", b"", b"", uses_support_library_vectors(f, n) as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(CONDITIONAL);
        if facts.is_empty() {
            return;
        }
        let scripts = p.own(BUILD_SCRIPT);
        for fact in facts {
            let m = p.module(fact.file);
            if m == u32::MAX {
                continue;
            }
            // `project.isGradleProject()`, with a minSdk greenlight can read.
            let use_support_lib = match p.module_info.get(m as usize).and_then(|i| i.vector_support_lib) {
                Some(v) => v,
                None => {
                    let dir = p.modules[m as usize].as_str();
                    let Some(script) = scripts.iter().find(|s| script_dir(p.path(s.file)) == dir) else { continue };
                    script.n == 1
                }
            };
            let Some(min_sdk) = p.module_info[m as usize].min_sdk else { continue };
            if min_sdk >= 24 || use_support_lib {
                continue;
            }
            let gradient = fact.n & 4 != 0;
            let fill_type = fact.n & 8 != 0;
            let version = ((fact.n >> 8) & 0xff_ffff) as i64 - 1;
            let mut threshold = 24;
            if !gradient && !fill_type {
                threshold = 21;
                if min_sdk >= 21 || version >= 21 {
                    continue;
                }
            }
            let template = match fact.n & 3 {
                0 => TAG_MESSAGE,
                1 => ATTR_MESSAGE,
                _ => REF_MESSAGE,
            };
            let msg = template.replace("{}", &threshold.to_string());
            let line = (fact.n >> 32) as u32;
            if line == 0 {
                out.report_with(&VECTOR_RASTER, fact, None, msg);
            } else {
                if out.suppressed_at(&VECTOR_RASTER, fact) {
                    continue;
                }
                let col = u32::from_le_bytes(p.s(fact.a).try_into().unwrap_or([0; 4]));
                out.report_at(&VECTOR_RASTER, fact.file, line, col, msg);
            }
        }
    }
}

/// `checkSize`.
fn check_size(f: &XmlFile, root: u32, out: &mut Sink) {
    let (Some(width), Some(height)) = (f.attr_uri(root, ANDROID_URI, b"width"), f.attr_uri(root, ANDROID_URI, b"height")) else { return };
    let wrong = if dip_size(&f.value(width)) > 200 {
        width
    } else if dip_size(&f.value(height)) > 200 {
        height
    } else {
        return;
    };
    let (line, col) = f.value_line_col(wrong);
    out.report_line_col(
        &VECTOR_RASTER,
        root,
        line,
        col,
        "Limit vector icons sizes to 200\u{D7}200 to keep icon drawing fast; see https://developer.android.com/studio/write/vector-asset-studio#when for more",
    );
}

/// `getDipSize`: -1 unless the value starts with a digit (`Character.isDigit`) and ends in `dp`
/// or `dip` with an `int` before it.
fn dip_size(s: &[u8]) -> i64 {
    let Ok(s) = std::str::from_utf8(s) else { return -1 };
    match s.chars().next() {
        Some(c) if java::is_digit(c) => {}
        _ => return -1,
    }
    let Some(num) = s.strip_suffix("dp").or_else(|| s.strip_suffix("dip")) else { return -1 };
    parse_java_int(num).unwrap_or(-1)
}

/// `Integer.parseInt`: an optional sign and decimal digits, within `int` range. (Java also takes
/// non-ASCII decimal digits there; a size written with them is read as no size here.)
fn parse_java_int(s: &str) -> Option<i64> {
    let (neg, digits) = match s.as_bytes().first()? {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut v: i64 = 0;
    for b in digits.bytes() {
        v = v * 10 + (b - b'0') as i64;
        if v > i32::MAX as i64 + 1 {
            return None;
        }
    }
    let v = if neg { -v } else { v };
    (v >= i32::MIN as i64 && v <= i32::MAX as i64).then_some(v)
}

/// The version qualifier of a resource folder (`drawable-anydpi-v21` → 21), or -1.
fn folder_version(folder: &str) -> i64 {
    let Some(i) = folder.rfind('-') else { return -1 };
    match folder[i + 1..].strip_prefix('v') {
        Some(digits) if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) => digits.parse().unwrap_or(-1),
        _ => -1,
    }
}

use super::vector_path::{is_build_script, script_dir, uses_support_library_vectors};
