//! lint's `StateListDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StateListDetector.java`.
//! Issues:
//! - StateListReachable: Unreachable state in a <selector> (xml-local)
//!
//! lint builds, for every child of a root `<selector>` in a drawable folder, the set of its
//! `name=value` state strings, and reports the first child whose set contains the whole set of an
//! earlier child: the earlier one matches whenever the later one would. Here the sets are never
//! built: "contains all" is asked of the attributes themselves.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static STATE_LIST_REACHABLE: RuleMeta = RuleMeta {
    id: "StateListReachable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STATE_LIST_REACHABLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    // `appliesTo`: drawable folders only; a `<selector>` in `res/color` is not looked at.
    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Drawable]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["selector"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // Only the document element.
        if f.root() != Some(e) {
            return;
        }
        let mut i = 0u32;
        for prev in f.children(e) {
            i += 1;
            // Every later child, whatever its tag.
            for current in f.children(e).skip(i as usize) {
                if contains_all(f, current, prev) {
                    out.report_elem(
                        &STATE_LIST_REACHABLE,
                        f,
                        current,
                        format!("This item is unreachable because a previous item (item #{i}) is a more general match than this one"),
                    );
                    // lint stops at the first one in a file.
                    return;
                }
            }
        }
    }
}

/// What an attribute contributes to its item's state set: the key lint compares by, or `None` if
/// the attribute is not a state.
///
/// lint's DOM gives an attribute without a prefix no local name, and lint skips it (`state_x="…"`
/// counts for nothing), except the default namespace declaration `xmlns`, whose local name is
/// `xmlns`. A local name starting with `state_` counts by that local name in any namespace (so
/// `app:state_x` and `android:state_x` are the same state). Any other attribute counts by its
/// qualified name when its namespace is not Android's (by URI, whatever the prefix), "since it
/// could be a custom state": that takes in `tools:` attributes and namespace declarations
/// (`xmlns:app`, in the xmlns namespace) as well.
#[inline]
fn state_key<'a>(f: &XmlFile<'a>, e: u32, a: &Attr) -> Option<&'a [u8]> {
    let name = f.attr_name(a);
    let Some(local) = f.dom_local_name(a) else {
        return if name == b"xmlns" { Some(name) } else { None };
    };
    if local.starts_with(b"state_") {
        return Some(local);
    }
    match f.attr_ns_uri(e, a) {
        Some(uri) if !uri.is_empty() && uri != ANDROID_URI => Some(name),
        _ => None,
    }
}

/// Whether every state of `prev` is a state of `current` with the same value (`attribute.getValue()`:
/// references decoded).
fn contains_all(f: &XmlFile, current: u32, prev: u32) -> bool {
    f.attrs(prev).iter().all(|pa| match state_key(f, prev, pa) {
        None => true,
        Some(key) => {
            let value = f.value(pa);
            f.attrs(current).iter().any(|ca| state_key(f, current, ca) == Some(key) && f.value(ca) == value)
        }
    })
}
