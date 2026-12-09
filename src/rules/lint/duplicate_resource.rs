//! lint's `DuplicateResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DuplicateResourceDetector.java`.
//! Issues: DuplicateDefinition, ReferenceType.
//!
//! lint keeps the names it has seen while it walks the files of one `values` folder, and reports
//! the second definition of a name where it meets it. greenlight's threads meet files in no fixed
//! order, so each definition is noted as a fact and the duplicates are found at the end, among the
//! facts of one folder taken in lint's visiting order: the same findings, in the same places.
//!
//! What lint does and this file therefore does too:
//! - the attribute is found by its local name, whatever its namespace: `tools:name="x"` next to
//!   `name="x"` defines `x` a second time;
//! - the type is `ResourceType.fromXmlTag`: the element's local name (`<x:string>` is a string),
//!   `<item>`'s `type` by its class name (`<item type="macro">` and `<item type="public">` are
//!   nothing), `<macro>`, `<overlayable>` and `<declare-styleable>` are types of their own;
//! - names, types and texts are the DOM's: references decoded;
//! - the alias check reads the element's first text or CDATA child, wherever it is (after a
//!   comment or a child element), and reports at that node;
//! - the uniqueness check of a `<style>` or `<declare-styleable>` runs once per name attribute
//!   of its first child, so a first child with `name` and `tools:name` reports everything twice.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DUPLICATE: RuleMeta = RuleMeta {
    id: "DuplicateDefinition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPE_MISMATCH: RuleMeta = RuleMeta {
    id: "ReferenceType",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE, &TYPE_MISMATCH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A definition: `a` the resource type, `b` the name as a field of `R`, `c` the name as written.
const DEFINITION: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["name"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // Any attribute whose local name is `name` (lint's visitor dispatches on it), in any
        // namespace or none.
        if f.attr(e, b"product").is_some() {
            return;
        }
        let tag = f.name(e);
        let parent_tag = f.parent(e).map(|p| f.name(p)).unwrap_or(b"#document");
        let is_first_child = || f.parent(e).and_then(|p| f.children(p).next()) == Some(e);
        let mut type_string: std::borrow::Cow<[u8]> = std::borrow::Cow::Borrowed(tag);
        if tag == b"item" {
            type_string = f.value_of(e, b"type").unwrap_or_default();
            if type_string.is_empty() {
                if parent_tag == b"style" && is_first_child() {
                    unique_names(f, f.parent(e).unwrap(), out);
                }
                return;
            }
        }
        // `public` declares nothing of its own; other unknown tags define no resource.
        let Some(ty) = from_xml_tag(f, e) else { return };
        if ty == "public" {
            return;
        }
        if ty == "attr" && parent_tag == b"declare-styleable" {
            if is_first_child() {
                unique_names(f, f.parent(e).unwrap(), out);
            }
            return;
        }
        if parent_tag != b"resources" {
            // Runtime resource overlays.
            return;
        }
        // The first text or CDATA child: an alias must point at a resource of its own type.
        if let Some(node) = f.text_nodes(e).next() {
            let value = f.node_value(&node);
            let text = String::from_utf8_lossy(&value);
            for (j, c) in text.char_indices() {
                if c == '@' {
                    if !text.as_bytes()[j + 1..].starts_with(&type_string) {
                        if let Some(url) = parse_ref(java_trim(&value)) {
                            let ok = url.ty == ty.as_bytes()
                                || (ty == "drawable" && (url.ty == b"color" || url.ty == b"mipmap"))
                                || ty == "macro"
                                || url.ty == b"macro";
                            if !ok {
                                let pos = f.text_location(&node);
                                out.report_line_col(&TYPE_MISMATCH, e, pos.line, pos.col, format!("Unexpected resource reference type; expected value of type `@{ty}/`"));
                            }
                        }
                    }
                    break;
                } else if !java::is_whitespace(c) {
                    break;
                }
            }
        }
        let name = f.value(a);
        out.fact(DEFINITION, e, a.name_start, ty.as_bytes(), &field_name(&name), &name, 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // lint starts over whenever the folder of the file it visits changes; one folder's
        // definitions are together in its visiting order.
        let facts = p.own_lint_order(DEFINITION);
        // The first definition of each (type, name) in the folder.
        let mut seen: std::collections::HashMap<(&[u8], &[u8]), &Fact> = std::collections::HashMap::new();
        let mut folder = "";
        for fact in facts {
            let path = p.path(fact.file);
            let dir = &path[..path.rfind('/').unwrap_or(0)];
            if dir != folder {
                folder = dir;
                seen.clear();
            }
            let (ty, name, original) = (p.s(fact.a), p.s(fact.b), p.s(fact.c));
            match seen.entry((ty, name)) {
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(fact);
                }
                std::collections::hash_map::Entry::Occupied(first) => {
                    let name = String::from_utf8_lossy(name);
                    let mut message = format!("`{name}` has already been defined in this folder");
                    if original != name.as_bytes() {
                        message.push_str(&format!(" (`{name}` is equivalent to `{}`)", String::from_utf8_lossy(original)));
                    }
                    // A file named like a configuration (`strings-de.xml`): this file's, else the
                    // first definition's.
                    if let Some(folder) = configuration_hint(p.path(fact.file)).or_else(|| configuration_hint(p.path(first.get().file))) {
                        message.push_str(&format!(
                            ". If you are trying to create qualified resources, they should be created in separate directories, such as `{folder}`. See https://developer.android.com/guide/topics/resources/providing-resources.html#AlternativeResources."
                        ));
                    }
                    out.report(&DUPLICATE, fact, message);
                }
            }
        }
    }
}

