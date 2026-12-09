//! lint's `ViewConstructorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewConstructorDetector.java`.
//! Issues:
//! - ViewConstructor: Missing View constructors for XML inflation (kotlin-semantic)
//!
//! lint visits every class that extends `android.view.View` (`applicableSuperClasses`) and is not
//! abstract, private, anonymous or a non-static inner class, and reports it at its name when none
//! of its constructors takes `(Context)`, `(Context, AttributeSet)` or `(Context, AttributeSet,
//! int)`.
//!
//! Kotlin only (greenlight does not read Java). The constructors are those of the Kotlin light class:
//! the primary constructor (or the implicit no-argument one), the secondary ones, and with
//! `@JvmOverloads` the overloads that drop trailing parameters with defaults; a parameter matches
//! by its declared type as the file names it (`Context` meaning `android.content.Context` by the
//! file's imports, `Int` and not `Int?` for `int`). A top-level `private` class is not private to
//! lint (it is not private in the JVM); a nested one is. An `object` has only its private
//! no-argument constructor; a class local to a function is visited too.
//!
//! "Extends View" needs the class hierarchy. greenlight follows supertypes through the project's own
//! classes (resolving each name as the compiler would: enclosing classes, explicit imports, the
//! package, star imports) until it reaches `android.view.View` or one of the platform's public
//! `View` subclasses (android.jar, API 35, listed below). A class whose chain leaves the project
//! for anything else (an androidx or other library view) is not reported: that needs the
//! classpath. Nor is one whose supertype's name may mean a Java class of the project (a Java file
//! of that name in the package the name would resolve to), which greenlight does not read.
//!
//! lint compares a parameter's type after expanding type aliases. A parameter whose type is a
//! simple name that may be an alias (not a standard-library class, not imported by name from
//! `android`, `java`, `kotlin` or `androidx`, not a class of the file, not a type parameter)
//! counts as any type; if a constructor could then be an XML one, the class is reported only when
//! the project declares no non-class by that name (no type alias of its own).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VIEW_CONSTRUCTOR: RuleMeta = RuleMeta {
    id: "ViewConstructor",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VIEW_CONSTRUCTOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A class lint would visit that lacks the constructors, at its name: `a` its fully qualified
/// name, `b` its supertypes (see `supertypes`), `c` its simple name.
const CANDIDATE: u16 = 1;
/// A class of the project with supertypes: `a` its fully qualified name, `b` its supertypes.
const CLASS: u16 = 2;

/// `android.view.View` and its public subclasses in android.jar (API 35).
pub(super) static PLATFORM_VIEWS: &[&str] = &[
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
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, c: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(list) = tree.child(c, K::SuperTypeList) else { return };
        let Some(name) = f.name(c) else { return };
        // Anonymous classes: an object literal's object.
        if tree.parent_of(c).is_some_and(|p| tree.k(p) == K::ObjectLiteral) {
            return;
        }
        let mut fq = Vec::new();
        let local = class_fq(f, c, &mut fq);
        let supers = supertypes(f, c, list);
        if !local {
            out.fact(CLASS, c, f.span(c).0, &fq, &supers, b"", 0);
        }
        if tree.k(c) == K::Class && (is_interface(f, c) || is_enum(f, c) || f.has_modifier(c, Soft::Annotation)) {
            return;
        }
        if f.has_modifier(c, Soft::Abstract) || f.has_modifier(c, Soft::Sealed) || f.has_modifier(c, Soft::Inner) {
            return;
        }
        // A nested private class is private in the JVM; a top-level one is not.
        let member = tree.parent_of(c).is_some_and(|p| tree.k(p) == K::ClassBody);
        if member && f.has_modifier(c, Soft::Private) {
            return;
        }
        let mut maybe = Vec::new();
        if has_xml_constructor(f, c, &mut maybe) {
            return;
        }
        let at = f.name_node(c).map(|nn| f.span(nn).0).unwrap_or(f.span(c).0);
        // `c`: the class's name, then `|` and the type names that may be aliases.
        let mut c_field = name.to_vec();
        for m in maybe {
            c_field.push(b'|');
            c_field.extend_from_slice(m);
        }
        out.fact(CANDIDATE, c, at, &fq, &supers, &c_field, 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let candidates = p.own(CANDIDATE);
        if candidates.is_empty() {
            return;
        }
        let hierarchy = Hierarchy::new(p, p.own(CLASS));
        for fact in candidates {
            let mut parts = p.s(fact.c).split(|&b| b == b'|');
            let name = parts.next().unwrap_or(b"");
            // A type name the project declares but not as a class: a type alias, which may stand
            // for `Context`, `AttributeSet` or `Int`.
            if parts.any(|m| p.declares(m) && !p.core(core::CLASS).iter().any(|c| p.s(c.b) == m)) {
                continue;
            }
            if hierarchy.any_is_view(p.s(fact.b), 0) {
                let msg = format!(
                    "Custom view `{}` is missing constructor used by tools: `(Context)` or `(Context,AttributeSet)` or `(Context,AttributeSet,int)`",
                    String::from_utf8_lossy(name)
                );
                out.report(&VIEW_CONSTRUCTOR, fact, msg);
            }
        }
    }
}

