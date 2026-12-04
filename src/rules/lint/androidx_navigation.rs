//! Androidx navigation lint: the checks that ship inside navigation-common's, navigation-runtime's
//! (2.9.6) and navigation3-ui's (1.2.0) AARs (`NavigationCommonIssueRegistry`,
//! `NavigationRuntimeIssueRegistry`, `Navigation3UiIssueRegistry`).
//!
//! Source: androidx `navigation/navigation-common-lint` (`EmptyNavDeepLinkDetector`,
//! `WrongStartDestinationTypeDetector`, `TypeSafeDestinationMissingAnnotationDetector`),
//! `navigation/navigation-runtime-lint` (`DeepLinkInActivityDestinationDetector`,
//! `WrongStartDestinationTypeDetector`, `WrongNavigateRouteDetector`,
//! `TypeSafeDestinationMissingAnnotationDetector`), `navigation/lint/common` (their bases),
//! `navigation3/navigation3-ui-lint` (`SceneEqualsHashCodeDetector`).
//! Issues: DeepLinkInActivityDestination, EmptyNavDeepLink, SceneEqualsHashCode; not ported:
//! WrongStartDestinationType, WrongNavigateRouteType, MissingSerializableAnnotation,
//! MissingKeepAnnotation.
//!
//! lint runs a library's checks only in modules that depend on it. These go by what only the
//! library gives: a `res/navigation` graph (read by the navigation runtime), a call of
//! `androidx.navigation.navDeepLink`, a class implementing `androidx.navigation3.scene.Scene`.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DEEP_LINK_IN_ACTIVITY: RuleMeta = RuleMeta {
    id: "DeepLinkInActivityDestination",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static EMPTY_NAV_DEEP_LINK: RuleMeta = RuleMeta {
    id: "EmptyNavDeepLink",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SCENE_EQUALS_HASH_CODE: RuleMeta = RuleMeta {
    id: "SceneEqualsHashCode",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEEP_LINK_IN_ACTIVITY, &EMPTY_NAV_DEEP_LINK, &SCENE_EQUALS_HASH_CODE];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "WrongStartDestinationType",
        "maps the argument to the resolved overload's parameter (`startDestination`, `startDestRoute`) and asks the compiler whether the expression names a class (not an object, a companion's value or a variable of that name)",
    ),
    (
        "WrongNavigateRouteType",
        "maps the argument to the resolved `navigate` overload's `route` parameter and asks the compiler whether the expression names a class",
    ),
    (
        "MissingSerializableAnnotation",
        "finds the route class through the resolved call: the callee's package for member builders (`deepLink`, `setUriPattern`, `activity` on implicit receivers), the receiver's type for `NavigatorProvider.navigation`, and the call's type arguments as the compiler infers them",
    ),
    (
        "MissingKeepAnnotation",
        "as MissingSerializableAnnotation, then the route class's fields' types (inferred ones included) resolved to enum classes, from libraries too",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    // --- DeepLinkInActivityDestination --------------------------------------------------------

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Navigation]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["deepLink"]
    }

    /// `DeepLinkInActivityDestinationDetector.visitElement`: a `<deepLink>` whose parent is an
    /// `<activity>`, at the element.
    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.parent(e).map_or(false, |p| f.name(p) == b"activity") {
            out.report_elem(
                &DEEP_LINK_IN_ACTIVITY,
                f,
                e,
                "Do not attach a <deeplink> to an <activity> destination. Attach the deeplink directly to the second activity or the start destination of a nav host in the second activity instead.",
            );
        }
    }

    // --- EmptyNavDeepLink and SceneEqualsHashCode ---------------------------------------------

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Call => empty_nav_deep_link(f, n, out),
            _ => scene_class(f, n, out),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        scene_finish(p, out);
    }
}

// --- EmptyNavDeepLink -------------------------------------------------------------------------

