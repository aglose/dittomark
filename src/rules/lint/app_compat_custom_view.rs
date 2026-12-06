//! lint's `AppCompatCustomViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatCustomViewDetector.kt`.
//! Issues:
//! - AppCompatCustomView: Appcompat Custom Widgets (kotlin-semantic)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static APP_COMPAT_CUSTOM_VIEW: RuleMeta = RuleMeta {
    id: "AppCompatCustomView",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_COMPAT_CUSTOM_VIEW];

pub static UNPORTED: &[(&str, &str)] = &[];

const BUILTIN_WIDGETS: &[&str] = &[
    "android.widget.AutoCompleteTextView",
    "android.widget.Button",
    "android.widget.CheckBox",
    "android.widget.CheckedTextView",
    "android.widget.EditText",
    "android.widget.ImageButton",
    "android.widget.ImageView",
    "android.widget.MultiAutoCompleteTextView",
    "android.widget.RadioButton",
    "android.widget.RatingBar",
    "android.widget.SeekBar",
    "android.widget.Spinner",
    "android.widget.TextView",
];

#[derive(Default)]
pub struct Check;

fn find_delegate(cx: &Typed, widget_name: &str, has_support: bool, has_androidx: bool) -> Option<String> {
    let support_fq = format!("android.support.v7.widget.AppCompat{widget_name}");
    if has_support && cx.sem.w.cp.class(&support_fq).is_some() {
        return Some(support_fq);
    }
    let androidx_fq = format!("androidx.appcompat.widget.AppCompat{widget_name}");
    if has_androidx && cx.sem.w.cp.class(&androidx_fq).is_some() {
        return Some(androidx_fq);
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::SuperTypeCallEntry, K::SuperTypeEntry]
    }

    fn sem_node(&self, cx: &mut Typed, entry: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        // Only classes (not interfaces/anonymous objects) — wait: anonymous object extending TextView
        // also counts as a custom view in lint, so check SuperTypeList parent is Class/ObjectDeclaration/ObjectLiteral.
        let Some(tr) = tree.descendants(entry).find(|&n| tree.k(n) == K::TypeReference) else {
            return;
        };
        if let Some(model) = cx.model() {
            if let Some(m) = model.module_for_file(f.path) {
                if model.depends_on(&m.dir, "androidx.appcompat:appcompat") == Some(false)
                    && model.depends_on(&m.dir, "com.android.support:appcompat-v7") == Some(false)
                {
                    return;
                }
            }
        }
        let has_support = cx.sem.w.cp.class("android.support.v7.widget.AppCompatTextView").is_some();
        let has_androidx = cx.sem.w.cp.class("androidx.appcompat.widget.AppCompatTextView").is_some();
        if !has_support && !has_androidx {
            return;
        }
        let t = cx.sem.type_of_ref(tr);
        let Some(super_fq) = ty::fq_of(&t) else { return };
        let Some(widget_name) = super_fq.strip_prefix("android.widget.") else {
            return;
        };
        if widget_name.contains('.') {
            return;
        }
        let super_fq_owned = super_fq.to_string();
        let widget_owned = widget_name.to_string();
        let delegate = if let Some(found) = find_delegate(cx, &widget_owned, has_support, has_androidx) {
            found
        } else if BUILTIN_WIDGETS.contains(&super_fq_owned.as_str()) {
            if has_androidx {
                format!("androidx.appcompat.widget.AppCompat{widget_owned}")
            } else {
                format!("android.support.v7.widget.AppCompat{widget_owned}")
            }
        } else {
            return;
        };
        out.report(
            &APP_COMPAT_CUSTOM_VIEW,
            tr,
            f.span(tr).0,
            format!("This custom view should extend `{delegate}` instead"),
        );
    }
}
