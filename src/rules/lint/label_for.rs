//! lint's `LabelForDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LabelForDetector.kt`.
//! Issues:
//! - LabelFor: Missing accessibility label (xml-local)
//!
//! Three things under one id:
//! - an `android:hint` that is empty, on an editable text field;
//! - a `TextView` with a `labelFor` (in any namespace: lint dispatches attributes by local name)
//!   and neither text nor content description;
//! - an editable text field that has neither a hint nor a label pointing at it, or has both.
//!
//! The last is decided when the whole file has been seen (lint's `afterCheckFile`), from the
//! fields in document order and the set of every `labelFor` value in the file. lint's loop over
//! the fields ends with `return` where `continue` was meant: at the first field that is properly
//! labelled (exactly one of hint and label, and for a label alone, minSdk >= 17) it stops looking
//! at the fields after it. So a file's unlabelled fields are reported only up to its first
//! well-labelled one. greenlight does the same.
//!
//! Which message, and whether any, depends on minSdk (`labelFor` does nothing before 17).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static LABEL_FOR: RuleMeta = RuleMeta {
    id: "LabelFor",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LABEL_FOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const HINT: &str = "Missing accessibility label: where minSdk < 17, you should provide an `android:hint`";
const LABEL_FOR_OR_HINT: &str = "Missing accessibility label: provide either a view with an `android:labelFor` that references this view or provide an `android:hint`";
const NOT_BOTH: &str =
    "Missing accessibility label: provide either a view with an `android:labelFor` that references this view or provide an `android:hint`, but not both";

pub struct Check {
    min_sdk: u32,
}

impl Default for Check {
    fn default() -> Check {
        Check { min_sdk: 1 }
    }
}

/// Where lint's `getElementLocation(element)` points, which is also what `Context.getLocation`
/// gives for an element when the context is not typed as an `XmlContext` (as in
/// `afterCheckFile`): the element if all of it, end tag included, is on one line; else its name.
fn element_location(f: &XmlFile, e: u32) -> u32 {
    let el = f.elem(e);
    if f.line_of(el.start) == f.line_of(el.close_end.saturating_sub(1)) {
        el.start
    } else {
        el.name_start
    }
}

#[inline]
fn is_text_field(name: &[u8]) -> bool {
    matches!(name, b"EditText" | b"AutoCompleteTextView" | b"MultiAutoCompleteTextView")
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.min_sdk = cfg.min_sdk;
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["labelFor"]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["EditText", "AutoCompleteTextView", "MultiAutoCompleteTextView"]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn attribute(&self, f: &XmlFile, e: u32, _a: &Attr, out: &mut Sink) {
        // Unlikely this is anything other than a TextView. If it is, bail.
        if f.name(e) != b"TextView" {
            return;
        }
        let empty = |name: &[u8]| f.android(e, name).is_none_or(|x| x.value_start == x.value_end);
        if empty(b"text") && empty(b"contentDescription") {
            // `getElementLocation(element, attribute = android:labelFor)`: that attribute if the
            // element has it (the one visited may be in another namespace), else the element.
            let at = match f.android(e, b"labelFor") {
                Some(label_for) => label_for.name_start,
                None => element_location(f, e),
            };
            out.report(
                &LABEL_FOR,
                e,
                at,
                "Missing accessibility label: when using `android:labelFor`, you must also define an `android:text` or an `android:contentDescription`",
            );
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if let Some(hint) = f.android(e, b"hint") {
            if hint.value_start == hint.value_end {
                out.report_attr(&LABEL_FOR, e, hint, "Empty `android:hint` attribute");
            }
        }
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        use super::hardcoded_values::attr_text;
        for e in f.elems() {
            if !is_text_field(f.name(e)) {
                continue;
            }
            let id = attr_text(f.android_str(e, b"id").unwrap_or(b""));
            let id: &[u8] = &id;
            let hint = f.android(e, b"hint").is_some();
            // Whether any `labelFor` in the file (in any namespace, on any element) names this
            // field. A label may say `@id/x` where the field says `@+id/x`, and the other way
            // round.
            let other_form = match (id.strip_prefix(b"@+id/"), id.strip_prefix(b"@id/")) {
                (Some(name), _) => Some((&b"@id/"[..], name)),
                (_, Some(name)) => Some((&b"@+id/"[..], name)),
                _ => None,
            };
            let labelled = f.elems().any(|el| {
                f.attrs(el).iter().any(|a| {
                    if f.local(a) != b"labelFor" {
                        return false;
                    }
                    let label = attr_text(f.attr_value(a));
                    let label: &[u8] = &label;
                    label == id || other_form.is_some_and(|(prefix, name)| label.strip_prefix(prefix) == Some(name))
                })
            });
            if hint != labelled && (!labelled || self.min_sdk >= 17) {
                // lint's quirk: a well-labelled field ends the check of the whole file.
                return;
            }
            let message = if hint && labelled {
                // labelFor is a no-op below 17, where the hint alone is right.
                if self.min_sdk < 17 {
                    continue;
                }
                NOT_BOTH
            } else if !hint && !labelled {
                if self.min_sdk < 17 {
                    HINT
                } else {
                    LABEL_FOR_OR_HINT
                }
            } else {
                // A label alone, below 17.
                HINT
            };
            out.report(&LABEL_FOR, e, element_location(f, e), message);
        }
    }
}
