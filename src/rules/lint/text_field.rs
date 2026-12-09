//! lint's `TextFieldDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TextFieldDetector.java`.
//! Issues:
//! - TextFields: Missing inputType (xml-local, except where the field has a `style`)
//!
//! An `EditText` should say what is typed into it, and what it says should agree with what its
//! id suggests (`@+id/phone` wants a `phone` input type).
//!
//! A field with an `android:inputType` is decided where it is met. A field without one but with
//! a `style` is decided at the end, because the style, or one it inherits from, may set the
//! input type: lint walks the style's ancestry in the project's resources
//! (`Lint.getStyleAttributes`), and so does `finish`, over facts noted for each such field and
//! each `<style>`. What that walk does, quirks included:
//! - every definition of a style counts, whatever its folder's configuration, in lint's file
//!   order (folders by name, then files by name); the first input type found is the one used;
//! - a style named `A.B` without a `parent` attribute inherits from `A`; with one it inherits
//!   from what the attribute names, but only if that is written as a reference
//!   (`@style/Base`): the usual `parent="Base"` is not followed (lint parses it as a resource
//!   URL, which it is not), so an input type set there is not seen and the field is reported;
//! - a `parent="@android:style/…"` is skipped;
//! - if the style, or a parent it does follow, is not defined in the project, lint gives up on
//!   the field (it may come from a library) and reports nothing. greenlight sees no libraries'
//!   resources, so a style that only a dependency defines always ends there.
//! A field in one module may use a style of another; greenlight does not know which modules depend
//! on which, so it looks at the field's own module's definitions first and then at every other
//! module's.
//!
//! lint's words are matched in ids ASCII-case-insensitively here; an id with non-ASCII letters
//! next to the word may be split into words differently.
//!
//! The mismatch findings are reported at the input type (the attribute, or the element when it
//! came from a style), the missing one at the element's name.