/// What `EmptyNavDeepLinkDetector.visitMethodCall` does with a `navDeepLink` call.
#[derive(PartialEq, Eq)]
enum DeepLinkCall {
    /// Not visited (another function, or nothing lint resolves), or typed, or without arguments.
    Skip,
    /// The first argument is a lambda: empty or not.
    Lambda(bool),
    /// The first argument is not a lambda expression: the detector's cast throws, and lint stops
    /// analysing the rest of the file.
    Throws,
}

/// `navDeepLink { }`: the detector takes any resolved method of that name; dittomark takes
/// navigation's own `androidx.navigation.navDeepLink`, by the file's imports or written in full
/// (a project function of that name is not followed).
fn deep_link_call(f: &KtFile, call: u32) -> DeepLinkCall {
    const NAME: &[u8] = b"navDeepLink";
    if callee_name(f, call) != Some(NAME) {
        return DeepLinkCall::Skip;
    }
    let resolves = match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(call) => {
            f.tree.k(p) == K::DotQualified && f.tree.first_child(p).map_or(false, |r| f.text(r) == b"androidx.navigation")
        }
        _ => refers_to(f, NAME, "androidx.navigation.navDeepLink"),
    };
    // `node.typeArgumentCount == 0`: the reified overload is always called with `<T>`.
    if !resolves || f.tree.child(call, K::TypeArgumentList).is_some() {
        return DeepLinkCall::Skip;
    }
    // `node.valueArguments[0]`: the first argument in parentheses, else the trailing lambda.
    let first = match value_args(f, call).next() {
        Some(a) => arg_expression(f, a),
        None => match f.tree.child(call, K::LambdaArgument) {
            Some(l) => f.tree.first_child(l),
            None => return DeepLinkCall::Skip,
        },
    };
    let Some(e) = first else { return DeepLinkCall::Skip };
    if f.tree.k(e) != K::Lambda {
        // A labeled, parenthesized or annotated lambda, a reference: not a `ULambdaExpression`.
        return DeepLinkCall::Throws;
    }
    let empty = f
        .tree
        .child(e, K::FunctionLiteral)
        .and_then(|fl| f.tree.child(fl, K::Block))
        .map_or(true, |b| f.tree.children(b).next().is_none());
    DeepLinkCall::Lambda(empty)
}

fn empty_nav_deep_link(f: &KtFile, call: u32, out: &mut Sink) {
    if deep_link_call(f, call) != DeepLinkCall::Lambda(true) {
        return;
    }
    // Quirk: a `navDeepLink(builder)` earlier in the file (lint visits calls in tree order, as
    // nodes are numbered) makes the detector throw, and lint analyses nothing after it.
    if (0..call).any(|n| f.tree.k(n) == K::Call && deep_link_call(f, n) == DeepLinkCall::Throws) {
        return;
    }
    let Some(name) = f.tree.first_child(call) else { return };
    out.report(&EMPTY_NAV_DEEP_LINK, call, f.span(name).0, "Creation of empty NavDeepLink");
}

// --- SceneEqualsHashCode ----------------------------------------------------------------------

/// A class declaration, for `finish`: `a` its fully qualified name (empty for a local class),
/// `b` its supertypes, `c` the names its enclosing classes give it access to; `n` the flags below.
///
/// `b`: one entry per supertype, comma-separated, each the candidate fully qualified names its
/// name may resolve to, `|`-separated in the compiler's order (explicit import alone; else
/// nested in an enclosing class, the file's package, the star imports); `!` for
/// `androidx.navigation3.scene.Scene` / `OverlayScene` themselves.
const CLASS: u16 = 1;
/// The class is an interface (also an annotation class: `PsiClass.isInterface`).
const INTERFACE: u64 = 1;
const DATA: u64 = 2;
/// It declares a JVM method `equals` with one parameter / `hashCode` with none.
const EQUALS: u64 = 4;
const HASH_CODE: u64 = 8;

const SCENE: &str = "androidx.navigation3.scene.Scene";
const OVERLAY_SCENE: &str = "androidx.navigation3.scene.OverlayScene";

