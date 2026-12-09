//! Androidx webkit lint (WebkitIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `webkit/webkit-lint` (`RenderProcessGoneDetector`,
//! `CrossOriginIsolatedAllowlistDetector`), checked against webkit 1.18.0's `lint.jar` (`lint-args`
//! beside each fixture's `expected.xml`).
//! Issues: MissingOnRenderProcessGone, CrossOriginIsolatedAllowlist.
//!
//! lint runs these checks in a module only when androidx.webkit is among its dependencies: Element
//! X's WebViewClient is reported, HomeSafe's (no webkit) is not. greenlight cannot see the dependency
//! graph; it takes a module to have webkit when one of its Kotlin files imports from
//! `androidx.webkit` or names `WebViewClientCompat` (which needs the library). A module that has
//! webkit only through another module or a library, and never says so, is not checked.
//!
//! MissingOnRenderProcessGone (`applicableSuperClasses` + `getApplicableConstructorTypes`):
//! - every concrete class or object (named or anonymous) that extends `android.webkit.WebViewClient`
//!   or `androidx.webkit.WebViewClientCompat`, and whose methods (its own and inherited:
//!   `findMethodsByName(…, true)`) include no `onRenderProcessGone` with two parameters other than
//!   those two classes' own, at its name (`object` for one without a name). greenlight follows the
//!   superclass chain through the project's own classes (facts, resolved by the file's imports and
//!   package); a chain through a class from elsewhere is not decided and not reported;
//! - every constructor call `WebViewClient()` / `WebViewClientCompat()` that is not a supertype's
//!   (`KtSuperTypeCallEntry`) or a `super(…)` delegation, at the call (its qualifier included).
//! lint's visitors meet everything inside an assignment to a Java bean property twice
//! (`webView.webViewClient = object : WebViewClient() {…}` is reported twice: Element X's oracle
//! has it so); greenlight counts the same way where the target is known (`visit_count`) and reports
//! nothing where it is not.
//!
//! CrossOriginIsolatedAllowlist: `setCrossOriginIsolatedAllowlist(…)` (or the property
//! assignment `crossOriginIsolatedAllowlist = …`) on a receiver whose type the source spells out as
//! `androidx.webkit.Profile` (see `androidx_appcompat::typed_receiver`); a receiver lint types by
//! resolving (`ProfileStore.getInstance().getOrCreateProfile(…)`) is not decided.
//!
//! Java sources are not parsed.