/// The project's classes and their supertypes, to follow a supertype up to `View`.
pub(super) struct Hierarchy<'p> {
    p: &'p Project<'p>,
    classes: std::collections::HashMap<&'p [u8], &'p [u8]>,
    known: std::collections::HashSet<&'p [u8]>,
}

impl<'p> Hierarchy<'p> {
    /// `facts`: `a` a class's fully qualified name, `b` its supertypes as `supertypes` writes them.
    pub(super) fn new(p: &'p Project, facts: &'p [Fact]) -> Hierarchy<'p> {
        let mut classes = std::collections::HashMap::new();
        for f in facts {
            classes.insert(p.s(f.a), p.s(f.b));
        }
        let known = p.core(core::CLASS).iter().map(|c| p.s(c.a)).collect();
        Hierarchy { p, classes, known }
    }

    /// Whether any of the supertypes (`;`-separated entries of `,`-separated candidate names, in
    /// the order the compiler would try them) is `View` or a subclass of it.
    pub(super) fn any_is_view(&self, supers: &[u8], depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        supers.split(|&b| b == b';').filter(|e| !e.is_empty()).any(|entry| {
            // The first candidate that names a class greenlight knows is the one the name means.
            for cand in entry.split(|&b| b == b',') {
                if PLATFORM_VIEWS.iter().any(|v| v.as_bytes() == cand) {
                    return true;
                }
                if let Some(s) = self.classes.get(cand) {
                    return self.any_is_view(s, depth + 1);
                }
                if self.known.contains(cand) {
                    return false;
                }
                // A Java class (greenlight does not read Java) may be the one the name means.
                if java_file_declares(self.p, cand) {
                    return false;
                }
            }
            false
        })
    }
}

/// Whether a Java source of the project is the file of the class a fully qualified name names (or
/// of the class it is nested in): one in its package named after it. (A Java file may also hold
/// package-private classes of other names; a platform view's name for one of those is not
/// considered.)
fn java_file_declares(p: &Project, fq: &[u8]) -> bool {
    let files = p.core(core::JAVA_FILE);
    if files.is_empty() {
        return false;
    }
    let mut start = 0;
    while let Some(dot) = fq[start..].iter().position(|&b| b == b'.').map(|i| start + i) {
        let package = &fq[..dot];
        let rest = &fq[dot + 1..];
        let class = &rest[..rest.iter().position(|&b| b == b'.').unwrap_or(rest.len())];
        if files.iter().any(|f| p.s(f.a) == package && p.s(f.b) == class) {
            return true;
        }
        start = dot + 1;
    }
    let first = &fq[..fq.iter().position(|&b| b == b'.').unwrap_or(fq.len())];
    files.iter().any(|f| f.a.len == 0 && p.s(f.b) == first)
}

/// The class's fully qualified name as lint's light classes name it (`pkg.Outer.Inner`); `true`
/// if it is local to a function (then the name is only its own).
pub(super) fn class_fq(f: &KtFile, c: u32, out: &mut Vec<u8>) -> bool {
    let tree = f.tree;
    let mut outer: Vec<u32> = Vec::new();
    let mut p = tree.parent_of(c);
    while let Some(a) = p {
        match tree.k(a) {
            K::Class | K::ObjectDeclaration => outer.push(a),
            K::ClassBody | K::File => {}
            _ => {
                out.extend_from_slice(f.name(c).unwrap_or(b""));
                return true;
            }
        }
        p = tree.parent_of(a);
    }
    out.extend_from_slice(package_name(f));
    for &o in outer.iter().rev() {
        if !out.is_empty() {
            out.push(b'.');
        }
        out.extend_from_slice(f.name(o).unwrap_or(b"Companion"));
    }
    if !out.is_empty() {
        out.push(b'.');
    }
    out.extend_from_slice(f.name(c).unwrap_or(b""));
    false
}

