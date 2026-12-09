//! lint's `PrivateKeyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PrivateKeyDetector.java`.
//! Issues:
//! - PackagedPrivateKey: Packaged private key (file-bytes, fatal)
//!
//! A whole-file scanner (`OtherFileScanner`). A file whose path ends in `pem` or `key` (no dot
//! needed, case does not matter: `server.pem`, `apikey`, `a.PEM`) is a private key when its first
//! line (up to the first `\n`, `\r` or `\r\n`, read as ASCII) starts with `---` and contains
//! `PRIVATE KEY`. An empty file has no first line. The report is at the file, with its parent
//! folder and name (`raw/server.pem`).
//!
//! lint looks at every file under the folders of the source sets: `res`, `assets` and the code
//! folders, at any depth, dot-folders and `build` folders in them included, test source sets too
//! in its command-line layout. greenlight lists `res` and `assets` (`FileKind::Asset` and
//! `FileKind::Blob`, outside test source sets) and misses a key in a code folder (`src/main/java`),
//! in a dot-folder or in a `build` folder. It reads the first 4 KiB of each file (more only for
//! a file whose first line is longer).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PACKAGED_PRIVATE_KEY: RuleMeta = RuleMeta {
    id: "PackagedPrivateKey",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PACKAGED_PRIVATE_KEY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Bytes read first from each candidate; the first line is nearly always shorter.
const PREFIX: usize = 4096;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&PACKAGED_PRIVATE_KEY) {
            return;
        }
        let mut files: Vec<u32> = Vec::new();
        for (i, sf) in p.files.iter().enumerate() {
            if matches!(sf.kind, FileKind::Asset | FileKind::Blob) && is_key_name(sf.rel.as_bytes()) && !p.in_test_sources(i as u32) {
                files.push(i as u32);
            }
        }
        if files.is_empty() {
            return;
        }
        // `Some(answer)`, or `None` when the first line goes past the prefix.
        let first = p.read_prefixes(&files, PREFIX, |_, bytes, complete| match bytes {
            None => Some(false),
            Some(b) => match b.iter().position(|&c| c == b'\n' || c == b'\r') {
                Some(end) => Some(is_private_key_line(&b[..end])),
                None if complete => Some(is_private_key_line(b)),
                None => None,
            },
        });
        let long: Vec<u32> = files.iter().zip(&first).filter(|(_, a)| a.is_none()).map(|(f, _)| *f).collect();
        let mut rest = p
            .read_files(&long, |_, bytes| {
                bytes.is_some_and(|b| {
                    let end = b.iter().position(|&c| c == b'\n' || c == b'\r').unwrap_or(b.len());
                    is_private_key_line(&b[..end])
                })
            })
            .into_iter();
        for (file, answer) in files.into_iter().zip(first) {
            let key = answer.unwrap_or_else(|| rest.next().unwrap_or(false));
            if key {
                let mut parts = p.path(file).rsplit('/');
                let name = parts.next().unwrap_or("");
                let shown = match parts.next() {
                    Some(parent) => format!("{parent}/{name}"),
                    None => name.to_string(),
                };
                out.report_file(&PACKAGED_PRIVATE_KEY, file, format!("The `{shown}` file seems to be a private key file. Please make sure not to embed this in your APK file."));
            }
        }
    }
}

/// `Lint.endsWith(path, "pem")` or `"key"`.
fn is_key_name(path: &[u8]) -> bool {
    path.len() >= 3 && (path[path.len() - 3..].eq_ignore_ascii_case(b"pem") || path[path.len() - 3..].eq_ignore_ascii_case(b"key"))
}

fn is_private_key_line(line: &[u8]) -> bool {
    line.starts_with(b"---") && line.windows(11).any(|w| w == b"PRIVATE KEY")
}