/// `ResourceType.fromXmlTag(element)`, by name: the element's local name; an `<item>` by its
/// `type` (`fromClassName`: only the types of `R`, so not `macro` or `public`); `eat-comment`
/// is nothing.
fn from_xml_tag(f: &XmlFile, e: u32) -> Option<&'static str> {
    let tag = f.name(e);
    let local = tag.iter().position(|&b| b == b':').map_or(tag, |i| &tag[i + 1..]);
    match local {
        b"eat-comment" => None,
        b"item" => {
            let ty = f.value_of(e, b"type")?;
            if ty.as_ref() == b"styleable" {
                return Some("styleable");
            }
            r_type(&ty)
        }
        b"declare-styleable" => Some("styleable"),
        b"public" => Some("public"),
        b"overlayable" => Some("overlayable"),
        b"macro" => Some("macro"),
        b"string-array" | b"integer-array" => Some("array"),
        _ => r_type(local),
    }
}

/// The resource types that are fields of `R` (`ResourceType.Kind.REAL`), but `styleable`.
fn r_type(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"anim" => "anim",
        b"animator" => "animator",
        b"array" => "array",
        b"attr" => "attr",
        b"bool" => "bool",
        b"color" => "color",
        b"dimen" => "dimen",
        b"drawable" => "drawable",
        b"font" => "font",
        b"fraction" => "fraction",
        b"id" => "id",
        b"integer" => "integer",
        b"interpolator" => "interpolator",
        b"layout" => "layout",
        b"menu" => "menu",
        b"mipmap" => "mipmap",
        b"navigation" => "navigation",
        b"plurals" => "plurals",
        b"raw" => "raw",
        b"string" => "string",
        b"style" => "style",
        b"transition" => "transition",
        b"xml" => "xml",
        _ => return None,
    })
}

/// The items of a `<style>` or the attributes of a `<declare-styleable>` must have distinct names.
fn unique_names(f: &XmlFile, parent: u32, out: &mut Sink) {
    let mut children = f.children(parent);
    if children.next().is_none() || children.next().is_none() {
        return;
    }
    let mut names: Vec<std::borrow::Cow<[u8]>> = Vec::new();
    for item in f.children(parent) {
        // `getAttributeNode("name")`: the attribute named exactly so.
        let Some(a) = f.attr(item, b"name") else { continue };
        let name = f.value(a);
        if names.contains(&name) {
            out.report_attr(&DUPLICATE, item, a, format!("`{}` has already been defined in this `<{}>`", String::from_utf8_lossy(&name), f.name_str(parent)));
        }
        names.push(name);
    }
}

// --- the hint for a file named like a configuration ---------------------------------------------