use crate::rules::prelude::*;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static TEXT_FIELDS: RuleMeta = RuleMeta {
    id: "TextFields",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TEXT_FIELDS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A field without `android:inputType` but with a style: `a` the `style` value, `b` the id;
/// `n` says which of the attributes that excuse a missing or mismatched type it has.
const FIELD: u16 = 1;
/// A `<style>`: `a` its name, `b` its `parent` attribute, `c` the `android:inputType` it sets;
/// `n` says whether it has each of the last two.
const STYLE: u16 = 2;

const HAS_INPUT_METHOD: u64 = 1;
const HAS_PHONE_NUMBER: u64 = 2;
const HAS_PASSWORD: u64 = 4;

const HAS_PARENT: u64 = 1;
const HAS_INPUT_TYPE: u64 = 2;

/// Where a finding about a field goes.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// The element's name.
    Name,
    /// The node the input type came from.
    InputType,
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["EditText", "style", "item"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        use super::hardcoded_values::attr_text;
        let el = f.elem(e);
        if f.kind == XmlKind::Values {
            if el.depth != 1 {
                return;
            }
            // A style is `<style name="…">` or, rarely, `<item type="style" name="…">`.
            match f.name(e) {
                b"style" => {}
                b"item" if f.attr_str(e, b"type") == Some(b"style") => {}
                _ => return,
            }
            let Some(name) = f.attr_str(e, b"name") else { return };
            let mut flags = 0;
            let parent = match f.attr_str(e, b"parent") {
                Some(p) => {
                    flags |= HAS_PARENT;
                    p
                }
                None => b"",
            };
            // The last item of a name is the one a style keeps.
            let mut input_type = None;
            for item in f.children(e) {
                if f.attr_str(item, b"name") == Some(b"android:inputType") {
                    flags |= HAS_INPUT_TYPE;
                    input_type = Some(item);
                }
            }
            let input_type = input_type.map(|item| item_value(f, item));
            out.fact(STYLE, e, el.start, name, parent, input_type.as_deref().unwrap_or(b""), flags);
            return;
        }
        if f.name(e) != b"EditText" {
            return;
        }
        let (mut input_type, mut id) = (None, None);
        let mut flags = 0;
        for a in f.attrs(e) {
            if !f.is_android(a) {
                continue;
            }
            match f.local(a) {
                b"inputType" => input_type = Some(a),
                b"id" => id = Some(a),
                b"inputMethod" => flags |= HAS_INPUT_METHOD,
                b"phoneNumber" => flags |= HAS_PHONE_NUMBER,
                b"password" => flags |= HAS_PASSWORD,
                _ => {}
            }
        }
        let id = id.map(|a| attr_text(f.attr_value(a)));
        let id: &[u8] = id.as_deref().unwrap_or(b"");
        match input_type {
            None => {
                let style = attr_text(f.attr_str(e, b"style").unwrap_or(b""));
                if style.is_empty() {
                    decide(id, None, flags, &mut |_, message| out.report(&TEXT_FIELDS, e, el.name_start, message));
                } else {
                    out.fact(FIELD, e, el.start, &style, id, b"", flags);
                }
            }
            Some(a) => {
                let value = attr_text(f.attr_value(a));
                decide(id, Some(&value), flags, &mut |place, message| {
                    let at = if place == Place::Name { el.name_start } else { a.name_start };
                    out.report(&TEXT_FIELDS, e, at, message)
                });
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let fields = p.own(FIELD);
        if fields.is_empty() {
            return;
        }
        let mut styles: HashMap<&[u8], Vec<&Fact>> = HashMap::new();
        for style in p.own(STYLE) {
            styles.entry(p.s(style.a)).or_default().push(style);
        }
        for defs in styles.values_mut() {
            if defs.len() > 1 {
                defs.sort_by(|x, y| lint_order(p, x).cmp(&lint_order(p, y)));
            }
        }
        for field in fields {
            let Some(input_type) = style_input_type(p, &styles, field) else { continue };
            decide(p.s(field.b), input_type, field.n, &mut |place, message| {
                // The fact is at the element's `<`, where lint points for an input type that
                // came from a style; the name is the next column.
                let mut at = *field;
                if place == Place::Name {
                    at.col += 1;
                }
                out.report(&TEXT_FIELDS, &at, message)
            });
        }
    }
}

/// The order lint meets resource files in: folders by name (`values` before `values-land`,
/// which plain path order would put first), files by name, then position.
pub(super) fn lint_order<'p>(p: &'p Project, fact: &Fact) -> (&'p str, &'p str, u32) {
    let path = p.path(fact.file);
    let (dir, file) = match path.rfind('/') {
        Some(i) => (&path[..i], &path[i + 1..]),
        None => ("", path),
    };
    (dir, file, fact.off)
}

/// `ResourceUrl.parse`: a reference to a resource, of a type that exists (anything else is not a
/// URL to lint, which matters for a style's `parent`: one that does not parse is not followed).
pub(super) fn parse_url(v: &[u8]) -> Option<ResRef<'_>> {
    #[rustfmt::skip]
    const TYPES: &[&[u8]] = &[
        b"anim", b"animator", b"array", b"attr", b"bool", b"color", b"dimen", b"drawable", b"font", b"fraction", b"id", b"integer",
        b"interpolator", b"layout", b"macro", b"menu", b"mipmap", b"navigation", b"overlayable", b"plurals", b"raw", b"sample", b"string",
        b"style", b"styleable", b"transition", b"xml",
    ];
    parse_ref(v).filter(|r| TYPES.contains(&r.ty))
}

