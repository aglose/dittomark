//! lint's `HandlerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HandlerDetector.java`.
//! Issues:
//! - HandlerLeak: Handler reference leaks (kotlin-syntactic)
//!
//! lint visits every class that is a subtype of `android.os.Handler` and skips the static ones
//! (in Kotlin: top-level, nested without `inner`, objects and companions) and those without a
//! containing class that are not anonymous (local classes). What is left is an `inner` class or
//! an object literal:
//!
//! - an object literal is reported at its `object` keyword unless an argument of its superclass
//!   call is a `Looper`; the message names "anonymous" and its superclass's qualified name;
//! - an inner class is reported at its name unless one of its constructors takes a `Looper`
//!   (nullable or not); the message names its qualified name. Quirk kept: an inner class inside
//!   an object literal (with no method in between) skips the constructor test, and a class
//!   declared in a function or object literal has no qualified name, so the message says
//!   `(null)`.
//!
//! What lintel decides from source: a supertype is `android.os.Handler` by the file's imports
//! (aliases included) or spelled out in full, or it is a class of the project that is one,
//! transitively. That needs every file, so the classes, their supertypes as written and the
//! candidates are noted as facts and the hierarchy is resolved in `finish`, the way Kotlin
//! resolves a supertype's name: an explicit import; else a class nested in an enclosing class,
//! innermost first; else the file's package; else a star import. A `Looper` parameter is
//! recognised by name and imports.
//!
//! Not decided (lintel does not report): an object literal whose superclass call has arguments
//! (whether one of them is a `Looper` is the type of an expression), and a supertype from a
//! library that extends `Handler`. Java sources are not parsed by lintel; this port is for
//! Kotlin.