/// The folder lint's message suggests for a values file whose base name has a dash
/// (`strings-de.xml`): `FolderConfiguration.getConfigForFolder(baseName)` (the part before the
/// first dash taken for the folder type), then `getFolderName(VALUES)`. `None` when the name has
/// no dash or its qualifiers are not a configuration.
fn configuration_hint(path: &str) -> Option<String> {
    let file = path.rsplit('/').next().unwrap_or(path);
    // `Lint.getBaseName`: up to the first dot, unless the name starts with it.
    let base = match file.find('.') {
        Some(i) if i > 0 => &file[..i],
        _ => file,
    };
    let dash = base.find('-')?;
    let qualifiers = folder_qualifiers(&base[dash + 1..])?;
    Some(if qualifiers.is_empty() { "values".to_string() } else { format!("values-{qualifiers}") })
}

/// The qualifiers of a folder name, in their canonical spelling (`en-rGB-night` of
/// `en-rgb-night`, `mdpi` of `160dpi`), or `None` when they are not qualifiers in the order
/// Android requires. This is sdk-common's `FolderConfiguration` as `manifest_resource.rs` reads
/// it, without the implied version (`getConfigForFolder` does not add one).
fn folder_qualifiers(config: &str) -> Option<String> {
    let mut qualifiers = String::new();
    // Case does not matter in a folder name; the canonical spelling is lower case, but for a
    // region (`rUS`) and a script (`Latn`).
    let lower = config.to_ascii_lowercase();
    let mut segments = lower.split('-').peekable();
    // The next place a qualifier may take: each kind has its place, and they come in order.
    let mut next = 0u8;
    while let Some(segment) = segments.next() {
        let text: String;
        let place = if let Some((locale, took_region)) = (next <= LOCALE).then(|| locale(segment, segments.peek().copied())).flatten() {
            if took_region {
                segments.next();
            }
            text = locale;
            LOCALE
        } else {
            let (place, canonical) = qualifier(segment)?;
            text = canonical.unwrap_or_else(|| segment.to_string());
            place
        };
        if place < next {
            return None;
        }
        next = place + 1;
        if text.is_empty() {
            continue;
        }
        if !qualifiers.is_empty() {
            qualifiers.push('-');
        }
        qualifiers.push_str(&text);
    }
    Some(qualifiers)
}

/// The place of the locale among a folder name's qualifiers.
const LOCALE: u8 = 2;

/// A language, with the region the next segment may give it, or a BCP 47 tag (`b+sr+Latn`), as
/// `LocaleQualifier` spells it; and whether the next segment was the region.
fn locale(segment: &str, following: Option<&str>) -> Option<(String, bool)> {
    let letters = |s: &str, n: std::ops::RangeInclusive<usize>| n.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase());
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    if let Some(tag) = segment.strip_prefix("b+") {
        let mut parts = tag.split('+');
        let language = parts.next().filter(|l| letters(l, 2..=3))?;
        let mut rest: Vec<String> = Vec::new();
        let mut classic = true;
        let mut region = None;
        for (i, part) in parts.enumerate() {
            if i == 0 && letters(part, 4..=4) {
                // A script: `Latn`.
                classic = false;
                rest.push(part[..1].to_ascii_uppercase() + &part[1..]);
            } else if region.is_none() && rest.len() == i && (letters(part, 2..=2) || digits(part, 3)) {
                classic &= part.len() == 2;
                region = Some(part.to_ascii_uppercase());
                rest.push(part.to_ascii_uppercase());
            } else {
                classic = false;
                rest.push(part.to_string());
            }
        }
        let text = if classic {
            match region {
                Some(region) => format!("{language}-r{region}"),
                None => language.to_string(),
            }
        } else {
            format!("b+{language}+{}", rest.join("+"))
        };
        return Some((text, false));
    }
    // `car` is the car dock, not a language.
    if !letters(segment, 2..=3) || segment == "car" {
        return None;
    }
    let region = following.and_then(|r| r.strip_prefix('r')).filter(|r| letters(r, 2..=2) || digits(r, 3));
    Some(match region {
        Some(region) => (format!("{segment}-r{}", region.to_ascii_uppercase()), true),
        None => (segment.to_string(), false),
    })
}

