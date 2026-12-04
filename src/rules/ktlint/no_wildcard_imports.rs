//! `standard:no-wildcard-imports` (`NoWildcardImportsRule`): `import a.b.*`, unless
//! `ij_kotlin_packages_to_use_import_on_demand` allows it (by default nothing in `ktlint_official`,
//! `java.util.*` and `kotlinx.android.synthetic.**` in the other code styles).

use super::imports::{import_path, parse_allowed_wildcard_imports};
use super::CodeStyle;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-wildcard-imports")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(path) = import_path(f, n) else { return };
        if !path.all_under {
            return;
        }
        let ec = super::props(out);
        let allowed = match ec.get("ij_kotlin_packages_to_use_import_on_demand") {
            Some(v) => parse_allowed_wildcard_imports(v),
            None if ec.code_style() == CodeStyle::KtlintOfficial => Vec::new(),
            None => parse_allowed_wildcard_imports("java.util.*,kotlinx.android.synthetic.**"),
        };
        if allowed.iter().all(|p| !p.matches(&path)) {
            out.ktlint(f.span(n).0, "Wildcard import");
        }
    }
}
