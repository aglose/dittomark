//! lint's `WrongIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongIdDetector.java`.
//! Issues:
//! - InvalidId: Invalid ID declaration (xml-local)
//! - NotSibling: Invalid Constraints (xml-local)
//! - UnknownId: Reference to an unknown id (xml-cross)
//! - UnknownIdInLayout: Reference to an id that is not in the current layout (xml-cross)
//!
//! `InvalidId` is about one attribute and is reported where it is met. The other three come out
//! of state the detector carries from file to file, so none of them can be decided in one file:
//!
//! - every `layout_*` reference, in a `RelativeLayout` or `ConstraintLayout` child, to an id the
//!   file does not define is kept in one map for the whole run, keyed by the id as written. A
//!   later reference to the same id, in any file, takes the entry over. At the end each entry
//!   gives one report, at the place of the last reference: `UnknownId` if no layout has the id,
//!   else `UnknownIdInLayout` if it was written `@+id/…`, else the sibling error kept for it;
//! - a sibling error (`NotSibling`) is reported at once only if that map has no entry for the id
//!   at that moment; otherwise it is kept, and comes out, or not, with the entry as above;
//! - a `RelativeLayout` with an `<include>` child that has no id makes lint look the included
//!   layout up by the whole attribute value (`@layout/x`, which is never a resource's name), fail,
//!   and drop the whole map: every reference kept so far, from every file, is forgotten.
//!
//! So each reference that is unknown to its file, or not a sibling, is a fact, and `finish` plays
//! them back in the order lint meets them: files in lint's order; in a file the layouts in
//! document order, each with its children's attributes sorted by name (lint's DOM keeps them so).
//!
//! The suggestion in `UnknownId` comes from the first 102 ids of a Java `HashSet`, in its
//! iteration order; `finish` reproduces that order (string hash, table size, insertion order).
//!
//! Ids and layouts are found by namespace (`android:id` is any attribute in the Android
//! namespace, a `layout_*` reference one in the Android or the res-auto namespace), and values
//! are the DOM's (references decoded); the ids of `constraint_referenced_ids` are trimmed as
//! Guava trims (Unicode white space, a no-break space included).
//!
//! Where lint itself is of two minds:
//! - lint's command line reads the id `@*android:id/x` as `@android:id/x`; lint under Gradle
//!   (`LintClient.isGradle()`) does not, and reports it as an invalid id. greenlight does the first
//!   for a file outside any Gradle module (lint's command-line layout, as the fixtures are) and
//!   the second for a file in one;
//! - which of the four issues are enabled changes what lint reports for the others (with
//!   `UnknownId` off, an unknown id comes out as `NotSibling`); `finish` asks, as lint does.
//!
//! Not reproduced: a hash bucket of eight or more ids, which Java turns into a tree with an order
//! of its own (it takes thousands of ids, or ids chosen for it).

