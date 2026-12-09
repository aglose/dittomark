//! lint's `ScopedStorageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ScopedStorageDetector.kt`.
//! Issues:
//! - ScopedStorage: Affected by scoped storage (xml-local)
//!
//! The findings are about each manifest's own `<uses-permission>`s; what lint filters them by
//! (`filterIncident`) is the main project's target level and its merged manifest (whether it may
//! manage all files, whether the app asks for legacy storage): see `storage_state`. Not seen:
//! libraries' (AARs') manifests.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SCOPED_STORAGE: RuleMeta = RuleMeta {
    id: "ScopedStorage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SCOPED_STORAGE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

use super::fine_location::{merged_groups, to_int_or_null};
use super::foreground_service_permission::{mains, target_of, CLI};

/// A `<uses-permission>` for reading or writing external storage: `n` is its `maxSdkVersion`
/// (`i32::MAX` without one that is a number, as an `i32` in the low bits), with `READ` set for
/// reading; `a` is lint's value location (`getValueLocation`), `line:column`.
const STORAGE: u16 = 1;
/// What the merged manifest says about storage, from a child of the root element: `n` is `MANAGES`
/// for a `MANAGE_EXTERNAL_STORAGE` permission, `LEGACY_TRUE` / `LEGACY_OTHER` for an
/// `<application>` whose `requestLegacyExternalStorage` is `"true"` / something else (absent:
/// no fact); `EDITED` if the element carries `tools:` attributes (instructions to the merger).
const STATE: u16 = 2;

const READ: u64 = 1 << 32;
const MANAGES: u64 = 1;
const LEGACY_TRUE: u64 = 2;
const LEGACY_OTHER: u64 = 4;
const EDITED: u64 = 8;

/// Android 10 and 13.
const Q: i32 = 29;
const TIRAMISU: i32 = 33;

/// lint's `getStoragePermissions` over a main project's merged manifest: (can manage storage,
/// requested legacy storage), or `None` where greenlight cannot tell what the merged manifest says.
fn storage_state(main: u32, group: &[&Fact]) -> Option<(bool, bool)> {
    let manages = group.iter().any(|f| f.n & MANAGES != 0);
    let legacy = group.iter().any(|f| f.n & LEGACY_TRUE != 0);
    if main == CLI {
        // One document, read as it is: `tools:node="remove"` is only an attribute there.
        return Some((manages, legacy));
    }
    // A Gradle build's merged manifest is the merger's output: greenlight decides only where that
    // cannot differ from the union of its manifests, with no merger instructions on these
    // elements and no two `<application>`s disagreeing about legacy storage.
    if group.iter().any(|f| f.n & EDITED != 0) || (legacy && group.iter().any(|f| f.n & LEGACY_OTHER != 0)) {
        return None;
    }
    Some((manages, legacy))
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
        &["uses-permission", "application"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // lint's merged manifest: the root's child elements, by their whole tag name.
        let top_level = f.parent(e).is_some() && f.parent(e) == f.root();
        let edited = || if f.attrs(e).iter().any(|a| f.attr_ns_uri(e, a) == Some(TOOLS_URI)) { EDITED } else { 0 };
        let name = f.name(e);
        if name == b"application" {
            if top_level {
                if let Some(legacy) = f.attr_uri(e, ANDROID_URI, b"requestLegacyExternalStorage") {
                    let n = if f.value(legacy).as_ref() == b"true" { LEGACY_TRUE } else { LEGACY_OTHER };
                    out.fact(STATE, e, f.elem(e).start, b"", b"", b"", n | edited());
                }
            }
            return;
        }
        let permission = f.attr_uri(e, ANDROID_URI, b"name");
        if top_level && name == b"uses-permission" && permission.is_some_and(|a| f.value(a).as_ref() == b"android.permission.MANAGE_EXTERNAL_STORAGE") {
            out.fact(STATE, e, f.elem(e).start, b"", b"", b"", MANAGES | edited());
        }
        // The element visitor skips a permission the merger is told to remove.
        if f.tools_attr(e, b"node").is_some_and(|a| f.value(a).as_ref() == b"remove") {
            return;
        }
        let Some(permission) = permission else { return };
        let read = match f.value(permission).as_ref() {
            b"android.permission.READ_EXTERNAL_STORAGE" => true,
            b"android.permission.WRITE_EXTERNAL_STORAGE" => false,
            b"android.permission.MANAGE_EXTERNAL_STORAGE" => {
                let (line, col) = f.value_line_col(permission);
                out.report_line_col(&SCOPED_STORAGE, e, line, col, "The Google Play store has a policy that limits usage of MANAGE_EXTERNAL_STORAGE");
                return;
            }
            _ => return,
        };
        // A `maxSdkVersion` that is not a number is none.
        let max = f.attr_uri(e, ANDROID_URI, b"maxSdkVersion").and_then(|a| to_int_or_null(&f.value(a))).unwrap_or(i32::MAX);
        let (line, col) = f.value_line_col(permission);
        out.fact(STORAGE, e, permission.value_start, format!("{line}:{col}").as_bytes(), b"", b"", max as u32 as u64 | if read { READ } else { 0 });
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let storage = p.own(STORAGE);
        if storage.is_empty() {
            return;
        }
        let groups = merged_groups(p, p.own(STATE));
        let mut report = |fact: &Fact, message: &str| {
            if out.suppressed_at(&SCOPED_STORAGE, fact) {
                return;
            }
            let (line, col) = p.str(fact.a).split_once(':').and_then(|(l, c)| Some((l.parse().ok()?, c.parse().ok()?))).unwrap_or((fact.line, fact.col));
            out.report_at(&SCOPED_STORAGE, fact.file, line, col, message);
        };
        for fact in storage {
            // lint's `filterIncident`, in the run of the app the manifest is linted with (the
            // first, for a library linted with more than one).
            let main = mains(p, fact.file)[0];
            let max = (fact.n & 0xffff_ffff) as u32 as i32;
            let read = fact.n & READ != 0;
            // An unknown target level is lint's -1.
            let target = target_of(p, main).map_or(-1, |t| t.min(i32::MAX as u32) as i32);
            let sdk = target.min(max);
            if sdk < Q {
                continue;
            }
            let group = groups.iter().find(|g| g.0 == main).map_or(&[][..], |g| &g.1[..]);
            let Some((manages, legacy)) = storage_state(main, group) else { continue };
            // An app that may manage all files is not held to scoped storage.
            if manages || (sdk == Q && legacy) {
                continue;
            }
            if sdk >= TIRAMISU {
                let message = if read {
                    "READ_EXTERNAL_STORAGE is deprecated (and is not granted) when targeting Android 13+. If you need to query or interact with MediaStore or media files on the shared storage, you should instead use one or more new storage permissions: `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` or `READ_MEDIA_AUDIO`."
                } else {
                    "WRITE_EXTERNAL_STORAGE is deprecated (and is not granted) when targeting Android 13+. If you need to write to shared storage, use the `MediaStore.createWriteRequest` intent."
                };
                report(fact, message);
            } else if !read {
                let message = if legacy {
                    "WRITE_EXTERNAL_STORAGE no longer provides write access when targeting Android 11+, even when using `requestLegacyExternalStorage`"
                } else if sdk == Q {
                    "WRITE_EXTERNAL_STORAGE no longer provides write access when targeting Android 10, unless you use `requestLegacyExternalStorage`"
                } else {
                    "WRITE_EXTERNAL_STORAGE no longer provides write access when targeting Android 10+"
                };
                report(fact, message);
            }
        }
    }
}
