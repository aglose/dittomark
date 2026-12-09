//! lint's `PxUsageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PxUsageDetector.java`.
//! Issues:
//! - SpUsage: Using dp instead of sp for text sizes (xml-cross)
//! - InOrMmUsage: Using mm or in dimensions (xml-local)
//! - PxUsage: Using 'px' dimension (xml-local)
//! - SmallSp: Text size is too small (xml-local)
//!
//! Three places are looked at, as in lint:
//! - every attribute of a layout or values file, whatever its namespace: a value that is a number
//!   and `px`, `mm` or `in`; and, for `textSize` (and `layout_height`, for small `sp`), `sp` below
//!   11 and `dp`. An attribute without a namespace has no local name in lint's DOM, so a bare
//!   `textSize="12dp"` is not a text size;
//! - the text of `<dimen>`, `<item type="dimen">` and of the items of a `<style>`, where the
//!   element's `name` says whether it is a text size. Here `android:textSize` counts for `dp` but,
//!   in lint, not for small `sp`, and the `px` message is quoted differently;
//! - `textSize="@dimen/x"` where `x` is defined in `dp`: the use and the definitions are noted as
//!   facts and matched in `finish`, within one module. lint takes the first definition its
//!   resource repository lists that is in `dp`: folders in the order of their names (`values`
//!   first), files by name. If that definition has `tools:ignore="SpUsage"` nothing is reported.
//!
//! Quirks kept: a `<style>` is no longer looked at after an item whose first node is not text or
//! whose text is followed by a comment or element (lint's loop `return`s); an `<item type="dimen">`
//! inside a style is reported twice, once as the style's item and once as a dimension.
//!
//! Not reproduced: lint crashes on a text size of more digits than an `int` holds
//! (`99999999999sp`) and then drops the rest of that file's findings; here that attribute is
//! skipped. Dimensions defined in another module or in a library are not looked up.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SP_USAGE: RuleMeta = RuleMeta {
    id: "SpUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static IN_OR_MM_USAGE: RuleMeta = RuleMeta {
    id: "InOrMmUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PX_USAGE: RuleMeta = RuleMeta {
    id: "PxUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SMALL_SP: RuleMeta = RuleMeta {
    id: "SmallSp",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SP_USAGE, &IN_OR_MM_USAGE, &PX_USAGE, &SMALL_SP];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `textSize="@dimen/NAME"`: `a` the name.
