//! lint's `PropertyFileDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PropertyFileDetector.kt`.
//! Issues:
//! - PropertyEscape: Incorrect property escapes (gradle)
//! - UsingHttp: Using HTTP instead of HTTPS (gradle)
//! - ProxyPassword: Proxy Password in Cleartext (gradle)
//!
//! lint runs this detector on `.properties` files (`Scope.PROPERTY_FILE`), per
//! `Project.getPropertyFiles`: `local.properties`, `gradle.properties` and
//! `gradle/wrapper/gradle-wrapper.properties` of the project directory (in a Gradle build, the
//! root's, once). The engine lists them (`FileKind::Text`) and `finish` reads them.
//!
//! Line by line (split at `\n`; lines starting with `#` or a space, and lines without `=`,
//! skipped):
//! - `distributionUrl=http\…`: `UsingHttp` at `http`, suggesting the https URL;
//! - `systemProp.http(s).proxyPassword=…`: `ProxyPassword` at the value, unless a `.gitignore`
//!   in the file's directory or above mentions the file's name;
//! - other lines with `\` or `:`: an unescaped `:` or a `\` before a character other than `\`
//!   or `:` is a wrong escape; `PropertyEscape` at the first one when the key ends in `.dir`, or
//!   when the value read as a path exists (`File(path).exists()`, relative to the working
//!   directory, as lint resolves it), suggesting the escaped value.
//!
//! A `//noinspection <id>` (any text with `noinspection ` and the id) on the line before
//! suppresses. `android.experimental.lint.version` / `android.r8.versionOverride` updates are
//! another issue's (`GradleDependency`, which needs the network).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static PROPERTY_ESCAPE: RuleMeta = RuleMeta {
    id: "PropertyEscape",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USING_HTTP: RuleMeta = RuleMeta {
    id: "UsingHttp",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PROXY_PASSWORD: RuleMeta = RuleMeta {
    id: "ProxyPassword",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROPERTY_ESCAPE, &USING_HTTP, &PROXY_PASSWORD];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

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
        for (file, sf) in p.files.iter().enumerate() {
            if sf.kind != FileKind::Text || !matches!(sf.rel.as_str(), "local.properties" | "gradle.properties" | "gradle/wrapper/gradle-wrapper.properties") {
                continue;
            }
            let path = p.root.join(&sf.rel);
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let contents = String::from_utf8_lossy(&bytes);
            for found in check(&contents, &mut || is_git_ignored(&path)) {
                if !out.is_enabled(found.issue) {
                    continue;
                }
                let (line, col) = crate::rules::lint::proguard::line_col(contents.as_bytes(), found.off);
                out.report_at(found.issue, file as u32, line, col, found.msg);
            }
        }
    }
}

/// A finding in a properties file: the issue, the byte offset in the file's text, the message.
pub(crate) struct Found {
    pub issue: &'static RuleMeta,
    pub off: usize,
    pub msg: String,
}

