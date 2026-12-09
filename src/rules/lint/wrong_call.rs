//! lint's `WrongCallDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongCallDetector.java`.
//! Issues:
//! - WrongCall: Using wrong draw/layout method (kotlin-syntactic)
//!
//! lint looks at calls to `onDraw`, `onMeasure` and `onLayout` that resolve to a method of
//! `android.view.View` or of a subclass, and reports, at the method name, one that is not on
//! `super`, or one on `super` whose enclosing method (UAST's `UMethod`: a member or top-level
//! function, a property accessor, or the constructor for an `init` block; not a local function or
//! a lambda) has another name. With no enclosing method (a property initializer) a `super` call is
//! not reported.
//!
//! greenlight decides "resolves to a member of a `View` subclass" from what the source spells out:
//!
//! - the class is a View subclass when one of its supertypes is one of the framework's public
//!   `View` subclasses (the list below, taken from `android.jar` of API 35) by import or by
//!   qualified name, or is a class declared in the same file that is one;
//! - `super.f(…)`: the supertype of the enclosing class; `f(…)` and `this.f(…)`: the nearest
//!   enclosing class (a local function of that name shadows it, and greenlight then reports nothing);
//!   `x.f(…)`: the declared type of `x` (a parameter, local or property with a written type, or
//!   an `as` cast in its initializer), and `(e as T).f(…)`;
//! - the call resolves when its argument count is the framework method's (`onDraw` 1, `onMeasure`
//!   2, `onLayout` 5) or a class declared in this file on the way up declares a function of that
//!   name and arity (an overload in a View subclass is a member of a View subclass too).
//!
//! Not decided, so not reported (known gaps): classes whose View ancestry goes through a library
//! class (AppCompat, Material, RecyclerView …) or a project class in another file, calls from an
//! object literal or a nested class inside a view, receivers whose type is not written.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WRONG_CALL: RuleMeta = RuleMeta {
    id: "WrongCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_CALL];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The public classes of `android.jar` (API 35) that extend `android.view.View`.
