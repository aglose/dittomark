//! lint's `MergeMarkerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MergeMarkerDetector.java`.
//! Issues:
//! - MergeMarker: Code contains merge marker (kotlin-syntactic)
//!
//! An `OtherFileScanner`: lint reads the text of every `.gradle`, `.kts`, `.properties` and `.xml`
//! file among the project's "other" files, and reports each line, after the first, that starts
//! with `<<<<<<< `, `=======` followed by `\n`, or `>>>>>>> `, at the line's start. The file is not
//! parsed, so a file whose markers break its XML is still read.
//!
//! greenlight reads the XML files lint lists there: the manifest and the files of the resource
//! folders. Not reported (gap): build scripts (lint reads a module's `build.gradle[.kts]` and
//! `settings.gradle[.kts]` only when the module is a lint project of a Gradle build, which greenlight
//! cannot tell), `.properties` files (not read by greenlight), and XML files under `assets/`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MERGE_MARKER: RuleMeta = RuleMeta {
    id: "MergeMarker",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MERGE_MARKER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn reads_raw_text(&self) -> bool {
        true
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let src = f.src;
        let len = src.len();
        let mut i = 0;
        // As lint: the line after each `\n` that is not the last character.
        while let Some(nl) = src[i..].iter().position(|&b| b == b'\n') {
            let off = i + nl + 1;
            if off >= len {
                break;
            }
            let rest = &src[off..];
            if rest.starts_with(b"<<<<<<< ") || rest.starts_with(b"=======\n") || rest.starts_with(b">>>>>>> ") {
                out.report(&MERGE_MARKER, u32::MAX, off as u32, "Missing merge marker?");
            }
            i = off;
        }
    }
}
