//! lint's `IgnoreWithoutReasonDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IgnoreWithoutReasonDetector.kt`.
//! Issues:
//! - IgnoreWithoutReason: @Ignore without Reason (kotlin-syntactic)
//!
//! lint visits every `org.junit.Ignore` annotation (a DEFINITION usage: each `UAnnotation` its
//! walk meets), skips one on a companion object, and reports at the annotation unless its `value`
//! evaluates (`ConstantEvaluator`) to a string that is not blank and not `"TODO"`, or, with the
//! option `allow-comments` (default true), a comment is adjacent to the annotation: its next PSI
//! sibling, past white space without a line break, or its previous sibling (the previous sibling
//! of its parent when it is the first child), past white space without a blank line.
//!
//! What greenlight decides from source:
//! - the annotation is `org.junit.Ignore` by the file's imports (or an alias), or written in full;
//! - the value: a string literal (escapes decoded), a template or `+` of strings, a reference to a
//!   `const val` of the same file (top level, or in an object or companion, by simple or
//!   `Object.NAME` name); a collection literal is not a string. Anything else (a constant from
//!   another file, a number) is left undecided and not reported;
//! - where it is: classes, interfaces, enum and annotation classes, objects that are not companions
//!   (nor object literals), named functions (local ones included), constructors and property
//!   accessors. lint also visits `@Ignore` placed where `org.junit.Ignore` (targets METHOD and
//!   TYPE) does not compile: on properties, parameters, local variables, enum entries, annotated
//!   expressions, or with a use-site target (`@get:Ignore`); there UAST shows it zero, one or two
//!   times depending on the place, so those are not reported.
//! - Quirk kept: a `@JvmStatic` function of a companion object appears twice in UAST (in the
//!   companion and as a static method of the outer class), so lint reports it twice.
//!
//! The `allow-comments` option is read by lint from `lint.xml`; greenlight's configuration does not
//! carry lint options, so the default (true) is used.
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static IGNORE_WITHOUT_REASON: RuleMeta = RuleMeta {
    id: "IgnoreWithoutReason",
    origin: Origin::Lint,
    set: "Testing",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&IGNORE_WITHOUT_REASON];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MESSAGE: &str = "Test is ignored without giving any explanation";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::AnnotationEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !names_class(f, n, "org.junit.Ignore") || has_use_site_target(f, n) {
            return;
        }
        let Some(parent) = f.tree.parent_of(n) else { return };
        let list = match f.tree.k(parent) {
            K::ModifierList => parent,
            K::Annotation => match f.tree.parent_of(parent) {
                Some(l) if f.tree.k(l) == K::ModifierList => l,
                _ => return,
            },
            _ => return,
        };
        let Some(owner) = f.tree.parent_of(list) else { return };
        let mut times = 1;
        match f.tree.k(owner) {
            K::Class | K::SecondaryConstructor | K::PrimaryConstructor | K::PropertyAccessor => {}
            K::ObjectDeclaration => {
                if is_companion(f, owner) || f.tree.parent_of(owner).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
                    return;
                }
            }
            K::Fun => {
                if f.name_node(owner).is_none() {
                    return;
                }
                // A @JvmStatic function of a companion is also a static method of the outer class.
                if f.has_annotation(owner, &[b"JvmStatic"]) && in_companion(f, owner) {
                    times = 2;
                }
            }
            _ => return,
        }

        // The value, if lint's ConstantEvaluator can be followed.
        let args: Vec<u32> = value_args(f, n).collect();
        let described = match args.as_slice() {
            [] => false,
            [a] => {
                if let Some(name) = f.tree.child(*a, K::ValueArgumentName) {
                    if f.text(name) != b"value" {
                        return;
                    }
                }
                let Some(e) = arg_expression(f, *a) else { return };
                match eval(f, e, 0) {
                    Some(Value::Str(s)) => s != "TODO" && !s.chars().all(java::kotlin_is_whitespace),
                    Some(Value::Other) => false,
                    None => return,
                }
            }
            _ => return,
        };
        if described || has_comment(f, n, parent) {
            return;
        }
        for _ in 0..times {
            out.report(&IGNORE_WITHOUT_REASON, n, f.span(n).0, MESSAGE);
        }
    }
}