const VIEW_CLASSES: &[&str] = &[
    "android.app.FragmentBreadCrumbs",
    "android.app.MediaRouteButton",
    "android.appwidget.AppWidgetHostView",
    "android.gesture.GestureOverlayView",
    "android.inputmethodservice.ExtractEditText",
    "android.inputmethodservice.KeyboardView",
    "android.media.tv.TvView",
    "android.media.tv.interactive.TvInteractiveAppView",
    "android.opengl.GLSurfaceView",
    "android.view.SurfaceView",
    "android.view.TextureView",
    "android.view.View",
    "android.view.ViewGroup",
    "android.view.ViewStub",
    "android.webkit.WebView",
    "android.widget.AbsListView",
    "android.widget.AbsSeekBar",
    "android.widget.AbsSpinner",
    "android.widget.AbsoluteLayout",
    "android.widget.ActionMenuView",
    "android.widget.AdapterView",
    "android.widget.AdapterViewAnimator",
    "android.widget.AdapterViewFlipper",
    "android.widget.AnalogClock",
    "android.widget.AutoCompleteTextView",
    "android.widget.Button",
    "android.widget.CalendarView",
    "android.widget.CheckBox",
    "android.widget.CheckedTextView",
    "android.widget.Chronometer",
    "android.widget.CompoundButton",
    "android.widget.DatePicker",
    "android.widget.DialerFilter",
    "android.widget.DigitalClock",
    "android.widget.EditText",
    "android.widget.ExpandableListView",
    "android.widget.FrameLayout",
    "android.widget.Gallery",
    "android.widget.GridLayout",
    "android.widget.GridView",
    "android.widget.HorizontalScrollView",
    "android.widget.ImageButton",
    "android.widget.ImageSwitcher",
    "android.widget.ImageView",
    "android.widget.LinearLayout",
    "android.widget.ListView",
    "android.widget.MediaController",
    "android.widget.MultiAutoCompleteTextView",
    "android.widget.NumberPicker",
    "android.widget.ProgressBar",
    "android.widget.QuickContactBadge",
    "android.widget.RadioButton",
    "android.widget.RadioGroup",
    "android.widget.RatingBar",
    "android.widget.RelativeLayout",
    "android.widget.ScrollView",
    "android.widget.SearchView",
    "android.widget.SeekBar",
    "android.widget.SlidingDrawer",
    "android.widget.Space",
    "android.widget.Spinner",
    "android.widget.StackView",
    "android.widget.Switch",
    "android.widget.TabHost",
    "android.widget.TabWidget",
    "android.widget.TableLayout",
    "android.widget.TableRow",
    "android.widget.TextClock",
    "android.widget.TextSwitcher",
    "android.widget.TextView",
    "android.widget.TimePicker",
    "android.widget.ToggleButton",
    "android.widget.Toolbar",
    "android.widget.TwoLineListItem",
    "android.widget.VideoView",
    "android.widget.ViewAnimator",
    "android.widget.ViewFlipper",
    "android.widget.ViewSwitcher",
    "android.widget.ZoomButton",
    "android.widget.ZoomControls",
    "android.widget.inline.InlineContentView",
    "android.window.SplashScreenView",
];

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
        let Some(name) = callee_name(f, n) else { return };
        let arity = match name {
            b"onDraw" => 1,
            b"onMeasure" => 2,
            b"onLayout" => 5,
            _ => return,
        };
        let args = value_args(f, n).count() + f.tree.children(n).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
        let receiver = match f.tree.parent_of(n) {
            Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && qualified_parts(f, p).map(|(_, s)| s) == Some(n) => {
                qualified_parts(f, p).map(|(r, _)| r)
            }
            _ => None,
        };
        // The class whose member the call resolves to, when it is a View subclass.
        let resolves = |class: Option<u32>, framework: bool| framework && args == arity || class.is_some_and(|c| declares_fun(f, c, name, args));
        let on_super = receiver.is_some_and(|r| f.tree.k(r) == K::Super);
        let ok = match receiver.map(|r| deparenthesize(f, r)) {
            None => {
                if local_fun_in_scope(f, n, name) {
                    return;
                }
                let Some(c) = enclosing_class(f, n) else { return };
                view_class(f, c, 0).is_some_and(|fw| resolves(Some(c), fw))
            }
            Some(r) => match f.tree.k(r) {
                K::This => {
                    let c = match f.tree.child(r, K::LabelQualifier) {
                        None => enclosing_class(f, n),
                        // `this@Name`: the enclosing class of that name (a label of a lambda or
                        // function is not a class, and greenlight does not follow it).
                        Some(l) => {
                            let label = f.text(l).strip_prefix(b"@").unwrap_or(b"");
                            let mut c = enclosing_class(f, n);
                            while let Some(cl) = c {
                                if f.name(cl) == Some(label) {
                                    break;
                                }
                                c = f.tree.parent_of(cl).and_then(|p| enclosing_class(f, p));
                            }
                            c
                        }
                    };
                    let Some(c) = c else { return };
                    view_class(f, c, 0).is_some_and(|fw| resolves(Some(c), fw))
                }
                K::Super => {
                    if f.tree.child(r, K::LabelQualifier).is_some() {
                        return;
                    }
                    let Some(c) = enclosing_class(f, n) else { return };
                    match f.tree.child(r, K::TypeArgumentList).and_then(|l| f.tree.descendants(l).find(|&t| f.tree.k(t) == K::TypeReference)) {
                        Some(t) => view_type(f, t, 0).is_some_and(|(cl, fw)| resolves(cl, fw)),
                        None => supertypes(f, c).any(|t| view_type(f, t, 0).is_some_and(|(cl, fw)| resolves(cl, fw))),
                    }
                }
                K::NameRef => declared_type(f, r).and_then(|t| view_type(f, t, 0)).is_some_and(|(cl, fw)| resolves(cl, fw)),
                K::BinaryWithType => cast_type(f, r).and_then(|t| view_type(f, t, 0)).is_some_and(|(cl, fw)| resolves(cl, fw)),
                _ => false,
            },
        };
        if !ok {
            return;
        }
        if on_super {
            match enclosing_method(f, n) {
                Some(Some(m)) if m == name => return,
                None => return,
                _ => {}
            }
        }
        let suggestion = match name {
            b"onDraw" => "draw",
            b"onMeasure" => "measure",
            _ => "layout",
        };
        let msg = format!("Suspicious method call; should probably call \"`{suggestion}`\" rather than \"`{}`\"", String::from_utf8_lossy(name));
        let callee = f.tree.first_child(n).unwrap_or(n);
        out.report(&WRONG_CALL, n, f.span(callee).0, msg);
    }
}