use crate::rules::prelude::*;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static HANDLER_LEAK: RuleMeta = RuleMeta {
    id: "HandlerLeak",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HANDLER_LEAK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const HANDLER: &str = "android.os.Handler";
const LOOPER: &str = "android.os.Looper";

// Facts.
/// A class: a = its name relative to the package (`Outer.Inner`), b = the file's package, n = flags.
const CLASS: u16 = 1;
/// A supertype of a class, as written: a = the name, b = the fully qualified name an explicit
/// import gives its first segment (empty if none), c = `base` for an object literal's superclass
/// call; n = the class's offset.
const SUPER: u16 = 2;
/// A star import of the file: a = the package or class imported from.
const STAR: u16 = 3;

/// A supertype is `android.os.Handler` itself.
const F_DIRECT: u64 = 1;
/// Declared in a function, or an object literal: not reachable by name, no qualified name.
const F_LOCAL: u64 = 2;
/// An inner class lint reports if it is a handler.
const F_INNER: u64 = 4;
/// An object literal lint reports if it is a handler.
const F_ANONYMOUS: u64 = 8;
/// The object literal's superclass call is `Handler(…)` itself.
const F_BASE_DIRECT: u64 = 16;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            if i.star {
                out.fact(STAR, i.node, f.span(i.node).0, i.path, b"", b"", 0);
            }
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let list = f.tree.child(n, K::SuperTypeList);
        if list.is_none() {
            return;
        }
        let off = class_offset(f, n);
        let literal = f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral);

        let mut flags = 0;
        for e in supertype_entries(f, n) {
            let base = literal && f.tree.k(e) == K::SuperTypeCallEntry;
            if names(f, e, HANDLER) {
                flags |= F_DIRECT;
                if base {
                    flags |= F_BASE_DIRECT;
                }
                continue;
            }
            let Some(ty) = entry_type(f, e) else { continue };
            let Some((written, first)) = written_name(f, ty) else { continue };
            let import = imported(f, first).unwrap_or(b"");
            out.fact(SUPER, n, f.span(e).0, written, import, if base { b"base" } else { b"" }, off as u64);
        }

        // The name relative to the package, whether it can be named at all, and lint's
        // `getParentOfType(UObjectLiteralExpression, stopAt = UMethod)`.
        let mut local = literal;
        let mut in_literal = None;
        let mut method_seen = false;
        let mut outer: Vec<&[u8]> = Vec::new();
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::Class | K::ObjectDeclaration => outer.push(f.name(a).unwrap_or(b"Companion")),
                K::ObjectLiteral => {
                    local = true;
                    if !method_seen && in_literal.is_none() {
                        in_literal = Some(a);
                    }
                }
                K::Fun | K::PropertyAccessor | K::SecondaryConstructor => {
                    local = true;
                    if !(f.tree.k(a) == K::Fun && is_local_fun(f, a)) {
                        method_seen = true;
                    }
                }
                K::Lambda | K::Property | K::ClassInitializer => local = true,
                _ => {}
            }
            p = f.tree.parent_of(a);
        }
        if local {
            flags |= F_LOCAL;
        }

        if literal {
            // An argument of the superclass call may be a `Looper`: that is the type of an
            // expression, not decided here.
            let call = supertype_entries(f, n).find(|&e| f.tree.k(e) == K::SuperTypeCallEntry);
            let has_args = call.and_then(|c| f.tree.child(c, K::ValueArgumentList)).is_some_and(|l| f.tree.children(l).next().is_some());
            if call.is_some() && !has_args {
                flags |= F_ANONYMOUS;
            }
        } else if f.tree.k(n) == K::Class && f.has_modifier(n, Soft::Inner) && (in_literal.is_some() || !has_looper_parameter(f, n)) {
            flags |= F_INNER;
        }

        let own = f.name(n).unwrap_or(b"Companion");
        let relative: std::borrow::Cow<[u8]> = if outer.is_empty() {
            own.into()
        } else {
            let mut v = Vec::new();
            for o in outer.iter().rev() {
                v.extend_from_slice(o);
                v.push(b'.');
            }
            v.extend_from_slice(own);
            v.into()
        };
        out.fact(CLASS, n, off, &relative, package_name(f), b"", flags);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let classes = p.own(CLASS);
        if !classes.iter().any(|c| c.n & F_DIRECT != 0) {
            return;
        }
        let h = Hierarchy::new(p, classes, p.own(SUPER), p.own(STAR), F_LOCAL, None);
        let mut state = vec![0u8; classes.len()];
        for (i, c) in classes.iter().enumerate() {
            if c.n & (F_INNER | F_ANONYMOUS) == 0 || !h.reaches(i, F_DIRECT, &mut state) {
                continue;
            }
            let name = if c.n & F_ANONYMOUS != 0 {
                let base = if c.n & F_BASE_DIRECT != 0 {
                    HANDLER.to_string()
                } else {
                    match h.supers[i].iter().find(|(_, tag)| *tag == b"base").and_then(|(t, _)| *t).map(|b| &classes[b]) {
                        Some(b) => String::from_utf8_lossy(&join(p.s(b.b), p.s(b.a))).into_owned(),
                        None => continue,
                    }
                };
                format!("anonymous {base}")
            } else if c.n & F_LOCAL != 0 {
                "null".to_string()
            } else {
                String::from_utf8_lossy(&join(p.s(c.b), p.s(c.a))).into_owned()
            };
            out.report(&HANDLER_LEAK, c, format!("This `Handler` class should be static or leaks might occur ({name})"));
        }
    }
}