fn scene_class(f: &KtFile, c: u32, out: &mut Sink) {
    let Some(list) = f.tree.child(c, K::SuperTypeList) else { return };
    let Some(name) = f.name_node(c) else { return };
    let pkg = package_name(f);
    let (fq, scopes) = class_scopes(f, c, pkg);
    let mut supers: Vec<u8> = Vec::new();
    for entry in f.tree.children(list) {
        let Some(ut) = f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { continue };
        let mut segs: Vec<&[u8]> = Vec::new();
        if !user_type_segments(f, ut, &mut segs) || segs.is_empty() {
            continue;
        }
        if !supers.is_empty() {
            supers.push(b',');
        }
        candidates(f, &segs, &scopes, pkg, &mut supers);
    }
    if supers.is_empty() {
        return;
    }
    let mut flags = 0;
    if is_interface(f, c) || f.has_modifier(c, Soft::Annotation) {
        flags |= INTERFACE;
    }
    if f.has_modifier(c, Soft::Data) {
        flags |= DATA;
    }
    for m in members(f, c) {
        if f.tree.k(m) != K::Fun {
            continue;
        }
        let want = match f.name(m) {
            Some(b"equals") => (EQUALS, 1),
            Some(b"hashCode") => (HASH_CODE, 0),
            _ => continue,
        };
        // `findMethodsByName(name, false)` on the light class: an internal function's JVM name
        // is mangled; the receiver and a suspend function's continuation are parameters.
        if f.has_modifier(m, Soft::Internal) {
            continue;
        }
        let params = value_params(f, m).count() + receiver_type(f, m).is_some() as usize + f.has_modifier(m, Soft::Suspend) as usize;
        if params == want.1 {
            flags |= want.0;
        }
    }
    let mut scope_bytes = Vec::new();
    for s in &scopes {
        if !scope_bytes.is_empty() {
            scope_bytes.push(b',');
        }
        scope_bytes.extend_from_slice(s);
    }
    out.fact(CLASS, c, f.span(name).0, &fq, &supers, &scope_bytes, flags);
}

/// The class's fully qualified name (empty for a local class) and the fully qualified names of
/// the classes it is nested in, innermost first.
fn class_scopes(f: &KtFile, c: u32, pkg: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut chain: Vec<&[u8]> = Vec::new();
    let mut local = false;
    let mut n = c;
    loop {
        match f.tree.k(n) {
            K::Class | K::ObjectDeclaration => chain.push(f.name(n).unwrap_or(b"Companion")),
            K::ClassBody => {}
            K::File => break,
            _ => {
                local = true;
                break;
            }
        }
        let Some(p) = f.tree.parent_of(n) else { break };
        n = p;
    }
    if local {
        return (Vec::new(), Vec::new());
    }
    chain.reverse();
    let mut names: Vec<Vec<u8>> = Vec::new();
    let mut cur = pkg.to_vec();
    for seg in chain {
        if !cur.is_empty() {
            cur.push(b'.');
        }
        cur.extend_from_slice(unquote(seg));
        names.push(cur.clone());
    }
    let fq = names.pop().unwrap_or_default();
    names.reverse();
    (fq, names)
}

/// The names of a user type (`a.b.C<T>` → a, b, C), outermost first; false if it is not plain.
fn user_type_segments<'a>(f: &KtFile<'a>, ut: u32, segs: &mut Vec<&'a [u8]>) -> bool {
    for c in f.tree.children(ut) {
        match f.tree.k(c) {
            K::UserType => {
                if !user_type_segments(f, c, segs) {
                    return false;
                }
            }
            K::NameRef => segs.push(unquote(f.text(c))),
            K::TypeArgumentList => {}
            _ => return false,
        }
    }
    true
}