/// lint's `getStyleAttributes(…, ANDROID_URI, "inputType")`, as far as the detector uses it:
/// `None` if the style cannot be resolved (nothing is reported then), `Some(None)` if it and the
/// styles it inherits from set no input type, else the first one found.
fn style_input_type<'p>(p: &'p Project, styles: &HashMap<&'p [u8], Vec<&'p Fact>>, field: &Fact) -> Option<Option<&'p [u8]>> {
    let url = parse_url(p.s(field.a))?;
    if url.is_framework() {
        return None;
    }
    if url.ty != b"style" {
        // Not a style (`?attr/editTextStyle`): if the project defines it there is a resource but
        // no style to read, and the field counts as having no input type. lint's repository has
        // no styleables, and of the `@+type/name` forms only `@+id/name` defines anything (the
        // shared facts note every one of them).
        if url.ty == b"styleable" {
            return None;
        }
        let is_id = url.ty == b"id";
        return p.core(core::RES_DEF).iter().any(|d| (is_id || d.n & res_flags::INLINE_ID == 0) && p.s(d.b) == url.name && p.s(d.a) == url.ty).then_some(None);
    }
    let module = p.module(field.file);
    let mut queue: Vec<&[u8]> = vec![url.name];
    let mut seen: Vec<&[u8]> = Vec::new();
    let mut found = None;
    let mut next = 0;
    // lint's own bound on the walk.
    while next < 30 && next < queue.len() {
        let name = queue[next];
        next += 1;
        if !seen.contains(&name) {
            seen.push(name);
        }
        // Not in the project: lint gives up rather than risk a false positive.
        let defs = styles.get(name)?;
        let own = defs.iter().filter(|d| p.module(d.file) == module);
        let others = defs.iter().filter(|d| p.module(d.file) != module);
        for def in own.chain(others) {
            if def.n & HAS_INPUT_TYPE != 0 && found.is_none() {
                found = Some(p.s(def.c));
            }
            if def.n & HAS_PARENT != 0 {
                let parent = p.s(def.b);
                if !parent.starts_with(b"@android:") {
                    // Only a parent written as a reference is followed.
                    if let Some(parent) = parse_url(parent) {
                        if parent.is_framework() {
                            return None;
                        }
                        if !seen.contains(&parent.name) {
                            seen.push(parent.name);
                            queue.push(parent.name);
                        }
                    }
                }
            } else if let Some(dot) = name.iter().rposition(|&b| b == b'.').filter(|&i| i > 0) {
                let parent = &name[..dot];
                if !seen.contains(&parent) {
                    seen.push(parent);
                    queue.push(parent);
                }
            }
        }
    }
    Some(found)
}

/// A style item's value as lint's resource repository holds it. Nearly always that is the
/// item's text with the white space around it removed, and then nothing is copied. Otherwise:
/// the text of the item and of the elements in it, comments left out and CDATA sections and
/// references replaced (an `xliff:g` stands for its `example` or its `id`), then unescaped as a
/// string resource is (`ValueXmlHelper.unescapeResourceString`).
fn item_value<'a>(f: &XmlFile<'a>, item: u32) -> std::borrow::Cow<'a, [u8]> {
    let raw = f.content(item);
    let text = f.text(item);
    let plain = !raw.iter().any(|&b| matches!(b, b'<' | b'&' | b'"' | b'\\')) && !text.iter().any(|&b| is_space(b));
    if plain {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut dom = Vec::with_capacity(raw.len());
    dom_text(f, item, &mut dom);
    std::borrow::Cow::Owned(unescape_resource_string(&dom))
}

/// Java's `Character.isWhitespace`, for the characters a resource file has.
#[inline]
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | 0x09..=0x0D | 0x1C..=0x1F)
}