/// Whether an annotation entry has a use-site target (`@get:Ignore`).
fn has_use_site_target(f: &KtFile, entry: u32) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return true };
    f.tok_range(entry).take_while(|&t| t < f.tree.tok_start[ty as usize]).any(|t| f.tok(t).kind == T::Colon)
}

fn in_companion(f: &KtFile, fun: u32) -> bool {
    let Some(body) = f.tree.parent_of(fun) else { return false };
    if f.tree.k(body) != K::ClassBody {
        return false;
    }
    f.tree.parent_of(body).is_some_and(|o| f.tree.k(o) == K::ObjectDeclaration && is_companion(f, o))
}

/// Whether an annotation entry names the class `fq`: by a simple name the imports resolve to it,
/// or spelled out in full.
fn names_class(f: &KtFile, entry: u32, fq: &str) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return false };
    let Some(user) = f.tree.child(ty, K::UserType) else { return false };
    if f.tree.child(user, K::TypeArgumentList).is_some() {
        return false;
    }
    match f.tree.child(user, K::UserType) {
        None => f.tree.child(user, K::NameRef).is_some_and(|n| refers_to(f, f.text(n), fq)),
        Some(_) => {
            let mut parts = fq.as_bytes().rsplit(|&b| b == b'.');
            let mut t = Some(user);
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

/// lint's `hasComment`: the annotation's next sibling, past white space without a line break, is
/// a comment; or its previous sibling (its parent's, when it has none), past white space without a
/// blank line, is one.
fn has_comment(f: &KtFile, entry: u32, parent: u32) -> bool {
    let comments = &f.lexed.comments;
    let (start, end) = f.span(entry);
    let (pstart, pend) = f.span(parent);
    // Next sibling: a comment inside the parent, separated by blanks only.
    let i = comments.partition_point(|c| c.start < end);
    if let Some(c) = comments.get(i) {
        if c.start < pend && f.src[end as usize..c.start as usize].iter().all(|&b| b == b' ' || b == b'\t') {
            return true;
        }
    }
    // Previous sibling: within the parent, or (for the first child) before the parent within
    // the grandparent, whose PSI text starts at the comments bound to it.
    let (from, lo) = if start > pstart {
        (start, pstart)
    } else {
        let Some(g) = f.tree.parent_of(parent) else { return false };
        let gstart = match f.tree.k(g) {
            K::ModifierList => f.span(g).0,
            _ => psi_start(f, g),
        };
        (pstart, gstart)
    };
    let j = comments.partition_point(|c| c.end <= from);
    if j == 0 {
        return false;
    }
    let c = &comments[j - 1];
    if c.start < lo {
        return false;
    }
    let gap = &f.src[c.end as usize..from as usize];
    gap.iter().all(|b| b.is_ascii_whitespace()) && !contains(gap, b"\n\n")
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

enum Value {
    Str(String),
    /// A constant that is not a string.
    Other,
}

/// lint's ConstantEvaluator, as far as the source decides it; `None` where it cannot be followed.
fn eval(f: &KtFile, e: u32, depth: u32) -> Option<Value> {
    if depth > 8 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let mut s = String::new();
            for entry in f.tree.children(e) {
                match f.tree.k(entry) {
                    K::LiteralStringEntry => s.push_str(std::str::from_utf8(f.text(entry)).ok()?),
                    K::EscapeStringEntry => s.push(unescape(f.text(entry))?),
                    K::ShortTemplateEntry => {
                        let name = &f.text(entry)[1..];
                        match resolve_const(f, None, name, e, depth)? {
                            Value::Str(v) => s.push_str(&v),
                            Value::Other => return None,
                        }
                    }
                    K::LongTemplateEntry => {
                        let inner = f.tree.first_child(entry)?;
                        match eval(f, inner, depth + 1)? {
                            Value::Str(v) => s.push_str(&v),
                            Value::Other => return None,
                        }
                    }
                    _ => return None,
                }
            }
            Some(Value::Str(s))
        }
        K::Binary => {
            if f.op_kind(e) != T::Plus {
                return None;
            }
            let mut kids = f.tree.children(e);
            let l = kids.next()?;
            let r = f.tree.last_child(e)?;
            match (eval(f, l, depth + 1)?, eval(f, r, depth + 1)?) {
                (Value::Str(a), Value::Str(b)) => Some(Value::Str(a + &b)),
                _ => None,
            }
        }
        K::NameRef => resolve_const(f, None, f.text(e), e, depth),
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if f.tree.k(recv) != K::NameRef || f.tree.k(sel) != K::NameRef {
                return None;
            }
            resolve_const(f, Some(f.text(recv)), f.text(sel), e, depth)
        }
        K::CollectionLiteral => Some(Value::Other),
        _ => None,
    }
}