/// A class's supertypes, `;`-separated, each as the fully qualified names it can stand for,
/// `,`-separated in the order the compiler looks: classes nested in the enclosing classes, an
/// explicit import, the file's package, star imports.
pub(super) fn supertypes(f: &KtFile, c: u32, list: u32) -> Vec<u8> {
    let tree = f.tree;
    let mut out = Vec::new();
    for entry in tree.children(list) {
        if !matches!(tree.k(entry), K::SuperTypeCallEntry | K::SuperTypeEntry) {
            continue;
        }
        let Some(t) = tree.child(entry, K::TypeReference) else { continue };
        let Some(name) = written_type_name(f, t) else { continue };
        if !out.is_empty() {
            out.push(b';');
        }
        candidates(f, c, name, &mut out);
    }
    out
}

/// The fully qualified names a type name written in the file can stand for, `,`-separated.
pub(super) fn candidates(f: &KtFile, from: u32, name: &[u8], out: &mut Vec<u8>) {
    let tree = f.tree;
    let (first, rest) = match name.iter().position(|&b| b == b'.') {
        Some(i) => (&name[..i], &name[i..]),
        None => (name, &b""[..]),
    };
    let start = out.len();
    let push = |out: &mut Vec<u8>, prefix: &[u8], sep: bool| {
        if out.len() > start {
            out.push(b',');
        }
        out.extend_from_slice(prefix);
        if sep {
            out.push(b'.');
        }
        out.extend_from_slice(first);
        out.extend_from_slice(rest);
    };
    // Classes nested in the classes around `from` (and in `from` itself), innermost first.
    let mut p = Some(from);
    while let Some(a) = p {
        if matches!(tree.k(a), K::Class | K::ObjectDeclaration) {
            if let Some(body) = tree.child(a, K::ClassBody) {
                if tree.children(body).any(|m| matches!(tree.k(m), K::Class | K::ObjectDeclaration) && f.name(m) == Some(first)) {
                    let mut fq = Vec::new();
                    class_fq(f, a, &mut fq);
                    push(out, &fq, true);
                }
            }
        }
        p = tree.parent_of(a);
    }
    if let Some(imp) = imported(f, first) {
        // An explicit import (or alias) decides: `first` stands for the imported path.
        if out.len() > start {
            out.push(b',');
        }
        out.extend_from_slice(imp);
        out.extend_from_slice(rest);
        return;
    }
    if !rest.is_empty() {
        // Written fully qualified.
        push(out, b"", false);
    }
    let pkg = package_name(f);
    push(out, pkg, !pkg.is_empty());
    for i in imports(f) {
        if i.star {
            push(out, i.path, true);
        }
    }
}

/// The name a type reference names, as written (`View`, `android.view.View`, `Outer.Inner`),
/// without nullability or type arguments. `None` for function types and the like.
pub(super) fn written_type_name<'a>(f: &KtFile<'a>, type_ref: u32) -> Option<&'a [u8]> {
    let mut t = type_ref;
    loop {
        match f.tree.k(t) {
            K::TypeReference | K::NullableType => t = f.tree.children(t).find(|&c| f.tree.k(c) != K::ModifierList)?,
            K::UserType => break,
            _ => return None,
        }
    }
    let r = f.tok_range(t);
    let first = f.tok(r.start);
    let mut end = first.end;
    let mut expect_ident = true;
    for i in r {
        let tk = f.tok(i);
        match tk.kind {
            T::Ident if expect_ident => {
                end = tk.end;
                expect_ident = false;
            }
            T::Dot if !expect_ident => expect_ident = true,
            _ => break,
        }
    }
    Some(&f.src[first.start as usize..end as usize])
}

/// What a constructor parameter is to `isXmlConstructor`.
#[derive(Clone, Copy, PartialEq)]
enum P<'a> {
    Context,
    AttributeSet,
    Int,
    Other,
    /// A type name that may be a type alias of one of the above (lint compares the expanded
    /// type): a simple name the file neither imports from the platform, `java`, `kotlin` or
    /// `androidx` nor declares as a class. `finish` decides it from what the project declares.
    Maybe(&'a [u8]),
}