const USE: u16 = 1;
/// A dimension defined in `dp`: `a` its name, `b` its value.
const DEFINITION: u16 = 2;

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
        ALL
    }

    fn elements(&self) -> &'static [&'static str] {
        &["style", "dimen", "item"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        let v = f.attr_value(a);
        let n = v.len();
        if n < 3 {
            return;
        }
        match (v[n - 2], v[n - 1]) {
            (b'p', b'x') if is_number(&v[..n - 2]) => {
                // 0px is 0dp at any density, and 1px is how a hairline is drawn.
                if !is_zero(v) && v != b"1px" {
                    out.report_attr(&PX_USAGE, e, a, "Avoid using \"`px`\" as units; use \"`dp`\" instead");
                }
                return;
            }
            (b'm', b'm') | (b'i', b'n') if is_number(&v[..n - 2]) => {
                if !is_zero(v) {
                    out.report_attr(&IN_OR_MM_USAGE, e, a, in_or_mm_message(&v[n - 2..]));
                }
                return;
            }
            // What is left is about `sp`, `dp`, `dip` and `@dimen/…`.
            (_, last) if last != b'p' && v[0] != b'@' => return,
            _ => {}
        }
        let Some(name) = local_name(f, a) else { return };
        if v.ends_with(b"sp") && (name == b"textSize" || name == b"layout_height") && is_number(&v[..n - 2]) {
            if is_small(v) {
                out.report_attr(&SMALL_SP, e, a, small_message(v));
            }
            return;
        }
        if name != b"textSize" {
            return;
        }
        if is_dp(v) {
            out.report_attr(&SP_USAGE, e, a, "Should use \"`sp`\" instead of \"`dp`\" for text sizes");
        } else if let Some(dimen) = v.strip_prefix(b"@dimen/") {
            out.fact(USE, e, a.name_start, dimen, b"", b"", 0);
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.kind != XmlKind::Values {
            return;
        }
        let tag = f.name(e);
        if tag == b"style" {
            for item in f.children(e) {
                if f.name(item) != b"item" {
                    continue;
                }
                match first_node(f, item) {
                    FirstNode::None => {}
                    FirstNode::Other => return,
                    FirstNode::Text { raw, start, alone } => {
                        check_text(f, item, raw, start, out);
                        if !alone {
                            return;
                        }
                    }
                }
            }
        } else if tag == b"dimen" || f.attr_str(e, b"type") == Some(b"dimen") {
            if let FirstNode::Text { raw, start, .. } = first_node(f, e) {
                check_text(f, e, raw, start, out);
            }
            if let Some(name) = defines_dimen(f, e) {
                let value = resource_value(f, e);
                if is_dp(&value) {
                    out.fact(DEFINITION, e, name.name_start, f.attr_value(name), &value, b"", 0);
                }
            }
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
        let first = first_definitions(p, p.own(DEFINITION));
        for u in uses {
            let Some(d) = first.get(&(p.module(u.file), p.s(u.a))) else { continue };
            // Suppressing the issue at the definition allows every use of it as a text size.
            if p.s(d.ignore).split(|&b| b == b',').any(|id| id == b"SpUsage" || id.eq_ignore_ascii_case(b"all")) {
                continue;
            }
            // The parenthesis is not closed in lint's message either.
            out.report(
                &SP_USAGE,
                u,
                format!(
                    "Should use \"`sp`\" instead of \"`dp`\" for text sizes (`@dimen/{}` is defined as `{}` in `{}`",
                    p.str(u.a),
                    p.str(d.b),
                    display_path(p.path(d.file))
                ),
            );
        }
    }
}

fn in_or_mm_message(unit: &[u8]) -> String {
    format!("Avoid using \"`{}`\" as units (it does not work accurately on all devices); use \"`dp`\" instead", String::from_utf8_lossy(unit))
}

fn small_message(size: &[u8]) -> String {
    format!("Avoid using sizes smaller than `11sp`: `{}`", String::from_utf8_lossy(size))
}

/// An attribute's local name as lint's DOM has it: none for an attribute without a namespace
/// (and for an `xmlns:` declaration, which has none either).
fn local_name<'a>(f: &XmlFile<'a>, a: &Attr) -> Option<&'a [u8]> {
    let prefix = f.prefix(a);
    if prefix.is_empty() || prefix == b"xmlns" {
        None
    } else {
        Some(f.local(a))
    }
}

/// `\d+(\.\d+)?`, all of it.
fn is_number(v: &[u8]) -> bool {
    let digits = v.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }
    let rest = &v[digits..];
    rest.is_empty() || (rest[0] == b'.' && rest.len() > 1 && rest[1..].iter().all(|b| b.is_ascii_digit()))
}

/// `\d+(\.\d+)?di?p`.
fn is_dp(v: &[u8]) -> bool {
    match v.strip_suffix(b"dip").or_else(|| v.strip_suffix(b"dp")) {
        Some(number) => is_number(number),
        None => false,
    }
}

/// lint's `isZero`: 0, 0.0, 00 and so on, with a unit; not 0.5 or 05.
fn is_zero(v: &[u8]) -> bool {
    if v.first() != Some(&b'0') {
        return false;
    }
    for &c in &v[1..] {
        if c != b'0' && c != b'.' {
            return !c.is_ascii_digit();
        }
    }
    true
}

/// A size in `sp` (already known to be a number and `sp`) whose whole part is 1 to 10.
fn is_small(v: &[u8]) -> bool {
    let whole = v.iter().take_while(|b| b.is_ascii_digit()).count();
    // More digits than Java's `int` holds make lint's `parseInt` throw; nothing is reported.
    match std::str::from_utf8(&v[..whole]).ok().and_then(|d| d.parse::<i32>().ok()) {
        Some(size) => size > 0 && size < 11,
        None => false,
    }
}

/// Java's `Character.isWhitespace`, for the characters XML text can hold below U+0080.
fn is_java_space(b: u8) -> bool {
    matches!(b, 9..=13 | 28..=32)
}

