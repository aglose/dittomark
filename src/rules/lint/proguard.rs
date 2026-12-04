//! lint's `ProguardDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardDetector.java`.
//! Issues:
//! - ProguardSplit: Proguard.cfg file contains generic Android rules (gradle)
//! - Proguard: Using obsolete ProGuard configuration (gradle)
//!
//! Not wired up: lint runs this detector on the project's ProGuard files (`Scope.PROGUARD_FILE`),
//! which lintel's engine does not list. What the check does with such a file is written below
//! (`check`) and tested against lint's own reports (`tests/fixtures/lint/proguard/*`), ready for
//! the engine to call. What the engine must list, as a `FileKind` of its own whose text a check
//! gets whole (like `xml_file` with `reads_raw_text`):
//! - lint's command-line layout: the files `project.properties`' `proguard.config` names
//!   (split at `:` and `;`, entries containing `${` skipped, relative to the project directory,
//!   existing ones), else `proguard.cfg` and `proguard-project.txt` in the project directory;
//! - a Gradle module: the analysed variant's ProGuard files (the existing files the build
//!   script's `proguardFiles(…)` / `consumerProguardFiles(…)` name, `proguard-rules.pro` by
//!   convention).
//!
//! The checks, on the file's text:
//! - `Proguard`: the ADT-era rule `-keepclasseswithmembernames class * {\n    public
//!   <init>(android.` appears: reported at its start;
//! - `ProguardSplit`: `-keep public class * extends android.app.Activity` appears, and a
//!   `project.properties` beside the file mentions `proguard.config` on a line that has no `#`
//!   before it: reported at its start, naming the file.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROGUARD_SPLIT: RuleMeta = RuleMeta {
    id: "ProguardSplit",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PROGUARD: RuleMeta = RuleMeta {
    id: "Proguard",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROGUARD_SPLIT, &PROGUARD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}

/// A finding in a ProGuard file: the issue, the byte offset in the file's text, the message.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Found {
    pub issue: &'static RuleMeta,
    pub off: usize,
    pub msg: String,
}

/// `ProguardDetector.run` on one ProGuard file: `file_name` its name, `contents` its text,
/// `project_properties` the text of the `project.properties` in the same directory, if there is
/// one; `wrong_keep` / `split` whether each issue is enabled (`context.isEnabled`).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn check(file_name: &str, contents: &[u8], project_properties: Option<&[u8]>, wrong_keep: bool, split: bool) -> Vec<Found> {
    let mut out = Vec::new();
    if wrong_keep {
        if let Some(i) = find(contents, b"-keepclasseswithmembernames class * {\n    public <init>(android.") {
            out.push(Found { issue: &PROGUARD, off: i, msg: "Obsolete ProGuard file; use `-keepclasseswithmembers` instead of `-keepclasseswithmembernames`".into() });
        }
    }
    if split {
        if let Some(i) = find(contents, b"-keep public class * extends android.app.Activity") {
            // Only when project.properties actually hooks the file up, not in a comment.
            if let Some(props) = project_properties {
                if let Some(p) = find(props, b"proguard.config") {
                    let line_start = props[..p].iter().rposition(|&c| c == b'\n').map_or(0, |n| n + 1);
                    if !props[line_start..=p].contains(&b'#') {
                        out.push(Found {
                            issue: &PROGUARD_SPLIT,
                            off: i,
                            msg: format!(
                                "Local ProGuard configuration contains general Android configuration: Inherit these settings instead? Modify `project.properties` to define `proguard.config=${{sdk.dir}}/tools/proguard/proguard-android.txt:{file_name}` and then keep only project-specific configuration here"
                            ),
                        });
                    }
                }
            }
        }
    }
    out
}

#[cfg_attr(not(test), allow(dead_code))]
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Line and column of an offset as `Location.create(file, contents, offset, offset)`.
    fn line_col(text: &[u8], off: usize) -> (u32, u32) {
        let line = text[..off].iter().filter(|&&c| c == b'\n').count() as u32 + 1;
        let start = text[..off].iter().rposition(|&c| c == b'\n').map_or(0, |n| n + 1);
        (line, std::str::from_utf8(&text[start..off]).unwrap().encode_utf16().count() as u32 + 1)
    }

    fn fixture(case: &str, file: &str) -> (Vec<u8>, Option<Vec<u8>>) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lint/proguard").join(case);
        (std::fs::read(dir.join(file)).unwrap(), std::fs::read(dir.join("project.properties")).ok())
    }

    /// What lint reported for `tests/fixtures/lint/proguard/cli` (its `expected.xml`).
    #[test]
    fn hooked_up() {
        let (text, props) = fixture("cli", "proguard.cfg");
        let found = check("proguard.cfg", &text, props.as_deref(), true, true);
        let got: Vec<(&str, (u32, u32), &str)> = found.iter().map(|f| (f.issue.id, line_col(&text, f.off), f.msg.as_str())).collect();
        assert_eq!(
            got,
            vec![
                ("Proguard", (7, 1), "Obsolete ProGuard file; use `-keepclasseswithmembers` instead of `-keepclasseswithmembernames`"),
                ("ProguardSplit", (2, 1), "Local ProGuard configuration contains general Android configuration: Inherit these settings instead? Modify `project.properties` to define `proguard.config=${sdk.dir}/tools/proguard/proguard-android.txt:proguard.cfg` and then keep only project-specific configuration here"),
            ]
        );
    }

    /// `tests/fixtures/lint/proguard/commented`: `#proguard.config=…` does not count.
    #[test]
    fn commented_out() {
        let (text, props) = fixture("commented", "proguard-project.txt");
        let found = check("proguard-project.txt", &text, props.as_deref(), true, true);
        let got: Vec<(&str, (u32, u32))> = found.iter().map(|f| (f.issue.id, line_col(&text, f.off))).collect();
        assert_eq!(got, vec![("Proguard", (7, 1))]);
        assert!(check("proguard-project.txt", &text, None, true, true).iter().all(|f| f.issue.id == "Proguard"));
    }
}
