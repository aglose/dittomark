//! lint's `ObsoleteLayoutParamsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ObsoleteLayoutParamsDetector.java`.
//! Issues:
//! - ObsoleteLayoutParam: Obsolete layout params (xml-local)
//!
//! A layout parameter is checked against the tag around its element. On a root element, or under
//! a `<merge>`, what is around it is wherever the file is `<include>`d, which lint finds out after
//! the last file: those attributes and every include are noted as facts and decided in `finish`.
//!
//! Which layout a tag extends comes from lint's built-in table (`DefaultSdkInfo`), not from the
//! classpath, so it is the same here.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static OBSOLETE_LAYOUT_PARAM: RuleMeta = RuleMeta {
    id: "ObsoleteLayoutParam",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&OBSOLETE_LAYOUT_PARAM];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A layout parameter on a root element or on a child of `<merge>`: `a` its local name.
const PENDING: u16 = 1;
/// An `<include layout="@layout/a">`: `a` the layout's name, `b` the tag around the include.
const INCLUDE: u16 = 2;

/// The layout that defines a layout parameter (lint's `getLayoutForAttribute`). Parameters lint
/// takes to be valid everywhere, and those it does not know, are not listed.
#[inline]
fn layout_for(name: &[u8]) -> Option<&'static str> {
    Some(match name {
        b"layout_x" | b"layout_y" => "AbsoluteLayout",
        b"layout_weight" => "LinearLayout",
        b"layout_column" | b"layout_columnSpan" | b"layout_row" | b"layout_rowSpan" => "GridLayout",
        b"layout_span" => "TableRow",
        b"layout_alignLeft"
        | b"layout_alignStart"
        | b"layout_alignRight"
        | b"layout_alignEnd"
        | b"layout_alignTop"
        | b"layout_alignBottom"
        | b"layout_alignParentTop"
        | b"layout_alignParentBottom"
        | b"layout_alignParentLeft"
        | b"layout_alignParentStart"
        | b"layout_alignParentRight"
        | b"layout_alignParentEnd"
        | b"layout_alignWithParentIfMissing"
        | b"layout_alignBaseline"
        | b"layout_centerInParent"
        | b"layout_centerVertical"
        | b"layout_centerHorizontal"
        | b"layout_toRightOf"
        | b"layout_toEndOf"
        | b"layout_toLeftOf"
        | b"layout_toStartOf"
        | b"layout_below"
        | b"layout_above" => "RelativeLayout",
        _ => return None,
    })
}

/// The view a framework view extends, by simple name: lint's `DefaultSdkInfo.getParent`.
fn parent_view(view: &[u8]) -> Option<&'static [u8]> {
    // `getParentViewName` drops type parameters first (`AdapterView<?>`).
    let view = match view.iter().position(|&b| b == b'<') {
        Some(i) => &view[..i],
        None => view,
    };
    Some(match view {
        b"CompoundButton" => b"Button",
        b"AbsSpinner" | b"AbsListView" => b"AdapterView",
        b"AbsSeekBar" => b"ProgressBar",
        b"AdapterView" | b"AbsoluteLayout" | b"LinearLayout" | b"RelativeLayout" | b"FrameLayout" | b"SlidingDrawer" => b"ViewGroup",
        b"ViewGroup" | b"TextView" | b"ImageView" | b"ProgressBar" | b"ViewStub" | b"SurfaceView" | b"AnalogClock" => b"View",
        b"CheckedTextView" | b"EditText" | b"Button" | b"DigitalClock" | b"Chronometer" => b"TextView",
        b"RadioButton" | b"ToggleButton" | b"CheckBox" | b"Switch" => b"CompoundButton",
        b"Spinner" | b"Gallery" => b"AbsSpinner",
        b"ImageButton" => b"ImageView",
        b"SeekBar" | b"RatingBar" => b"AbsSeekBar",
        b"ListView" | b"GridView" => b"AbsListView",
        b"ViewSwitcher" | b"ViewFlipper" => b"ViewAnimator",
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
        _ => return None,
    })
}

/// Whether a parameter defined by `layout` may be set on a child of `parent_tag`.
fn valid_in(layout: &str, parent_tag: &[u8]) -> bool {
    // A custom view may extend anything.
    if parent_tag.contains(&b'.') || parent_tag == b"view" {
        return true;
    }
    let mut tag = parent_tag;
    loop {
        if tag == layout.as_bytes() {
            return true;
        }
        match parent_view(tag) {
            Some(up) => tag = up,
            None => return false,
        }
    }
}

/// `layout_column` belongs to TableRow as well as to GridLayout.
#[inline]
fn valid_param(name: &[u8], layout: &str, parent_tag: &[u8]) -> bool {
    valid_in(layout, parent_tag) || (name == b"layout_column" && valid_in("TableRow", parent_tag))
}

