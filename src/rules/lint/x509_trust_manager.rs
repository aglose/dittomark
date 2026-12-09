//! lint's `X509TrustManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/X509TrustManagerDetector.java`.
//! Issues:
//! - CustomX509TrustManager: Implements custom TLS trust manager (kotlin-syntactic)
//! - TrustAllX509TrustManager: Insecure TLS/SSL trust manager (kotlin-syntactic)
//!
//! lint visits every class (named, companion, object declaration, object literal, interface)
//! that is a subtype of `javax.net.ssl.X509TrustManager` and reports CustomX509TrustManager at
//! its name (`object` for an object without one). Unless the class is an interface it then looks
//! up every method named `checkServerTrusted`, then `checkClientTrusted`, in the class *and its
//! supertypes* (`findMethodsByName(name, true)`), and reports TrustAllX509TrustManager at the
//! name of each one that is not abstract and whose body holds no expression but `return` and
//! blocks. Quirks kept:
//!
//! - inherited methods are reported again for each subclass, at the method in the superclass
//!   (and overridden ones too: the lookup does not drop them);
//! - a method without a body that is not abstract counts as empty;
//! - an expression body is never empty (`= Unit` holds a reference);
//! - an interface's methods with a body are found from a class implementing it;
//! - members a class gets by delegation (`X509TrustManager by x`) are light methods with no
//!   source: lint reports them at the file, without a line. An object literal has none.
//!
//! What greenlight decides from source: a supertype is `X509TrustManager` (or the JDK's
//! `X509ExtendedTrustManager`, which implements it) by the file's imports or spelled out in full,
//! or it is a class of the project that is one, transitively. That needs every file, so the
//! classes, their supertypes as written, and their candidate methods are noted as facts and the
//! hierarchy is resolved in `finish`, the way Kotlin resolves a supertype's name: an explicit
//! import; else a class nested in an enclosing class, innermost first; else the file's package;
//! else a star import. A supertype from a library other than the two above is not followed (lint
//! would find a library class implementing `X509TrustManager`, and its methods), and neither is a
//! local class (declared in a function) used as a supertype.
//!
//! The bytecode branch (`checkClass`, for library classes) needs class files and is not ported.
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CUSTOM_X509_TRUST_MANAGER: RuleMeta = RuleMeta {
    id: "CustomX509TrustManager",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TRUST_ALL_X509_TRUST_MANAGER: RuleMeta = RuleMeta {
    id: "TrustAllX509TrustManager",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_X509_TRUST_MANAGER, &TRUST_ALL_X509_TRUST_MANAGER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const TRUST_MANAGER: &str = "javax.net.ssl.X509TrustManager";
const EXTENDED: &str = "javax.net.ssl.X509ExtendedTrustManager";
const METHODS: [&[u8]; 2] = [b"checkServerTrusted", b"checkClientTrusted"];
const CUSTOM_MESSAGE: &str = "Implementing a custom `X509TrustManager` is error-prone and likely to be insecure. It is likely to \
    disable certificate validation altogether, and is non-trivial to implement correctly without calling Android's default \
    implementation.";

// Facts.
/// A class: a = its name relative to the package (`Outer.Inner`), b = the file's package, n = flags.
const CLASS: u16 = 1;
/// A supertype of a class, as written: a = the name (`Base`, `a.b.Base`), b = the fully qualified
/// name an explicit import gives its first segment (empty if none), n = the class's offset.
const SUPER: u16 = 2;
/// A method that lint finds empty: a = its name, n = its class's offset.
const METHOD: u16 = 3;
/// A member a class gets by delegating `X509TrustManager`, at the start of the file: a = its name,
/// n = the class's offset.
const DELEGATE: u16 = 4;
/// A star import of the file: a = the package or class imported from.
const STAR: u16 = 5;

/// A supertype is `X509TrustManager` (or `X509ExtendedTrustManager`) itself.
const F_DIRECT: u64 = 1;
const F_INTERFACE: u64 = 2;
/// Declared in a function, or an object literal: not reachable by name.
const F_LOCAL: u64 = 4;
/// An enum entry with a body: its supertype is the enum, whose offset is in the flags' upper half.
const F_ENTRY: u64 = 8;
/// A `typealias`: not a class, but a name for the supertype it stands for.
const F_ALIAS: u64 = 16;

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
        &[K::Class, K::ObjectDeclaration, K::EnumEntry, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let kind = f.tree.k(n);
        if kind == K::TypeAlias {
            return type_alias(f, n, out);
        }
        // An enum entry with a body is a class of its own, a subclass of the enum.
        let entry = kind == K::EnumEntry;
        if entry && f.tree.child(n, K::ClassBody).is_none() {
            return;
        }
        let list = f.tree.child(n, K::SuperTypeList);
        let off = class_offset(f, n);
        let interface = kind == K::Class && is_interface(f, n);
        let literal = f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral);

        // The methods lint would find empty, and which members the class overrides itself.
        let mut any = false;
        let mut overrides = [false; 2];
        for m in members(f, n) {
            if f.tree.k(m) != K::Fun {
                continue;
            }
            let Some(name) = f.name(m) else { continue };
            let Some(which) = METHODS.iter().position(|x| *x == name) else { continue };
            if f.has_modifier(m, Soft::Override) && value_params(f, m).count() == 2 {
                overrides[which] = true;
            }
            let body = f.tree.child(m, K::Block);
            let expression = body_expression(f, m);
            if f.has_modifier(m, Soft::Abstract) || (interface && body.is_none() && expression.is_none()) {
                continue;
            }
            let complex = match body {
                Some(b) => statements(f, b).any(|s| !is_blank(f, s) && (f.tree.k(s) != K::Return || f.tree.children(s).any(|x| is_expression(f.tree.k(x))))),
                None => expression.is_some(),
            };
            if !complex {
                out.fact(METHOD, m, f.span(f.name_node(m).unwrap_or(m)).0, name, b"", b"", off as u64);
                any = true;
            }
        }
        if list.is_none() && !any && !entry {
            return;
        }

        let mut flags = if interface { F_INTERFACE } else { 0 };
        if entry {
            // Its supertype is the enum it is in: found by the enum's offset, kept above the flags.
            if let Some(owner) = f.tree.parent_of(n).and_then(|b| f.tree.parent_of(b)).filter(|&c| f.tree.k(c) == K::Class) {
                flags |= F_ENTRY | (class_offset(f, owner) as u64) << 32;
            }
        }
        for e in supertype_entries(f, n) {
            if names(f, e, TRUST_MANAGER) || names(f, e, EXTENDED) {
                flags |= F_DIRECT;
                // Members delegated to another object are light methods without source.
                if !literal && f.tree.k(e) == K::DelegatedSuperTypeEntry && names(f, e, TRUST_MANAGER) {
                    for (i, name) in METHODS.iter().enumerate() {
                        if !overrides[i] {
                            out.fact(DELEGATE, n, 0, name, b"", b"", off as u64);
                        }
                    }
                }
                continue;
            }
            let Some(ty) = entry_type(f, e) else { continue };
            let Some((written, first)) = written_name(f, ty) else { continue };
            let import = imported(f, first).unwrap_or(b"");
            out.fact(SUPER, n, f.span(e).0, written, import, b"", off as u64);
        }

        // The name relative to the package, and whether it can be named at all.
        let mut local = literal || entry;
        let mut outer: Vec<&[u8]> = Vec::new();
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::Class | K::ObjectDeclaration => outer.push(f.name(a).unwrap_or(b"Companion")),
                K::Fun | K::Lambda | K::PropertyAccessor | K::Property | K::ClassInitializer | K::SecondaryConstructor | K::ObjectLiteral => local = true,
                _ => {}
            }
            p = f.tree.parent_of(a);
        }
        if local {
            flags |= F_LOCAL;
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
        let key = |file: u32, off: u64| (file, off as u32);
        let mut by_key: HashMap<(u32, u32), usize> = HashMap::new();
        let mut by_fq: HashMap<Vec<u8>, usize> = HashMap::new();
        for (i, c) in classes.iter().enumerate() {
            by_key.insert((c.file, c.off), i);
            if c.n & F_LOCAL == 0 {
                by_fq.entry(join(p.s(c.b), p.s(c.a))).or_insert(i);
            }
        }
        let mut stars: HashMap<u32, Vec<&[u8]>> = HashMap::new();
        for s in p.own(STAR) {
            stars.entry(s.file).or_default().push(p.s(s.a));
        }

        // Each class's supertypes in the project.
        let mut parents: Vec<Vec<usize>> = vec![Vec::new(); classes.len()];
        for s in p.own(SUPER) {
            let Some(&ci) = by_key.get(&key(s.file, s.n)) else { continue };
            let c = &classes[ci];
            let written = p.s(s.a);
            let import = p.s(s.b);
            let package = p.s(c.b);
            let mut candidates: Vec<Vec<u8>> = Vec::new();
            let rest = written.iter().position(|&b| b == b'.').map(|i| &written[i..]);
            if !import.is_empty() {
                // An explicit import decides the first segment.
                let mut v = import.to_vec();
                v.extend_from_slice(rest.unwrap_or(b""));
                candidates.push(v);
            } else {
                // Classes nested in the enclosing classes, innermost first; the package; star imports.
                let relative = p.s(c.a);
                let mut scope = relative;
                while let Some(i) = scope.iter().rposition(|&b| b == b'.') {
                    scope = &scope[..i];
                    candidates.push(join(package, &join(scope, written)));
                }
                candidates.push(join(package, written));
                for star in stars.get(&s.file).map(|v| v.as_slice()).unwrap_or(&[]) {
                    candidates.push(join(star, written));
                }
                if rest.is_some() {
                    candidates.push(written.to_vec());
                }
            }
            if let Some(&target) = candidates.iter().find_map(|cand| by_fq.get(cand)) {
                parents[ci].push(target);
            }
        }
        // An enum entry's body is a subclass of its enum.
        for (ci, c) in classes.iter().enumerate() {
            if c.n & F_ENTRY != 0 {
                if let Some(&owner) = by_key.get(&key(c.file, c.n >> 32)) {
                    parents[ci].push(owner);
                }
            }
        }

        // Which classes are trust managers.
        let mut state = vec![0u8; classes.len()]; // 0 unknown, 1 in progress, 2 yes, 3 no
        fn is_tm(i: usize, classes: &[Fact], parents: &[Vec<usize>], state: &mut [u8]) -> bool {
            match state[i] {
                2 => return true,
                1 | 3 => return false,
                _ => {}
            }
            state[i] = 1;
            let yes = classes[i].n & F_DIRECT != 0 || parents[i].iter().any(|&q| is_tm(q, classes, parents, state));
            state[i] = if yes { 2 } else { 3 };
            yes
        }

        let mut methods: HashMap<(u32, u32), Vec<&Fact>> = HashMap::new();
        for m in p.own(METHOD).iter().chain(p.own(DELEGATE)) {
            methods.entry(key(m.file, m.n)).or_default().push(m);
        }
        for i in 0..classes.len() {
            if !is_tm(i, classes, &parents, &mut state) {
                continue;
            }
            let c = &classes[i];
            if c.n & F_ALIAS != 0 {
                continue;
            }
            out.report(&CUSTOM_X509_TRUST_MANAGER, c, CUSTOM_MESSAGE);
            if c.n & F_INTERFACE != 0 {
                continue;
            }
            // The class and its supertypes in the project, each once.
            let mut chain = vec![i];
            let mut j = 0;
            while j < chain.len() {
                for &q in &parents[chain[j]] {
                    if !chain.contains(&q) {
                        chain.push(q);
                    }
                }
                j += 1;
            }
            for name in METHODS {
                for &k in &chain {
                    for m in methods.get(&key(classes[k].file, classes[k].off as u64)).map(|v| v.as_slice()).unwrap_or(&[]) {
                        if p.s(m.a) == name {
                            out.report(&TRUST_ALL_X509_TRUST_MANAGER, m, message(name));
                        }
                    }
                }
            }
        }
    }
}