use super::androidx_appcompat::{resolve_name, typed_receiver};
use super::chrome_os_source::{call_start, type_is_one_of};
use crate::rules::prelude::*;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static MISSING_ON_RENDER_PROCESS_GONE: RuleMeta = RuleMeta {
    id: "MissingOnRenderProcessGone",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static CROSS_ORIGIN_ISOLATED_ALLOWLIST: RuleMeta = RuleMeta {
    id: "CrossOriginIsolatedAllowlist",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_ON_RENDER_PROCESS_GONE, &CROSS_ORIGIN_ISOLATED_ALLOWLIST];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WEB_VIEW_CLIENT: &str = "android.webkit.WebViewClient";
const WEB_VIEW_CLIENT_COMPAT: &str = "androidx.webkit.WebViewClientCompat";
const ROOTS: &[&str] = &[WEB_VIEW_CLIENT, WEB_VIEW_CLIENT_COMPAT];
/// A supertype that is neither a WebViewClient nor has the method (`PLAIN_INTERFACES`).
const PLAIN: &[u8] = b"=plain";
const PLAIN_INTERFACES: &[&str] = &[
    "java.lang.Runnable",
    "java.lang.Cloneable",
    "java.lang.AutoCloseable",
    "java.lang.Comparable",
    "java.io.Closeable",
    "java.io.Serializable",
];
const PROFILE: &[&str] = &["androidx.webkit.Profile"];

const RENDER_MSG: &str = "WebViewClient should implement `onRenderProcessGone` to handle render process crashes or out-of-memory errors. Otherwise, the app will crash when the render process is shut down.";
const CROSS_ORIGIN_MSG: &str = "Calling setCrossOriginIsolatedAllowlist enables potentially dangerous cross-origin isolated APIs (such as SharedArrayBuffer). Ensure only trusted origins are added to the allowlist.";

/// Facts. `WEBKIT`: the file's module has webkit (an import from it, or `WebViewClientCompat`).
const WEBKIT: u16 = 1;
/// A class or object with supertypes, or one declaring a two-parameter `onRenderProcessGone`: `a`
/// its fully qualified name (empty when it has none: anonymous, local), `b` its supertypes, one
/// per line, each a `|`-separated list of the names it may resolve to (see `supertype`), `n`
/// `CLASS_*` flags and the number of times lint visits it (`<< 8`; 0 when unknown). Noted at its
/// name location.
const CLASS: u16 = 2;
/// A `WebViewClient()` / `WebViewClientCompat()` constructor call: `n` the number of visits.
const CTOR: u16 = 3;

const CLASS_HAS_METHOD: u64 = 1;
/// Interface, enum, annotation or abstract: visited, never reported.
const CLASS_NOT_CONCRETE: u64 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::Call, K::Binary]
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let webkit = imports(f).any(|i| i.path.starts_with(b"androidx.webkit") && (i.path.len() == 15 || i.path[15] == b'.'));
        if webkit {
            out.fact(WEBKIT, 0, 0, b"", b"", b"", 0);
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Class | K::ObjectDeclaration => class(f, n, out),
            K::Call => call(f, n, out),
            _ => allowlist_assignment(f, n, out),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let mut modules: Vec<u32> = p.own(WEBKIT).iter().map(|fact| p.module(fact.file)).collect();
        modules.sort_unstable();
        modules.dedup();
        if modules.is_empty() {
            return;
        }
        let has_webkit = |file: u32| modules.binary_search(&p.module(file)).is_ok();

        let classes = p.own(CLASS);
        let mut h = Hierarchy::new(p, classes, ROOTS, CLASS_HAS_METHOD);
        for (i, fact) in classes.iter().enumerate() {
            if !has_webkit(fact.file) || fact.n & CLASS_NOT_CONCRETE != 0 {
                continue;
            }
            let times = (fact.n >> 8) as usize;
            if times == 0 {
                continue;
            }
            if let Kind::Sub { has_method: false } = h.classify(i, 0) {
                for _ in 0..times {
                    out.report(&MISSING_ON_RENDER_PROCESS_GONE, fact, RENDER_MSG);
                }
            }
        }
        for fact in p.own(CTOR) {
            if has_webkit(fact.file) {
                for _ in 0..fact.n {
                    out.report(&MISSING_ON_RENDER_PROCESS_GONE, fact, RENDER_MSG);
                }
            }
        }
    }
}

// --- Class hierarchies through the project's own classes (shared with androidx_work) ----------

/// What a class is, as far as the project's sources say.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    /// Extends one of the roots; whether a method the caller looks for (`method_bit` of a class's
    /// fact) is among its methods (the roots' own excepted).
    Sub { has_method: bool },
    /// Does not; whether it has the method (an interface's default method is inherited too).
    Other { has_method: bool },
    /// A supertype is from elsewhere (a library): it may be a root's subclass, or have the method.
    Unknown,
}

/// The project's classes, from a check's class facts (`a` the qualified name, `b` the supertypes
/// as `encode_supertypes` writes them) and the shared ones (a class without a fact of the check's
/// has no supertypes, so is no root's subclass).
pub(crate) struct Hierarchy<'a> {
    p: &'a Project<'a>,
    classes: &'a [Fact],
    by_name: HashMap<&'a [u8], Option<usize>>,
    memo: Vec<Option<Kind>>,
    roots: &'static [&'static str],
    method_bit: u64,
}