/// The name of the `UMethod` around a node: `Some(Some(name))` for a function, `Some(None)` for
/// a method with another name (an accessor, a constructor or `init`), `None` when there is none.
fn enclosing_method<'a>(f: &KtFile<'a>, n: u32) -> Option<Option<&'a [u8]>> {
    let mut cur = f.tree.parent_of(n);
    while let Some(a) = cur {
        match f.tree.k(a) {
            K::Fun if !is_local_fun(f, a) => return Some(f.name(a)),
            K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor => return Some(None),
            K::Property if !is_local(f, a) => return None,
            K::Class | K::ObjectDeclaration | K::File => return None,
            _ => {}
        }
        cur = f.tree.parent_of(a);
    }
    None
}

fn is_local_fun(f: &KtFile, fun: u32) -> bool {
    !matches!(f.tree.parent_of(fun).map(|p| f.tree.k(p)), Some(K::File) | Some(K::ClassBody) | None)
}

/// A local function of this name in a block around the call shadows the members.
fn local_fun_in_scope(f: &KtFile, n: u32, name: &[u8]) -> bool {
    let mut cur = f.tree.parent_of(n);
    while let Some(a) = cur {
        if f.tree.k(a) == K::Block && f.tree.children(a).any(|s| f.tree.k(s) == K::Fun && f.name(s) == Some(name)) {
            return true;
        }
        if matches!(f.tree.k(a), K::Class | K::ObjectDeclaration) {
            return false;
        }
        cur = f.tree.parent_of(a);
    }
    false
}

/// The class, object or object literal a node is in (its body, not its header).
fn enclosing_class(f: &KtFile, n: u32) -> Option<u32> {
    let body = strict_parent(f, n, K::ClassBody)?;
    let c = f.tree.parent_of(body)?;
    matches!(f.tree.k(c), K::Class | K::ObjectDeclaration).then_some(c)
}

fn supertypes<'a>(f: &'a KtFile, class: u32) -> impl Iterator<Item = u32> + 'a {
    let list = f.tree.child(class, K::SuperTypeList);
    list.into_iter()
        .flat_map(move |l| f.tree.children(l))
        .filter_map(move |e| f.tree.child(e, K::TypeReference))
}

/// Whether a class declared in this file is a View subclass: `Some(true)` when its ancestry
/// (through classes of this file) reaches a framework View class, `None` when that is not known.
fn view_class(f: &KtFile, class: u32, depth: u32) -> Option<bool> {
    if depth > 8 {
        return None;
    }
    supertypes(f, class).find_map(|t| view_type(f, t, depth + 1).map(|(_, fw)| fw))
}

/// Whether a type reference names a View subclass: `(class declared in this file, true)`.
fn view_type(f: &KtFile, t: u32, depth: u32) -> Option<(Option<u32>, bool)> {
    let segs = type_segments(f, t)?;
    if segs.len() == 1 {
        let name = segs[0];
        if imported(f, name).is_none() {
            if let Some(c) = file_class(f, name) {
                return view_class(f, c, depth).map(|fw| (Some(c), fw));
            }
        }
        let fw = match imported(f, name) {
            Some(path) => VIEW_CLASSES.iter().any(|fq| fq.as_bytes() == path),
            None => VIEW_CLASSES.iter().any(|fq| fq.rsplit('.').next().map(str::as_bytes) == Some(name) && refers_to(f, name, fq)),
        };
        return fw.then_some((None, true));
    }
    let fw = VIEW_CLASSES.iter().any(|fq| {
        let mut parts = fq.split('.');
        segs.iter().all(|s| parts.next().map(str::as_bytes) == Some(*s)) && parts.next().is_none()
    });
    fw.then_some((None, true))
}

