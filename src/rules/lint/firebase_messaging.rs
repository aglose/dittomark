//! lint's `FirebaseMessagingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FirebaseMessagingDetector.java`.
//! Issues:
//! - MissingFirebaseInstanceTokenRefresh: Missing Firebase Messaging Callback (kotlin-syntactic)
//!
//! lint visits every class that inherits, directly or through other classes, from
//! `com.google.firebase.messaging.FirebaseMessagingService` (`applicableSuperClasses`), and
//! reports the class at its name unless the class itself declares a method named `onNewToken`.
//! Only the class's own methods count: a subclass of a service that implements `onNewToken` is
//! reported too (a quirk kept). Anonymous objects are classes for lint; it reports them at the
//! `object` keyword.
//!
//! greenlight has no classpath, so it follows the inheritance through the project's own Kotlin
//! classes and typealiases, resolving each supertype name the way the compiler does from source:
//! classes nested in the enclosing classes, then an explicit import (or its alias), then the
//! file's package, then `*` imports. Java sources are not parsed, so a Java class between a
//! Kotlin class and the service breaks the chain (no finding), and a supertype from a library
//! other than the service itself (a library subclass of the service) is not followed.

use crate::rules::prelude::*;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static MISSING_FIREBASE_INSTANCE_TOKEN_REFRESH: RuleMeta = RuleMeta {
    id: "MissingFirebaseInstanceTokenRefresh",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_FIREBASE_INSTANCE_TOKEN_REFRESH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SERVICE: &[u8] = b"com.google.firebase.messaging.FirebaseMessagingService";

/// A class or object (`a` = its fully qualified name, empty for an anonymous object;
/// `b` = its supertypes, as `types::encode` writes them; `c` = its simple name;
/// `n` = `HAS_ON_NEW_TOKEN`).
const CLASS: u16 = 0;
/// A typealias (`a` = its fully qualified name, `b` = its target, encoded the same way).
const ALIAS: u16 = 1;
const HAS_ON_NEW_TOKEN: u64 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        types::record(f, n, out, CLASS, ALIAS, |f, class| if declares_on_new_token(f, class) { HAS_ON_NEW_TOKEN } else { 0 });
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let classes = p.own(CLASS);
        if classes.is_empty() {
            return;
        }
        let h = types::Hierarchy::new(p, classes, p.own(ALIAS));
        for c in classes {
            if p.s(c.a) == SERVICE || c.n & HAS_ON_NEW_TOKEN != 0 {
                continue;
            }
            if h.inherits(c, SERVICE) {
                out.report(
                    &MISSING_FIREBASE_INSTANCE_TOKEN_REFRESH,
                    c,
                    "Apps that use Firebase Cloud Messaging should implement `onNewToken()` in order to observe token changes",
                );
            }
        }
    }
}

/// Whether `UClass.getMethods()` has a method named `onNewToken`: the light class's methods go by
/// their JVM names (measured with lint): a function's `@JvmName` (an `internal` one's name is
/// mangled to `onNewToken$module` without it, unless it is `@PublishedApi`), a property accessor's `@JvmName` (on the accessor
/// or as `@get:`/`@set:` on the property), and the static twins of a companion object's
/// `@JvmStatic` members. A property named `onNewToken` (its getter is `getOnNewToken`) does not
/// count.
fn declares_on_new_token(f: &KtFile, class: u32) -> bool {
    let has = |m: u32, statics_only: bool| -> bool {
        match f.tree.k(m) {
            K::Fun => {
                if statics_only && !f.has_annotation(m, &[b"JvmStatic"]) {
                    return false;
                }
                match jvm_name(f, m, None) {
                    Some(name) => name == b"onNewToken",
                    None => f.name(m) == Some(b"onNewToken") && (!f.has_modifier(m, Soft::Internal) || f.has_annotation(m, &[b"PublishedApi"])),
                }
            }
            K::Property => {
                if statics_only && !f.has_annotation(m, &[b"JvmStatic"]) {
                    return false;
                }
                [b"get" as &[u8], b"set"].iter().any(|t| jvm_name(f, m, Some(t)) == Some(b"onNewToken"))
                    || f.tree.children(m).any(|a| f.tree.k(a) == K::PropertyAccessor && jvm_name(f, a, None) == Some(b"onNewToken"))
            }
            _ => false,
        }
    };
    members(f, class).any(|m| {
        has(m, false) || (f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m) && members(f, m).any(|c| has(c, true)))
    })
}