/// Where lint meets a file: the `res` directory (that of `main` before those of other source
/// sets), the folder in it, the file. lint takes the folders of a `res` directory in name order
/// (`layout` before `layout-land`), then the files of each; whole paths do not sort that way
/// (`-` sorts before `/`).
fn visit_key(path: &str) -> (bool, &str, &str, &str) {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
    (!res.ends_with("main/res"), res, folder, file)
}

/// Facts in the order lint met their places: module by module, file by file.
fn in_visit_order<'f>(p: &Project, facts: &'f [Fact]) -> Vec<&'f Fact> {
    let mut v: Vec<&Fact> = facts.iter().collect();
    v.sort_by_key(|x| (p.module(x.file), visit_key(p.path(x.file)), x.off));
    v
}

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
        &["include"]
    }

    // lint asks for every attribute and returns at once for all but these: the parameters
    // `getLayoutForAttribute` knows.
    fn attributes(&self) -> &'static [&'static str] {
        &[
            "layout_x",
            "layout_y",
            "layout_weight",
            "layout_column",
            "layout_columnSpan",
            "layout_row",
            "layout_rowSpan",
            "layout_span",
            "layout_alignLeft",
            "layout_alignStart",
            "layout_alignRight",
            "layout_alignEnd",
            "layout_alignTop",
            "layout_alignBottom",
            "layout_alignParentTop",
            "layout_alignParentBottom",
            "layout_alignParentLeft",
            "layout_alignParentStart",
            "layout_alignParentRight",
            "layout_alignParentEnd",
            "layout_alignWithParentIfMissing",
            "layout_alignBaseline",
            "layout_centerInParent",
            "layout_centerVertical",
            "layout_centerHorizontal",
            "layout_toRightOf",
            "layout_toEndOf",
            "layout_toLeftOf",
            "layout_toStartOf",
            "layout_below",
            "layout_above",
        ]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if !f.is_android(a) {
            return;
        }
        let name = f.local(a);
        let Some(layout) = layout_for(name) else { return };
        let parent_tag = match f.parent(e) {
            Some(p) => f.name(p),
            None => b"merge",
        };
        if parent_tag == b"merge" {
            // On a root element, or under a merge: it depends on where the file is included.
            out.fact(PENDING, e, a.name_start, name, b"", b"", 0);
            return;
        }
        if !valid_param(name, layout, parent_tag) {
            out.report_attr(
                &OBSOLETE_LAYOUT_PARAM,
                e,
                a,
                format!("Invalid layout param in a `{}`: `{}`", String::from_utf8_lossy(parent_tag), String::from_utf8_lossy(name)),
            );
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // The `layout` attribute, as written: no namespace. `@android:layout/…` is not ours.
        let Some(layout) = f.attr_str(e, b"layout").and_then(|v| v.strip_prefix(b"@layout/")) else { return };
        let Some(parent) = f.parent(e) else { return };
        let tag = f.name(parent);
        if !tag.contains(&b'.') && tag != b"merge" {
            out.fact(INCLUDE, e, f.elem(e).start, layout, tag, b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let includes = p.own(INCLUDE);
        if includes.is_empty() {
            return;
        }
        // lint's state is per project, which is a Gradle module; and it takes the pending
        // attributes and the includes in the order it met them.
        let includes = in_visit_order(p, includes);
        let pending = in_visit_order(p, p.own(PENDING));
        let mut module = u32::MAX;
        let mut stopped = false;
        for fact in pending {
            let m = p.module(fact.file);
            if m != module {
                module = m;
                stopped = false;
            }
            if stopped {
                continue;
            }
            // The file's name without `.xml` is the layout's name.
            let file = visit_key(p.path(fact.file)).3;
            let layout = file.strip_suffix(".xml").unwrap_or(file).as_bytes();
            let name = p.s(fact.a);
            let Some(defined_by) = layout_for(name) else { continue };
            let mut here = includes.iter().filter(|i| p.module(i.file) == m && p.s(i.a) == layout).peekable();
            // Nobody includes this file.
            if here.peek().is_none() {
                continue;
            }
            if here.clone().any(|i| valid_param(name, defined_by, p.s(i.b))) {
                continue;
            }
            // lint's quirk: when the attribute it is about to report is suppressed it does not
            // skip it, it returns, and so drops every pending attribute after it as well.
            let ignore = p.s(fact.ignore);
            if ignore.split(|&b| b == b',').any(|id| id == OBSOLETE_LAYOUT_PARAM.id.as_bytes() || id.eq_ignore_ascii_case(b"all")) {
                stopped = true;
                continue;
            }
            let mut message = format!("Invalid layout param '`{}`' (", String::from_utf8_lossy(name));
            for (k, include) in here.enumerate() {
                if k > 0 {
                    message.push_str(", ");
                }
                let (_, _, folder, file) = visit_key(p.path(include.file));
                message.push_str(&format!("included from within a `{}` in `{folder}/{file}`", p.str(include.b)));
            }
            message.push(')');
            out.report(&OBSOLETE_LAYOUT_PARAM, fact, message);
        }
    }
}
