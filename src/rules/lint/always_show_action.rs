//! lint's `AlwaysShowActionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AlwaysShowActionDetector.java`.
//! Issues:
//! - AlwaysShowAction: Usage of showAsAction=always (kotlin-syntactic)
//!
//! Two halves, both ported (the source half for Kotlin only: greenlight does not parse Java).
//!
//! Menu XML: every `showAsAction` attribute of a menu file (any namespace, or none), in lint's
//! visiting order (document order; an element's attributes by qualified name). A value counts as
//! `always` or `ifRoom` when it is exactly that, or when it holds a `|` and its first flag that is
//! one of the two is that one. If some are `always` and there is more than one attribute, and
//! either more than two are `always` or none is `ifRoom`, lint reports at the first `always`.
//! Quirk kept: when a `showAsAction` attribute is suppressed (`tools:ignore` on it or around it),
//! the detector sets `mIgnoreFile` and never resets it, so that file and every menu file lint
//! visits after it in the same project report nothing. lint visits a res directory's folders in
//! name order (`menu` before `menu-v21`), then their files by name, so the files' facts are put in
//! that order in `finish`.
//!
//! Kotlin: references to `android.view.MenuItem.SHOW_AS_ACTION_ALWAYS` are reported, at the name,
//! once the project (module) is done, unless it also refers to `MenuItem.SHOW_AS_ACTION_IF_ROOM`.
//! A reference counts as `MenuItem`'s field when written `MenuItem.X` (by import, alias, or fully
//! qualified), or as a bare name (or an alias) imported from `android.view.MenuItem` and not
//! shadowed by a local declaration; lint follows an aliased import to the field's own name too.
//! A bare `SHOW_AS_ACTION_IF_ROOM` greenlight cannot resolve (inherited in a `MenuItem` implementation)
//! is taken as one, so that no `ALWAYS` is reported where lint might see an `IF_ROOM`; a bare
//! `SHOW_AS_ACTION_ALWAYS` greenlight cannot resolve is not reported.