impl<'a> Hierarchy<'a> {
    pub(crate) fn new(p: &'a Project<'a>, classes: &'a [Fact], roots: &'static [&'static str], method_bit: u64) -> Self {
        let mut by_name: HashMap<&[u8], Option<usize>> = HashMap::new();
        for fact in p.core(core::CLASS) {
            by_name.entry(p.s(fact.a)).or_insert(None);
        }
        let mut seen: HashMap<&[u8], u32> = HashMap::new();
        for (i, fact) in classes.iter().enumerate() {
            let name = p.s(fact.a);
            if name.is_empty() {
                continue;
            }
            *seen.entry(name).or_insert(0) += 1;
            by_name.insert(name, Some(i));
        }
        // The same name declared twice (source sets): not decided.
        for (name, count) in seen {
            if count > 1 {
                by_name.remove(name);
            }
        }
        Hierarchy { p, classes, by_name, memo: vec![None; classes.len()], roots, method_bit }
    }

    pub(crate) fn classify(&mut self, i: usize, depth: u32) -> Kind {
        if let Some(k) = self.memo[i] {
            return k;
        }
        if depth > 64 {
            return Kind::Unknown;
        }
        let fact = &self.classes[i];
        let mut sub = false;
        let mut unknown = false;
        let mut has_method = fact.n & self.method_bit != 0;
        for entry in self.p.s(fact.b).split(|&b| b == b'\n').filter(|e| !e.is_empty()) {
            match self.resolve(entry) {
                Resolved::Root => sub = true,
                Resolved::Plain => {}
                Resolved::Unknown => unknown = true,
                Resolved::Project(j) => match self.classify(j, depth + 1) {
                    Kind::Sub { has_method: m } => {
                        sub = true;
                        has_method |= m;
                    }
                    Kind::Other { has_method: m } => has_method |= m,
                    Kind::Unknown => unknown = true,
                },
            }
        }
        let kind = if unknown {
            Kind::Unknown
        } else if sub {
            Kind::Sub { has_method }
        } else {
            Kind::Other { has_method }
        };
        self.memo[i] = Some(kind);
        kind
    }

    /// The first of a supertype's candidate names that names something: a root, a project
    /// class. A candidate starting with `!` is what the name certainly is (an import, a nested
    /// class).
    fn resolve(&self, entry: &[u8]) -> Resolved {
        for cand in entry.split(|&b| b == b'|') {
            let (certain, name) = match cand.strip_prefix(b"!") {
                Some(n) => (true, n),
                None => (false, cand),
            };
            if self.roots.iter().any(|r| r.as_bytes() == name) {
                return Resolved::Root;
            }
            if name == PLAIN {
                return Resolved::Plain;
            }
            match self.by_name.get(name) {
                Some(Some(j)) => return Resolved::Project(*j),
                Some(None) => return Resolved::Plain,
                None if certain => return Resolved::Unknown,
                None => {}
            }
        }
        Resolved::Unknown
    }
}

enum Resolved {
    Root,
    Project(usize),
    /// A project class with no fact of the check's: no supertypes, no method.
    Plain,
    Unknown,
}

/// A class's supertypes, one per line, each the `|`-separated names it may resolve to (see
/// `supertype`); `None` when it has none.
pub(crate) fn encode_supertypes(f: &KtFile, n: u32, roots: &[&str]) -> Option<Vec<u8>> {
    let list = f.tree.child(n, K::SuperTypeList)?;
    let mut supers = Vec::new();
    for e in f.tree.children(list) {
        if !matches!(f.tree.k(e), K::SuperTypeCallEntry | K::SuperTypeEntry | K::DelegatedSuperTypeEntry) {
            continue;
        }
        let Some(t) = f.tree.child(e, K::TypeReference) else { continue };
        if !supers.is_empty() {
            supers.push(b'\n');
        }
        if !supertype(f, n, t, roots, &mut supers) {
            // Not a class type greenlight can name (a function type, …): not decided.
            supers.extend_from_slice(b"!?");
        }
    }
    Some(supers)
}

fn class(f: &KtFile, n: u32, out: &mut Sink) {
    let has_method = f.tree.child(n, K::ClassBody).is_some_and(|b| {
        f.tree.children(b).any(|m| {
            f.tree.k(m) == K::Fun
                && f.name(m) == Some(b"onRenderProcessGone".as_slice())
                && receiver_type(f, m).is_none()
                && value_params(f, m).count() == 2
        })
    });
    let supers = encode_supertypes(f, n, ROOTS);
    if supers.is_none() && !has_method {
        return;
    }
    let supers = supers.unwrap_or_default();
    let compat = f.tree.child(n, K::SuperTypeList).is_some_and(|l| {
        f.tree.children(l).any(|e| f.tree.child(e, K::TypeReference).is_some_and(|t| type_is_one_of(f, t, &[WEB_VIEW_CLIENT_COMPAT])))
    });
    if compat {
        out.fact(WEBKIT, n, f.span(n).0, b"", b"", b"", 0);
    }
    let mut flags = has_method as u64;
    let k = f.tree.k(n);
    if k == K::Class
        && (is_interface(f, n) || is_enum(f, n) || f.has_modifier(n, Soft::Annotation) || f.has_modifier(n, Soft::Abstract) || f.has_modifier(n, Soft::Sealed))
    {
        flags |= CLASS_NOT_CONCRETE;
    }
    // `getNameLocation`: the name, or the `object` keyword of an object without one.
    let off = match f.name_node(n) {
        Some(nn) => f.span(nn).0,
        None => match f.own_token(n, T::Object) {
            Some(t) => f.tok(t).start,
            None => return,
        },
    };
    let visits = visit_count(f, n).unwrap_or(0);
    let fq = qualified_name(f, n);
    out.fact(CLASS, n, off, &fq, &supers, b"", flags | (visits as u64) << 8);
}

/// The fully qualified name of a class or object declared at the top level or nested in other
/// named ones; empty for an anonymous or local one.
pub(crate) fn qualified_name(f: &KtFile, n: u32) -> Vec<u8> {
    let mut names: Vec<&[u8]> = Vec::new();
    let mut cur = n;
    loop {
        match f.tree.k(cur) {
            K::Class | K::ObjectDeclaration => match f.name(cur) {
                Some(name) => names.push(name),
                // A companion object without a name is `Companion`.
                None if f.has_modifier(cur, Soft::Companion) => names.push(b"Companion"),
                None => return Vec::new(),
            },
            _ => return Vec::new(),
        }
        let Some(p) = f.tree.parent_of(cur) else { return Vec::new() };
        match f.tree.k(p) {
            K::File => break,
            K::ClassBody => cur = f.tree.parent_of(p).unwrap_or(p),
            _ => return Vec::new(),
        }
    }
    let mut fq = package_name(f).to_vec();
    for name in names.iter().rev() {
        if !fq.is_empty() {
            fq.push(b'.');
        }
        fq.extend_from_slice(name);
    }
    fq
}

/// Appends the names a supertype may resolve to, most likely first: a class nested in an
/// enclosing class of the file (certain), a root (by `refers_to_type`), the explicit import (certain),
/// a class of the file's package. A qualified name is taken as written.
fn supertype(f: &KtFile, class: u32, t: u32, roots: &[&str], out: &mut Vec<u8>) -> bool {
    let Some(name) = super::chrome_os_source::type_name(f, t) else { return false };
    if name.contains(&b'.') {
        out.push(b'!');
        out.extend_from_slice(name);
        return true;
    }
    // Nested in an enclosing class of this file.
    let mut cur = class;
    while let Some(p) = f.tree.parent_of(cur) {
        if f.tree.k(p) == K::ClassBody {
            let declares = f.tree.children(p).any(|m| matches!(f.tree.k(m), K::Class | K::ObjectDeclaration) && f.name(m) == Some(name));
            if declares {
                let Some(owner) = f.tree.parent_of(p) else { return false };
                let fq = qualified_name(f, owner);
                if fq.is_empty() {
                    return false;
                }
                out.push(b'!');
                out.extend_from_slice(&fq);
                out.push(b'.');
                out.extend_from_slice(name);
                return true;
            }
        }
        cur = p;
    }
    for root in roots {
        if refers_to_type(f, name, root) {
            out.extend_from_slice(root.as_bytes());
            return true;
        }
    }
    // Interfaces of the JDK known to declare no `onRenderProcessGone`.
    if PLAIN_INTERFACES.iter().any(|c| refers_to_type(f, name, c)) {
        out.extend_from_slice(PLAIN);
        return true;
    }
    if let Some(path) = imported(f, name) {
        out.push(b'!');
        out.extend_from_slice(path);
        return true;
    }
    let pkg = package_name(f);
    out.extend_from_slice(pkg);
    if !pkg.is_empty() {
        out.push(b'.');
    }
    out.extend_from_slice(name);
    true
}

fn call(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(name) = callee_name(f, n) else { return };
    match name {
        b"WebViewClient" | b"WebViewClientCompat" => {
            let fq = if name == b"WebViewClient" { WEB_VIEW_CLIENT } else { WEB_VIEW_CLIENT_COMPAT };
            if !constructs(f, n, name, fq) {
                return;
            }
            if name == b"WebViewClientCompat" {
                out.fact(WEBKIT, n, f.span(n).0, b"", b"", b"", 0);
            }
            let Some(times) = visit_count(f, n) else { return };
            out.fact(CTOR, n, call_start(f, n), b"", b"", b"", times as u64);
        }
        b"setCrossOriginIsolatedAllowlist" => {
            let Some(q) = f.tree.parent_of(n) else { return };
            if !matches!(f.tree.k(q), K::DotQualified | K::SafeQualified) || f.tree.last_child(q) != Some(n) {
                return;
            }
            let Some(recv) = f.tree.first_child(q) else { return };
            if !typed_receiver(f, recv).is_some_and(|t| type_is_one_of(f, t, PROFILE)) {
                return;
            }
            report_visits(f, n, out, call_start(f, n));
        }
        _ => {}
    }
}

/// Whether a call of this name is the class's constructor: by the file's imports or package, or
/// fully qualified (`android.webkit.WebViewClient()`).
fn constructs(f: &KtFile, call: u32, name: &[u8], fq: &str) -> bool {
    match f.tree.parent_of(call) {
        Some(q) if matches!(f.tree.k(q), K::DotQualified) && f.tree.last_child(q) == Some(call) => {
            let Some(recv) = f.tree.first_child(q) else { return false };
            let qualifier = f.text(recv);
            qualifier.len() + 1 + name.len() == fq.len() && fq.as_bytes().starts_with(qualifier) && fq.as_bytes()[qualifier.len()] == b'.'
        }
        Some(q) if matches!(f.tree.k(q), K::SafeQualified) && f.tree.last_child(q) == Some(call) => false,
        _ => refers_to(f, name, fq),
    }
}

/// `profile.crossOriginIsolatedAllowlist = …`: UAST's setter call, met once, at the assignment.
fn allowlist_assignment(f: &KtFile, n: u32, out: &mut Sink) {
    if f.op_kind(n) != T::Eq {
        return;
    }
    let Some(left) = f.tree.first_child(n) else { return };
    if !matches!(f.tree.k(left), K::DotQualified | K::SafeQualified) {
        return;
    }
    let Some((recv, sel)) = qualified_parts(f, left) else { return };
    if f.tree.k(sel) != K::NameRef || f.text(sel) != b"crossOriginIsolatedAllowlist" {
        return;
    }
    if !typed_receiver(f, recv).is_some_and(|t| type_is_one_of(f, t, PROFILE)) {
        return;
    }
    report_visits(f, n, out, f.span(n).0);
}

fn report_visits(f: &KtFile, n: u32, out: &mut Sink, off: u32) {
    let Some(k) = visit_count(f, n) else { return };
    for _ in 0..k {
        out.report(&CROSS_ORIGIN_ISOLATED_ALLOWLIST, n, off, CROSS_ORIGIN_MSG);
    }
}

/// How many times lint's UAST visitors meet a node: twice for each enclosing assignment to a Java
/// bean property (UAST adds the setter's call, holding the same expressions), once otherwise
/// (measured: a local variable's or a Kotlin property's assignment). The bean property greenlight
/// knows here is `WebView.webViewClient` on a receiver whose type the source spells out; any
/// other enclosing assignment whose target is not a local variable or parameter is not decided.
fn visit_count(f: &KtFile, n: u32) -> Option<u32> {
    let mut count = 1;
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        if f.tree.k(p) == K::Binary && f.op_kind(p) == T::Eq {
            count *= setter_count(f, p)?;
        }
        cur = p;
    }
    Some(count)
}

fn setter_count(f: &KtFile, assignment: u32) -> Option<u32> {
    let left = f.tree.first_child(assignment)?;
    match f.tree.k(left) {
        K::ArrayAccess => Some(1),
        // A local variable, parameter or property of the file (a Kotlin property: no bean).
        K::NameRef => match resolve_name(f, left) {
            Some(d) if matches!(f.tree.k(d), K::Property | K::ValueParameter | K::DestructuringEntry) => Some(1),
            _ => None,
        },
        K::DotQualified | K::SafeQualified => {
            let (recv, sel) = qualified_parts(f, left)?;
            if f.tree.k(sel) == K::NameRef
                && f.text(sel) == b"webViewClient"
                && typed_receiver(f, recv).is_some_and(|t| type_is_one_of(f, t, &["android.webkit.WebView"]))
            {
                Some(2)
            } else {
                None
            }
        }
        _ => None,
    }
}
