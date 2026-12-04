//! detekt `EnumNaming` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/EnumNaming.kt
//! Default options: {"aliases": ["EnumEntryName"], "enumEntryPattern": "[A-Z][_a-zA-Z0-9]*"}

use super::class_naming::NamePattern;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EnumNaming",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    // detekt reads a rule's aliases from its configuration; this is the default configuration's.
    aliases: &["EnumEntryName"],
};

pub struct Rule {
    enum_entry_pattern: NamePattern,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { enum_entry_pattern: NamePattern::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.enum_entry_pattern = NamePattern::new(cfg.str("enumEntryPattern", "[A-Z][_a-zA-Z0-9]*"));
    }

    fn kinds(&self) -> &'static [K] {
        if self.enum_entry_pattern.supported() {
            &[K::EnumEntry]
        } else {
            &[]
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `enumEntry.name?.matches(pattern) != true`: an entry without a name would be reported.
        if f.name(n).map_or(false, |name| self.enum_entry_pattern.matches(name)) {
            return;
        }
        // Quirk: the rule overrides `visitEnumEntry` without calling super, so the visitor does
        // not descend into an entry's body, and an enum declared in there is not checked.
        if f.tree.ancestor(n, &[K::EnumEntry]).is_some() {
            return;
        }
        out.name(f, n, format!("Enum entry names should match the pattern: {}", self.enum_entry_pattern.text()));
    }
}
