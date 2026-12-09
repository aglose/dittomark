//! lint's `CustomViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CustomViewDetector.kt`.
//! Issues:
//! - CustomViewStyleable: Mismatched Styleable/Custom View Name (kotlin-syntactic)
//!
//! lint visits calls of `obtainStyledAttributes` that resolve to a member of
//! `android.content.Context` (or a subclass), taking the argument for parameter 0 when the call has
//! one argument and 1 otherwise, and calls of `androidx.core.content.withStyledAttributes` (the
//! Kotlin extension, a static method `ContextKt.withStyledAttributes(Context, …)`), taking the
//! argument for parameter 2, which is the second argument written (the receiver is parameter 0).
//! When that argument is an `R.styleable.X` reference, it looks at the nearest enclosing class:
//! a subclass of `android.view.View` whose name is not `X`, or a subclass of
//! `android.view.ViewGroup.LayoutParams` nested in a class `Outer` with `X` not `Outer_Layout`, is
//! reported at the argument.
//!
//! What greenlight decides from source:
//! - `obtainStyledAttributes`' receiver is a `Context` when it is a name that resolves in the file
//!   to a parameter or property declared `Context` (by the imports), or, inside a `View` subclass,
//!   `context` / `getContext()` that resolve to no declaration of the file (so `View.getContext()`).
//!   Other receivers (`context.theme` is a `Resources.Theme`, whose method lint does not visit) and
//!   implicit receivers are not reported.
//! - `withStyledAttributes` by the file's imports; its receiver is then a `Context`.
//! - the class's superclass: one of the framework's `View` (or `LayoutParams`) subclasses (the
//!   public subclasses in android-35's `android.jar`, listed below), named by the imports or in
//!   full, or a class of the same file that extends one. A superclass from a library (AppCompat,
//!   Material, ConstraintLayout) or another file leaves it open, and nothing is reported.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CUSTOM_VIEW_STYLEABLE: RuleMeta = RuleMeta {
    id: "CustomViewStyleable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_VIEW_STYLEABLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CONTEXT: &str = "android.content.Context";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let name = callee_name(f, n);
        let obtain = match name {
            Some(b"obtainStyledAttributes") => true,
            Some(b"withStyledAttributes") => false,
            _ => return,
        };
        let Some(q) = f.tree.parent_of(n) else { return };
        if !matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) || f.tree.last_child(q) != Some(n) {
            return;
        }
        let recv = f.tree.first_child(q).unwrap();
        let args: Vec<u32> = value_args(f, n).collect();
        if args.iter().any(|&a| is_named_arg(f, a)) {
            return;
        }
        let index = if obtain {
            if !is_context(f, recv) {
                return;
            }
            if args.len() == 1 {
                0
            } else {
                1
            }
        } else {
            if !refers_to(f, b"withStyledAttributes", "androidx.core.content.withStyledAttributes") {
                return;
            }
            1
        };
        let Some(&arg) = args.get(index) else { return };
        let Some(e) = arg_expression(f, arg) else { return };
        let Some(styleable) = styleable_name(f, e) else { return };

        let Some(cls) = f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration]) else { return };
        if f.tree.parent_of(cls).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
            return;
        }
        let class_name = f.name(cls).unwrap_or(b"Companion");
        match extends(f, cls, 0) {
            Some(Super::View) => {
                if styleable != class_name {
                    let msg = format!(
                        "By convention, the custom view (`{}`) and the declare-styleable (`{}`) should have the same name (various editor features rely on this convention)",
                        String::from_utf8_lossy(class_name),
                        String::from_utf8_lossy(styleable)
                    );
                    out.report(&CUSTOM_VIEW_STYLEABLE, n, f.span(e).0, msg);
                }
            }
            Some(Super::LayoutParams) => {
                let Some(outer) = f.tree.parent_of(cls).and_then(|p| f.tree.ancestor(p, &[K::Class, K::ObjectDeclaration])) else { return };
                if f.tree.parent_of(outer).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
                    return;
                }
                let outer_name = String::from_utf8_lossy(f.name(outer).unwrap_or(b"Companion")).into_owned();
                let expected = format!("{outer_name}_Layout");
                if styleable != expected.as_bytes() {
                    let msg = format!(
                        "By convention, the declare-styleable (`{}`) for a layout parameter class (`{}`) is expected to be the surrounding class (`{}`) plus \"`_Layout`\", e.g. `{}`. (Various editor features rely on this convention.)",
                        String::from_utf8_lossy(styleable),
                        String::from_utf8_lossy(class_name),
                        outer_name,
                        expected
                    );
                    out.report(&CUSTOM_VIEW_STYLEABLE, n, f.span(e).0, msg);
                }
            }
            _ => {}
        }
    }
}

