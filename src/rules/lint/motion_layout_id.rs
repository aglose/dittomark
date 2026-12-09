//! lint's `MotionLayoutIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionLayoutIdDetector.kt`.
//! Issues:
//! - MotionLayoutMissingId: Views inside MotionLayout require an android:id (xml-local)
//!
//! Each child element of a `MotionLayout` (either package's) that is a view and has no attribute
//! `id` in the android namespace, reported at its name. The message names the prefix the
//! document's root binds to the android namespace (the first such declaration in attribute-name
//! order, as the DOM's `lookupPrefix` finds it), else `android`.
//!
//! "Is a view" is lint's `isView`: `View`, or a simple name in lint's own table of framework views
//! (`DefaultSdkInfo.getParent`); other simple names are not views; a qualified name is a view if
//! the class resolves and extends `android.view.View`. greenlight knows the framework's classes
//! (`android.view.View` and its public subclasses in API 35, the platform lint's command line
//! compiles against here).
//!
//! Known gap: a qualified name of a project or library class (`androidx.…`, `com.example.MyView`)
//! needs the classpath: greenlight reports nothing for it.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MOTION_LAYOUT_MISSING_ID: RuleMeta = RuleMeta {
    id: "MotionLayoutMissingId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_LAYOUT_MISSING_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // A `LayoutDetector`.
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["android.support.constraint.motion.MotionLayout", "androidx.constraintlayout.motion.widget.MotionLayout"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        for child in f.children(e) {
            if !is_view(f.name(child)) || f.attr_uri(child, ANDROID_URI, b"id").is_some() {
                continue;
            }
            let prefix = android_prefix(f);
            out.report(
                &MOTION_LAYOUT_MISSING_ID,
                child,
                f.elem(child).name_start,
                format!("Views inside `MotionLayout` require an `{}:id` attribute", String::from_utf8_lossy(prefix)),
            );
        }
    }
}

/// `document.lookupPrefix(ANDROID_URI) ?: "android"`: the root's declarations only, met in the
/// DOM's attribute order (by qualified name).
fn android_prefix<'a>(f: &XmlFile<'a>) -> &'a [u8] {
    let Some(root) = f.root() else { return b"android" };
    f.attrs_lint_order(root)
        .find_map(|a| {
            let name = f.attr_name(a);
            name.strip_prefix(b"xmlns:").filter(|_| f.attr_value(a) == ANDROID_URI)
        })
        .unwrap_or(b"android")
}

/// lint's `isView(tagName)`.
fn is_view(tag: &[u8]) -> bool {
    if tag == b"View" || framework_parent(tag) {
        return true;
    }
    match tag.iter().position(|&b| b == b'.') {
        // A simple name not in the table, or a name starting with a dot.
        None | Some(0) => false,
        Some(_) => FRAMEWORK_VIEWS.binary_search(&tag).is_ok(),
    }
}

/// `DefaultSdkInfo.getParentViewName(tag) != null`: the views lint's table knows a parent for
/// (a tag has no type parameters to strip).
fn framework_parent(tag: &[u8]) -> bool {
    matches!(
        tag,
        b"CompoundButton"
            | b"AbsSpinner"
            | b"AbsListView"
            | b"AbsSeekBar"
            | b"AdapterView"
            | b"ViewGroup"
            | b"TextView"
            | b"CheckedTextView"
            | b"RadioButton"
            | b"Spinner"
            | b"ImageButton"
            | b"ImageView"
            | b"EditText"
            | b"ProgressBar"
            | b"ToggleButton"
            | b"ViewStub"
            | b"Button"
            | b"SeekBar"
            | b"CheckBox"
            | b"Switch"
            | b"Gallery"
            | b"SurfaceView"
            | b"AbsoluteLayout"
            | b"LinearLayout"
            | b"RelativeLayout"
            | b"ListView"
            | b"ViewSwitcher"
            | b"FrameLayout"
            | b"HorizontalScrollView"
            | b"ViewAnimator"
            | b"TabHost"
            | b"TableRow"
            | b"RadioGroup"
            | b"TabWidget"
            | b"ExpandableListView"
            | b"TableLayout"
            | b"ScrollView"
            | b"GridView"
            | b"WebView"
            | b"AutoCompleteTextView"
            | b"MultiAutoCompleteTextView"
            | b"MediaController"
            | b"SlidingDrawer"
            | b"DialerFilter"
            | b"DigitalClock"
            | b"Chronometer"
            | b"ImageSwitcher"
            | b"TextSwitcher"
            | b"AnalogClock"
            | b"TwoLineListItem"
            | b"ZoomControls"
            | b"DatePicker"
            | b"TimePicker"
            | b"VideoView"
            | b"ZoomButton"
            | b"RatingBar"
            | b"ViewFlipper"
            | b"NumberPicker"
    )
}