/// The project's classes and the supertypes among them, resolved from the facts a check notes:
/// classes (a = the name relative to the package, b = the package, n = flags with `local` set for
/// one that cannot be named), supertypes as written (a = the name, b = what an explicit import
/// makes of its first segment, c = a tag of the check's, n = the class's offset) and star imports
/// (a = the package or class). Shared by this file's, `parcel.rs`'s and `override_concrete.rs`'s
/// checks.
pub(crate) struct Hierarchy<'a, 'p> {
    pub classes: &'a [Fact],
    /// The supertypes of each class that are classes of the project.
    pub parents: Vec<Vec<usize>>,
    /// Every supertype of each class, as written: the class of the project it is, if any, and its tag.
    pub supers: Vec<Vec<(Option<usize>, &'p [u8])>>,
}

impl<'a, 'p> Hierarchy<'a, 'p> {
    ///
    /// `known`, if given, holds the fully qualified names of other classes of the project (the
    /// shared `core::CLASS` facts): a supertype that names one of them, though not among
    /// `classes`, is kept with an empty tag, as a class of the project rather than of a library.
    pub fn new(p: &'p Project, classes: &'a [Fact], supers: &[Fact], stars: &[Fact], local: u64, known: Option<&HashSet<&[u8]>>) -> Hierarchy<'a, 'p> {
        let mut by_key: HashMap<(u32, u32), usize> = HashMap::new();
        let mut by_fq: HashMap<Vec<u8>, usize> = HashMap::new();
        for (i, c) in classes.iter().enumerate() {
            by_key.insert((c.file, c.off), i);
            if c.n & local == 0 {
                by_fq.entry(join(p.s(c.b), p.s(c.a))).or_insert(i);
            }
        }
        let mut star_map: HashMap<u32, Vec<&[u8]>> = HashMap::new();
        for s in stars {
            star_map.entry(s.file).or_default().push(p.s(s.a));
        }
        let mut parents: Vec<Vec<usize>> = vec![Vec::new(); classes.len()];
        let mut all: Vec<Vec<(Option<usize>, &'p [u8])>> = vec![Vec::new(); classes.len()];
        for s in supers {
            let Some(&ci) = by_key.get(&(s.file, s.n as u32)) else { continue };
            let c = &classes[ci];
            let written = p.s(s.a);
            let import = p.s(s.b);
            let package = p.s(c.b);
            let mut candidates: Vec<Vec<u8>> = Vec::new();
            let rest = written.iter().position(|&b| b == b'.').map(|i| &written[i..]);
            if !import.is_empty() {
                let mut v = import.to_vec();
                v.extend_from_slice(rest.unwrap_or(b""));
                candidates.push(v);
            } else {
                let mut scope = p.s(c.a);
                while let Some(i) = scope.iter().rposition(|&b| b == b'.') {
                    scope = &scope[..i];
                    candidates.push(join(package, &join(scope, written)));
                }
                candidates.push(join(package, written));
                for star in star_map.get(&s.file).map(|v| v.as_slice()).unwrap_or(&[]) {
                    candidates.push(join(star, written));
                }
                if rest.is_some() {
                    candidates.push(written.to_vec());
                }
            }
            let target = candidates.iter().find_map(|cand| by_fq.get(cand)).copied();
            if let Some(t) = target {
                parents[ci].push(t);
            }
            let in_project = target.is_none() && known.is_some_and(|k| candidates.iter().any(|cand| k.contains(cand.as_slice())));
            all[ci].push((target, if in_project { b"" } else { p.s(s.c) }));
        }
        Hierarchy { classes, parents, supers: all }
    }

    /// Whether class `i` or one of its supertypes in the project has a flag of `bit`. `state`
    /// (one per class, zeroed) memoizes the answers for one `bit`.
    pub fn reaches(&self, i: usize, bit: u64, state: &mut [u8]) -> bool {
        match state[i] {
            2 => return true,
            1 | 3 => return false,
            _ => {}
        }
        state[i] = 1;
        let yes = self.classes[i].n & bit != 0 || self.parents[i].iter().any(|&q| self.reaches(q, bit, state));
        state[i] = if yes { 2 } else { 3 };
        yes
    }

    /// Class `i` and its supertypes in the project, each once, nearest first.
    pub fn chain(&self, i: usize) -> Vec<usize> {
        let mut chain = vec![i];
        let mut j = 0;
        while j < chain.len() {
            for &q in &self.parents[chain[j]] {
                if !chain.contains(&q) {
                    chain.push(q);
                }
            }
            j += 1;
        }
        chain
    }
}

pub(crate) fn join(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() {
        return b.to_vec();
    }
    let mut v = Vec::with_capacity(a.len() + 1 + b.len());
    v.extend_from_slice(a);
    v.push(b'.');
    v.extend_from_slice(b);
    v
}

/// A function declared in a block: a local function, which UAST does not make a method.
pub(crate) fn is_local_fun(f: &KtFile, fun: u32) -> bool {
    f.tree.parent_of(fun).is_some_and(|p| f.tree.k(p) == K::Block)
}

/// Whether a constructor of the class (primary or secondary) has a parameter of type `Looper`.
fn has_looper_parameter(f: &KtFile, class: u32) -> bool {
    let primary = f.tree.child(class, K::PrimaryConstructor).into_iter();
    let secondary = members(f, class).filter(|&m| f.tree.k(m) == K::SecondaryConstructor);
    primary.chain(secondary).any(|ctor| {
        f.tree.child(ctor, K::ValueParameterList).is_some_and(|l| {
            f.tree.children(l).filter(|&p| f.tree.k(p) == K::ValueParameter).any(|p| {
                let Some(mut t) = declared_type(f, p) else { return false };
                if let Some(n) = f.tree.child(t, K::NullableType) {
                    t = n;
                }
                f.tree.child(t, K::UserType).is_some_and(|u| user_type_names(f, u, LOOPER))
            })
        })
    })
}

/// Where lint's name location of a class is: its name, else the `object` keyword.
pub(crate) fn class_offset(f: &KtFile, n: u32) -> u32 {
    match f.name_node(n) {
        Some(name) => f.span(name).0,
        None => f.own_token(n, T::Object).map(|t| f.tok(t).start).unwrap_or(f.span(n).0),
    }
}

pub(crate) fn supertype_entries<'a>(f: &'a KtFile, decl: u32) -> impl Iterator<Item = u32> + 'a {
    f.tree.child(decl, K::SuperTypeList).map(|l| f.tree.children(l)).into_iter().flatten()
}

