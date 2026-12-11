//! lint's `WearRecentsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearRecentsDetector.kt` and
//! `com/android/tools/lint/checks/WearDetector.kt`.
//! Issues:
//! - WearRecents: Wear OS: Recents and app resume (manifest + Kotlin)
//!
//! Runs only in Wear projects (`WearDetector.isWearProject`: `<uses-feature
//! android:name="android.hardware.type.watch">` as a direct child of the manifest root).
//! Reports:
//! - Manifest `<activity>` with `android:excludeFromRecents` but without `android:noHistory`;
//! - Manifest `<activity>` without `android:excludeFromRecents` and without `android:taskAffinity`;
//! - Resolved Kotlin references to `FLAG_ACTIVITY_NEW_TASK` or `FLAG_ACTIVITY_CLEAR_TOP`.

use super::types::Typed;
use super::wear_back_navigation::{note_watch, Wear};
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::ty::Ty;

pub const IMPLEMENTED: bool = true;

pub static WEAR_RECENTS: RuleMeta = RuleMeta {
    id: "WearRecents",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_RECENTS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A Wear feature declaration (`note_watch`).
const WATCH: u16 = 1;
/// A candidate finding waiting for `Wear::of`: `n` encodes the message kind (1 = noHistory,
/// 2 = taskAffinity, 3 = intent flag).
const FINDING: u16 = 2;

const MSG_NO_HISTORY: &str = "In addition to `excludeFromRecents`, set `noHistory` flag to avoid showing this activity in recents";
const MSG_TASK_AFFINITY: &str = "Set `taskAffinity` for Wear activities to make them appear correctly in recents";
const MSG_FLAGS: &str = "Avoid using `FLAG_ACTIVITY_NEW_TASK` and `FLAG_ACTIVITY_CLEAR_TOP`";

const FLAG_NEW_TASK: &[u8] = b"FLAG_ACTIVITY_NEW_TASK";
const FLAG_CLEAR_TOP: &[u8] = b"FLAG_ACTIVITY_CLEAR_TOP";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-feature", "activity"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"uses-feature" {
            note_watch(f, e, out, WATCH);
            return;
        }
        if f.name(e) != b"activity" {
            return;
        }
        if f.attr_uri(e, ANDROID_URI, b"excludeFromRecents").is_some() {
            if f.attr_uri(e, ANDROID_URI, b"noHistory").is_none() {
                out.fact(FINDING, e, f.elem(e).start, b"", b"", b"", 1);
            }
            return;
        }
        if f.attr_uri(e, ANDROID_URI, b"taskAffinity").is_none() {
            out.fact(FINDING, e, f.elem(e).start, b"", b"", b"", 2);
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        if in_non_expr_position(f, node) {
            return;
        }
        let raw = f.text_str(node).trim_matches('`').as_bytes();
        let parent = tree.parent_of(node);
        let is_qualified_sel = parent.is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node));

        let is_flag_name = |name: &[u8]| name == FLAG_NEW_TASK || name == FLAG_CLEAR_TOP;
        let matches_name = is_flag_name(raw)
            || (!is_qualified_sel && cx.imports().iter().any(|imp| !imp.star && imp.alias == Some(raw) && is_flag_name(imp.last())));
        if !matches_name {
            return;
        }

        // Only report resolved references (matching lint's `visitReference` contract).
        let resolved = if is_qualified_sel {
            let p = parent.unwrap();
            !matches!(cx.sem.type_of(p), Ty::Unknown)
        } else {
            match cx.sem.resolve_value(node, raw) {
                Val::Local(_) | Val::Member(_) | Val::NodeMember(_) | Val::Top(_) | Val::EnumEntry(_) => true,
                Val::Classifier(_) | Val::Package(_) => false,
                Val::Unknown(_) => {
                    // Imported static Java field (e.g. `import android.content.Intent.FLAG_ACTIVITY_CLEAR_TOP`
                    // or aliased import) resolves via `type_of` or classpath lookup.
                    !matches!(cx.sem.type_of(node), Ty::Unknown) || imported_static_field_exists(cx, raw)
                }
            }
        };
        if resolved {
            out.fact(FINDING, node, f.span(node).0, b"", b"", b"", 3);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let findings = p.own(FINDING);
        if findings.is_empty() {
            return;
        }
        let wear = Wear::of(p, WATCH);
        let gradle = !p.modules.is_empty();
        for fact in findings {
            if gradle && p.in_test_sources(fact.file) {
                continue;
            }
            if !wear.is_wear(p, fact.file) {
                continue;
            }
            let msg = match fact.n {
                1 => MSG_NO_HISTORY,
                2 => MSG_TASK_AFFINITY,
                _ => MSG_FLAGS,
            };
            out.report(&WEAR_RECENTS, fact, msg);
        }
    }
}

/// Whether `node` (a `NameRef`) is in a non-expression position (import, package, type reference,
/// named argument label, or direct callee of a call expression).
fn in_non_expr_position(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(node) {
        match tree.k(p) {
            K::ValueArgumentName | K::PackageDirective => return true,
            K::Call if tree.first_child(p) == Some(node) => return true,
            _ => {}
        }
    }
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::ImportDirective | K::ImportList | K::PackageDirective | K::UserType => return true,
            K::Block | K::Fun | K::Class | K::File => break,
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    false
}

/// Check if an unqualified `NameRef` refers to an explicitly imported static field/property
/// (including aliased imports like `import android.content.Intent.FLAG_ACTIVITY_NEW_TASK as X`).
fn imported_static_field_exists(cx: &mut Typed, raw: &[u8]) -> bool {
    let f = cx.f;
    for imp in imports(f) {
        if imp.star {
            continue;
        }
        let local = imp.alias.unwrap_or_else(|| imp.last());
        if local != raw {
            continue;
        }
        let Ok(path_str) = std::str::from_utf8(imp.path) else { continue };
        let Some((owner, member)) = path_str.rsplit_once('.') else { continue };
        if let Some(cls) = cx.sem.class(owner) {
            match cls {
                crate::sem::Cls::Lib(lib) => {
                    if lib.members.iter().any(|m| &*m.name == member) {
                        return true;
                    }
                }
                crate::sem::Cls::Proj(_) => return true,
            }
        }
    }
    false
}
