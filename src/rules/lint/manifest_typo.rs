//! lint's `ManifestTypoDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestTypoDetector.java`.
//! Issues: ManifestTypo.
//!
//! Every element of a manifest whose tag is not one the detector knows, but is within three edits
//! of one it does, is reported as a misspelling of it.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MANIFEST_TYPO: RuleMeta = RuleMeta {
    id: "ManifestTypo",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MANIFEST_TYPO];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The detector's `sValidTags`, in the order its `HashSet` gives them back.
///
/// The order shows: with exactly two suggestions the message names them as the set yields them
/// (`<activity> or <action>`), not sorted. The set is Guava's `newHashSetWithExpectedSize(32)`,
/// a `HashMap` of 64 buckets that never grows here, so its order is fixed by the tags' hash
/// codes; this is that order, printed by the JVM.
const VALID_TAGS: [&str; 32] = [
    "supports-gl-texture",
    "activity",
    "data",
    "permission-tree",
    "activity-alias",
    "adopt-permissions",
    "meta-data",
    "supports-screens",
    "compatible-screens",
    "permission-group",
    "provider",
    "intent-filter",
    "action",
    "uses-library",
    "instrumentation",
    "path-permission",
    "eat-comment",
    "uses-sdk",
    "receiver",
    "manifest",
    "permission",
    "sdk-library",
    "uses-feature",
    "protected-broadcast",
    "uses-permission",
    "uses-sdk-library",
    "application",
    "service",
    "grant-uri-permission",
    "original-package",
    "category",
    "uses-configuration",
];

/// The longest valid tag, and so (plus the three edits allowed) the longest tag worth comparing.
const LONGEST: usize = 20;
const MAX_EDITS: usize = 3;

fn is_valid(tag: &[u8]) -> bool {
    matches!(
        tag,
        b"manifest"
            | b"application"
            | b"activity"
            | b"service"
            | b"provider"
            | b"receiver"
            | b"sdk-library"
            | b"uses-feature"
            | b"uses-library"
            | b"uses-sdk"
            | b"uses-sdk-library"
            | b"instrumentation"
            | b"uses-permission"
            | b"permission"
            | b"permission-tree"
            | b"permission-group"
            | b"uses-configuration"
            | b"activity-alias"
            | b"intent-filter"
            | b"meta-data"
            | b"action"
            | b"category"
            | b"data"
            | b"grant-uri-permission"
            | b"path-permission"
            | b"supports-screens"
            | b"compatible-screens"
            | b"supports-gl-texture"
            | b"eat-comment"
            | b"original-package"
            | b"protected-broadcast"
            | b"adopt-permissions"
    )
}

/// lint's `isEditableTo(valid, tag, 3)`: the Levenshtein distance between the two is at most
/// three. `tag` is in UTF-16 units, as a Java string is; the valid tags are ASCII.
fn editable(valid: &[u8], tag: &[u16]) -> bool {
    let (m, n) = (valid.len(), tag.len());
    if m.abs_diff(n) > MAX_EDITS {
        return false;
    }
    // One row of the table at a time: `row[i]` is the distance from the first `i` characters of
    // `valid` to the characters of `tag` seen so far.
    let mut row = [0usize; LONGEST + 1];
    for (i, cell) in row.iter_mut().enumerate().take(m + 1) {
        *cell = i;
    }
    for (j, &t) in tag.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = j + 1;
        for i in 1..=m {
            let above = row[i];
            row[i] = if valid[i - 1] as u16 == t { diagonal } else { 1 + above.min(row[i - 1]).min(diagonal) };
            diagonal = above;
        }
    }
    row[m] <= MAX_EDITS
}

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
        ALL
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let tag = f.name(e);
        if is_valid(tag) || tag.len() > 4 * (LONGEST + MAX_EDITS) {
            return;
        }
        // The tag as Java has it, to count edits in the same units.
        let mut units = [0u16; LONGEST + MAX_EDITS];
        let mut len = 0;
        if tag.is_ascii() {
            if tag.len() > units.len() {
                return;
            }
            for &b in tag {
                units[len] = b as u16;
                len += 1;
            }
        } else {
            for u in String::from_utf8_lossy(tag).encode_utf16() {
                if len == units.len() {
                    return;
                }
                units[len] = u;
                len += 1;
            }
        }
        let tag_units = &units[..len];
        let mut found = [""; VALID_TAGS.len()];
        let mut count = 0;
        for valid in VALID_TAGS {
            if editable(valid.as_bytes(), tag_units) {
                found[count] = valid;
                count += 1;
            }
        }
        if count == 0 {
            return;
        }
        let found = &mut found[..count];
        let suggestion = match found {
            [one] => format!("<{one}>"),
            // As the set gave them.
            [first, second] => format!("<{first}> or <{second}>"),
            _ => {
                // `formatList` sorts. Every suggestion starts with `<` and ends with `>`, and the
                // tags hold only letters and `-`, which sort before `>`: the order of the bare
                // tags is not the order of the suggestions when one is a prefix of another.
                let mut all: Vec<String> = found.iter().map(|t| format!("<{t}>")).collect();
                all.sort();
                all.join(", ")
            }
        };
        out.report_elem(&MANIFEST_TYPO, f, e, format!("Misspelled tag `<{}>`: Did you mean `{suggestion}`?", String::from_utf8_lossy(tag)));
    }
}