use std::collections::HashMap;

fn join(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() {
        return b.to_vec();
    }
    let mut v = Vec::with_capacity(a.len() + 1 + b.len());
    v.extend_from_slice(a);
    v.push(b'.');
    v.extend_from_slice(b);
    v
}

fn message(name: &[u8]) -> String {
    format!(
        "`{}` is empty, which could cause insecure network traffic due to trusting arbitrary TLS/SSL certificates presented by peers",
        String::from_utf8_lossy(name)
    )
}

/// Where lint's name location of a class is: its name, else the `object` keyword.
fn class_offset(f: &KtFile, n: u32) -> u32 {
    match f.name_node(n) {
        Some(name) => f.span(name).0,
        None => f.own_token(n, T::Object).map(|t| f.tok(t).start).unwrap_or(f.span(n).0),
    }
}

fn supertype_entries<'a>(f: &'a KtFile, decl: u32) -> impl Iterator<Item = u32> + 'a {
    f.tree.child(decl, K::SuperTypeList).map(|l| f.tree.children(l)).into_iter().flatten()
}

/// The user type a supertype entry names.
fn entry_type(f: &KtFile, entry: u32) -> Option<u32> {
    f.tree.child(f.tree.child(entry, K::TypeReference)?, K::UserType)
}

/// A user type's name as written, from its first segment to its last (`a.b.C`), and its first
/// segment.
fn written_name<'a>(f: &KtFile<'a>, ty: u32) -> Option<(&'a [u8], &'a [u8])> {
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

/// A `typealias`: a name for a type, which a class may then have as a supertype. Noted as a class
/// that is no class (`F_ALIAS`): a trust manager when it names `X509TrustManager` itself, else
/// one when the type it names is.
fn type_alias(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(name) = f.name_node(n) else { return };
    let off = f.span(name).0;
    let Some(ty) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return };
    let mut flags = F_ALIAS;
    if names_type(f, ty, TRUST_MANAGER) || names_type(f, ty, EXTENDED) {
        flags |= F_DIRECT;
    } else if let Some((written, first)) = written_name(f, ty) {
        let import = imported(f, first).unwrap_or(b"");
        out.fact(SUPER, n, off, written, import, b"", off as u64);
    }
    out.fact(CLASS, n, off, f.text(name), package_name(f), b"", flags);
}

/// A `;` the parser keeps as an error node (`{ ;; }`): lint's body has no statement there.
fn is_blank(f: &KtFile, s: u32) -> bool {
    f.tree.k(s) == K::Error && f.text(s).iter().all(|b| *b == b';' || b.is_ascii_whitespace())
}

/// Whether a supertype entry names the class `fq`: by a simple name the imports resolve to it, or
/// spelled out in full.
fn names(f: &KtFile, entry: u32, fq: &str) -> bool {
    match entry_type(f, entry) {
        Some(ty) => names_type(f, ty, fq),
        None => false,
    }
}

/// Whether a user type names the class `fq`.
fn names_type(f: &KtFile, ty: u32, fq: &str) -> bool {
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