/// `android.view.View` and its public subclasses in the API 35 platform (`android.jar`), sorted.
static FRAMEWORK_VIEWS: &[&[u8]] = &[
    b"android.app.FragmentBreadCrumbs",
    b"android.app.MediaRouteButton",
    b"android.appwidget.AppWidgetHostView",
    b"android.gesture.GestureOverlayView",
    b"android.inputmethodservice.ExtractEditText",
    b"android.inputmethodservice.KeyboardView",
    b"android.media.tv.TvView",
    b"android.media.tv.interactive.TvInteractiveAppView",
    b"android.opengl.GLSurfaceView",
    b"android.view.SurfaceView",
    b"android.view.TextureView",
    b"android.view.View",
    b"android.view.ViewGroup",
    b"android.view.ViewStub",
    b"android.webkit.WebView",
    b"android.widget.AbsListView",
    b"android.widget.AbsSeekBar",
    b"android.widget.AbsSpinner",
    b"android.widget.AbsoluteLayout",
    b"android.widget.ActionMenuView",
    b"android.widget.AdapterView",
    b"android.widget.AdapterViewAnimator",
    b"android.widget.AdapterViewFlipper",
    b"android.widget.AnalogClock",
    b"android.widget.AutoCompleteTextView",
    b"android.widget.Button",
    b"android.widget.CalendarView",
    b"android.widget.CheckBox",
    b"android.widget.CheckedTextView",
    b"android.widget.Chronometer",
    b"android.widget.CompoundButton",
    b"android.widget.DatePicker",
    b"android.widget.DialerFilter",
    b"android.widget.DigitalClock",
    b"android.widget.EditText",
    b"android.widget.ExpandableListView",
    b"android.widget.FrameLayout",
    b"android.widget.Gallery",
    b"android.widget.GridLayout",
    b"android.widget.GridView",
    b"android.widget.HorizontalScrollView",
    b"android.widget.ImageButton",
    b"android.widget.ImageSwitcher",
    b"android.widget.ImageView",
    b"android.widget.LinearLayout",
    b"android.widget.ListView",
    b"android.widget.MediaController",
    b"android.widget.MultiAutoCompleteTextView",
    b"android.widget.NumberPicker",
    b"android.widget.ProgressBar",
    b"android.widget.QuickContactBadge",
    b"android.widget.RadioButton",
    b"android.widget.RadioGroup",
    b"android.widget.RatingBar",
    b"android.widget.RelativeLayout",
    b"android.widget.ScrollView",
    b"android.widget.SearchView",
    b"android.widget.SeekBar",
    b"android.widget.SlidingDrawer",
    b"android.widget.Space",
    b"android.widget.Spinner",
    b"android.widget.StackView",
    b"android.widget.Switch",
    b"android.widget.TabHost",
    b"android.widget.TabWidget",
    b"android.widget.TableLayout",
    b"android.widget.TableRow",
    b"android.widget.TextClock",
    b"android.widget.TextSwitcher",
    b"android.widget.TextView",
    b"android.widget.TimePicker",
    b"android.widget.ToggleButton",
    b"android.widget.Toolbar",
    b"android.widget.TwoLineListItem",
    b"android.widget.VideoView",
    b"android.widget.ViewAnimator",
    b"android.widget.ViewFlipper",
    b"android.widget.ViewSwitcher",
    b"android.widget.ZoomButton",
    b"android.widget.ZoomControls",
    b"android.widget.inline.InlineContentView",
    b"android.window.SplashScreenView",
];