fn file_class(f: &KtFile, name: &[u8]) -> Option<u32> {
    (0..f.tree.kind.len() as u32).find(|&c| f.tree.k(c) == K::Class && f.name(c) == Some(name))
}

/// Whether a class of this file, or one of its supertypes declared in this file, declares a
/// function of this name taking `args` arguments.
fn declares_fun(f: &KtFile, class: u32, name: &[u8], args: usize) -> bool {
    let mut c = Some(class);
    let mut depth = 0;
    while let Some(cl) = c {
        if depth > 8 {
            return false;
        }
        depth += 1;
        if let Some(body) = f.tree.child(cl, K::ClassBody) {
            if f.tree.children(body).any(|m| f.tree.k(m) == K::Fun && f.name(m) == Some(name) && value_params(f, m).count() == args) {
                return true;
            }
        }
        c = supertypes(f, cl).find_map(|t| match type_segments(f, t)?.as_slice() {
            [one] if imported(f, one).is_none() => file_class(f, one),
            _ => None,
        });
    }
    false
}

// --- the declared type of a name, shared with this crate's other ports of this batch ----------

/// The segments of a type reference's (possibly nullable, possibly qualified) user type, without
/// type arguments: `["android", "os", "Parcel"]`.
pub(crate) fn type_segments<'a>(f: &KtFile<'a>, t: u32) -> Option<Vec<&'a [u8]>> {
    let mut u = f.tree.children(t).find(|&c| matches!(f.tree.k(c), K::UserType | K::NullableType))?;
    while f.tree.k(u) == K::NullableType {
        u = f.tree.children(u).find(|&c| matches!(f.tree.k(c), K::UserType | K::NullableType))?;
    }
    let mut segs = Vec::new();
    user_type(f, u, &mut segs)?;
    Some(segs)
}

fn user_type<'a>(f: &KtFile<'a>, u: u32, segs: &mut Vec<&'a [u8]>) -> Option<()> {
    for c in f.tree.children(u) {
        match f.tree.k(c) {
            K::UserType => user_type(f, c, segs)?,
            K::NameRef => segs.push(f.text(c)),
            K::TypeArgumentList => {}
            _ => return None,
        }
    }
    Some(())
}

/// Whether a type reference names the class `fq` (`android.os.Parcel`): spelled out, or by its
/// simple name where that refers to it.
pub(crate) fn is_type(f: &KtFile, t: u32, fq: &str) -> bool {
    let Some(segs) = type_segments(f, t) else { return false };
    if segs.len() == 1 {
        let last = fq.rsplit('.').next().unwrap_or(fq).as_bytes();
        return match imported(f, segs[0]) {
            Some(path) => path == fq.as_bytes(),
            None => segs[0] == last && refers_to(f, last, fq) && file_class(f, last).is_none(),
        };
    }
    let mut parts = fq.split('.');
    segs.iter().all(|s| parts.next().map(str::as_bytes) == Some(*s)) && parts.next().is_none()
}

/// The type of `e as T` or `e as? T`.
pub(crate) fn cast_type(f: &KtFile, e: u32) -> Option<u32> {
    if f.tree.k(e) != K::BinaryWithType {
        return None;
    }
    f.tree.child(e, K::TypeReference)
}