use crate::rules::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static INVALID_ID: RuleMeta = RuleMeta {
    id: "InvalidId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static NOT_SIBLING: RuleMeta = RuleMeta {
    id: "NotSibling",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNKNOWN_ID: RuleMeta = RuleMeta {
    id: "UnknownId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNKNOWN_ID_IN_LAYOUT: RuleMeta = RuleMeta {
    id: "UnknownIdInLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_ID, &NOT_SIBLING, &UNKNOWN_ID, &UNKNOWN_ID_IN_LAYOUT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An id some layout gives a view (`a` the value of `android:id`, as written), or, with `n` = 1,
/// one a values file declares with `<item type="id">` (`a` its name).
const GLOBAL_ID: u16 = 1;
/// Something `checkLayout` did: `a` the id referred to, `b` the attribute's local name, `c` its
/// place in lint's order within the file, `n` what happened (the bits below).
const EVENT: u16 = 2;

/// The id is not defined in the file: lint keeps the reference.
const KEEP: u64 = 1;
/// The reference is to the view's own id.
const SELF: u64 = 2;
/// The id is not among the siblings.
const NOT_A_SIBLING: u64 = 4;
/// The layout is a `ConstraintLayout`.
const CONSTRAINT: u64 = 8;
/// An `<include>` without an id: lint drops every reference it kept.
const FORGET: u64 = 16;

/// An `android:id` written `@*android:…`: `a` what lint's command line says about it, `b` what
/// lint under Gradle says (each empty for nothing).
const STAR_ID: u16 = 3;

const CONSTRAINT_OLD: &str = "android.support.constraint.ConstraintLayout";
const CONSTRAINT_NEW: &str = "androidx.constraintlayout.widget.ConstraintLayout";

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
        &["RelativeLayout", "item", "android.support.percent.PercentRelativeLayout", CONSTRAINT_OLD, CONSTRAINT_NEW]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["id"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"item" {
            if f.value_of(e, b"type").as_deref() == Some(b"id") {
                if let Some(name) = f.attr(e, b"name") {
                    let value = f.value(name);
                    if !value.is_empty() {
                        out.fact(GLOBAL_ID, e, name.name_start, &value, b"", b"", 1);
                    }
                }
            }
        } else {
            check_layout(f, e, out);
        }
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // `android:id` by namespace, whatever the prefix.
        if f.kind != XmlKind::Layout || f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        let id = f.value(a);
        out.fact(GLOBAL_ID, e, a.name_start, &id, b"", b"", 0);
        if let Some(rest) = id.strip_prefix(b"@*android:") {
            // lint's command line reads `@*android:x` as `@android:x` (`!LintClient.isGradle()`),
            // lint under Gradle does not. Which one ran is known in `finish`, by whether the file
            // is in a Gradle module. (The ids lint keeps are rewritten too, but no reference it
            // compares with them can be either spelling.)
            let rewritten = [&b"@"[..], rest].concat();
            let (cli, gradle) = (invalid_message(&rewritten), invalid_message(&id));
            if cli.is_some() || gradle.is_some() {
                out.fact(STAR_ID, e, a.name_start, cli.unwrap_or_default().as_bytes(), gradle.unwrap_or_default().as_bytes(), b"", 0);
            }
            return;
        }
        if let Some(message) = invalid_message(&id) {
            out.report_attr(&INVALID_ID, e, a, message);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(STAR_ID) {
            // In a Gradle module, lint ran under Gradle.
            let message = if p.module(fact.file) == u32::MAX { p.s(fact.a) } else { p.s(fact.b) };
            if !message.is_empty() {
                out.report(&INVALID_ID, fact, String::from_utf8_lossy(message).into_owned());
            }
        }
        let events = p.own(EVENT);
        if events.is_empty() {
            return;
        }
        // lint's order: a module at a time, files as visited, and in a file as `checkLayout` goes.
        let mut order: Vec<&Fact> = events.iter().collect();
        order.sort_by(|x, y| {
            p.module(x.file)
                .cmp(&p.module(y.file))
                .then_with(|| p.lint_rank(x.file).cmp(&p.lint_rank(y.file)))
                .then_with(|| p.s(x.c).cmp(p.s(y.c)))
        });
        let mut start = 0;
        while start < order.len() {
            let module = p.module(order[start].file);
            let end = start + order[start..].iter().position(|r| p.module(r.file) != module).unwrap_or(order.len() - start);
            replay(p, module, &order[start..end], out);
            start = end;
        }
    }
}

/// What `visitAttribute` says about an `android:id` value, if anything.
fn invalid_message(id: &[u8]) -> Option<String> {
    let form = |name: &[u8]| {
        let suggested: Vec<u8> = name.iter().map(|&b| if b == b'/' { b'_' } else { b }).collect();
        format!("ID definitions **must** be of the form `@+id/name`; try using `@+id/{}`", String::from_utf8_lossy(&suggested))
    };
    if id == b"@+id/" || id == b"@id/" {
        Some("Invalid id: missing value".to_string())
    } else if let Some(name) = id.strip_prefix(b"@+id/") {
        name.contains(&b'/').then(|| form(name))
    } else if id.starts_with(b"@+") && !id.starts_with(b"@+android:id/") {
        Some(form(&id[2..]))
    } else if !id.starts_with(b"@id/") && !id.starts_with(b"@android:id/") {
        let mut message = String::from("Invalid id; ID definitions **must** be of the form `@+id/name`");
        if let Some(ResRef { name, .. }) = parse_ref(id) {
            message.push_str("; did you mean `@+id/");
            message.push_str(&String::from_utf8_lossy(name));
            message.push_str("`?");
        }
        Some(message)
    } else {
        None
    }
}

fn strip_id_prefix(id: &[u8]) -> &[u8] {
    id.strip_prefix(b"@+id/").or_else(|| id.strip_prefix(b"@id/")).unwrap_or(id)
}

/// The `android:id` of an element (`getAttributeNS(ANDROID_URI, "id")`), as the DOM has it.
fn android_id<'a>(f: &XmlFile<'a>, e: u32) -> Option<std::borrow::Cow<'a, [u8]>> {
    f.attr_uri(e, ANDROID_URI, b"id").map(|a| f.value(a))
}