/// The string a `@JvmName("…")` on a declaration gives, with the use-site target `target`
/// (`@get:JvmName`) or none.
fn jvm_name<'a>(f: &KtFile<'a>, decl: u32, target: Option<&[u8]>) -> Option<&'a [u8]> {
    f.annotations(decl).find_map(|a| {
        if f.annotation_name(a) != b"JvmName" {
            return None;
        }
        let r = f.tok_range(a);
        let site = (r.end > r.start + 2 && f.tok(r.start + 2).kind == T::Colon).then(|| f.tok_text(r.start + 1));
        if site != target {
            return None;
        }
        let arg = value_args(f, a).next().and_then(|v| arg_expression(f, v))?;
        plain_string(f, arg)
    })
}

/// Classes, their supertypes as the source names them, and inheritance across the project.
pub(crate) mod types {
    use super::*;

    /// Record a class, object or typealias: where lint reports it (its name; an anonymous
    /// object's `object` keyword), its fully qualified name and its supertypes' candidate names.
    pub fn record(f: &KtFile, n: u32, out: &mut Sink, class_tag: u16, alias_tag: u16, flags: impl Fn(&KtFile, u32) -> u64) {
        let mut fq = Vec::new();
        let named = qualified_name(f, n, &mut fq);
        let mut sup = Vec::new();
        let ctx = Ctx::new(f, n);
        if f.tree.k(n) == K::TypeAlias {
            if !named {
                return;
            }
            if let Some(t) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) {
                ctx.encode(f, t, &mut sup);
            }
            let at = f.name_node(n).unwrap_or(n);
            out.fact(alias_tag, n, f.span(at).0, &fq, &sup, b"", 0);
            return;
        }
        if let Some(list) = f.tree.child(n, K::SuperTypeList) {
            for e in f.tree.children(list) {
                let Some(t) = f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { continue };
                if !sup.is_empty() {
                    sup.push(b'\n');
                }
                ctx.encode(f, t, &mut sup);
            }
        }
        let bits = flags(f, n);
        // lint's name location: the name, else (an anonymous object, a companion without a
        // name) the `object` keyword, after any modifiers.
        let at = match f.name_node(n) {
            Some(name) => f.span(name).0,
            None => f.own_token(n, T::Object).map_or(f.span(n).0, |t| f.tok(t).start),
        };
        if !named {
            fq.clear();
        }
        // The simple name (`nameFromSource`): `Companion` for a companion object without one,
        // empty for an anonymous object.
        let simple = match f.name(n) {
            Some(name) => name,
            None if f.tree.k(n) == K::ObjectDeclaration && is_companion(f, n) => b"Companion",
            None => b"",
        };
        out.fact(class_tag, n, at, &fq, &sup, simple, bits);
    }

    /// The fully qualified name of a declaration: package, enclosing classes, name. False for an
    /// anonymous object or a declaration inside a function (never named as a supertype from
    /// another file; its candidates still resolve against the project).
    fn qualified_name(f: &KtFile, n: u32, out: &mut Vec<u8>) -> bool {
        let mut parts: Vec<&[u8]> = Vec::new();
        let mut cur = n;
        let mut ok = true;
        loop {
            match f.tree.k(cur) {
                K::Class | K::ObjectDeclaration | K::TypeAlias => match f.name(cur) {
                    Some(name) => parts.push(name),
                    None => {
                        // A companion object without a name is `Companion`.
                        if f.tree.k(cur) == K::ObjectDeclaration && is_companion(f, cur) {
                            parts.push(b"Companion");
                        } else {
                            ok = false;
                        }
                    }
                },
                K::Fun | K::Lambda | K::PropertyAccessor | K::ObjectLiteral => ok = false,
                K::File => break,
                _ => {}
            }
            match f.tree.parent_of(cur) {
                Some(p) => cur = p,
                None => break,
            }
        }
        let pkg = package_name(f);
        out.extend_from_slice(pkg);
        for p in parts.iter().rev() {
            if !out.is_empty() {
                out.push(b'.');
            }
            out.extend_from_slice(p);
        }
        ok
    }

    /// What a file says about how a name resolves.
    struct Ctx {
        /// Fully qualified names of the enclosing classes, innermost first.
        outer: Vec<Vec<u8>>,
    }

    impl Ctx {
        fn new(f: &KtFile, n: u32) -> Ctx {
            let mut outer = Vec::new();
            let mut cur = f.tree.parent_of(n);
            while let Some(c) = cur {
                if matches!(f.tree.k(c), K::Class | K::ObjectDeclaration) {
                    let mut fq = Vec::new();
                    if qualified_name(f, c, &mut fq) {
                        outer.push(fq);
                    }
                }
                cur = f.tree.parent_of(c);
            }
            Ctx { outer }
        }

        /// A supertype as its candidate fully qualified names, best first, separated by spaces,
        /// each led by its kind: `D` definitive (an explicit import: it is that or nothing),
        /// `O` a class nested in an enclosing class, `C` a candidate from the package or a `*`
        /// import (each taken if the project declares it, or it is the class looked for; a `C`
        /// that Java code may declare stops the search, as greenlight cannot tell). Backticks are
        /// dropped from imports as from the written name. A candidate an aliased import names
        /// is hidden (`import a.Foo as Bar`: `Foo` is no longer `a.Foo` through the package or
        /// `import a.*`, measured with lint).
        fn encode(&self, f: &KtFile, user_type: u32, out: &mut Vec<u8>) {
            let mut path = Vec::new();
            user_type_path(f, user_type, &mut path);
            if path.is_empty() {
                return;
            }
            let first_end = path.iter().position(|&b| b == b'.').unwrap_or(path.len());
            let (first, rest) = path.split_at(first_end);
            let put = |kind: u8, prefix: &[u8], name: &[u8], out: &mut Vec<u8>| {
                if out.last().is_some_and(|&b| b != b'\n') {
                    out.push(b' ');
                }
                out.push(kind);
                out.extend_from_slice(prefix);
                if !prefix.is_empty() {
                    out.push(b'.');
                }
                out.extend_from_slice(name);
            };
            for o in &self.outer {
                put(b'O', o, &path, out);
            }
            if let Some(i) = imports(f).find(|i| !i.star && unquoted(i.local_name()) == first) {
                let mut full = unquoted_path(i.path);
                full.extend_from_slice(rest);
                put(b'D', b"", &full, out);
                return;
            }
            if first_end < path.len() {
                // Written qualified: a fully qualified name, or one relative to the package.
                put(b'C', b"", &path, out);
            }
            let hidden = |prefix: &[u8]| {
                imports(f).any(|i| {
                    if i.star || i.alias.is_none() {
                        return false;
                    }
                    let p = unquoted_path(i.path);
                    p.len() == prefix.len() + 1 + first.len() && p.starts_with(prefix) && p[prefix.len()] == b'.' && p.ends_with(first)
                })
            };
            let pkg = package_name(f);
            if !hidden(pkg) {
                put(b'C', pkg, &path, out);
            }
            for i in imports(f).filter(|i| i.star) {
                let star = unquoted_path(i.path);
                if !hidden(&star) {
                    put(b'C', &star, &path, out);
                }
            }
        }
    }

    fn unquoted(t: &[u8]) -> &[u8] {
        if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
            &t[1..t.len() - 1]
        } else {
            t
        }
    }

    /// An import path with each segment's backticks dropped.
    fn unquoted_path(p: &[u8]) -> Vec<u8> {
        p.iter().copied().filter(|&b| b != b'`').collect()
    }

    /// The dotted name of a user type, without type arguments: `a.b.C` of `a.b.C<Int>`.
    fn user_type_path(f: &KtFile, ut: u32, out: &mut Vec<u8>) {
        for c in f.tree.children(ut) {
            match f.tree.k(c) {
                K::UserType => user_type_path(f, c, out),
                K::NameRef => {
                    if !out.is_empty() {
                        out.push(b'.');
                    }
                    let t = f.text(c);
                    if t.len() >= 2 && t[0] == b'`' {
                        out.extend_from_slice(&t[1..t.len() - 1]);
                    } else {
                        out.extend_from_slice(t);
                    }
                }
                _ => {}
            }
        }
    }

    pub struct Hierarchy<'p, 'a> {
        p: &'p Project<'a>,
        classes: HashMap<&'p [u8], &'p Fact>,
        aliases: HashMap<&'p [u8], &'p Fact>,
    }

    impl<'p, 'a> Hierarchy<'p, 'a> {
        pub fn new(p: &'p Project<'a>, classes: &'p [Fact], aliases: &'p [Fact]) -> Self {
            let mut c = HashMap::new();
            for fact in classes {
                let fq = p.s(fact.a);
                if !fq.is_empty() {
                    c.entry(fq).or_insert(fact);
                }
            }
            let mut a = HashMap::new();
            for fact in aliases {
                a.entry(p.s(fact.a)).or_insert(fact);
            }
            Hierarchy { p, classes: c, aliases: a }
        }

        /// The project class with this fully qualified name (the first one noted).
        pub fn class(&self, fq: &[u8]) -> Option<&'p Fact> {
            self.classes.get(fq).copied()
        }

        /// Whether a class inherits, through any number of project classes and typealiases,
        /// from the class `target` (lint's `inheritsFrom(…, strict = false)` on its supertypes).
        pub fn inherits(&self, class: &Fact, target: &[u8]) -> bool {
            self.inherits_any(class, &[target])
        }

        /// `inherits` for any of several classes.
        pub fn inherits_any(&self, class: &Fact, targets: &[&[u8]]) -> bool {
            let mut seen = Vec::new();
            self.supers_inherit(self.p.s(class.b), targets, &mut seen, 0)
        }

        fn supers_inherit(&self, supers: &'p [u8], targets: &[&[u8]], seen: &mut Vec<&'p [u8]>, depth: u32) -> bool {
            if depth > 64 {
                return false;
            }
            for sup in supers.split(|&b| b == b'\n') {
                if let Some(fq) = self.resolve(sup, targets, depth) {
                    if targets.contains(&fq) {
                        return true;
                    }
                    if seen.contains(&fq) {
                        continue;
                    }
                    seen.push(fq);
                    if let Some(c) = self.classes.get(fq) {
                        if self.supers_inherit(self.p.s(c.b), targets, seen, depth + 1) {
                            return true;
                        }
                    }
                }
            }
            false
        }

        /// The class an encoded supertype names, following typealiases.
        fn resolve(&self, sup: &'p [u8], targets: &[&[u8]], depth: u32) -> Option<&'p [u8]> {
            if depth > 64 {
                return None;
            }
            for cand in sup.split(|&b| b == b' ') {
                let Some((&kind, fq)) = cand.split_first() else { continue };
                if let Some(a) = self.aliases.get(fq) {
                    return self.resolve(self.p.s(a.b), targets, depth + 1);
                }
                if targets.contains(&fq) || self.classes.contains_key(fq) {
                    return Some(fq);
                }
                if kind == b'D' {
                    return Some(fq);
                }
                if kind == b'C' && self.p.java_may_declare(fq) {
                    return None;
                }
            }
            None
        }
    }
}