/// The text of an element as the resource repository reads it (`getTextNode`).
fn dom_text(f: &XmlFile, e: u32, out: &mut Vec<u8>) {
    use super::hardcoded_values::attr_text;
    let el = f.elem(e);
    let src = f.src;
    let end = el.content_end as usize;
    let mut i = el.open_end as usize;
    let mut children = f.children(e);
    let mut child = children.next();
    // Character data up to `to`: references replaced. (A line break that `attr_text` turns into
    // a space is white space either way.)
    let chars = |from: usize, to: usize, out: &mut Vec<u8>| out.extend_from_slice(&attr_text(&src[from..to]));
    while i < end {
        let Some(lt) = src[i..end].iter().position(|&b| b == b'<').map(|d| i + d) else { break };
        chars(i, lt, out);
        let rest = &src[lt..end];
        if rest.starts_with(b"<!--") {
            i = find(rest, b"-->").map_or(end, |d| lt + d + 3);
        } else if rest.starts_with(b"<![CDATA[") {
            let close = find(rest, b"]]>").map_or(end, |d| lt + d);
            out.extend_from_slice(&src[(lt + 9).min(close)..close]);
            i = (close + 3).min(end);
        } else if rest.starts_with(b"<?") {
            i = find(rest, b"?>").map_or(end, |d| lt + d + 2);
        } else {
            // A child element.
            let Some(c) = child else { break };
            let ce = f.elem(c);
            if ce.start as usize != lt {
                break;
            }
            let example = if f.name(c) == b"xliff:g" { f.attr_str(c, b"example").map(|v| (v, true)).or_else(|| f.attr_str(c, b"id").map(|v| (v, false))) } else { None };
            match example {
                Some((v, true)) => {
                    out.push(b'(');
                    out.extend_from_slice(&attr_text(v));
                    out.push(b')');
                }
                Some((v, false)) => {
                    out.extend_from_slice(b"${");
                    out.extend_from_slice(&attr_text(v));
                    out.push(b'}');
                }
                None => dom_text(f, c, out),
            }
            i = (ce.close_end as usize).max(lt + 1);
            child = children.next();
        }
    }
    if i < end {
        chars(i, end, out);
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// `ValueXmlHelper.unescapeResourceString(s, false, true)`: white space around the value
/// removed and runs of it inside made one space, quotes removed, backslash escapes replaced.
fn unescape_resource_string(s: &[u8]) -> Vec<u8> {
    // Whether the character at `index` has an odd number of backslashes before it.
    let escaped = |index: usize| {
        if index == 0 || index == s.len() {
            return false;
        }
        let backslashes = s[..index].iter().rev().take_while(|&&b| b == b'\\').count();
        backslashes % 2 == 1
    };
    let (mut i, mut n) = (0, s.len());
    while i < n && is_space(s[i]) {
        i += 1;
    }
    let trim_end = |i: usize, mut n: usize| {
        while n > i {
            if !is_space(s[n - 1]) {
                // White space after a backslash stays.
                if n < s.len() && escaped(n) {
                    n += 1;
                }
                break;
            }
            n -= 1;
        }
        n
    };
    n = trim_end(i, n);
    // Quotes around the value: any number, and the two sides need not match.
    let (quote_start, quote_end) = (i, n);
    while i < n && s[i] == b'"' {
        i += 1;
    }
    while n > i {
        if s[n - 1] != b'"' {
            if n < s.len() && escaped(n) {
                n += 1;
            }
            break;
        }
        n -= 1;
    }
    if i == quote_start {
        while i < n && is_space(s[i]) {
            i += 1;
        }
    }
    if n == quote_end {
        n = trim_end(i, n);
    }
    let mut out = Vec::with_capacity(n.saturating_sub(i));
    let mut prev_space = false;
    while i < n {
        let c = s[i];
        if c == b'\\' && i + 1 < n {
            prev_space = false;
            let next = s[i + 1];
            // lint asks for a character after the four digits, so an escape that ends the value
            // is not one.
            if next == b'u' && i + 5 < n {
                let code = std::str::from_utf8(&s[i + 2..i + 6]).ok().and_then(|h| u32::from_str_radix(h, 16).ok());
                match code.and_then(char::from_u32) {
                    Some(ch) => {
                        out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                        i += 6;
                    }
                    None => {
                        out.push(c);
                        i += 1;
                    }
                }
                continue;
            }
            out.push(match next {
                b'n' => b'\n',
                b't' => b'\t',
                other => other,
            });
            i += 2;
            continue;
        }
        i += 1;
        if c == b'"' {
            continue;
        }
        if is_space(c) {
            if !prev_space {
                out.push(b' ');
            }
            prev_space = true;
            continue;
        }
        prev_space = false;
        out.push(c);
    }
    out
}

/// What lint says about a field, given its id, its input type (`None` if it has none), and which
/// other attributes it has.
fn decide(id: &[u8], input_type: Option<&[u8]>, flags: u64, report: &mut dyn FnMut(Place, String)) {
    // `TODO` is what lint's own quickfix writes.
    let input_type = match input_type {
        Some(t) if t != b"TODO" => t,
        _ => {
            // An input method may provide the input type.
            if flags & HAS_INPUT_METHOD == 0 {
                report(Place::Name, "This text field does not specify an `inputType`".to_string());
            }
            return;
        }
    };
    // lint means to skip the layout editor's default names here, but compares the whole
    // `@+id/editText1`, which never starts with `editText`.
    if id.is_empty() || id.starts_with(b"editText") {
        return;
    }
    let has = |needle: &[u8]| contains(input_type, needle);
    let mut mismatch = |what: &str| report(Place::InputType, format!("The view name (`{}`) suggests this is {what} in the `inputType`", String::from_utf8_lossy(id)));
    if index_of_word(id, b"phone", true, true).is_some() {
        if !has(b"phone") && flags & HAS_PHONE_NUMBER == 0 {
            mismatch("a phone number, but it does not include '`phone`'");
        }
        return;
    }
    if [&b"width"[..], b"height", b"size", b"length", b"weight", b"number"].iter().any(|w| index_of_word(id, w, false, true).is_some()) {
        if !has(b"number") && !has(b"phone") {
            report(
                Place::InputType,
                format!("The view name (`{}`) suggests this is a number, but it does not include a numeric `inputType` (such as '`numberSigned`')", String::from_utf8_lossy(id)),
            );
        }
        return;
    }
    if index_of_word(id, b"password", true, true).is_some() {
        if !has(b"Password") && flags & HAS_PASSWORD == 0 {
            mismatch("a password, but it does not include '`textPassword`'");
        }
        return;
    }
    if index_of_word(id, b"email", true, true).is_some() {
        if !has(b"Email") {
            mismatch("an e-mail address, but it does not include '`textEmail`'");
        }
        return;
    }
    if id.len() >= 3 && index_of_word(id, b"pin", false, true) == Some(id.len() - 3) {
        if !has(b"numberPassword") && flags & HAS_PASSWORD == 0 {
            mismatch("a password, but it does not include '`numberPassword`'");
        }
        return;
    }
    if (index_of_word(id, b"uri", false, false).is_some() || index_of_word(id, b"url", false, false).is_some()) && !has(b"textUri") {
        mismatch("a URI, but it does not include '`textUri`'");
    }
    if index_of_word(id, b"date", false, false).is_some() && !has(b"date") {
        mismatch("a date, but it does not include '`date`' or '`datetime`'");
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// lint's `indexOfWord`: where `word` (lower case) is in an id, matching across case and
/// skipping places where it is only part of a longer word. A word starts at the start of the
/// name, after `_`, or at a capital; it ends at the end, before `_`, or before a capital.
/// `allow_prefix` accepts a match at the start whatever follows it, `allow_suffix` one at the
/// end whatever precedes it.
fn index_of_word(sentence: &[u8], word: &[u8], allow_prefix: bool, allow_suffix: bool) -> Option<usize> {
    let n = sentence.len();
    if n == 0 || word.len() > n {
        return None;
    }
    let start = if sentence.starts_with(b"@+id/") {
        5
    } else if sentence.starts_with(b"@id/") {
        4
    } else {
        0
    };
    // One past the last index a match can start at.
    let m = n - (word.len() - 1);
    for i in start..m {
        let c = sentence[i];
        if !sentence[i..i + word.len()].eq_ignore_ascii_case(word) {
            continue;
        }
        if i <= start && allow_prefix {
            return Some(i);
        }
        if i == m - 1 && allow_suffix {
            return Some(i);
        }
        if i <= start || sentence[i - 1] == b'_' || c.is_ascii_uppercase() {
            if i == m - 1 {
                return Some(i);
            }
            let after = sentence[i + word.len()];
            if after == b'_' || after.is_ascii_uppercase() {
                return Some(i);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        let w = |s: &str, word: &str| index_of_word(s.as_bytes(), word.as_bytes(), false, false).is_some();
        assert!(!w("", "foo"));
        assert!(!w("foo", "bar"));
        assert!(w("foo", "foo"));
        assert!(w("Foo", "foo"));
        assert!(w("foo_bar", "foo"));
        assert!(w("foo_bar", "bar"));
        assert!(w("fooBar", "bar"));
        assert!(w("my_foo", "foo"));
        assert!(w("my_foo_bar", "foo"));
        assert!(!w("foobar", "foo"));
        assert!(!w("barfoo", "foo"));
        assert!(w("phoneNumber", "phone"));
        assert!(!w("phonenumber", "phone"));
        assert!(index_of_word(b"phonenumber", b"phone", true, true).is_some());
        assert!(index_of_word(b"@+id/myphone", b"phone", true, true).is_some());
        assert!(index_of_word(b"@+id/xphonex", b"phone", true, true).is_none());
        assert_eq!(index_of_word(b"@+id/spin", b"pin", false, true), Some(6));
        assert_eq!(index_of_word(b"@+id/pinCode", b"pin", false, true), Some(5));
        assert!(index_of_word(b"@+id/sizeable", b"size", false, true).is_none());
    }
}