/// Guava's `CharMatcher.whitespace()`, which `Splitter.trimResults()` trims.
fn guava_whitespace(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

thread_local! {
    /// The children's `android:id` attributes of the layout being checked, as indices into the
    /// document's attributes. Kept between layouts to keep its allocation.
    static SIBLINGS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// lint's `checkLayout`, for one `RelativeLayout` or `ConstraintLayout`: the references among
/// its children.
fn check_layout(f: &XmlFile, layout: u32, out: &mut Sink) {
    if !f.elem(layout).has_child_elems {
        return;
    }
    SIBLINGS.with(|siblings| {
        let mut siblings = siblings.borrow_mut();
        siblings.clear();
        for child in f.children(layout) {
            let id = f.attr_uri(child, ANDROID_URI, b"id");
            match id {
                Some(a) if !f.value(a).is_empty() => {
                    let index = f.elem(child).attr_start + f.attrs(child).iter().position(|o| std::ptr::eq(o, a)).unwrap_or(0) as u32;
                    siblings.push(index);
                }
                _ => {
                    // An include without an id (and with some layout named): lint looks the
                    // layout up by the whole value, `@layout/x`, finds nothing, gives up on this
                    // layout, and forgets every reference it had kept.
                    if f.name(child) == b"include" && f.value_of(child, b"layout").is_some_and(|l| !l.is_empty()) {
                        out.fact(EVENT, layout, f.elem(layout).start, b"", b"", &order_key(layout, 0, 0, 0), FORGET);
                        return;
                    }
                }
            }
        }
        let name = f.name(layout);
        let constraint = name == CONSTRAINT_OLD.as_bytes() || name == CONSTRAINT_NEW.as_bytes();
        for child in f.children(layout) {
            for a in f.attrs(child) {
                let local = f.dom_local_name(a);
                let raw = f.attr_value(a);
                // Cheap tests on the bytes first: an id reference (or a character reference that
                // may be its `@`) in a `layout_` attribute, or the referenced ids.
                let reference = local.is_some_and(|l| l.starts_with(b"layout_")) && matches!(raw.first(), Some(b'@' | b'&'));
                let referenced = constraint && local == Some(b"constraint_referenced_ids");
                if !reference && !referenced {
                    continue;
                }
                let value = f.value(a);
                if value.starts_with(b"@+id/") || value.starts_with(b"@id/") {
                    let ns = f.attr_ns_uri(child, a);
                    if reference && (ns == Some(ANDROID_URI) || ns == Some(AUTO_URI)) {
                        check_reference(f, layout, child, a, &value, 0, constraint, &siblings, out);
                    }
                } else if referenced {
                    // Split on commas, each part trimmed (as Guava trims), empty parts dropped.
                    let Ok(text) = std::str::from_utf8(&value) else { continue };
                    let parts = text.split(',').map(|s| s.trim_matches(guava_whitespace)).filter(|s| !s.is_empty());
                    for (i, id) in parts.enumerate() {
                        check_reference(f, layout, child, a, id.as_bytes(), i as u32, true, &siblings, out);
                    }
                }
            }
        }
    });
}

/// lint's `checkIdReference`. Nothing is reported here: what it finds becomes an event.
#[allow(clippy::too_many_arguments)]
fn check_reference(f: &XmlFile, layout: u32, child: u32, a: &Attr, id: &[u8], index: u32, constraint: bool, siblings: &[u32], out: &mut Sink) {
    let bare = strip_id_prefix(id);
    // The siblings' ids: the same text, or the same id written the other way.
    let mut exact = false;
    let mut other_form = false;
    for &s in siblings {
        let sid = f.value(&f.doc.attrs[s as usize]);
        if sid.as_ref() == id {
            exact = true;
            break;
        }
        // `@+id/x` for `@id/x` and the reverse; either for a bare `x`: a sibling id with a
        // prefix and the same name, which is not `id` itself.
        if sid.len() != bare.len() && strip_id_prefix(&sid) == bare {
            other_form = true;
        }
    }
    let mut what = 0;
    if exact {
        // A reference to itself is noticed only when written exactly as the view's own id.
        let own = android_id(f, child).unwrap_or_default();
        let self_id = strip_id_prefix(&own);
        if !self_id.is_empty() && bare == self_id {
            what |= SELF;
        }
    } else if !other_form && !(constraint && strip_id_prefix(&android_id(f, layout).unwrap_or_default()) == bare) {
        // (A ConstraintLayout's children may refer to the layout itself.)
        what |= NOT_A_SIBLING;
    }
    // lint's `idDefined(mFileIds, id)`: the ids of the file are those its attribute visitor
    // collected, which it does in layout files only. A sibling written the same way, or the
    // other way with a prefix on both sides, is among them; anything else needs a look at the
    // whole file.
    let in_file = f.kind == XmlKind::Layout && (exact || (other_form && id.len() != bare.len()) || file_defines(f, id));
    if !in_file {
        what |= KEEP;
    }
    if what == 0 {
        return;
    }
    if constraint {
        what |= CONSTRAINT;
    }
    // lint meets an element's attributes sorted by name.
    let rank = f.attrs(child).iter().filter(|o| f.attr_name(o) < f.attr_name(a)).count() as u32;
    out.fact(EVENT, child, a.name_start, id, f.local(a), &order_key(layout, child, rank, index), what);
}

/// lint's `idDefined(mFileIds, id)`: some view of the file has the id, as written or, for a
/// prefixed id, written the other way; a bare name counts as `@+id/name` only.
fn file_defines(f: &XmlFile, id: &[u8]) -> bool {
    let bare = strip_id_prefix(id);
    let prefixed = bare.len() != id.len();
    f.elems().any(|e| {
        f.attrs(e).iter().any(|a| {
            f.local(a) == b"id" && f.attr_ns_uri(e, a) == Some(ANDROID_URI) && {
                let v = f.value(a);
                v.as_ref() == id || if prefixed { strip_id_prefix(&v) == bare && v.len() != bare.len() } else { v.strip_prefix(b"@+id/") == Some(id) }
            }
        })
    })
}

/// Where an event comes in lint's order within a file: layouts in document order, then the
/// layout's children, then the child's attributes by name, then the ids of one attribute.
fn order_key(layout: u32, child: u32, rank: u32, index: u32) -> [u8; 16] {
    let mut key = [0; 16];
    key[..4].copy_from_slice(&layout.to_be_bytes());
    key[4..8].copy_from_slice(&child.to_be_bytes());
    key[8..12].copy_from_slice(&rank.to_be_bytes());
    key[12..].copy_from_slice(&index.to_be_bytes());
    key
}

/// The ids bound to views or declared, in one module: lint's `mGlobalIds`, a set of ids as
/// written, in which a declared id is `@+id/name`.
struct Global<'a> {
    /// The names of the ids written `@+id/name`.
    new: HashSet<&'a [u8]>,
    /// The other values of `android:id`, whole.
    other: HashSet<&'a [u8]>,
    /// Both, in the order lint added them: (the name or the whole value, whether it is `@+id/…`).
    added: Vec<(&'a [u8], bool)>,
}

impl<'a> Global<'a> {
    fn add(&mut self, value: &'a [u8], declared: bool) {
        let (text, new) = match (declared, value.strip_prefix(b"@+id/")) {
            (true, _) => (value, true),
            (false, Some(name)) => (name, true),
            (false, None) => (value, false),
        };
        if if new { self.new.insert(text) } else { self.other.insert(text) } {
            self.added.push((text, new));
        }
    }

    /// lint's `idDefined(mGlobalIds, id)`: the id as written, or a prefixed id written the other
    /// way; a bare name counts as `@+id/name` only.
    fn defines(&self, id: &[u8]) -> bool {
        if let Some(name) = id.strip_prefix(b"@+id/") {
            self.new.contains(name) || self.other.contains([b"@id/", name].concat().as_slice())
        } else if let Some(name) = id.strip_prefix(b"@id/") {
            self.other.contains(id) || self.new.contains(name)
        } else {
            self.other.contains(id) || self.new.contains(id)
        }
    }
}

/// Play one module's events back through lint's state, and report what is left at the end.
fn replay(p: &Project, module: u32, events: &[&Fact], out: &mut ProjectSink) {
    // lint's `mHandles` (a map that keeps insertion order; a later reference to the same id
    // replaces the place but not the position) and `mPendingNotSibling`.
    let mut handles: Vec<(&[u8], &Fact)> = Vec::new();
    let mut index: HashMap<&[u8], usize> = HashMap::new();
    let mut pending: HashMap<&[u8], &Fact> = HashMap::new();
    for &ev in events {
        if ev.n & FORGET != 0 {
            handles.clear();
            index.clear();
            pending.clear();
            continue;
        }
        let id = p.s(ev.a);
        if ev.n & KEEP != 0 {
            match index.get(id) {
                Some(&i) => handles[i].1 = ev,
                None => {
                    index.insert(id, handles.len());
                    handles.push((id, ev));
                }
            }
        }
        if ev.n & (SELF | NOT_A_SIBLING) != 0 {
            if index.contains_key(id) {
                // Possibly an unknown id: decided at the end.
                pending.insert(id, ev);
            } else {
                out.report(&NOT_SIBLING, ev, sibling_message(p, ev));
            }
        }
    }
    if handles.is_empty() {
        return;
    }
    let mut global = Global { new: HashSet::new(), other: HashSet::new(), added: Vec::new() };
    let mut ids: Vec<&Fact> = p.own(GLOBAL_ID).iter().filter(|f| p.module(f.file) == module).collect();
    ids.sort_by_key(|x| (p.lint_rank(x.file), x.off));
    for fact in ids {
        global.add(p.s(fact.a), fact.n == 1);
    }
    let mut dictionary: Option<Vec<&[u8]>> = None;
    // `checkHandles` asks which of its issues are on: with `UnknownId` off an unknown id falls
    // through to the sibling error kept for it, and with `UnknownIdInLayout` off so does an id
    // defined in another layout.
    let (check_exists, check_same_layout) = (out.is_enabled(&UNKNOWN_ID), out.is_enabled(&UNKNOWN_ID_IN_LAYOUT));
    for (id, at) in handles {
        let bound = global.defines(id);
        if !bound && check_exists {
            let name = strip_id_prefix(id);
            let dictionary = dictionary.get_or_insert_with(|| spelling_dictionary(&global));
            let suggestions = spelling_suggestions(name, dictionary);
            let mut message = format!("The id \"`{}`\" is not defined anywhere.", String::from_utf8_lossy(name));
            if suggestions.len() > 1 {
                message.push_str(" Did you mean one of {");
                for (i, s) in suggestions.iter().enumerate() {
                    if i > 0 {
                        message.push_str(", ");
                    }
                    message.push_str(&String::from_utf8_lossy(s));
                }
                message.push_str("} ?");
            } else if let Some(s) = suggestions.first() {
                message.push_str(" Did you mean ");
                message.push_str(&String::from_utf8_lossy(s));
                message.push_str(" ?");
            }
            out.report(&UNKNOWN_ID, at, message);
        } else if check_same_layout && bound && id.starts_with(b"@+id/") {
            out.report(
                &UNKNOWN_ID_IN_LAYOUT,
                at,
                format!("The id \"`{}`\" is not referring to any views in this layout", String::from_utf8_lossy(strip_id_prefix(id))),
            );
        } else if let Some(ev) = pending.get(id) {
            // The message of the last sibling error kept for the id, at the last place the id was
            // kept from: not always the same attribute.
            out.report(&NOT_SIBLING, at, sibling_message(p, ev));
        }
    }
}

fn sibling_message(p: &Project, ev: &Fact) -> String {
    let id = p.s(ev.a);
    if ev.n & SELF != 0 {
        let own = String::from_utf8_lossy(strip_id_prefix(id));
        format!("Cannot be relative to self: id={own}, {}={own}", p.str(ev.b))
    } else {
        format!(
            "`{}` is not a sibling in the same `{}`",
            String::from_utf8_lossy(id),
            if ev.n & CONSTRAINT != 0 { "ConstraintLayout" } else { "RelativeLayout" }
        )
    }
}

// --- the spelling suggestion, in the order of Java's hash sets -----------------------------------

/// `String.hashCode()` spread as `HashMap` spreads it.
fn java_hash(s: &[u8]) -> u32 {
    let mut h: u32 = 0;
    match std::str::from_utf8(s) {
        Ok(text) => {
            for unit in text.encode_utf16() {
                h = h.wrapping_mul(31).wrapping_add(unit as u32);
            }
        }
        Err(_) => {
            for &b in s {
                h = h.wrapping_mul(31).wrapping_add(b as u32);
            }
        }
    }
    h ^ (h >> 16)
}

/// The iteration order of a Java `HashSet` that started with `capacity` buckets and had these
/// distinct keys added in this order: bucket by bucket, and within a bucket as added. (A bucket
/// of eight or more keys becomes a tree in Java, with an order of its own; not reproduced.)
fn java_set_order<T: Copy>(keys: &[(T, u32)], mut capacity: usize) -> Vec<T> {
    while keys.len() * 4 > capacity * 3 {
        capacity *= 2;
    }
    let mut order: Vec<(usize, T)> = keys.iter().map(|&(k, h)| (h as usize & (capacity - 1), k)).collect();
    order.sort_by_key(|&(bucket, _)| bucket);
    order.into_iter().map(|(_, k)| k).collect()
}

/// lint's `createSpellingDictionary`: the names of the `@+id/…` ids of `mGlobalIds`, in the order
/// a walk of that set gives them, put into a new set, which is then walked.
fn spelling_dictionary<'a>(global: &Global<'a>) -> Vec<&'a [u8]> {
    // `mGlobalIds` is a `HashSet(100)`: 128 buckets. Its keys are the ids as written; a declared
    // id is there as `@+id/name`.
    let mut buf = Vec::new();
    let keys: Vec<((&[u8], bool), u32)> = global
        .added
        .iter()
        .map(|&(text, new)| {
            buf.clear();
            if new {
                buf.extend_from_slice(b"@+id/");
            }
            buf.extend_from_slice(text);
            ((text, new), java_hash(&buf))
        })
        .collect();
    let names: Vec<(&[u8], u32)> = java_set_order(&keys, 128).into_iter().filter(|&(_, new)| new).map(|(name, _)| (name, java_hash(name))).collect();
    java_set_order(&names, 16)
}

