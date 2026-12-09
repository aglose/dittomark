//! Android lint's `private-apis.txt` lookup (non-SDK restricted reflection APIs).
//!
//! Read lazily from the installed Android command-line tools' `tools.lint-checks.jar` (or
//! `GREENLIGHT_LINT_CHECKS_JAR`), once per process per jar path, with a binary-searched class index
//! over the raw `private-apis.txt` bytes.

use super::zip::{Store, Zip};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Restriction level from Android's `private-apis.txt` (`PrivateApiDetector` / `Restriction`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Restriction {
    Unknown,
    Deny,
    Maybe,
    MaybeMaxO,
    MaybeMaxP,
    MaybeMaxQ,
    MaybeMaxR,
}

impl Restriction {
    fn from_tag(tag: &[u8]) -> Restriction {
        match tag {
            b"BLOCKED" => Restriction::Deny,
            b"UNSUPPORTED" => Restriction::Maybe,
            b"MAX_TARGET_O" => Restriction::MaybeMaxO,
            b"MAX_TARGET_P" => Restriction::MaybeMaxP,
            b"MAX_TARGET_Q" => Restriction::MaybeMaxQ,
            b"MAX_TARGET_R" => Restriction::MaybeMaxR,
            _ => Restriction::Unknown,
        }
    }
}

/// Indexed view of `private-apis.txt`: `(cls_start, cls_end, block_start, block_end)`.
pub struct PrivateApiDb {
    data: Vec<u8>,
    classes: Vec<(u32, u32, u32, u32)>,
}

