//! lint's `KeyboardNavigationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/KeyboardNavigationDetector.java`.
//! Issues:
//! - KeyboardInaccessibleWidget: Keyboard inaccessible widget (xml-local)
//!
//! Called for every attribute whose local name is `clickable`, whatever its namespace (lint
//! dispatches by local name and the detector does not test the namespace); `focusable` is read
//! from the android namespace.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static KEYBOARD_INACCESSIBLE_WIDGET: RuleMeta = RuleMeta {
    id: "KeyboardInaccessibleWidget",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&KEYBOARD_INACCESSIBLE_WIDGET];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

pub struct Check {
    min_sdk: u32,
}

impl Default for Check {
    fn default() -> Check {
        Check { min_sdk: 1 }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // Starting with O, clickable already implies focusable.
        if self.min_sdk < 26 {
            &[XmlKind::Layout]
        } else {
            &[]
        }
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["clickable"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        use super::hardcoded_values::value_is;
        if !value_is(f, a, b"true") || f.android(e, b"focusable").is_some_and(|focusable| value_is(f, focusable, b"true")) {
            return;
        }
        out.report_attr(&KEYBOARD_INACCESSIBLE_WIDGET, e, a, "'clickable' attribute found, please also add 'focusable'");
    }
}