/// The written type of what a simple name resolves to, looking only at this file: a local
/// property or destructuring entry declared before the use, a lambda's, function's, `for` or
/// `catch` parameter, a member (or companion member, or constructor parameter) of an enclosing
/// class, or a top-level property; a property without a written type counts when its initializer
/// is an `as` cast. `None` when the name resolves to something without a written type, or greenlight
/// cannot tell (an explicit import, a member that could be inherited).
pub(crate) fn declared_type(f: &KtFile, use_: u32) -> Option<u32> {
    let name = f.text(use_);
    let typed = |p: u32| declared_type_of(f, p);
    let mut child = use_;
    let mut cur = f.tree.parent_of(use_);
    while let Some(a) = cur {
        match f.tree.k(a) {
            K::Block => {
                let mut found = None;
                for s in f.tree.children(a) {
                    if s >= child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(Some(s)),
                        K::DestructuringDeclaration => {
                            if let Some(d) = f.tree.children(s).find(|&d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                                found = Some(Some(d));
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(p) = found {
                    return p.and_then(typed);
                }
            }
            K::FunctionLiteral => {
                let list = f.tree.child(a, K::ValueParameterList);
                match list {
                    None if name == b"it" => return None,
                    None => {}
                    Some(l) => {
                        for p in f.tree.children(l) {
                            if f.tree.k(p) == K::ValueParameter {
                                if f.name(p) == Some(name) {
                                    return typed(p);
                                }
                                if f.tree.descendants(p).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                                    return None;
                                }
                            }
                        }
                    }
                }
            }
            K::Fun | K::SecondaryConstructor if f.tree.k(child) != K::ModifierList => {
                if let Some(p) = value_params(f, a).find(|&p| f.name(p) == Some(name)) {
                    return typed(p);
                }
            }
            K::For | K::Catch => {
                let params = f.tree.children(a).chain(f.tree.child(a, K::ValueParameterList).into_iter().flat_map(|l| f.tree.children(l)));
                for p in params {
                    if f.tree.k(p) != K::ValueParameter {
                        continue;
                    }
                    if f.name(p) == Some(name) {
                        return typed(p);
                    }
                    if f.tree.descendants(p).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                        return None;
                    }
                }
            }
            K::Class | K::ObjectDeclaration if f.tree.k(child) != K::ModifierList => {
                if let Some(ctor) = f.tree.child(a, K::PrimaryConstructor) {
                    if let Some(p) = value_params(f, ctor).find(|&p| f.name(p) == Some(name)) {
                        return typed(p);
                    }
                }
                if let Some(body) = f.tree.child(a, K::ClassBody) {
                    if let Some(p) = f.tree.children(body).find(|&c| f.tree.k(c) == K::Property && f.name(c) == Some(name)) {
                        return typed(p);
                    }
                    for c in f.tree.children(body) {
                        if f.tree.k(c) == K::ObjectDeclaration && is_companion(f, c) {
                            if let Some(b) = f.tree.child(c, K::ClassBody) {
                                if let Some(p) = f.tree.children(b).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name)) {
                                    return typed(p);
                                }
                            }
                        }
                    }
                }
                if f.tree.child(a, K::SuperTypeList).is_some() {
                    return None;
                }
            }
            K::File => {
                if imported(f, name).is_some() {
                    return None;
                }
                let p = f.tree.children(a).find(|&c| f.tree.k(c) == K::Property && f.name(c) == Some(name))?;
                return typed(p);
            }
            _ => {}
        }
        child = a;
        cur = f.tree.parent_of(a);
    }
    None
}

fn declared_type_of(f: &KtFile, p: u32) -> Option<u32> {
    if let Some(t) = f.name_node(p).and_then(|nm| f.tree.children(p).find(|&c| c > nm && f.tree.k(c) == K::TypeReference)) {
        return Some(t);
    }
    if f.tree.k(p) == K::Property {
        // `val v = x as T`
        let init = deparenthesize(f, initializer(f, p)?);
        if f.tree.k(init) == K::BinaryWithType && matches!(f.op_kind(init), T::As | T::AsSafe) {
            return f.tree.child(init, K::TypeReference);
        }
    }
    None
}
