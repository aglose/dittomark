//! lint's `ChildInNonViewGroupDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChildInNonViewGroupDetector.kt`.
//! Issues:
//! - ChildInNonViewGroup: Only view groups can have children (xml-local)
//!
//! Every child element (not a layout marker tag) of an element (not a marker either) whose tag is
//! a known view that does not extend `ViewGroup`, reported at the child's name. lint asks its
//! `SdkInfo`; the command line's (and Gradle's) is `DefaultSdkInfo`, a fixed table of framework
//! widgets keyed by simple name: the tag's part after the last `.` is looked up, so
//! `com.example.TextView` is a `TextView`, and an unknown view is taken to be a view group.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CHILD_IN_NON_VIEW_GROUP: RuleMeta = RuleMeta {
    id: "ChildInNonViewGroup",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CHILD_IN_NON_VIEW_GROUP];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

const AAPT_URI: &[u8] = b"http://schemas.android.com/aapt";

/// `isLayoutMarkerTag(element)`: by the DOM local name; `attr` only in the aapt namespace.
fn is_marker(f: &XmlFile, e: u32) -> bool {
    let tag = f.name(e);
    let (prefix, local) = match tag.iter().position(|&b| b == b':') {
        Some(i) => (&tag[..i], &tag[i + 1..]),
        None => (&tag[..0], tag),
    };
    match local {
        b"requestFocus" | b"tag" | b"layout" | b"variable" | b"data" | b"import" => true,
        b"attr" => f.ns_uri(e, prefix) == Some(AAPT_URI),
        _ => false,
    }
}

/// `DefaultSdkInfo.getParent`: the superclass of a framework widget, by simple name.
fn parent_of(name: &[u8]) -> Option<&'static [u8]> {
    Some(match name {
        b"CompoundButton" => b"Button",
        b"AbsSpinner" | b"AbsListView" => b"AdapterView",
        b"AbsSeekBar" => b"ProgressBar",
        b"AdapterView" => b"ViewGroup",
        b"ViewGroup" | b"TextView" | b"ImageView" | b"ProgressBar" | b"ViewStub" | b"SurfaceView" | b"AnalogClock" => b"View",
        b"CheckedTextView" | b"EditText" | b"Button" | b"DigitalClock" | b"Chronometer" => b"TextView",
        b"RadioButton" | b"ToggleButton" | b"CheckBox" | b"Switch" => b"CompoundButton",
        b"Spinner" | b"Gallery" => b"AbsSpinner",
        b"ImageButton" => b"ImageView",
        b"SeekBar" | b"RatingBar" => b"AbsSeekBar",
        b"AbsoluteLayout" | b"LinearLayout" | b"RelativeLayout" | b"FrameLayout" | b"SlidingDrawer" => b"ViewGroup",
        b"ListView" | b"GridView" => b"AbsListView",
        b"ViewSwitcher" => b"ViewAnimator",
        b"HorizontalScrollView" | b"ViewAnimator" | b"TabHost" | b"ScrollView" | b"MediaController" | b"DatePicker" | b"TimePicker" => b"FrameLayout",
        b"TableRow" | b"RadioGroup" | b"TabWidget" | b"TableLayout" | b"ZoomControls" | b"NumberPicker" => b"LinearLayout",
        b"ExpandableListView" => b"ListView",
        b"WebView" => b"AbsoluteLayout",
        b"AutoCompleteTextView" => b"EditText",
        b"MultiAutoCompleteTextView" => b"AutoCompleteTextView",
        b"DialerFilter" | b"TwoLineListItem" => b"RelativeLayout",
        b"ImageSwitcher" | b"TextSwitcher" => b"ViewSwitcher",
        b"VideoView" => b"SurfaceView",
        b"ZoomButton" => b"ImageButton",
        b"ViewFlipper" => b"ViewAnimator",
        _ => return None,
    })
}

/// `DefaultSdkInfo.isSubViewOf("ViewGroup", tag)`. The interface test there (`Checkable`) never
/// names `ViewGroup`.
fn is_view_group(tag: &[u8]) -> bool {
    // `getRawType`: type parameters stripped; then the simple name.
    let raw = tag.iter().position(|&b| b == b'<').map_or(tag, |i| &tag[..i]);
    let mut child: &[u8] = raw.iter().rposition(|&b| b == b'.').map_or(raw, |i| &raw[i + 1..]);
    while child != b"View" {
        if child == b"ViewGroup" {
            return true;
        }
        match parent_of(child) {
            Some(p) => child = p,
            // Unknown view: err on the side of caution.
            None => return true,
        }
    }
    false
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
        // lint visits every element and looks at its children: each child once, about its parent.
        for e in f.elems() {
            if !f.elem(e).has_child_elems || is_view_group(f.name(e)) || is_marker(f, e) {
                continue;
            }
            for child in f.children(e) {
                if is_marker(f, child) {
                    continue;
                }
                out.report(
                    &CHILD_IN_NON_VIEW_GROUP,
                    child,
                    f.elem(child).name_start,
                    format!("A {} should have no children declared in XML", f.name_str(e)),
                );
            }
        }
    }
}