use crate::rules::lint::chrome_os_source::{names_one_of, resolve_local, visit_count};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ALWAYS_SHOW_ACTION: RuleMeta = RuleMeta {
    id: "AlwaysShowAction",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ALWAYS_SHOW_ACTION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A menu file whose `showAsAction` attributes call for a finding, at the first `always`.
const XML_REPORT: u16 = 1;
/// A menu file with a suppressed `showAsAction` attribute (silences it and later files).
const XML_SUPPRESSED: u16 = 2;
/// A Kotlin reference to `MenuItem.SHOW_AS_ACTION_ALWAYS`.
const KT_ALWAYS: u16 = 3;
/// A Kotlin reference that is (or may be) `MenuItem.SHOW_AS_ACTION_IF_ROOM`.
const KT_IF_ROOM: u16 = 4;

const ALWAYS: &[u8] = b"SHOW_AS_ACTION_ALWAYS";
const IF_ROOM: &[u8] = b"SHOW_AS_ACTION_IF_ROOM";
const MENU_ITEM: &str = "android.view.MenuItem";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Menu]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let mut total = 0usize;
        let mut first_always: Option<(u32, u32)> = None;
        let mut always = 0usize;
        let mut if_room = 0usize;
        for e in f.elems() {
            let mut attrs: [Option<&Attr>; 4] = [None; 4];
            let mut k = 0;
            for a in f.attrs(e) {
                if f.local(a) == b"showAsAction" && f.prefix(a) != b"xmlns" && k < attrs.len() {
                    attrs[k] = Some(a);
                    k += 1;
                }
            }
            if k == 0 {
                continue;
            }
            // lint visits an element's attributes sorted by qualified name.
            let list = &mut attrs[..k];
            list.sort_by(|a, b| f.attr_name(a.unwrap()).cmp(f.attr_name(b.unwrap())));
            for a in list.iter().flatten() {
                if suppressed(f, e) {
                    out.fact(XML_SUPPRESSED, e, a.name_start, b"", b"", b"", 0);
                    return;
                }
                total += 1;
                match classify(f.attr_value(a)) {
                    Some(true) => {
                        always += 1;
                        first_always.get_or_insert((e, a.name_start));
                    }
                    Some(false) => if_room += 1,
                    None => {}
                }
            }
        }
        if always > 0 && total > 1 && (always > 2 || if_room == 0) {
            if let Some((e, off)) = first_always {
                out.fact(XML_REPORT, e, off, b"", b"", b"", 0);
            }
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        if !contains(f.src, b"SHOW_AS_ACTION_") {
            return;
        }
        // Names imported (perhaps under an alias) from MenuItem's two fields.
        let mut aliases: Vec<(&[u8], bool)> = Vec::new();
        for i in imports(f) {
            if i.star || !i.path.starts_with(MENU_ITEM.as_bytes()) || i.path.get(MENU_ITEM.len()) != Some(&b'.') {
                continue;
            }
            match i.last() {
                ALWAYS => aliases.push((i.local_name(), true)),
                IF_ROOM => aliases.push((i.local_name(), false)),
                _ => {}
            }
        }
        let star = imports(f).any(|i| i.star && i.path == MENU_ITEM.as_bytes());
        let imports_end = f.tree.child(0, K::ImportList).map_or(0, |l| f.tree.end[l as usize]);
        for n in imports_end..f.tree.end[0] {
            if f.tree.k(n) != K::NameRef {
                continue;
            }
            let t = f.text(n);
            let named = t == ALWAYS || t == IF_ROOM;
            if !named && !aliases.iter().any(|(a, _)| *a == t) {
                continue;
            }
            let field = match f.tree.parent_of(n) {
                Some(p) if f.tree.k(p) == K::DotQualified && f.tree.last_child(p) == Some(n) => {
                    if !named {
                        continue;
                    }
                    let Some((recv, _)) = qualified_parts(f, p) else { continue };
                    let menu_item = match f.tree.k(recv) {
                        K::NameRef => resolve_local(f, recv, f.text(recv)).is_none() && names_one_of(f, f.text(recv), &[MENU_ITEM]),
                        K::DotQualified => f.text(recv) == MENU_ITEM.as_bytes(),
                        _ => false,
                    };
                    if !menu_item {
                        continue;
                    }
                    Some(t == ALWAYS)
                }
                Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified | K::CallableRef) && f.tree.first_child(p) != Some(n) => continue,
                _ => {
                    if resolve_local(f, n, t).is_some() {
                        continue;
                    }
                    match aliases.iter().find(|(a, _)| *a == t) {
                        Some(&(_, is_always)) => Some(is_always),
                        // Another explicit import of this name: not MenuItem's.
                        None if imported(f, t).is_some() => continue,
                        None if star => Some(t == ALWAYS),
                        // Unresolved: an IF_ROOM may be lint's; an ALWAYS is not reported.
                        None if t == IF_ROOM => Some(false),
                        None => None,
                    }
                }
            };
            match field {
                Some(true) => {
                    // Each visit adds a location (twice inside an assignment to a Java property).
                    if let Some(k) = visit_count(f, n) {
                        for _ in 0..k {
                            out.fact(KT_ALWAYS, n, f.span(n).0, b"", b"", b"", 0);
                        }
                    }
                }
                Some(false) => out.fact(KT_IF_ROOM, n, f.span(n).0, b"", b"", b"", 0),
                None => {}
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // Menu files, in lint's order within each module.
        let mut xml: Vec<&Fact> = p.own(XML_REPORT).iter().chain(p.own(XML_SUPPRESSED)).collect();
        if !xml.is_empty() {
            xml.sort_by(|a, b| {
                let (ka, kb) = (lint_order_key(p.path(a.file)), lint_order_key(p.path(b.file)));
                (p.module(a.file), ka).cmp(&(p.module(b.file), kb))
            });
            let mut ignored_module: Option<u32> = None;
            for fact in xml {
                let m = p.module(fact.file);
                if ignored_module == Some(m) {
                    continue;
                }
                if fact.tag == XML_SUPPRESSED {
                    ignored_module = Some(m);
                    continue;
                }
                out.report(&ALWAYS_SHOW_ACTION, fact, "Prefer \"`ifRoom`\" instead of \"`always`\"");
            }
        }
        let always = p.own(KT_ALWAYS);
        if always.is_empty() {
            return;
        }
        let if_room = p.own(KT_IF_ROOM);
        for fact in always {
            let m = p.module(fact.file);
            if if_room.iter().any(|r| p.module(r.file) == m) {
                continue;
            }
            out.report(&ALWAYS_SHOW_ACTION, fact, "Prefer \"`SHOW_AS_ACTION_IF_ROOM`\" instead of \"`SHOW_AS_ACTION_ALWAYS`\"");
        }
    }
}

/// `Some(true)` for an `always` value, `Some(false)` for `ifRoom`, as lint counts them.
fn classify(value: &[u8]) -> Option<bool> {
    match value {
        b"always" => return Some(true),
        b"ifRoom" => return Some(false),
        _ => {}
    }
    if !value.contains(&b'|') {
        return None;
    }
    for flag in value.split(|&b| b == b'|') {
        match flag {
            b"always" => return Some(true),
            b"ifRoom" => return Some(false),
            _ => {}
        }
    }
    None
}

/// `tools:ignore` naming this issue (or `all`) on the element or one around it: what lint's
/// `driver.isSuppressed(context, ISSUE, attribute)` sees.
fn suppressed(f: &XmlFile, e: u32) -> bool {
    let mut cur = Some(e);
    while let Some(el) = cur {
        if let Some(v) = f.attr_str(el, b"tools:ignore") {
            if v.split(|&b| b == b',').any(|id| {
                let id = id.trim_ascii();
                id == ALWAYS_SHOW_ACTION.id.as_bytes() || id.eq_ignore_ascii_case(b"all")
            }) {
                return true;
            }
        }
        cur = f.parent(el);
    }
    false
}

/// lint's order of resource files: by res directory, then folder name, then file name.
fn lint_order_key(path: &str) -> (&str, &str, &str) {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
    (res, folder, file)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