/// A qualifier other than a locale: its place in the order, and its canonical spelling where that
/// is not the segment.
fn qualifier(segment: &str) -> Option<(u8, Option<String>)> {
    let place = match segment {
        "feminine" | "masculine" | "neuter" => 3,
        "ldrtl" | "ldltr" => 4,
        "small" | "normal" | "large" | "xlarge" => 8,
        "long" | "notlong" => 9,
        "round" | "notround" => 10,
        "widecg" | "nowidecg" => 11,
        "highdr" | "lowdr" => 12,
        "port" | "land" | "square" => 13,
        "car" | "desk" | "television" | "appliance" | "watch" | "vrheadset" => 14,
        "night" | "notnight" => 15,
        "ldpi" | "mdpi" | "tvdpi" | "hdpi" | "xhdpi" | "xxhdpi" | "xxxhdpi" | "nodpi" | "anydpi" => 16,
        "notouch" | "stylus" | "finger" => 17,
        "keysexposed" | "keyshidden" | "keyssoft" => 18,
        "nokeys" | "qwerty" | "12key" => 19,
        "navexposed" | "navhidden" => 20,
        "nonav" | "dpad" | "trackball" | "wheel" => 21,
        _ => u8::MAX,
    };
    if place != u8::MAX {
        return Some((place, None));
    }
    // The ones that carry a number, which is spelled without leading zeros.
    let number = |prefix: &str, suffix: &str| -> Option<u32> {
        let digits = segment.strip_prefix(prefix)?.strip_suffix(suffix)?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok()
    };
    if let Some(n) = number("v", "") {
        return Some((23, Some(format!("v{n}"))));
    }
    if let Some(n) = number("sw", "dp") {
        return Some((5, Some(format!("sw{n}dp"))));
    }
    if let Some(n) = number("w", "dp") {
        return Some((6, Some(format!("w{n}dp"))));
    }
    if let Some(n) = number("h", "dp") {
        return Some((7, Some(format!("h{n}dp"))));
    }
    if let Some(n) = number("", "dpi") {
        // A density given as a number is the named one when there is one.
        let name = match n {
            120 => "ldpi",
            160 => "mdpi",
            213 => "tvdpi",
            240 => "hdpi",
            320 => "xhdpi",
            480 => "xxhdpi",
            640 => "xxxhdpi",
            65534 => "anydpi",
            65535 => "nodpi",
            _ => return Some((16, Some(format!("{n}dpi")))),
        };
        return Some((16, Some(name.to_string())));
    }
    // A mobile country code below 100 and a network code of 0 are taken for "any": the
    // qualifier is accepted and leaves nothing in the configuration.
    if segment.len() == 6 && segment.starts_with("mcc") {
        return number("mcc", "").map(|n| (0, Some(if n < 100 { String::new() } else { segment.to_string() })));
    }
    if (4..=6).contains(&segment.len()) && segment.starts_with("mnc") {
        return number("mnc", "").map(|n| (1, Some(if n == 0 { String::new() } else { format!("mnc{n:03}") })));
    }
    if let Some((a, b)) = segment.split_once('x') {
        let side = |s: &str| if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) { s.parse::<u32>().ok() } else { None };
        let (a, b) = (side(a)?, side(b)?);
        // The longer side first.
        return Some((22, Some(format!("{}x{}", a.max(b), a.min(b)))));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints() {
        // What lint 9.6 suggested for these file names (tests/fixtures/lint/duplicate_resource/adv_hint).
        let hint = |name: &str| configuration_hint(&format!("res/values/{name}"));
        assert_eq!(hint("strings-de.xml").as_deref(), Some("values-de"));
        assert_eq!(hint("x-en-rgb-night.xml").as_deref(), Some("values-en-rGB-night"));
        assert_eq!(hint("y-160dpi.xml").as_deref(), Some("values-mdpi"));
        assert_eq!(hint("k-b+sr+latn.xml").as_deref(), Some("values-b+sr+Latn"));
        assert_eq!(hint("k-mcc310-mnc4.xml").as_deref(), Some("values-mcc310-mnc004"));
        assert_eq!(hint("k-mcc050.xml").as_deref(), Some("values"));
        assert_eq!(hint("k-night-v4.xml").as_deref(), Some("values-night-v4"));
        assert_eq!(hint("k-LAND.x.xml").as_deref(), Some("values-land"));
        assert_eq!(hint("my-strings.xml"), None);
        assert_eq!(hint("k-land-port.xml"), None);
        assert_eq!(hint("k-port-en.xml"), None);
        assert_eq!(hint("strings.xml"), None);
    }
}