/// The user type a supertype entry names.
pub(crate) fn entry_type(f: &KtFile, entry: u32) -> Option<u32> {
    f.tree.child(f.tree.child(entry, K::TypeReference)?, K::UserType)
}

/// A user type's name as written (`a.b.C`), and its first segment.
pub(crate) fn written_name<'a>(f: &KtFile<'a>, ty: u32) -> Option<(&'a [u8], &'a [u8])> {
    let last = f.tree.child(ty, K::NameRef)?;
    let mut first = last;
    let mut u = ty;
    while let Some(inner) = f.tree.child(u, K::UserType) {
        first = f.tree.child(inner, K::NameRef)?;
        u = inner;
    }
    let (s, e) = (f.span(first).0, f.span(last).1);
    Some((&f.src[s as usize..e as usize], f.text(first)))
}

/// Whether a supertype entry names the class `fq`.
pub(crate) fn names(f: &KtFile, entry: u32, fq: &str) -> bool {
    entry_type(f, entry).is_some_and(|ty| user_type_names(f, ty, fq))
}

/// Whether a user type names the class `fq`: by a simple name the imports resolve to it, or
/// spelled out in full.
pub(crate) fn user_type_names(f: &KtFile, ty: u32, fq: &str) -> bool {
    match f.tree.child(ty, K::UserType) {
        None => f.tree.child(ty, K::NameRef).is_some_and(|n| refers_to(f, f.text(n), fq)),
        Some(_) => {
            let mut parts = fq.as_bytes().rsplit(|&b| b == b'.');
            let mut t = Some(ty);
            while let Some(u) = t {
                let Some(n) = f.tree.child(u, K::NameRef) else { return false };
                if parts.next() != Some(f.text(n)) {
                    return false;
                }
                t = f.tree.child(u, K::UserType);
            }
            parts.next().is_none()
        }
    }
}