fn unescape(t: &[u8]) -> Option<char> {
    match t {
        b"\\t" => Some('\t'),
        b"\\b" => Some('\u{8}'),
        b"\\n" => Some('\n'),
        b"\\r" => Some('\r'),
        b"\\'" => Some('\''),
        b"\\\"" => Some('"'),
        b"\\\\" => Some('\\'),
        b"\\$" => Some('$'),
        _ if t.len() == 6 && t.starts_with(b"\\u") => {
            let v = u32::from_str_radix(std::str::from_utf8(&t[2..]).ok()?, 16).ok()?;
            char::from_u32(v)
        }
        _ => None,
    }
}

/// The value of a `const val` of this file: `NAME` (in an enclosing object or companion, innermost
/// first, else at the top level) or `Holder.NAME` (a top-level object, or a top-level class's
/// companion). An explicit import of the name means it comes from elsewhere.
fn resolve_const(f: &KtFile, holder: Option<&[u8]>, name: &[u8], at: u32, depth: u32) -> Option<Value> {
    let decl = match holder {
        None => {
            if imported(f, name).is_some() {
                return None;
            }
            let mut found = None;
            let mut p = f.tree.parent_of(at);
            while let Some(a) = p {
                if matches!(f.tree.k(a), K::Class | K::ObjectDeclaration) {
                    if let Some(d) = const_in(f, a, name) {
                        found = Some(d);
                        break;
                    }
                }
                p = f.tree.parent_of(a);
            }
            match found {
                Some(d) => d,
                None => f.tree.children(0).find(|&d| is_const_named(f, d, name))?,
            }
        }
        Some(h) => {
            if imported(f, h).is_some() {
                return None;
            }
            let c = f.tree.children(0).find(|&d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration) && f.name(d) == Some(h))?;
            const_in(f, c, name)?
        }
    };
    eval(f, initializer(f, decl)?, depth + 1)
}

/// A `const val` named `name` in an object, or in a class's companion object.
fn const_in(f: &KtFile, class: u32, name: &[u8]) -> Option<u32> {
    if f.tree.k(class) == K::ObjectDeclaration {
        if let Some(d) = members(f, class).find(|&d| is_const_named(f, d, name)) {
            return Some(d);
        }
    }
    for m in members(f, class) {
        if f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m) {
            if let Some(d) = members(f, m).find(|&d| is_const_named(f, d, name)) {
                return Some(d);
            }
        }
    }
    None
}

fn is_const_named(f: &KtFile, d: u32, name: &[u8]) -> bool {
    f.tree.k(d) == K::Property && f.has_modifier(d, Soft::Const) && f.name(d) == Some(name)
}