/// `PropertyFileDetector.run` on one file's text. `git_ignored` answers `isGitIgnored` for the
/// file (see `is_git_ignored`); it is asked only for a proxy password line.
pub(crate) fn check(contents: &str, git_ignored: &mut dyn FnMut() -> bool) -> Vec<Found> {
    let mut out = Vec::new();
    let mut offset = 0;
    for line in contents.split('\n') {
        let here = offset;
        offset += line.len() + 1;
        if line.starts_with('#') || line.starts_with(' ') {
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let value_start = eq + 1;
        const DISTRIBUTION: &str = "distributionUrl=http\\";
        if line.starts_with(DISTRIBUTION) {
            let https = format!("https{}", &line[DISTRIBUTION.len() - 1..]);
            let escaped = https.replace('\\', "\\\\");
            push(&mut out, contents, &USING_HTTP, here + value_start, format!("Replace HTTP with HTTPS for better security; use {escaped}"));
        } else if line.starts_with("systemProp.http.proxyPassword=") || line.starts_with("systemProp.https.proxyPassword=") {
            if git_ignored() {
                return out;
            }
            push(
                &mut out,
                contents,
                &PROXY_PASSWORD,
                here + value_start,
                "Storing passwords in clear text is risky; make sure this file is not shared or checked in via version control".into(),
            );
        } else if line.contains('\\') || line.contains(':') {
            check_escapes(&mut out, contents, line, here, value_start);
        }
    }
    out
}

/// `checkEscapes`.
fn check_escapes(out: &mut Vec<Found>, contents: &str, line: &str, offset: usize, value_start: usize) {
    let b = line.as_bytes();
    let mut escaped = false;
    let mut had_non_path_escape = false;
    let mut error_start: Option<usize> = None;
    let mut path: Vec<u8> = Vec::new();
    for i in value_start..b.len() {
        let c = b[i];
        if c == b'\\' {
            escaped = !escaped;
            // `\` at the line's end: a continuation.
            if escaped && i < b.len() - 1 {
                path.push(c);
            }
        } else if c == b':' {
            if !escaped {
                had_non_path_escape = true;
                error_start.get_or_insert(i);
            } else {
                escaped = false;
            }
            path.push(c);
        } else {
            if escaped {
                had_non_path_escape = true;
                error_start.get_or_insert(i);
            }
            escaped = false;
            path.push(c);
        }
    }
    if path.is_empty() {
        return;
    }
    let key = &line[..value_start];
    let exists = || std::path::Path::new(&*String::from_utf8_lossy(&path)).exists();
    if !(had_non_path_escape && key.ends_with(".dir=") || exists()) {
        return;
    }
    // A path that exists without any wrong escape: lint's `errorStart` stays -1, and it reports
    // at `offset - 1`, the line break before the line.
    let start = match error_start {
        Some(e) => offset + e,
        None => offset.saturating_sub(1),
    };
    let escaped_path = suggest_escapes(&line[value_start..]);
    let msg = format!(
        "Windows file separators (`\\`) and drive letter separators (':') must be escaped (`\\\\`) in property files; use {}",
        escaped_path.replace('\\', "\\\\")
    );
    push(out, contents, &PROPERTY_ESCAPE, start, msg);
}

/// `report`, with `isSuppressed`: a `noinspection ` comment naming the issue on the line before.
fn push(out: &mut Vec<Found>, source: &str, issue: &'static RuleMeta, off: usize, msg: String) {
    if !is_suppressed(issue, source.as_bytes(), off) {
        out.push(Found { issue, off, msg });
    }
}

/// `PropertyFileDetector.isSuppressed`.
fn is_suppressed(issue: &RuleMeta, source: &[u8], offset: usize) -> bool {
    // `source.lastIndexOf('\n', offset) - 1`
    let Some(nl) = source[..(offset + 1).min(source.len())].iter().rposition(|&c| c == b'\n') else { return false };
    if nl == 0 {
        return false;
    }
    let prev_line_end = nl - 1;
    let prev_line_begin = source[..=prev_line_end].iter().rposition(|&c| c == b'\n').unwrap_or(0);
    let find = |needle: &[u8], from: usize| source[from..].windows(needle.len()).position(|w| w == needle).map(|i| i + from);
    match find(b"noinspection ", prev_line_begin) {
        Some(s) if s < prev_line_end => matches!(find(issue.id.as_bytes(), s), Some(i) if i < prev_line_end),
        _ => false,
    }
}

/// `suggestEscapes(value)`: unescape `\:` and `\\`, then escape as `Properties.store` writes a
/// value.
fn suggest_escapes(value: &str) -> String {
    escape_property_value(&value.replace("\\:", ":").replace("\\\\", "\\"))
}

/// `SdkUtils.escapePropertyValue`: `Properties.saveConvert(value, escapeSpace = false,
/// escUnicode = false)`.
fn escape_property_value(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for (x, c) in s.chars().enumerate() {
        if (c as u32) > 61 && (c as u32) < 127 {
            if c == '\\' {
                out.push_str("\\\\");
            } else {
                out.push(c);
            }
            continue;
        }
        match c {
            ' ' => {
                if x == 0 {
                    out.push('\\');
                }
                out.push(' ');
            }
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{c}' => out.push_str("\\f"),
            '=' | ':' | '#' | '!' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// `isGitIgnored`: a `.gitignore` in the file's directory or any above it whose text contains
/// the file's name.
pub(crate) fn is_git_ignored(file: &std::path::Path) -> bool {
    let Some(name) = file.file_name().map(|n| n.to_string_lossy().into_owned()) else { return false };
    let mut dir = file.parent();
    while let Some(d) = dir {
        if let Ok(text) = std::fs::read(d.join(".gitignore")) {
            if text.windows(name.len()).any(|w| w == name.as_bytes()) {
                return true;
            }
        }
        dir = d.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_col(text: &str, off: usize) -> (u32, u32) {
        let line = text[..off].matches('\n').count() as u32 + 1;
        let start = text[..off].rfind('\n').map_or(0, |n| n + 1);
        (line, text[start..off].encode_utf16().count() as u32 + 1)
    }

    fn run(case: &str, file: &str) -> Vec<(&'static str, (u32, u32), String)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lint/property_file").join(case).join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        check(&text, &mut || is_git_ignored(&path)).into_iter().map(|f| (f.issue.id, line_col(&text, f.off), f.msg)).collect()
    }

    /// `tests/fixtures/lint/property_file/cli/expected.xml` (lint's command line).
    #[test]
    fn local_properties() {
        let msg = |v: &str| format!("Windows file separators (`\\`) and drive letter separators (':') must be escaped (`\\\\`) in property files; use {v}");
        assert_eq!(
            run("cli", "local.properties"),
            vec![
                ("PropertyEscape", (2, 10), msg("C\\\\:\\\\\\\\Users\\\\\\\\me\\\\\\\\sdk")),
                ("PropertyEscape", (4, 12), msg("D\\\\:\\\\\\\\x")),
                ("PropertyEscape", (10, 11), msg("foo\\\\\\\\tbar")),
            ]
        );
    }

    /// `tests/fixtures/lint/property_file/gradle_root/expected.xml` (`./gradlew lint`).
    #[test]
    fn gradle_root() {
        let proxy = "Storing passwords in clear text is risky; make sure this file is not shared or checked in via version control".to_string();
        assert_eq!(run("gradle_root", "gradle.properties"), vec![("ProxyPassword", (2, 31), proxy.clone()), ("ProxyPassword", (4, 32), proxy)]);
        assert_eq!(
            run("gradle_root", "gradle/wrapper/gradle-wrapper.properties"),
            vec![("UsingHttp", (2, 17), "Replace HTTP with HTTPS for better security; use https\\\\://services.gradle.org/distributions/gradle-9.9.1-bin.zip".to_string())]
        );
    }

    /// `tests/fixtures/lint/property_file/gitignored/expected.xml`: the root's `.gitignore`
    /// names `gradle.properties`.
    #[test]
    fn git_ignored() {
        assert!(run("gitignored", "gradle.properties").is_empty());
        assert_eq!(run("gitignored", "gradle/wrapper/gradle-wrapper.properties").len(), 1);
    }
}
