//! lint's `ButtonDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ButtonDetector.java`.
//! Issues:
//! - BackButton: Back button (xml-local, off by default)
//! - ButtonCase: Cancel/OK dialog button capitalization (xml-local)
//! - ButtonOrder: Button order (xml-local)
//! - ButtonStyle: Button should be borderless (xml-local)
//!
//! lint runs this detector twice over the resources. The first time it reports what a layout
//! shows by itself (a button bar's style, `@android:string/yes`, a hard-coded "OK" or "Cancel" in
//! the wrong place) and, in the values files, notes which strings say OK, Cancel or Back. Having
//! found any, it goes over the layouts again and looks at the buttons whose `@string/…` is one
//! of those. All through, it remembers the button groups it has reported so as to report each
//! once.
//!
//! Here the layout-only findings are reported as the file is read. What depends on the strings,
//! or on what has been reported before, is noted as facts and replayed in `finish` in lint's
//! order: every module's files folder by folder, first pass, then second pass.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BACK_BUTTON: RuleMeta = RuleMeta {
    id: "BackButton",
    origin: Origin::Lint,
    set: "Usability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static BUTTON_CASE: RuleMeta = RuleMeta {
    id: "ButtonCase",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static BUTTON_ORDER: RuleMeta = RuleMeta {
    id: "ButtonOrder",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static BUTTON_STYLE: RuleMeta = RuleMeta {
    id: "ButtonStyle",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BACK_BUTTON, &BUTTON_CASE, &BUTTON_ORDER, &BUTTON_STYLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A child of the element around a string that says OK, Cancel or Back (lint records them all
/// when it finds one): `a` the `name`, `b` its text; `n` has bit 1 when it is itself such a
/// string, and `NO_LABEL` when it has no text to record.
const LABEL: u16 = 1;
const NO_LABEL: u64 = 2;
/// A `<Button>` the order check may have to speak about: `a` its `android:text`, `c` the texts of
/// the buttons of its group (NUL-separated) when the message lists them; `n` the flags below,
/// and the index of the element around it from bit 8 up.
const BUTTON: u16 = 2;

/// As a Cancel button it is in the wrong place.
const WRONG_AS_CANCEL: u64 = 1;
/// As an OK button it is in the wrong place.
const WRONG_AS_OK: u64 = 2;
/// The group is a LinearLayout or a TableRow: the message lists its buttons.
const LISTED: u64 = 4;
/// The text is a hard-coded "Cancel" (or `@android:string/cancel`) or "OK": first pass.
const FIRST_PASS: u64 = 8;

/// Where lint's `getElementLocation(element)` points: at the element (its `<`) when the whole of
/// it, end tag included, is on one line, and otherwise at its tag name.
#[inline]
fn element_location(f: &XmlFile, e: u32) -> u32 {
    let el = f.elem(e);
    if f.line_of(el.start) == f.line_of(el.close_end) {
        el.start
    } else {
        el.name_start
    }
}

/// Java's `Character.isWhitespace`, for the bytes it can be asked about here.
#[inline]
fn is_java_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | 0x1C..=0x1F)
}

/// Java's `String.trim`: everything up to and including the space character goes.
fn java_trim(mut t: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = t {
        if *first <= b' ' {
            t = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., last] = t {
        if *last <= b' ' {
            t = rest;
        } else {
            break;
        }
    }
    t
}

/// lint's `stripLabel`: trimmed, and without the quotes around it if it has a matching pair.
fn strip_label(text: &[u8]) -> &[u8] {
    let t = java_trim(text);
    if t.len() > 2 && (t[0] == b'"' || t[0] == b'\'') && t[0] == t[t.len() - 1] {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// Text as the XML parser hands it over: with character and entity references replaced.
fn decoded(raw: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    if !raw.contains(&b'&') {
        return std::borrow::Cow::Borrowed(raw);
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'&' {
            if let Some(len) = raw[i + 1..].iter().take(12).position(|&b| b == b';') {
                let name = &raw[i + 1..i + 1 + len];
                let ch = match name {
                    b"amp" => Some('&'),
                    b"lt" => Some('<'),
                    b"gt" => Some('>'),
                    b"quot" => Some('"'),
                    b"apos" => Some('\''),
                    [b'#', b'x', hex @ ..] => std::str::from_utf8(hex).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32),
                    [b'#', dec @ ..] => std::str::from_utf8(dec).ok().and_then(|d| d.parse().ok()).and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = ch {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    i += len + 2;
                    continue;
                }
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    std::borrow::Cow::Owned(out)
}

/// The text and CDATA nodes directly inside an element, as the DOM has them: text is cut where a
/// child element, a comment, a CDATA section or a processing instruction begins. Calls `visit`
/// with each node's raw bytes and where they start, until it returns true.
fn text_nodes<'a>(f: &XmlFile<'a>, e: u32, mut visit: impl FnMut(&'a [u8], u32) -> bool) {
    let el = f.elem(e);
    let src = f.src;
    let end = el.content_end as usize;
    let mut i = el.open_end as usize;
    if !el.has_child_elems && !src[i..end].contains(&b'<') {
        // The usual string: one run of text.
        if i < end {
            visit(&src[i..end], i as u32);
        }
        return;
    }
    let mut children = f.children(e).peekable();
    while i < end {
        let next = src[i..end].iter().position(|&b| b == b'<').map_or(end, |d| i + d);
        if next > i && visit(&src[i..next], i as u32) {
            return;
        }
        if next >= end {
            return;
        }
        let rest = &src[next..end];
        let find = |from: usize, needle: &[u8]| rest[from.min(rest.len())..].windows(needle.len()).position(|w| w == needle).map(|p| p + from);
        i = if rest.starts_with(b"<!--") {
            find(4, b"-->").map_or(end, |p| next + p + 3)
        } else if rest.starts_with(b"<![CDATA[") {
            let close = find(9, b"]]>").unwrap_or(rest.len());
            if close > 9 && visit(&rest[9..close], (next + 9) as u32) {
                return;
            }
            (next + close + 3).min(end)
        } else if rest.starts_with(b"<?") {
            find(2, b"?>").map_or(end, |p| next + p + 2)
        } else {
            match children.peek() {
                Some(&c) if f.elem(c).start as usize == next => {
                    children.next();
                    (f.elem(c).close_end as usize).max(next + 1)
                }
                _ => next + 1,
            }
        };
    }
}

/// What a text node of a `<string>` says, the way lint reads it: the first character that is
/// neither white space nor a quote must start "Cancel", "OK" or "Back" (in any case), and the
/// whole text, stripped, must then be that word. Returns the word and the stripped text.
fn said(text: &[u8]) -> Option<(&'static str, &[u8])> {
    let at = text.iter().position(|&c| !is_java_space(c) && c != b'"' && c != b'\'')?;
    let rest = &text[at..];
    let word = [CANCEL, OK, BACK].into_iter().find(|w| rest.len() >= w.len() && rest[..w.len()].eq_ignore_ascii_case(w.as_bytes()))?;
    let label = strip_label(text);
    label.eq_ignore_ascii_case(word.as_bytes()).then_some((word, label))
}

/// The same question, asked of an element: whether one of its text nodes says one of the words.
fn says_a_word(f: &XmlFile, e: u32) -> bool {
    let mut found = false;
    text_nodes(f, e, |raw, _| {
        // The cheap test first: nothing is decoded for a string that starts with another letter.
        found = may_say(raw) && said(&decoded(raw)).is_some();
        found
    });
    found
}

/// Whether a raw text node could pass `said`: its first character that is no space and no quote
/// is a C, an O or a B, or a reference that might decode to one.
#[inline]
fn may_say(raw: &[u8]) -> bool {
    match raw.iter().find(|&&c| !is_java_space(c) && c != b'"' && c != b'\'') {
        Some(c) => matches!(c, b'c' | b'C' | b'o' | b'O' | b'b' | b'B' | b'&'),
        None => false,
    }
}

const CANCEL: &str = "Cancel";
const OK: &str = "OK";
const BACK: &str = "Back";

/// lint's `isEnglishResource(context, true)`: by the folder's locale if it has one, else by
/// `tools:locale` on the root element, else yes.
fn is_english(f: &XmlFile) -> bool {
    let config = split_folder(f.folder()).1;
    if let Some(locale) = locale_of(config) {
        return language_of(locale).eq_ignore_ascii_case("en");
    }
    if let Some(locale) = f.root().and_then(|r| f.attr_ns(r, b"tools", b"locale")) {
        let locale = std::str::from_utf8(f.attr_value(locale)).unwrap_or("");
        if !locale.is_empty() {
            if !locale.contains('-') {
                // A bare language: two or three letters, or a BCP 47 tag.
                let lang = language_of(locale);
                if (lang.len() == 2 || lang.len() == 3) && lang.bytes().all(|b| b.is_ascii_alphabetic()) {
                    return lang.eq_ignore_ascii_case("en");
                }
            } else if let Some(l) = locale_of(locale) {
                return language_of(l).eq_ignore_ascii_case("en");
            }
        }
    }
    true
}

/// Java's `String.regionMatches(toffset, other, ooffset, len)`.
fn region_matches(this: &[u8], toffset: i64, other: &[u8], ooffset: i64, len: i64) -> bool {
    if ooffset < 0 || toffset < 0 || toffset > this.len() as i64 - len || ooffset > other.len() as i64 - len {
        return false;
    }
    if len <= 0 {
        return true;
    }
    this[toffset as usize..(toffset + len) as usize] == other[ooffset as usize..(ooffset + len) as usize]
}

/// lint's `idReferencesMatch`: equal, or one is `@+id/x` and the other `@id/x`. Kept as written
/// there, down to what it does with values that are neither.
fn id_references_match(id1: &[u8], id2: &[u8]) -> bool {
    if id1.is_empty() || id2.is_empty() {
        return false;
    }
    if id1.starts_with(b"@+id/") {
        if id2.starts_with(b"@+id/") {
            id1 == id2
        } else {
            id1.len() as i64 - id2.len() as i64 == 1 && region_matches(id1, 5, id2, 4, id2.len() as i64 - 4)
        }
    } else if id2.starts_with(b"@id/") {
        id1 == id2
    } else {
        id2.len() as i64 - id1.len() as i64 == 1 && region_matches(id2, 5, id1, 4, id1.len() as i64 - 4)
    }
}

/// Whether an id names a `<Button>` among the children: the first child with that id decides.
fn is_button_id(f: &XmlFile, parent: u32, target: &[u8]) -> bool {
    for child in f.children(parent) {
        if id_references_match(f.android_str(child, b"id").unwrap_or(b""), target) {
            return f.name(child) == b"Button";
        }
    }
    false
}

#[inline]
fn is_true(f: &XmlFile, e: u32, attribute: &[u8]) -> bool {
    f.android_str(e, attribute) == Some(b"true")
}

#[inline]
fn is_row(tag: &[u8]) -> bool {
    tag == b"LinearLayout" || tag == b"TableRow"
}

/// lint's `isWrongPosition`: a Cancel button belongs on the left, an OK button on the right.
fn wrong_position(f: &XmlFile, e: u32, parent: u32, cancel: bool) -> bool {
    let mut siblings = f.children(parent);
    // A button alone is in no order.
    if siblings.next().is_none() || siblings.next().is_none() {
        return false;
    }
    let layout = f.name(parent);
    if is_row(layout) {
        if f.android_str(parent, b"orientation") == Some(b"vertical") {
            return false;
        }
        // Anything before a Cancel button, or after an OK button.
        if cancel {
            f.children(parent).next() != Some(e)
        } else {
            f.elem(e).end < f.elem(parent).end
        }
    } else if layout == b"RelativeLayout" || layout == b"android.support.percent.PercentRelativeLayout" {
        if cancel {
            f.android_str(e, b"layout_toRightOf").is_some_and(|id| is_button_id(f, parent, id))
                || (is_true(f, e, b"layout_alignParentRight") && !is_true(f, e, b"layout_alignParentLeft"))
        } else {
            // lint's slip, kept: for an OK button it asks whether `layout_toLeftOf` is there, and
            // then looks up the id in `layout_toRightOf`.
            (f.android(e, b"layout_toLeftOf").is_some() && is_button_id(f, parent, f.android_str(e, b"layout_toRightOf").unwrap_or(b"")))
                || (is_true(f, e, b"layout_alignParentLeft") && !is_true(f, e, b"layout_alignParentRight"))
        }
    } else {
        false
    }
}

/// lint's `isInButtonBar`: the parent's style says so, or it is a horizontal row of nothing but
/// buttons, at least two.
fn in_button_bar(f: &XmlFile, parent: u32) -> bool {
    if let Some(style) = f.attr_str(parent, b"style") {
        if style.windows(14).any(|w| w == b"buttonBarStyle") {
            return true;
        }
    }
    let mut count = 0;
    let mut all_buttons = true;
    for child in f.children(parent) {
        count += 1;
        all_buttons &= f.name(child) == b"Button";
    }
    count >= 2 && all_buttons && is_row(f.name(parent)) && f.android_str(parent, b"orientation") != Some(b"vertical")
}

const SELECTABLE: &[u8] = b"?android:attr/selectableItemBackground";

#[derive(Default)]
pub struct Check;

impl Check {
    fn string(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let mut found = false;
        let mut english = None;
        text_nodes(f, e, |raw, start| {
            if !may_say(raw) {
                return false;
            }
            let text = decoded(raw);
            let Some((word, label)) = said(&text) else { return false };
            // Not English: lint neither records the string nor has an opinion on its case.
            if !*english.get_or_insert_with(|| is_english(f)) {
                return true;
            }
            found = true;
            if word != BACK && label != word.as_bytes() {
                // lint points at the first character of the text that is not white space.
                let lead = raw.iter().position(|&c| !is_java_space(c)).unwrap_or(0);
                let tip = if word == OK { "ok" } else { "cancel" };
                out.report(
                    &BUTTON_CASE,
                    e,
                    start + lead as u32,
                    format!("The standard Android way to capitalize {} is \"{word}\" (tip: use `@android:string/{tip}` instead)", String::from_utf8_lossy(label)),
                );
            }
            false
        });
        if !found {
            return;
        }
        // lint records the name and text of every child of the parent each time it finds such a
        // string. The record is the same each time, so it is noted once, at the first.
        let note = |item: u32, out: &mut Sink| {
            let name = f.attr_str(item, b"name").unwrap_or(b"");
            let applicable = (item == e || (f.name(item) == b"string" && says_a_word(f, item))) as u64;
            // The first text node that is not blank is the label.
            let mut noted = false;
            text_nodes(f, item, |raw, start| {
                let text = decoded(raw);
                let label = strip_label(&text);
                if label.is_empty() {
                    return false;
                }
                out.fact(LABEL, item, start, name, label, b"", applicable);
                noted = true;
                true
            });
            if !noted && applicable != 0 {
                out.fact(LABEL, item, f.elem(item).start, name, b"", b"", applicable | NO_LABEL);
            }
        };
        match f.parent(e) {
            Some(parent) => {
                if f.children(parent).take_while(|&c| c != e).any(|c| f.name(c) == b"string" && says_a_word(f, c)) {
                    return;
                }
                for item in f.children(parent) {
                    note(item, out);
                }
            }
            // A `<string>` that is the whole document: the only element under its parent.
            None => note(e, out),
        }
    }

    fn button(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let parent = f.parent(e);
        if let Some(parent) = parent {
            if f.attr(e, b"style").is_none() && in_button_bar(f, parent) {
                // A selectable background, on the button or on anything around it, is a style of
                // its own.
                let mut up = Some(e);
                let mut selectable = false;
                while let Some(el) = up {
                    if f.android_str(el, b"background") == Some(SELECTABLE) {
                        selectable = true;
                        break;
                    }
                    up = f.parent(el);
                }
                if !selectable {
                    out.report(
                        &BUTTON_STYLE,
                        e,
                        element_location(f, e),
                        "Buttons in button bars should be borderless; use `style=\"?android:attr/buttonBarButtonStyle\"` (and `?android:attr/buttonBarStyle` on the parent)",
                    );
                }
            }
        }

        let Some(attr) = f.android(e, b"text") else { return };
        let raw = f.attr_value(attr);
        let text = decoded(raw);
        let text: &[u8] = &text;
        let flags = match text {
            b"Cancel" | b"@android:string/cancel" => match parent {
                Some(p) if wrong_position(f, e, p, true) => FIRST_PASS | WRONG_AS_CANCEL,
                _ => return,
            },
            b"OK" | b"@android:string/ok" => match parent {
                Some(p) if wrong_position(f, e, p, false) => FIRST_PASS | WRONG_AS_OK,
                _ => return,
            },
            b"@android:string/yes" | b"@android:string/no" => {
                let yes = text == b"@android:string/yes";
                let (returns, not, instead) = if yes { ("OK", "Yes", "ok") } else { ("Cancel", "No", "cancel") };
                out.report_attr(
                    &BUTTON_CASE,
                    e,
                    attr,
                    format!(
                        "{} actually returns \"{returns}\", not \"{not}\"; use @android:string/{instead} instead or create a local string resource for {not}",
                        String::from_utf8_lossy(text)
                    ),
                );
                return;
            }
            // A string of the project's: what it says is known when the values files are.
            _ if text.starts_with(b"@string/") => {
                let mut flags = 0;
                if let Some(p) = parent {
                    if wrong_position(f, e, p, true) {
                        flags |= WRONG_AS_CANCEL;
                    }
                    if wrong_position(f, e, p, false) {
                        flags |= WRONG_AS_OK;
                    }
                }
                flags
            }
            _ => return,
        };
        let at = element_location(f, e);
        match parent {
            // The message lists the buttons of the row.
            Some(row) if flags & (WRONG_AS_CANCEL | WRONG_AS_OK) != 0 && is_row(f.name(row)) => {
                let mut texts = Vec::new();
                for sibling in f.children(row) {
                    if f.name(sibling) == b"Button" {
                        texts.extend_from_slice(&decoded(f.android_str(sibling, b"text").unwrap_or(b"")));
                        texts.push(0);
                    }
                }
                texts.pop();
                out.fact(BUTTON, e, at, text, b"", &texts, flags | LISTED | (row as u64) << 8);
            }
            _ => out.fact(BUTTON, e, at, text, b"", b"", flags | (parent.unwrap_or(u32::MAX) as u64) << 8),
        }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["Button", "string"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"string" {
            self.string(f, e, out);
        } else {
            self.button(f, e, out);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let buttons = p.own(BUTTON);
        if buttons.is_empty() {
            return;
        }
        // Everything in the order lint meets it: module by module (its state is per project),
        // the `res` directory of `main` before those of other source sets, folders by name
        // (`layout` before `values`), files by name.
        let key = |x: &Fact| {
            let path = p.path(x.file);
            let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
            let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
            (p.module(x.file), !res.ends_with("main/res"), res, folder, file, x.off)
        };
        let mut all: Vec<&Fact> = buttons.iter().chain(p.own(LABEL)).collect();
        all.sort_by(|a, b| key(a).cmp(&key(b)));

        let mut start = 0;
        while start < all.len() {
            let module = p.module(all[start].file);
            let end = start + all[start..].iter().position(|x| p.module(x.file) != module).unwrap_or(all.len() - start);
            let facts = &all[start..end];
            start = end;

            // The strings that say OK, Cancel or Back, and the label of every string recorded
            // with them; the groups already reported (lint remembers their elements, and its
            // documents stay in memory from one pass to the next).
            let mut applicable: std::collections::HashSet<&[u8]> = std::collections::HashSet::new();
            let mut labels: std::collections::HashMap<&[u8], &[u8]> = std::collections::HashMap::new();
            let mut reported: std::collections::HashSet<(u32, u64)> = std::collections::HashSet::new();

            // First pass: the hard-coded buttons, with the labels known so far (in a module with
            // one `res` directory, none: layouts come before values).
            for fact in facts {
                if fact.tag == LABEL {
                    if fact.n & 1 != 0 {
                        applicable.insert(p.s(fact.a));
                    }
                    if fact.n & NO_LABEL == 0 {
                        labels.insert(p.s(fact.a), p.s(fact.b));
                    }
                } else if fact.n & FIRST_PASS != 0 {
                    report_order(p, out, fact, fact.n & WRONG_AS_CANCEL != 0, &labels, &mut reported);
                }
            }
            if applicable.is_empty() {
                continue;
            }
            // Second pass: the buttons whose text is one of those strings.
            for fact in facts {
                if fact.tag != BUTTON || fact.n & FIRST_PASS != 0 {
                    continue;
                }
                let Some(name) = p.s(fact.a).strip_prefix(b"@string/") else { continue };
                if !applicable.contains(name) {
                    continue;
                }
                let label = labels.get(name).copied().unwrap_or(b"");
                if label.eq_ignore_ascii_case(CANCEL.as_bytes()) {
                    if fact.n & WRONG_AS_CANCEL != 0 {
                        report_order(p, out, fact, true, &labels, &mut reported);
                    }
                } else if label.eq_ignore_ascii_case(OK.as_bytes()) {
                    if fact.n & WRONG_AS_OK != 0 {
                        report_order(p, out, fact, false, &labels, &mut reported);
                    }
                } else if label.eq_ignore_ascii_case(BACK.as_bytes()) {
                    out.report(&BACK_BUTTON, fact, "Back buttons are not standard on Android; see design guide's navigation section");
                }
            }
        }
    }
}

/// lint's `report`: one finding per group of buttons, with the row as it is and as it should be.
fn report_order<'p>(
    p: &'p Project,
    out: &mut ProjectSink,
    fact: &Fact,
    cancel: bool,
    labels: &std::collections::HashMap<&'p [u8], &'p [u8]>,
    reported: &mut std::collections::HashSet<(u32, u64)>,
) {
    // The group counts as reported even when this finding is then suppressed.
    if !reported.insert((fact.file, fact.n >> 8)) {
        return;
    }
    let mut message = String::from(if cancel { "Cancel button should be on the left" } else { "OK button should be on the right" });
    if fact.n & LISTED != 0 {
        let mut row: Vec<String> = p
            .s(fact.c)
            .split(|&b| b == 0)
            .map(|text| {
                // lint's `getLabel`: the framework's two strings by what they say, the project's
                // strings by their recorded label, anything else as written.
                let label: &[u8] = match text {
                    b"@android:string/ok" => b"OK",
                    b"@android:string/cancel" => b"Cancel",
                    _ if text.starts_with(b"@android:string/") => text,
                    _ => text.strip_prefix(b"@string/").and_then(|name| labels.get(name).copied()).unwrap_or(text),
                };
                let label = String::from_utf8_lossy(label);
                if label.contains(' ') && !label.contains('"') {
                    format!("\"{label}\"")
                } else {
                    label.into_owned()
                }
            })
            .collect();
        let was = describe(&row);
        // lint's `sortButtons`, as written: one sweep, swapping a Cancel to the front and an OK
        // to the back where it meets them (what is swapped in is not looked at again).
        let n = row.len();
        for i in 0..n {
            if row[i].eq_ignore_ascii_case(CANCEL) && i > 0 {
                row.swap(0, i);
            } else if row[i].eq_ignore_ascii_case(OK) && i < n - 1 {
                row.swap(n - 1, i);
            }
        }
        message.push_str(&format!(" (was \"{was}\", should be \"{}\")", describe(&row)));
    }
    out.report(&BUTTON_ORDER, fact, message);
}

/// lint's `describeButtons`: the labels with ` | ` between them. It puts the separator in only
/// once it has written something, so buttons without text at the start of the row leave no trace.
fn describe(row: &[String]) -> String {
    let mut out = String::new();
    for label in row {
        if !out.is_empty() {
            out.push_str(" | ");
        }
        out.push_str(label);
    }
    out
}