fn find_lint_checks_jar(entries: &[PathBuf]) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GREENLIGHT_LINT_CHECKS_JAR").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    let mut sdks: Vec<PathBuf> = Vec::new();
    for e in entries {
        if e.file_name().is_some_and(|n| n == "android.jar") {
            if let Some(sdk) = e.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                sdks.push(sdk.to_path_buf());
            }
        }
    }
    for env in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(v) = std::env::var_os(env).filter(|v| !v.is_empty()) {
            sdks.push(PathBuf::from(v));
        }
    }
    for fallback in ["/opt/android-sdk", "/usr/local/lib/android/sdk"] {
        sdks.push(PathBuf::from(fallback));
    }
    for sdk in sdks {
        let latest = sdk.join("cmdline-tools/latest/lib/lint/tools.lint-checks.jar");
        if latest.is_file() {
            return Some(latest);
        }
        let ct = sdk.join("cmdline-tools");
        if let Ok(rd) = std::fs::read_dir(&ct) {
            for ent in rd.flatten() {
                let candidate = ent.path().join("lib/lint/tools.lint-checks.jar");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn read_private_apis_from_jar(jar: &Path) -> Option<PrivateApiDb> {
    let f = File::open(jar).ok()?;
    let len = f.metadata().ok()?.len();
    let zip = Zip::open(Store::File(f, len)).ok()?;
    let (at, _) = zip.entries().find(|&(_, name)| name == b"private-apis.txt")?;
    let mut unused_inflated = 0u64;
    let data = zip.read(at, &mut unused_inflated).ok()?;

    let mut classes: Vec<(u32, u32, u32, u32)> = Vec::new();
    let mut pos = 0usize;
    let mut cur_cls: Option<(u32, u32, u32, u32)> = None;
    let mut sorted = true;

    while pos < data.len() {
        let line_start = pos;
        let line_end = match data[pos..].iter().position(|&b| b == b'\n') {
            Some(rel) => pos + rel,
            None => data.len(),
        };
        pos = line_end + 1;

        let mut line = &data[line_start..line_end];
        if line.ends_with(b"\r") {
            line = &line[..line.len() - 1];
        }
        // Lines look like: L<internal/Class>;-><member>...
        if !line.starts_with(b"L") {
            continue;
        }
        let Some(semi) = line[1..].windows(3).position(|w| w == b";->") else {
            continue;
        };
        let cs = (line_start + 1) as u32;
        let ce = (line_start + 1 + semi) as u32;
        let cls_bytes = &data[cs as usize..ce as usize];
        let next_end = (line_end + 1).min(data.len()) as u32;

        match cur_cls {
            Some((ps, pe, bs, _)) if &data[ps as usize..pe as usize] == cls_bytes => {
                cur_cls = Some((ps, pe, bs, next_end));
            }
            Some(prev) => {
                if &data[prev.0 as usize..prev.1 as usize] > cls_bytes {
                    sorted = false;
                }
                classes.push(prev);
                cur_cls = Some((cs, ce, line_start as u32, next_end));
            }
            None => {
                cur_cls = Some((cs, ce, line_start as u32, next_end));
            }
        }
    }
    if let Some(last) = cur_cls {
        classes.push(last);
    }
    if !sorted {
        classes.sort_by(|a, b| data[a.0 as usize..a.1 as usize].cmp(&data[b.0 as usize..b.1 as usize]));
    }
    Some(PrivateApiDb { data, classes })
}

impl PrivateApiDb {
    /// Load (and cache process-wide) the `private-apis.txt` database for `classpath`.
    /// Returns `None` if no installed `tools.lint-checks.jar` with `private-apis.txt` is found.
    pub fn for_classpath(entries: &[PathBuf]) -> Option<Arc<PrivateApiDb>> {
        static CACHE: Mutex<Vec<(PathBuf, Option<Arc<PrivateApiDb>>)>> = Mutex::new(Vec::new());
        let jar = find_lint_checks_jar(entries)?;
        {
            let guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, cached)) = guard.iter().find(|(p, _)| *p == jar) {
                return cached.clone();
            }
        }
        let built = read_private_apis_from_jar(&jar).map(Arc::new);
        let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, cached)) = guard.iter().find(|(p, _)| *p == jar) {
            return cached.clone();
        }
        guard.push((jar, built.clone()));
        built
    }

    fn class_block(&self, owner_internal: &[u8]) -> Option<&[u8]> {
        let idx = self
            .classes
            .binary_search_by(|c| self.data[c.0 as usize..c.1 as usize].cmp(owner_internal))
            .ok()?;
        let (_, _, start, end) = self.classes[idx];
        Some(&self.data[start as usize..end as usize])
    }

    /// Whether `owner_internal` (e.g. `android/view/View$AttachInfo`) appears in `private-apis.txt`.
    pub fn has_class(&self, owner_internal: &str) -> bool {
        self.class_block(owner_internal.as_bytes()).is_some()
    }

    /// Restriction for method `name` with JVM parameter descriptor `param_desc` (e.g. `"(IIII)"`).
    pub fn method_restriction(&self, owner_internal: &str, name: &str, param_desc: &str) -> Restriction {
        let Some(block) = self.class_block(owner_internal.as_bytes()) else {
            return Restriction::Unknown;
        };
        let owner = owner_internal.as_bytes();
        let name = name.as_bytes();
        let pdesc = param_desc.as_bytes();
        let prefix_len = 1 + owner.len() + 3; // L + owner + ;->
        for raw in block.split(|&b| b == b'\n') {
            let line = raw.strip_suffix(b"\r").unwrap_or(raw);
            if line.len() <= prefix_len {
                continue;
            }
            if !line.starts_with(b"L") || &line[1..1 + owner.len()] != owner || &line[1 + owner.len()..prefix_len] != b";->" {
                continue;
            }
            let rest = &line[prefix_len..];
            let Some(rest) = rest.strip_prefix(name) else { continue };
            let Some(rest) = rest.strip_prefix(pdesc) else { continue };
            let Some(comma) = rest.iter().position(|&b| b == b',') else { continue };
            return Restriction::from_tag(&rest[comma + 1..]);
        }
        Restriction::Unknown
    }

    /// Restriction for field `name`.
    pub fn field_restriction(&self, owner_internal: &str, name: &str) -> Restriction {
        let Some(block) = self.class_block(owner_internal.as_bytes()) else {
            return Restriction::Unknown;
        };
        let owner = owner_internal.as_bytes();
        let name = name.as_bytes();
        let prefix_len = 1 + owner.len() + 3;
        for raw in block.split(|&b| b == b'\n') {
            let line = raw.strip_suffix(b"\r").unwrap_or(raw);
            if line.len() <= prefix_len {
                continue;
            }
            if !line.starts_with(b"L") || &line[1..1 + owner.len()] != owner || &line[1 + owner.len()..prefix_len] != b";->" {
                continue;
            }
            let rest = &line[prefix_len..];
            let Some(rest) = rest.strip_prefix(name) else { continue };
            let Some(rest) = rest.strip_prefix(b":") else { continue };
            let Some(comma) = rest.iter().position(|&b| b == b',') else { continue };
            return Restriction::from_tag(&rest[comma + 1..]);
        }
        Restriction::Unknown
    }
}
