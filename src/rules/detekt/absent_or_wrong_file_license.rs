//! detekt `AbsentOrWrongFileLicense` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/AbsentOrWrongFileLicense.kt
//! Default options: {"licenseTemplateIsRegex": false, "licenseTemplate": ""}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AbsentOrWrongFileLicense",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    license_template: String,
    /// The template as a regular expression, when `licenseTemplateIsRegex` is set.
    regex: Option<Regex>,
    /// The template is a pattern greenlight's matcher cannot compile: the rule then reports
    /// nothing rather than guess.
    unsupported: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { license_template: String::new(), regex: None, unsupported: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// `matchesLicense(file.text)`. detekt reads a file with its line separators converted to
    /// `\n`, so the template is compared with the text as if it had only those.
    fn matches(&self, src: &[u8]) -> bool {
        match &self.regex {
            None => {
                // `text.startsWith(licenseTemplate)`.
                let mut i = 0;
                for &want in self.license_template.as_bytes() {
                    let Some(&got) = src.get(i) else { return false };
                    let got = if got == b'\r' {
                        if src.get(i + 1) == Some(&b'\n') {
                            i += 1;
                        }
                        b'\n'
                    } else {
                        got
                    };
                    if got != want {
                        return false;
                    }
                    i += 1;
                }
                true
            }
            Some(regex) => {
                // `regex.find(text)?.range?.start == 0`: the first match is at the very start.
                let text = String::from_utf8_lossy(src);
                if text.contains('\r') {
                    let text = text.replace("\r\n", "\n").replace('\r', "\n");
                    regex.find(&text).map(|m| m.0) == Some(0)
                } else {
                    regex.find(&text).map(|m| m.0) == Some(0)
                }
            }
        }
    }
}

/// Where the compiler's empty package directive goes in a file without package, imports or file
/// annotations: at the start, or, after a shebang (`#!` to the end of the first line), at the first
/// thing after it that is not white space.
fn after_shebang(src: &[u8]) -> u32 {
    if !src.starts_with(b"#!") {
        return 0;
    }
    let line = src.iter().position(|&b| b == b'\n').unwrap_or(src.len());
    (line + src[line..].iter().take_while(|&&b| matches!(b, b' ' | b'\t' | b'\n' | 0x0c)).count()) as u32
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.license_template = cfg.str("licenseTemplate", "");
        self.regex = None;
        self.unsupported = false;
        if cfg.bool("licenseTemplateIsRegex", false) {
            // `licenseTemplate.toRegex(RegexOption.MULTILINE)`.
            match Regex::new(&format!("(?m){}", self.license_template)) {
                Ok(r) => self.regex = Some(r),
                Err(_) => self.unsupported = true,
            }
        }
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        // The default template is empty, and everything starts with nothing.
        if self.unsupported || self.license_template.is_empty() {
            return;
        }
        // The text detekt sees has no byte-order mark.
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        if self.matches(&f.src[bom..]) {
            return;
        }
        // `Entity.atPackageOrFirstDecl(file)`: the package directive. The compiler's tree has
        // one even when the file does not: an empty element right after the file annotations,
        // or at the very start of the file (before its comments) if there are none.
        let tree = f.tree;
        // After a shebang line it is placed past the line break and white space that follow the
        // shebang (but before any comment).
        let at = match tree.child(0, K::PackageDirective) {
            Some(p) => f.span(p).0,
            None => tree.child(0, K::FileAnnotationList).map_or_else(|| after_shebang(&f.src[bom..]) + bom as u32, |a| f.span(a).1),
        };
        // (The engine does not count a byte-order mark as a column, as detekt does not.)
        let name = f.path.rsplit(['/', '\\']).next().unwrap_or(f.path);
        out.at(0, at, format!("Expected license not found or incorrect in the file: {name}."));
    }
}
