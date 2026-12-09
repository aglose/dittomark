//! lint's `ActivityIconColorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ActivityIconColorDetector.kt`.
//! Issues:
//! - ActivityIconColor: Ongoing activity icon is not white (Kotlin + drawable/mipmap XML & images)
//!
//! Phase 1 finds calls to `androidx.wear.ongoing.OngoingActivity.Builder.setAnimatedIcon` and
//! `setStaticIcon`, resolving the resource argument (`R.drawable.<name>`, `R.mipmap.<name>`, or a
//! local/property constant initialized to one). Phase 2 (`finish`) checks matching drawable/mipmap
//! resources:
//! - XML drawables/mipmaps: `fillColor`, `strokeColor`, or `color` attributes whose value matches
//!   `#[a-fA-F\d]{6}` (6-digit hex) and is neither `#000000` nor `#ffffff` are reported at the
//!   attribute value location.
//! - Binary images (excluding `.xml` and `.json`): decoded via `crate::image::read` and checked
//!   with `IconDetector.isWhite`; non-white images are reported at the Kotlin call argument.

use super::types::Typed;
use crate::engine::FileKind;
use crate::image::{self, Known, Pixels};
use crate::rules::prelude::*;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static ACTIVITY_ICON_COLOR: RuleMeta = RuleMeta {
    id: "ActivityIconColor",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACTIVITY_ICON_COLOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A call to `OngoingActivity.Builder.setAnimatedIcon` / `setStaticIcon`:
/// `a` = resource name (e.g. `"ic_foo"`), `n` = 1 if animated else 0.
const ICON_CALL: u16 = 1;
/// An XML `fillColor` / `strokeColor` / `color` attribute in `res/drawable*` or `res/mipmap*`
/// with a non-black/non-white 6-hex color: `a` = resource name (filename without `.xml`).
const XML_COLOR: u16 = 2;

const BUILDER_FQ: &str = "androidx.wear.ongoing.OngoingActivity.Builder";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Drawable, XmlKind::Mipmap]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["fillColor", "strokeColor", "color"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        let val = f.value(a);
        if !is_non_monochrome_six_hex(val.as_ref()) {
            return;
        }
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        let res_name = file_name.strip_suffix(".xml").unwrap_or(file_name);
        if res_name.is_empty() {
            return;
        }
        out.fact(XML_COLOR, e, a.value_start, res_name.as_bytes(), b"", b"", 0);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = callee_name(f, call) else { return };
        if !matches!(name, b"setAnimatedIcon" | b"setStaticIcon") {
            return;
        }
        let Some(is_animated) = cx.for_all_callees(call, |_, callee| {
            let sig = &callee.sig;
            if &*sig.owner == BUILDER_FQ && matches!(&*sig.name, "setAnimatedIcon" | "setStaticIcon") {
                Some(&*sig.name == "setAnimatedIcon")
            } else {
                None
            }
        }) else {
            return;
        };
        let Some(first_arg) = value_args(f, call).next() else { return };
        let Some(arg_expr) = arg_expression(f, first_arg) else { return };
        let Some(res_name) = extract_resource_name(f, arg_expr, 0) else { return };
        out.fact(ICON_CALL, arg_expr, f.span(arg_expr).0, res_name.as_bytes(), b"", b"", u64::from(is_animated));
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let calls = p.own(ICON_CALL);
        if calls.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        // Match `iconSetCalls[url.name] = IconSetterInfo(...)`: last call in lint visiting order wins.
        let mut ordered_calls: Vec<&Fact> = calls.iter().filter(|f| !gradle || !p.in_test_sources(f.file)).collect();
        if ordered_calls.is_empty() {
            return;
        }
        ordered_calls.sort_by_key(|f| (p.lint_rank(f.file), f.off));
        let mut by_mod_name: HashMap<(u32, &str), &Fact> = HashMap::new();
        for &fact in &ordered_calls {
            let m = p.module(fact.file);
            by_mod_name.insert((m, p.str(fact.a)), fact);
        }

        // Phase 2a: XML drawables / mipmaps.
        for xml_fact in p.own(XML_COLOR) {
            if gradle && p.in_test_sources(xml_fact.file) {
                continue;
            }
            let m = p.module(xml_fact.file);
            let res_name = p.str(xml_fact.a);
            if let Some(&call_fact) = by_mod_name.get(&(m, res_name)) {
                out.report(&ACTIVITY_ICON_COLOR, xml_fact, message(call_fact.n != 0));
            }
        }

        // Phase 2b: binary drawable / mipmap images.
        let mut candidates: Vec<(u32, &Fact)> = Vec::new();
        for (i, sf) in p.files.iter().enumerate() {
            let idx = i as u32;
            if sf.kind == FileKind::Dir || (gradle && p.in_test_sources(idx)) {
                continue;
            }
            let Some((folder, file_name)) = res_folder_and_file(&sf.rel) else { continue };
            let folder_base = folder.split('-').next().unwrap_or(folder);
            if folder_base != "drawable" && folder_base != "mipmap" {
                continue;
            }
            if file_name.ends_with(".xml") || file_name.ends_with(".json") {
                continue;
            }
            let res_name = file_name.rsplit_once('.').map_or(file_name, |(stem, _)| stem);
            let m = p.module(idx);
            if let Some(&call_fact) = by_mod_name.get(&(m, res_name)) {
                candidates.push((idx, call_fact));
            }
        }
        if candidates.is_empty() {
            return;
        }
        let file_ids: Vec<u32> = candidates.iter().map(|&(idx, _)| idx).collect();
        let results = p.read_files(&file_ids, |_, bytes| {
            let b = bytes?;
            match image::read(b) {
                Known::Is(Some(img)) if matches!(img.pixels, Pixels::Argb(_)) => Some(is_white(&img)),
                _ => None,
            }
        });
        let mut reported_calls: HashSet<(u32, u32)> = HashSet::new();
        for ((_, call_fact), white) in candidates.into_iter().zip(results) {
            if white == Some(false) && reported_calls.insert((call_fact.file, call_fact.off)) {
                out.report(&ACTIVITY_ICON_COLOR, call_fact, message(call_fact.n != 0));
            }
        }
    }
}