/// Java's `String.trim`: everything up to U+0020 goes, at both ends.
pub(super) fn trim(mut v: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = v {
        if *first <= b' ' {
            v = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., last] = v {
        if *last <= b' ' {
            v = rest;
        } else {
            break;
        }
    }
    v
}

/// The first DOM node inside an element, as lint's parser builds it.
pub(super) enum FirstNode<'a> {
    /// The element is empty.
    None,
    /// Text: its bytes as written, where it starts, and whether it is the element's only node.
    Text { raw: &'a [u8], start: u32, alone: bool },
    /// A comment, a CDATA section or an element.
    Other,
}

pub(super) fn first_node<'a>(f: &XmlFile<'a>, e: u32) -> FirstNode<'a> {
    let content = f.content(e);
    match content.iter().position(|&b| b == b'<') {
        _ if content.is_empty() => FirstNode::None,
        Some(0) => FirstNode::Other,
        Some(end) => FirstNode::Text { raw: &content[..end], start: f.elem(e).open_end, alone: false },
        None => FirstNode::Text { raw: content, start: f.elem(e).open_end, alone: true },
    }
}

/// Where lint says a text node is: at its first character that is not whitespace.
pub(super) fn text_location(raw: &[u8], start: u32) -> u32 {
    start + raw.iter().take_while(|&&b| b <= b' ').count() as u32
}

