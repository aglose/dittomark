//! lint's `TextViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TextViewDetector.java`.
//! Issues:
//! - TextViewEdits: TextView should probably be an EditText instead (xml-local)
//! - SelectableText: Dynamic text should probably be selectable (xml-local, off by default)
//!
//! Only attributes in the android namespace count, for both issues. The message names the
//! attribute as written (`android:inputType`).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TEXT_VIEW_EDITS: RuleMeta = RuleMeta {
    id: "TextViewEdits",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SELECTABLE_TEXT: RuleMeta = RuleMeta {
    id: "SelectableText",
    origin: Origin::Lint,
    set: "Usability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TEXT_VIEW_EDITS, &SELECTABLE_TEXT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["TextView", "Button", "ToggleButton", "CheckBox", "RadioButton", "CheckedTextView", "Switch"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        use super::hardcoded_values::value_is;
        let tag = f.name(e);
        let is_text_view = tag == b"TextView";
        // A TextView whose text is set from code (it has an id and no text) and that is neither
        // hidden nor clickable probably shows data.
        let (mut text, mut id, mut other) = (false, false, false);
        for a in f.attrs(e) {
            if !f.is_android(a) {
                continue;
            }
            let name = f.local(a);
            if is_text_view {
                match name {
                    b"text" => text = true,
                    b"id" => id = true,
                    b"textIsSelectable" | b"visibility" | b"onClick" => other = true,
                    _ => {}
                }
            }
            let is_edit_attribute = match name {
                b"autoText" | b"password" | b"phoneNumber" | b"privateImeOptions" | b"capitalize" | b"cursorVisible" | b"digits" | b"editorExtras"
                | b"imeOptions" | b"imeActionLabel" | b"imeActionId" | b"inputMethod" | b"numeric" => true,
                b"bufferType" => value_is(f, a, b"editable"),
                b"editable" => value_is(f, a, b"true"),
                b"inputType" => a.value_start != a.value_end && !value_is(f, a, b"none"),
                _ => false,
            };
            if is_edit_attribute {
                let attribute = String::from_utf8_lossy(f.attr_name(a));
                let message = if is_text_view {
                    format!("Attribute `{attribute}` should not be used with `<TextView>`: Change element type to `<EditText>` ?")
                } else {
                    format!("Attribute `{attribute}` should not be used with `<{}>`: intended for editable text widgets", String::from_utf8_lossy(tag))
                };
                out.report_attr(&TEXT_VIEW_EDITS, e, a, message);
            }
        }
        if is_text_view && id && !text && !other {
            out.report(&SELECTABLE_TEXT, e, f.elem(e).name_start, "Consider making the text value selectable by specifying `android:textIsSelectable=\"true\"`");
        }
    }
}