fn param_kind<'a>(f: &KtFile<'a>, param: u32) -> P<'a> {
    if f.has_modifier(param, Soft::Vararg) {
        return P::Other;
    }
    let Some(t) = declared_type(f, param) else { return P::Other };
    let nullable = f.tree.children(t).any(|c| f.tree.k(c) == K::NullableType);
    let Some(name) = written_type_name(f, t) else { return P::Other };
    let is = |fq: &str| if name.contains(&b'.') { name == fq.as_bytes() } else { refers_to_type(f, name, fq) };
    if is("android.content.Context") {
        P::Context
    } else if is("android.util.AttributeSet") {
        P::AttributeSet
    } else if !nullable && is("kotlin.Int") {
        P::Int
    } else if !name.contains(&b'.') && !is_type_parameter(f, param, name) && could_be_alias(f, name) {
        P::Maybe(name)
    } else {
        P::Other
    }
}

/// Whether a name is a type parameter of a declaration around a node (lint compares a type
/// parameter's own name, never its bound).
fn is_type_parameter(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(at);
    while let Some(a) = cur {
        if let Some(list) = tree.child(a, K::TypeParameterList) {
            if tree.children(list).any(|p| f.name(p) == Some(name)) {
                return true;
            }
        }
        cur = tree.parent_of(a);
    }
    false
}

/// Whether a simple type name may stand for a type alias: not a standard-library class, not
/// imported by name from a package without such aliases, not a class of this file.
fn could_be_alias(f: &KtFile, name: &[u8]) -> bool {
    const STDLIB: &[&str] = &["kotlin.Any", "kotlin.String", "kotlin.Boolean", "kotlin.Long", "kotlin.Float", "kotlin.Double", "kotlin.Short", "kotlin.Byte", "kotlin.Char", "kotlin.Unit", "kotlin.Int"];
    if STDLIB.iter().any(|fq| refers_to_type(f, name, fq)) {
        return false;
    }
    if let Some(imp) = imported(f, name) {
        if [&b"android."[..], b"java.", b"javax.", b"kotlin.", b"androidx."].iter().any(|p| imp.starts_with(p)) {
            return false;
        }
    }
    let tree = f.tree;
    !(0..tree.len()).any(|n| matches!(tree.k(n), K::Class | K::ObjectDeclaration) && f.name(n) == Some(name))
}

/// Whether a signature is `(Context)`, `(Context, AttributeSet)` or `(Context, AttributeSet,
/// int)`; `Maybe` parameters count as any kind, and the names they need are added to `maybe`.
fn is_xml_signature<'a>(params: &[P<'a>], maybe: &mut Vec<&'a [u8]>) -> bool {
    const WANT: [P; 3] = [P::Context, P::AttributeSet, P::Int];
    if params.is_empty() || params.len() > 3 {
        return false;
    }
    let mut names = Vec::new();
    for (p, w) in params.iter().zip(WANT) {
        match p {
            P::Maybe(n) => names.push(*n),
            p if *p == w => {}
            _ => return false,
        }
    }
    if names.is_empty() {
        return true;
    }
    maybe.extend(names);
    false
}

/// Whether any JVM constructor of the class takes `(Context)`, `(Context, AttributeSet)` or
/// `(Context, AttributeSet, int)`; where that depends on what a type name stands for, the names
/// are added to `maybe`.
fn has_xml_constructor<'a>(f: &KtFile<'a>, c: u32, maybe: &mut Vec<&'a [u8]>) -> bool {
    let tree = f.tree;
    if tree.k(c) == K::ObjectDeclaration {
        return false;
    }
    let mut ctors: Vec<u32> = Vec::new();
    if let Some(pc) = tree.child(c, K::PrimaryConstructor) {
        ctors.push(pc);
    }
    if let Some(body) = tree.child(c, K::ClassBody) {
        ctors.extend(tree.children(body).filter(|&m| tree.k(m) == K::SecondaryConstructor));
    }
    for ctor in ctors {
        let params: Vec<u32> = value_params(f, ctor).collect();
        let kinds: Vec<P> = params.iter().map(|&p| param_kind(f, p)).collect();
        if is_xml_signature(&kinds, maybe) {
            return true;
        }
        if f.has_annotation(ctor, &[b"JvmOverloads"]) {
            // One overload per parameter with a default value, dropping them from the last.
            let defaulted: Vec<usize> = params.iter().enumerate().filter(|(_, &p)| has_default(f, p)).map(|(i, _)| i).collect();
            let mut keep = vec![true; params.len()];
            for &d in defaulted.iter().rev() {
                keep[d] = false;
                let sig: Vec<P> = kinds.iter().zip(&keep).filter(|(_, &k)| k).map(|(&p, _)| p).collect();
                if is_xml_signature(&sig, maybe) {
                    return true;
                }
            }
        }
    }
    false
}

fn has_default(f: &KtFile, param: u32) -> bool {
    f.own_token(param, T::Eq).is_some()
}
