//! lint's `ArraySizeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ArraySizeDetector.java`.
//! Issues:
//! - InconsistentArrays: Inconsistencies in array element counts (xml-cross)
//!
//! lint notes the size of every array as it goes through the values files, then goes through
//! what it noted file by file, in the order of the files' paths, and reports each name once: at
//! the first file whose array of that name is not the size of the first one seen. A second pass
//! over the resources finds where the arrays are, and the finding is put on the first of them it
//! visits. greenlight notes each array as a fact and does both at the end.
//!
//! Quirks kept because lint has them:
//! - The two orders are not the same. Paths are compared as text, where `values-de/` sorts before
//!   `values/` (`-` is before `/`); folders are visited by name, `values` first. So the message
//!   names the sizes in path order (`2 in values-fr/…, 3 in values-de/…`) while the finding is on
//!   the declaration in `values`.
//! - Arrays are told apart by name only: an `<array>` and a `<string-array>` of one name are
//!   compared.
//! - `tools:ignore` on any one declaration of a name silences the name.
//!
//! lint visits a module's resource folders source set by source set; greenlight knows folders, not
//! the build's source sets, and takes `src/main/res` first and the others by path.

use crate::rules::prelude::*;
use std::collections::hash_map::Entry;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static INCONSISTENT_ARRAYS: RuleMeta = RuleMeta {
    id: "InconsistentArrays",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCONSISTENT_ARRAYS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An array is declared: `a` its name, `n` how many child elements it has.
const ARRAY: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["array", "string-array", "integer-array"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        match f.attr_str(e, b"name") {
            Some(name) if !name.is_empty() => {
                out.fact(ARRAY, e, f.elem(e).start, name, b"", b"", f.children(e).count() as u64);
            }
            _ => out.report_elem(&INCONSISTENT_ARRAYS, f, e, format!("Missing name attribute in `{}` declaration", f.name_str(e))),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // Facts come file by file in the order of the files' paths: lint's first pass.
        let facts = p.own(ARRAY);
        // Per module and name: the first array seen, and once another size is met, the message.
        let mut seen: HashMap<(u32, &[u8]), (&Fact, Option<String>)> = HashMap::new();
        let mut conflicts = 0;
        for fact in facts {
            let name = p.s(fact.a);
            match seen.entry((p.module(fact.file), name)) {
                Entry::Vacant(v) => {
                    v.insert((fact, None));
                }
                Entry::Occupied(mut o) => {
                    let (first, message) = o.get_mut();
                    if message.is_none() && first.n != fact.n {
                        *message = Some(format!(
                            "Array `{}` has an inconsistent number of items ({} in `{}`, {} in `{}`)",
                            String::from_utf8_lossy(name),
                            fact.n,
                            name_with_parent(p.path(fact.file)),
                            first.n,
                            name_with_parent(p.path(first.file)),
                        ));
                        conflicts += 1;
                    }
                }
            }
        }
        if conflicts == 0 {
            return;
        }
        // The second pass: of the declarations of a name in conflict, the first lint visits.
        // The value: that declaration, or `None` once one of them is found suppressed.
        let mut place: HashMap<(u32, &[u8]), Option<&Fact>> = HashMap::with_capacity(conflicts);
        for fact in facts {
            let key = (p.module(fact.file), p.s(fact.a));
            if seen.get(&key).is_some_and(|(_, message)| message.is_some()) {
                let suppressed = ignores(p.s(fact.ignore));
                match place.entry(key) {
                    Entry::Vacant(v) => {
                        v.insert(if suppressed { None } else { Some(fact) });
                    }
                    Entry::Occupied(mut o) => {
                        if suppressed {
                            *o.get_mut() = None;
                        } else if let Some(best) = o.get_mut() {
                            if visit_key(p, fact) < visit_key(p, best) {
                                *best = fact;
                            }
                        }
                    }
                }
            }
        }
        for (key, at) in place {
            if let (Some(at), Some((_, Some(message)))) = (at, seen.remove(&key)) {
                out.report(&INCONSISTENT_ARRAYS, at, message);
            }
        }
    }
}

/// Whether a `tools:ignore` list names this issue.
fn ignores(ids: &[u8]) -> bool {
    !ids.is_empty() && ids.split(|&b| b == b',').any(|id| id == INCONSISTENT_ARRAYS.id.as_bytes() || id.eq_ignore_ascii_case(b"all"))
}

/// `values-de/arrays.xml` of `app/src/main/res/values-de/arrays.xml`.
fn name_with_parent(path: &str) -> &str {
    let mut slashes = path.rmatch_indices('/');
    slashes.next();
    match slashes.next() {
        Some((i, _)) => &path[i + 1..],
        None => path,
    }
}

/// What lint's visit of the resources is ordered by: the `res` folder (the main source set's
/// first), then the folder's name, then the file's; and within a file, the position.
fn visit_key<'a>(p: &'a Project, fact: &Fact) -> (bool, &'a str, &'a str, &'a str, u32) {
    let path = p.path(fact.file);
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
    (!res.ends_with("src/main/res"), res, folder, file, fact.off)
}