fn message(is_animated: bool) -> &'static str {
    if is_animated {
        "The animated icon for an ongoing activity should be white with a transparent background"
    } else {
        "The static icon for an ongoing activity should be white with a transparent background"
    }
}

/// Matches `ActivityIconColorDetector`: `COLOR_REGEX = Regex("#[a-fA-F\\d]{6}")` and neither
/// `#000000` nor `#ffffff` (case-insensitive).
fn is_non_monochrome_six_hex(val: &[u8]) -> bool {
    val.len() == 7
        && val[0] == b'#'
        && val[1..].iter().all(|b| b.is_ascii_hexdigit())
        && !val.eq_ignore_ascii_case(b"#000000")
        && !val.eq_ignore_ascii_case(b"#ffffff")
}

/// Extract `(folder, file_name)` from a path containing `/res/<folder>/<file_name>` or starting
/// with `res/<folder>/<file_name>`.
fn res_folder_and_file(rel: &str) -> Option<(&str, &str)> {
    let after_res = rel.strip_prefix("res/").or_else(|| rel.split_once("/res/").map(|(_, r)| r))?;
    let (folder, file_name) = after_res.split_once('/')?;
    if file_name.contains('/') {
        return None;
    }
    Some((folder, file_name))
}

/// Extract a resource name from `R.<type>.<name>`, `<pkg>.R.<type>.<name>`, or a local/member
/// `val` initialized to such a resource reference.
fn extract_resource_name<'a>(f: &'a KtFile, expr: u32, depth: u8) -> Option<&'a str> {
    if depth > 4 {
        return None;
    }
    let tree = f.tree;
    let e = unwrap_parens(f, expr);
    match tree.k(e) {
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if tree.k(sel) != K::NameRef {
                return None;
            }
            let res_name = f.text_str(sel).trim_matches('`');
            if tree.k(recv) != K::DotQualified {
                return None;
            }
            let (r_owner, r_type) = qualified_parts(f, recv)?;
            if tree.k(r_type) != K::NameRef {
                return None;
            }
            let r_owner_last = match tree.k(r_owner) {
                K::NameRef => f.text_str(r_owner),
                K::DotQualified => qualified_parts(f, r_owner).map(|(_, s)| f.text_str(s))?,
                _ => return None,
            };
            if r_owner_last == "R" && !res_name.is_empty() {
                Some(res_name)
            } else {
                None
            }
        }
        K::NameRef => {
            let target = f.text(e);
            // Look for an enclosing local `val` or class property initialized to a resource ref.
            let mut cur = tree.parent_of(e);
            while let Some(scope) = cur {
                if matches!(tree.k(scope), K::Block | K::ClassBody | K::File) {
                    for child in tree.children(scope) {
                        if tree.k(child) == K::Property && f.name(child) == Some(target) && f.span(child).0 < f.span(e).0 {
                            if let Some(init) = crate::rules::psi::initializer(f, child) {
                                return extract_resource_name(f, init, depth + 1);
                            }
                        }
                    }
                }
                cur = tree.parent_of(scope);
            }
            None
        }
        _ => None,
    }
}

fn unwrap_parens(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        match f.tree.first_child(e) {
            Some(c) => e = c,
            None => break,
        }
    }
    e
}

/// `IconDetector.isWhite`: every pixel that is not fully transparent is white, or a grey pixel
/// that differs from at least one 4-connected neighbour (anti-aliasing).
fn is_white(img: &image::Image) -> bool {
    let (w, h) = (img.width, img.height);
    let rgb = |x: u32, y: u32| img.rgb(x, y).unwrap_or(0);
    for y in 0..h {
        for x in 0..w {
            let c = rgb(x, y);
            if c & 0xFF00_0000 != 0 && c & 0x00FF_FFFF != 0x00FF_FFFF {
                let (r, g, b) = ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff);
                if r == g && r == b {
                    if (x < w - 1 && c != rgb(x + 1, y))
                        || (x > 0 && c != rgb(x - 1, y))
                        || (y < h - 1 && c != rgb(x, y + 1))
                        || (y > 0 && c != rgb(x, y - 1))
                    {
                        continue;
                    }
                }
                return false;
            }
        }
    }
    true
}