/// lint's `getSpellingSuggestions`: among the first 102 names, those nearest to the id, if
/// nearer than the limit (two edits for a name of four letters or more, else one).
fn spelling_suggestions<'a>(id: &[u8], dictionary: &[&'a [u8]]) -> Vec<&'a [u8]> {
    let id_text = String::from_utf8_lossy(id);
    let s: Vec<u16> = id_text.encode_utf16().collect();
    let max = if s.len() >= 4 { 2 } else { 1 };
    let mut matches: Vec<(usize, &[u8])> = Vec::new();
    for &candidate in dictionary.iter().take(102) {
        let t: Vec<u16> = String::from_utf8_lossy(candidate).encode_utf16().collect();
        if let Some(d) = edit_distance(&s, &t, max) {
            if d <= max {
                matches.push((d, candidate));
            }
        }
    }
    // The nearest group, but the loop stops one short of the limit: names exactly `max` edits
    // away are never suggested.
    for d in 0..max {
        let mut found: Vec<&[u8]> = matches.iter().filter(|m| m.0 == d).map(|m| m.1).collect();
        if !found.is_empty() {
            found.sort();
            return found;
        }
    }
    Vec::new()
}

/// lint's `editDistance(s, t, max)`: Levenshtein, or `None` when the lengths alone differ by
/// more than `max`.
fn edit_distance(s: &[u16], t: &[u16], max: usize) -> Option<usize> {
    if s == t {
        return Some(0);
    }
    if s.len().abs_diff(t.len()) > max {
        return None;
    }
    let mut prev: Vec<usize> = (0..=s.len()).collect();
    let mut cur = vec![0; s.len() + 1];
    for j in 1..=t.len() {
        cur[0] = j;
        for i in 1..=s.len() {
            cur[i] = if s[i - 1] == t[j - 1] { prev[i - 1] } else { 1 + prev[i].min(cur[i - 1]).min(prev[i - 1]) };
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    Some(prev[s.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_order() {
        // "Aa" and "BB" share a hash in Java; `"a".hashCode()` is 97.
        assert_eq!(java_hash(b"Aa"), java_hash(b"BB"));
        assert_eq!(java_hash(b"a"), 97);
        // Twelve keys fit sixteen buckets; a thirteenth doubles the table.
        let keys: Vec<(u32, u32)> = (0..13).map(|i| (i, 16 + i)).collect();
        assert_eq!(java_set_order(&keys[..12], 16), vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(java_set_order(&[(0, 17), (1, 1), (2, 0)], 16), vec![2, 0, 1]);
        assert_eq!(java_set_order(&keys, 16)[0], 0);
    }

    #[test]
    fn distance() {
        let u = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(edit_distance(&u("anchr"), &u("anchor"), 2), Some(1));
        assert_eq!(edit_distance(&u("anch"), &u("anchor"), 2), Some(2));
        assert_eq!(edit_distance(&u("a"), &u("anchor"), 2), None);
        assert_eq!(spelling_suggestions(b"anchr", &[b"anchor", b"other"]), vec![b"anchor"]);
        // Two edits away is within the limit but never suggested; short names get nothing.
        assert!(spelling_suggestions(b"anch", &[b"anchor"]).is_empty());
        assert!(spelling_suggestions(b"ab", &[b"abc"]).is_empty());
    }
}
