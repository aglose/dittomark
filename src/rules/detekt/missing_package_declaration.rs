//! detekt `MissingPackageDeclaration` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/MissingPackageDeclaration.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MissingPackageDeclaration",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/*.kts"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        // `file.packageDirective?.text.isNullOrBlank()`: no `package` written. Reported at the
        // file: its first character, whatever that is.
        let written = f.tree.child(0, K::PackageDirective).map_or(false, |p| !f.text(p).iter().all(|c| c.is_ascii_whitespace()));
        if !written {
            out.at(0, 0, "The file does not contain a package declaration.");
        }
    }
}
