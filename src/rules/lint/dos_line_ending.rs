//! lint's `DosLineEndingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DosLineEndingDetector.kt`.
//! Issues:
//! - MangledCRLF: Mangled file line endings (xml-local, off by default)
//!
//! A layout file with two carriage returns in a row (`\r\r\n`, what an old editor plugin made of
//! `\r\n`) is reported once, at the start of the last line with something on it before them.
//! When no line feed comes before them (they end the file's first line) the place reported is the
//! second carriage return itself.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MANGLED_CRLF: RuleMeta = RuleMeta {
    id: "MangledCRLF",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MANGLED_CRLF];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

/// `Character.isWhitespace`, for a byte of the source.
#[inline]
fn is_space(b: u8) -> bool {
    matches!(b, 9..=13 | 28..=32)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let src = f.src;
        // The second of two carriage returns in a row.
        let Some(i) = src.windows(2).position(|w| w == b"\r\r").map(|p| p + 1) else { return };
        // lint reads the two characters before it, and fails on a file that starts with them.
        if i < 2 {
            return;
        }
        let Some(root) = f.root() else { return };
        // Back to the start of the most recent line that is not blank.
        let mut blank = src[i - 2..i].iter().all(|&b| is_space(b));
        let mut begin = i;
        for index in (0..=i - 2).rev() {
            let d = src[index];
            if d == b'\n' {
                begin = index + 1;
                if !blank {
                    break;
                }
            } else if !is_space(d) {
                blank = false;
            }
        }
        out.report(&MANGLED_CRLF, root, begin as u32, "Incorrect line ending: found carriage return (`\\r`) without corresponding newline (`\\n`)");
    }
}