/// `…R.styleable.X`: the name `X`.
fn styleable_name<'a>(f: &KtFile<'a>, e: u32) -> Option<&'a [u8]> {
    let e = deparenthesize(f, e);
    if f.tree.k(e) != K::DotQualified {
        return None;
    }
    let (recv, sel) = qualified_parts(f, e)?;
    if f.tree.k(sel) != K::NameRef {
        return None;
    }
    // recv: `R.styleable` or `a.b.R.styleable`
    let (r, styleable) = match f.tree.k(recv) {
        K::DotQualified => qualified_parts(f, recv)?,
        _ => return None,
    };
    if f.tree.k(styleable) != K::NameRef || f.text(styleable) != b"styleable" {
        return None;
    }
    let r_name = match f.tree.k(r) {
        K::NameRef => r,
        K::DotQualified => {
            let (_, last) = qualified_parts(f, r)?;
            last
        }
        _ => return None,
    };
    if f.tree.k(r_name) != K::NameRef || f.text(r_name) != b"R" {
        return None;
    }
    Some(f.text(sel))
}

#[derive(Clone, Copy, PartialEq)]
enum Super {
    View,
    LayoutParams,
    Neither,
}

/// What a class extends, if the source settles it.
fn extends(f: &KtFile, class: u32, depth: u32) -> Option<Super> {
    if depth > 16 || f.tree.k(class) != K::Class {
        return if f.tree.k(class) == K::ObjectDeclaration && f.tree.child(class, K::SuperTypeList).is_none() { Some(Super::Neither) } else { None };
    }
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return Some(Super::Neither) };
    let has_primary = f.tree.child(class, K::PrimaryConstructor).is_some();
    let has_secondary = members(f, class).any(|m| f.tree.k(m) == K::SecondaryConstructor);
    let mut open = false;
    for e in f.tree.children(list) {
        let may_be_class = match f.tree.k(e) {
            K::SuperTypeCallEntry => true,
            K::SuperTypeEntry => !has_primary && has_secondary,
            _ => false,
        };
        if !may_be_class {
            continue;
        }
        let Some(user) = f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { continue };
        let segments = segments(f, user);
        if segments.is_empty() {
            open = true;
            continue;
        }
        // A framework class, by an explicit import of its first segment, a star import, or in full.
        let mut candidates: Vec<Vec<u8>> = Vec::new();
        let first = segments[0];
        let rest = join(&segments[1..]);
        if let Some(path) = imported(f, first) {
            candidates.push(if rest.is_empty() { path.to_vec() } else { [path, b".", &rest].concat() });
        } else {
            let written = join(&segments);
            for i in imports(f).filter(|i| i.star) {
                candidates.push([i.path, b".", &written].concat());
            }
            candidates.push(written);
        }
        for c in &candidates {
            let s = std::str::from_utf8(c).unwrap_or("");
            if VIEWS.contains(&s) {
                return Some(Super::View);
            }
            if LAYOUT_PARAMS.contains(&s) {
                return Some(Super::LayoutParams);
            }
        }
        // A class of this file.
        if segments.len() == 1 && imported(f, first).is_none() {
            if let Some(c) = f.tree.children(0).find(|&d| f.tree.k(d) == K::Class && f.name(d) == Some(first)) {
                match extends(f, c, depth + 1) {
                    Some(Super::Neither) => continue,
                    other => return other,
                }
            }
        }
        open = true;
    }
    if open {
        None
    } else {
        Some(Super::Neither)
    }
}

fn segments<'a>(f: &KtFile<'a>, user: u32) -> Vec<&'a [u8]> {
    let mut v = Vec::new();
    let mut t = Some(user);
    while let Some(u) = t {
        if f.tree.child(u, K::TypeArgumentList).is_some() {
            return Vec::new();
        }
        match f.tree.child(u, K::NameRef) {
            Some(n) => v.push(f.text(n)),
            None => return Vec::new(),
        }
        t = f.tree.child(u, K::UserType);
    }
    v.reverse();
    v
}

fn join(parts: &[&[u8]]) -> Vec<u8> {
    parts.join(&b'.')
}

