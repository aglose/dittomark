//! `standard:enum-entry-name-case` (`EnumEntryNameCaseRule`): enum entry names as
//! `ktlint_enum_entry_name_casing` says (`upper_cases`, `camel_cases`, or by default
//! `upper_or_camel_cases`), reported at the start of the entry (its doc comment or annotations
//! included).

use super::naming_util::*;
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

struct Casing {
    re: Regex,
    msg: &'static str,
}

fn casings() -> &'static [Casing; 3] {
    static C: OnceLock<[Casing; 3]> = OnceLock::new();
    C.get_or_init(|| {
        [
            Casing {
                re: ktlint_regex("[A-Z][A-Z_\\d]*"),
                msg: "Enum entry name should be uppercase underscore-separated names like \"ENUM_ENTRY\"",
            },
            Casing { re: ktlint_regex("[A-Z]([A-Za-z\\d]*)"), msg: "Enum entry name should be upper camel-case like \"EnumEntry\"" },
            Casing {
                re: ktlint_regex("[A-Z]([A-Za-z\\d]*|[A-Z_\\d]*)"),
                msg: "Enum entry name should be uppercase underscore-separated names like \"ENUM_ENTRY\" or upper camel-case like \"EnumEntry\"",
            },
        ]
    })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:enum-entry-name-case")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((_, name)) = identifier(f, n) else { return };
        // `KtPsiUtil.unquoteIdentifier`.
        let name = if name.len() >= 2 && name.starts_with('`') && name.ends_with('`') { &name[1..name.len() - 1] } else { name };
        let casing = match super::props(out).get("ktlint_enum_entry_name_casing").map(|v| v.to_ascii_lowercase()).as_deref() {
            Some("upper_cases") => &casings()[0],
            Some("camel_cases") => &casings()[1],
            _ => &casings()[2],
        };
        if !casing.re.matches(name) {
            out.ktlint(psi_start(f, n), casing.msg);
        }
    }
}