/// The candidate fully qualified names of a supertype, in resolution order, into `out`.
fn candidates(f: &KtFile, segs: &[&[u8]], scopes: &[Vec<u8>], pkg: &[u8], out: &mut Vec<u8>) {
    let first = segs[0];
    let rest = &segs[1..];
    let mut written = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        if i > 0 {
            written.push(b'.');
        }
        written.extend_from_slice(s);
    }
    if written == SCENE.as_bytes() || written == OVERLAY_SCENE.as_bytes() || (rest.is_empty() && (refers_to_type(f, first, SCENE) || refers_to_type(f, first, OVERLAY_SCENE))) {
        out.push(b'!');
        return;
    }
    let mut cands: Vec<Vec<u8>> = Vec::new();
    let qualify = |base: &[u8]| {
        let mut c = base.to_vec();
        for r in rest {
            c.push(b'.');
            c.extend_from_slice(r);
        }
        c
    };
    if let Some(path) = imported(f, first) {
        // An explicit import (or alias) decides alone.
        cands.push(qualify(path));
    } else {
        for s in scopes {
            let mut base = s.clone();
            base.push(b'.');
            base.extend_from_slice(first);
            cands.push(qualify(&base));
        }
        let mut base = pkg.to_vec();
        if !base.is_empty() {
            base.push(b'.');
        }
        base.extend_from_slice(first);
        cands.push(qualify(&base));
        for i in imports(f) {
            if i.star {
                let mut base = i.path.to_vec();
                base.push(b'.');
                base.extend_from_slice(first);
                cands.push(qualify(&base));
            }
        }
        if !rest.is_empty() {
            // Written in full, `a.b.C` is package `a.b`'s class.
            cands.push(written);
        }
    }
    for (i, c) in cands.iter().enumerate() {
        if i > 0 {
            out.push(b'|');
        }
        out.extend_from_slice(c);
    }
}

/// `SceneEqualsHashCodeDetector.visitClass` for every class that has `Scene` or `OverlayScene`
/// among its supertypes, through the project's classes and interfaces. A supertype from a
/// library other than navigation3 is not followed (navigation3's own scene classes are final).
fn scene_finish(p: &Project, out: &mut ProjectSink) {
    let facts = p.own(CLASS);
    if facts.is_empty() {
        return;
    }
    let mut by_name: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (i, fact) in facts.iter().enumerate() {
        let fq = p.s(fact.a);
        if !fq.is_empty() {
            by_name.entry(fq).or_insert(i);
        }
    }
    // 0 unknown, 1 in progress, 2 no, 3 yes.
    let mut state = vec![0u8; facts.len()];
    for i in 0..facts.len() {
        if is_scene(p, facts, &by_name, &mut state, i) {
            let fact = &facts[i];
            let fq = p.s(fact.a);
            if fq == SCENE.as_bytes() || fq == OVERLAY_SCENE.as_bytes() {
                continue;
            }
            if fact.n & (INTERFACE | DATA) != 0 || fact.n & (EQUALS | HASH_CODE) == EQUALS | HASH_CODE {
                continue;
            }
            out.report(
                &SCENE_EQUALS_HASH_CODE,
                fact,
                "Classes implementing `Scene` must either be a `data class` or explicitly override both `equals()` and `hashCode()`.",
            );
        }
    }
}

fn is_scene(p: &Project, facts: &[Fact], by_name: &std::collections::HashMap<&[u8], usize>, state: &mut [u8], i: usize) -> bool {
    match state[i] {
        1 | 2 => return false,
        3 => return true,
        _ => {}
    }
    state[i] = 1;
    let mut yes = false;
    for sup in p.s(facts[i].b).split(|&b| b == b',') {
        if sup == b"!" {
            yes = true;
            break;
        }
        // The first candidate that is a project class is what the name resolves to.
        if let Some(j) = sup.split(|&b| b == b'|').find_map(|c| by_name.get(c).copied()) {
            if is_scene(p, facts, by_name, state, j) {
                yes = true;
                break;
            }
        }
    }
    state[i] = if yes { 3 } else { 2 };
    yes
}

fn unquote(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}