/// Whether `obtainStyledAttributes`' receiver is certainly a `Context`.
fn is_context(f: &KtFile, recv: u32) -> bool {
    match f.tree.k(recv) {
        K::NameRef => match resolve(f, recv) {
            Resolved::Decl(d) => typed_context(f, d),
            Resolved::Nothing => f.text(recv) == b"context" && in_view(f, recv),
            Resolved::Unknown => false,
        },
        K::Call => {
            callee_name(f, recv) == Some(b"getContext")
                && value_args(f, recv).next().is_none()
                && f.tree.child(recv, K::LambdaArgument).is_none()
                && !declares_fun(f, b"getContext")
                && in_view(f, recv)
        }
        _ => false,
    }
}

/// Whether the file declares a function of this name anywhere (which could be what a call means).
fn declares_fun(f: &KtFile, name: &[u8]) -> bool {
    (0..f.tree.len()).any(|n| f.tree.k(n) == K::Fun && f.name(n) == Some(name))
}

/// Inside a `View` subclass, directly (not in a nested class, object or lambda).
fn in_view(f: &KtFile, n: u32) -> bool {
    let Some(c) = f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration, K::FunctionLiteral]) else { return false };
    f.tree.k(c) == K::Class && extends(f, c, 0) == Some(Super::View)
}

fn typed_context(f: &KtFile, d: u32) -> bool {
    let Some(mut t) = f.tree.child(d, K::TypeReference) else { return false };
    if let Some(nn) = f.tree.child(t, K::NullableType) {
        t = nn;
    }
    let Some(user) = f.tree.child(t, K::UserType) else { return false };
    let segs = segments(f, user);
    match segs.as_slice() {
        [one] => refers_to(f, one, CONTEXT),
        _ => join(&segs) == CONTEXT.as_bytes(),
    }
}

enum Resolved {
    /// A parameter or property of the file.
    Decl(u32),
    /// No declaration of the file: a member inherited from a superclass, or something imported.
    Nothing,
    /// The file cannot say.
    Unknown,
}

/// The declaration a simple name resolves to, as far as the file says.
fn resolve(f: &KtFile, e: u32) -> Resolved {
    let name = f.text(e);
    let mut child = e;
    let mut p = f.tree.parent_of(e);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(a) {
                    if s == child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(Resolved::Decl(s)),
                        K::DestructuringDeclaration => {
                            if f.tree.children(s).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                                found = Some(Resolved::Unknown);
                            }
                        }
                        K::Fun | K::Class | K::ObjectDeclaration if f.name(s) == Some(name) => found = Some(Resolved::Unknown),
                        _ => {}
                    }
                }
                if let Some(r) = found {
                    return r;
                }
            }
            K::Fun | K::SecondaryConstructor | K::PropertyAccessor | K::Catch | K::FunctionLiteral => {
                if let Some(l) = f.tree.child(a, K::ValueParameterList) {
                    for x in f.tree.descendants(l) {
                        match f.tree.k(x) {
                            K::ValueParameter if f.name(x) == Some(name) => return Resolved::Decl(x),
                            K::DestructuringEntry if f.name(x) == Some(name) => return Resolved::Unknown,
                            _ => {}
                        }
                    }
                }
                if f.tree.k(a) == K::FunctionLiteral {
                    // `it`, or a member of a receiver the lambda may have.
                    return Resolved::Unknown;
                }
            }
            K::For | K::When | K::If | K::While => {
                if f.tree.descendants(a).take_while(|&x| x < child).any(|y| matches!(f.tree.k(y), K::ValueParameter | K::DestructuringEntry | K::Property) && f.name(y) == Some(name)) {
                    return Resolved::Unknown;
                }
            }
            K::Class | K::ObjectDeclaration => {
                // In an initializer or `init`, the primary constructor's parameters come first.
                let list = f.tree.child(a, K::PrimaryConstructor).and_then(|pc| f.tree.child(pc, K::ValueParameterList));
                let param = list.and_then(|l| f.tree.children(l).find(|&x| f.name(x) == Some(name)));
                if let Some(x) = param {
                    let property = f.own_token(x, T::Val).is_some() || f.own_token(x, T::Var).is_some();
                    if property || initializer_context(f, e, a) {
                        return Resolved::Decl(x);
                    }
                }
                if let Some(m) = members(f, a).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name)) {
                    return Resolved::Decl(m);
                }
                // An inherited member, if any, comes next: the file cannot say more.
                return Resolved::Nothing;
            }
            K::File => {
                if f.tree.children(a).any(|d| f.tree.k(d) == K::Property && f.name(d) == Some(name)) {
                    return Resolved::Unknown;
                }
                return Resolved::Nothing;
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    Resolved::Unknown
}