/// Text as the parser hands it over: character references and the five named entities resolved.
pub(super) fn decoded(raw: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    if !raw.contains(&b'&') {
        return std::borrow::Cow::Borrowed(raw);
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'&' {
            if let Some(len) = raw[i..].iter().take(12).position(|&b| b == b';') {
                let name = &raw[i + 1..i + len];
                let c = match name {
                    b"amp" => Some('&'),
                    b"lt" => Some('<'),
                    b"gt" => Some('>'),
                    b"quot" => Some('"'),
                    b"apos" => Some('\''),
                    _ => {
                        let text = std::str::from_utf8(name).unwrap_or("");
                        let code = match text.strip_prefix("#x") {
                            Some(hex) => u32::from_str_radix(hex, 16).ok(),
                            None => text.strip_prefix('#').and_then(|d| d.parse().ok()),
                        };
                        code.and_then(char::from_u32)
                    }
                };
                if let Some(c) = c {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                    i += len + 1;
                    continue;
                }
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    std::borrow::Cow::Owned(out)
}

/// lint's `checkItem`: the text of a dimension or of a style's item, judged by its last two
/// characters and, for text sizes, by the `name` of the element it is in.
fn check_text(f: &XmlFile, item: u32, raw: &[u8], start: u32, out: &mut Sink) {
    let text = decoded(raw);
    // The last character that is not whitespace, unless it is the very first one.
    let Some(j) = text.iter().rposition(|&b| !is_java_space(b)) else { return };
    if j == 0 {
        return;
    }
    let at = text_location(raw, start);
    let value = trim(&text);
    let number = &value[..value.len().saturating_sub(2)];
    match (text[j - 1], text[j]) {
        (b'p', b'x') => {
            if is_number(number) && !is_zero(value) && value != b"1px" {
                // Quoted differently from the message for an attribute.
                out.report(&PX_USAGE, item, at, "Avoid using `\"px\"` as units; use `\"dp\"` instead");
            }
        }
        (b'm', b'm') | (b'i', b'n') => {
            if is_number(number) && !is_zero(value) {
                out.report(&IN_OR_MM_USAGE, item, at, in_or_mm_message(&value[value.len() - 2..]));
            }
        }
        (b'd', b'p') | (b'i', b'p') => {
            if matches!(f.attr_str(item, b"name"), Some(b"textSize") | Some(b"android:textSize")) && is_dp(value) {
                out.report(&SP_USAGE, item, at, "Should use \"`sp`\" instead of \"`dp`\" for text sizes");
            }
        }
        (b's', b'p') => {
            // lint compares with `textSize` alone here: an `android:textSize` item is not checked.
            if matches!(f.attr_str(item, b"name"), Some(b"textSize") | Some(b"layout_height")) && is_number(number) && is_small(value) {
                out.report(&SMALL_SP, item, at, small_message(value));
            }
        }
        _ => {}
    }
}

/// The `name` attribute of an element that defines a dimension resource: a `<dimen>` or an
/// `<item type="dimen">` directly inside `<resources>`.
pub(super) fn defines_dimen<'a>(f: &XmlFile<'a>, e: u32) -> Option<&'a Attr> {
    let parent = f.parent(e)?;
    if f.parent(parent).is_some() || f.name(parent) != b"resources" {
        return None;
    }
    if f.name(e) != b"dimen" && !(f.name(e) == b"item" && f.attr_str(e, b"type") == Some(b"dimen")) {
        return None;
    }
    f.attr(e, b"name")
}

/// The value lint's resource repository holds for a values element: its text (comments dropped,
/// CDATA and the text of child elements kept, entities resolved), then read the way a string
/// resource is: whitespace trimmed and collapsed, quotes removed, backslash escapes resolved.
pub(super) fn resource_value<'a>(f: &XmlFile<'a>, e: u32) -> std::borrow::Cow<'a, [u8]> {
    let raw = f.content(e);
    let plain = trim(raw);
    if !plain.iter().any(|&b| matches!(b, b'<' | b'&' | b'"' | b'\\') || b <= b' ') {
        return std::borrow::Cow::Borrowed(plain);
    }
    // The text content.
    let mut text = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let rest = &raw[i..];
        if rest[0] != b'<' {
            let end = rest.iter().position(|&b| b == b'<').unwrap_or(rest.len());
            text.extend_from_slice(&decoded(&rest[..end]));
            i += end;
        } else if rest.starts_with(b"<![CDATA[") {
            let end = find(rest, b"]]>").unwrap_or(rest.len());
            text.extend_from_slice(&rest[9.min(end)..end]);
            i += end + 3;
        } else {
            let close: &[u8] = if rest.starts_with(b"<!--") { b"-->" } else { b">" };
            i += find(rest, close).map(|at| at + close.len()).unwrap_or(rest.len());
        }
    }
    // Read as a resource string.
    let text = String::from_utf8_lossy(&text);
    let mut out = String::with_capacity(text.len());
    let (mut escaped, mut quoted, mut space) = (false, false, false);
    let mut chars = text.trim().chars();
    while let Some(c) = chars.next() {
        if escaped {
            escaped = false;
            match c {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = chars.clone().take(4).collect();
                    match u32::from_str_radix(&hex, 16).ok().filter(|_| hex.len() == 4).and_then(char::from_u32) {
                        Some(u) => {
                            out.push(u);
                            chars.nth(3);
                        }
                        None => out.push(c),
                    }
                }
                _ => out.push(c),
            }
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if c.is_whitespace() && !quoted {
            if !space {
                out.push(' ');
            }
            space = true;
            continue;
        } else {
            out.push(c);
        }
        space = false;
    }
    std::borrow::Cow::Owned(out.into_bytes())
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The order in which lint's resource repository lists the definitions of one resource: by
/// resource folder name (`values` before `values-land`), then by file name.
pub(super) fn repository_order(path: &str) -> (&str, &str, &str) {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
    (res, folder, file)
}

/// `values-land/dimens.xml`: how lint names a resource file in a message.
pub(super) fn display_path(path: &str) -> String {
    let (_, folder, file) = repository_order(path);
    format!("{folder}/{file}")
}

/// Per module and name, the definition lint meets first.
pub(super) fn first_definitions<'p>(p: &'p Project, definitions: &'p [Fact]) -> std::collections::HashMap<(u32, &'p [u8]), &'p Fact> {
    let mut first: std::collections::HashMap<(u32, &[u8]), &Fact> = std::collections::HashMap::with_capacity(definitions.len());
    for d in definitions {
        first
            .entry((p.module(d.file), p.s(d.a)))
            .and_modify(|best| {
                // Facts of one file come in the order they are written; an earlier file's stay.
                if repository_order(p.path(d.file)) < repository_order(p.path(best.file)) {
                    *best = d;
                }
            })
            .or_insert(d);
    }
    first
}