/// Whether a reference inside a class is in its `init` blocks, property initializers or
/// supertype calls (where the primary constructor's parameters are in scope), not in a function.
fn initializer_context(f: &KtFile, e: u32, class: u32) -> bool {
    let mut p = f.tree.parent_of(e);
    while let Some(a) = p {
        if a == class {
            return true;
        }
        match f.tree.k(a) {
            K::Fun | K::PropertyAccessor | K::SecondaryConstructor | K::Class | K::ObjectDeclaration => return false,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    false
}

// The public subclasses of android.view.View and of android.view.ViewGroup.LayoutParams in
// android-35's android.jar (their superclass chains read from the class files).
const VIEWS: &[&str] = &[
    "android.app.FragmentBreadCrumbs", "android.app.MediaRouteButton",
    "android.appwidget.AppWidgetHostView", "android.gesture.GestureOverlayView",
    "android.inputmethodservice.ExtractEditText", "android.inputmethodservice.KeyboardView",
    "android.media.tv.TvView", "android.media.tv.interactive.TvInteractiveAppView",
    "android.opengl.GLSurfaceView", "android.view.SurfaceView", "android.view.TextureView",
    "android.view.View", "android.view.ViewGroup", "android.view.ViewStub",
    "android.webkit.WebView", "android.widget.AbsListView", "android.widget.AbsSeekBar",
    "android.widget.AbsSpinner", "android.widget.AbsoluteLayout", "android.widget.ActionMenuView",
    "android.widget.AdapterView", "android.widget.AdapterViewAnimator",
    "android.widget.AdapterViewFlipper", "android.widget.AnalogClock",
    "android.widget.AutoCompleteTextView", "android.widget.Button", "android.widget.CalendarView",
    "android.widget.CheckBox", "android.widget.CheckedTextView", "android.widget.Chronometer",
    "android.widget.CompoundButton", "android.widget.DatePicker", "android.widget.DialerFilter",
    "android.widget.DigitalClock", "android.widget.EditText", "android.widget.ExpandableListView",
    "android.widget.FrameLayout", "android.widget.Gallery", "android.widget.GridLayout",
    "android.widget.GridView", "android.widget.HorizontalScrollView", "android.widget.ImageButton",
    "android.widget.ImageSwitcher", "android.widget.ImageView", "android.widget.LinearLayout",
    "android.widget.ListView", "android.widget.MediaController",
    "android.widget.MultiAutoCompleteTextView", "android.widget.NumberPicker",
    "android.widget.ProgressBar", "android.widget.QuickContactBadge", "android.widget.RadioButton",
    "android.widget.RadioGroup", "android.widget.RatingBar", "android.widget.RelativeLayout",
    "android.widget.ScrollView", "android.widget.SearchView", "android.widget.SeekBar",
    "android.widget.SlidingDrawer", "android.widget.Space", "android.widget.Spinner",
    "android.widget.StackView", "android.widget.Switch", "android.widget.TabHost",
    "android.widget.TabWidget", "android.widget.TableLayout", "android.widget.TableRow",
    "android.widget.TextClock", "android.widget.TextSwitcher", "android.widget.TextView",
    "android.widget.TimePicker", "android.widget.ToggleButton", "android.widget.Toolbar",
    "android.widget.TwoLineListItem", "android.widget.VideoView", "android.widget.ViewAnimator",
    "android.widget.ViewFlipper", "android.widget.ViewSwitcher", "android.widget.ZoomButton",
    "android.widget.ZoomControls", "android.widget.inline.InlineContentView",
    "android.window.SplashScreenView",
];

const LAYOUT_PARAMS: &[&str] = &[
    "android.app.ActionBar.LayoutParams", "android.view.ViewGroup.LayoutParams",
    "android.view.ViewGroup.MarginLayoutParams", "android.view.WindowManager.LayoutParams",
    "android.widget.AbsListView.LayoutParams", "android.widget.AbsoluteLayout.LayoutParams",
    "android.widget.ActionMenuView.LayoutParams", "android.widget.FrameLayout.LayoutParams",
    "android.widget.Gallery.LayoutParams", "android.widget.GridLayout.LayoutParams",
    "android.widget.LinearLayout.LayoutParams", "android.widget.RadioGroup.LayoutParams",
    "android.widget.RelativeLayout.LayoutParams", "android.widget.TableLayout.LayoutParams",
    "android.widget.TableRow.LayoutParams", "android.widget.Toolbar.LayoutParams",
];
