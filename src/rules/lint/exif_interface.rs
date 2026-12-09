//! lint's `ExifInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ExifInterfaceDetector.java`.
//! Issues:
//! - ExifInterface: Using android.media.ExifInterface (kotlin-syntactic)
//!
//! The detector reports every use of the framework's `android.media.ExifInterface` that UAST shows
//! it as a reference to the class (or to one of its members, through an import):
//!
//! - an import of the class, of one of its members, or of all its members (`.*`), at the
//!   imported name (`android.…`);
//! - a constructor call whose callee is spelled `ExifInterface` (an alias does not count: the
//!   detector compares the identifier), at the call, or at the qualified expression around it
//!   (`android.media.ExifInterface(p)` from `android`);
//! - a qualified reference whose selector is the name `ExifInterface` (`android.media.ExifInterface`,
//!   also before `::class` or `::member`), at the outermost qualified expression around it.
//!
//! Type references (`val e: android.media.ExifInterface`) are never reported in Kotlin: the
//! detector reads them from the Java PSI of a variable, which a Kotlin variable does not give.
//! The location climbs from the reference through every parent that is a reference expression
//! (qualified expressions and callable references), as lint's `replace` does; only the start of
//! that range is reported, and it moves only when the reference is a selector.
//!
//! What greenlight decides from names: a simple name refers to `android.media.ExifInterface` by the
//! file's imports (`refers_to`); a qualified one by being spelled out from `android.media`. An
//! imported member (`import android.media.ExifInterface.TAG_MAKE`) is taken to exist, as it does
//! in code that compiles (lint reports only members it resolves).
//!
//! The message names the replacement class: `android.support.media.ExifInterface` when the old
//! support library is on the classpath, else `androidx.exifinterface.media.ExifInterface`. greenlight
//! cannot see the classpath and gives the AndroidX name (the support library is long retired).
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static EXIF_INTERFACE: RuleMeta = RuleMeta {
    id: "ExifInterface",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXIF_INTERFACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MESSAGE: &str = "Avoid using `android.media.ExifInterface`; use `androidx.exifinterface.media.ExifInterface` instead";
const OLD: &[u8] = b"android.media.ExifInterface";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective, K::Call, K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::ImportDirective => import(f, n, out),
            K::Call => {
                if callee_name(f, n) != Some(b"ExifInterface") {
                    return;
                }
                let parent = f.tree.parent_of(n).unwrap_or(0);
                let resolves = match f.tree.k(parent) {
                    K::DotQualified | K::SafeQualified if qualified_parts(f, parent).map(|(_, s)| s) == Some(n) => {
                        let receiver = qualified_parts(f, parent).map(|(r, _)| r).unwrap_or(n);
                        is_chain(f, receiver, &[b"android", b"media"])
                    }
                    _ => !is_shadowed_exif(f, n) && refers_to(f, b"ExifInterface", "android.media.ExifInterface"),
                };
                if resolves {
                    report(f, n, out);
                }
            }
            _ => {
                if f.tree.ancestor(n, &[K::ImportDirective, K::PackageDirective]).is_some() {
                    return;
                }
                let Some((receiver, selector)) = qualified_parts(f, n) else { return };
                if f.tree.k(selector) == K::NameRef && f.text(selector) == b"ExifInterface" && is_chain(f, receiver, &[b"android", b"media"]) {
                    report(f, n, out);
                }
            }
        }
    }
}

/// Whether a local/member/top-level declaration named `ExifInterface` shadows `android.media.ExifInterface`.
fn is_shadowed_exif(f: &KtFile, call: u32) -> bool {
    if f.tree.children(0).any(|d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration | K::Fun | K::TypeAlias) && f.name(d) == Some(b"ExifInterface")) {
        return true;
    }
    let mut cur = call;
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                for s in f.tree.children(a) {
                    if s == cur {
                        break;
                    }
                    if matches!(f.tree.k(s), K::Fun | K::Property | K::Class | K::ObjectDeclaration) && f.name(s) == Some(b"ExifInterface") {
                        return true;
                    }
                }
            }
            K::ClassBody => {
                for m in f.tree.children(a) {
                    if matches!(f.tree.k(m), K::Fun | K::Property | K::Class | K::ObjectDeclaration) && f.name(m) == Some(b"ExifInterface") {
                        return true;
                    }
                }
            }
            _ => {}
        }
        cur = a;
        p = f.tree.parent_of(a);
    }
    false
}

/// `import android.media.ExifInterface`, `….ExifInterface.*`, `….ExifInterface.MEMBER [as X]`.
fn import(f: &KtFile, n: u32, out: &mut Sink) {
    let r = f.tok_range(n);
    if r.len() < 2 {
        return;
    }
    let first = r.start + 1;
    let start = f.tok(first).start;
    let mut end = f.tok(first).end;
    let mut i = first + 1;
    while i < r.end {
        match f.tok(i).kind {
            T::Dot | T::Mul => {}
            T::As => break,
            _ => end = f.tok(i).end,
        }
        i += 1;
    }
    let path = &f.src[start as usize..end as usize];
    let Some(rest) = path.strip_prefix(OLD) else { return };
    // The class itself (also `.*`), or one member of it.
    let member = match rest {
        [] => true,
        [b'.', m @ ..] => !m.is_empty() && !m.contains(&b'.'),
        _ => false,
    };
    if member {
        out.report(&EXIF_INTERFACE, n, start, MESSAGE);
    }
}

/// Report at the outermost reference expression around `n` (lint's `replace`).
fn report(f: &KtFile, n: u32, out: &mut Sink) {
    let mut at = n;
    while let Some(p) = f.tree.parent_of(at) {
        match f.tree.k(p) {
            K::DotQualified | K::SafeQualified | K::CallableRef => at = p,
            _ => break,
        }
    }
    out.report(&EXIF_INTERFACE, n, f.span(at).0, MESSAGE);
}

/// Whether `n` is the qualified name `a.b.c` given as segments.
fn is_chain(f: &KtFile, n: u32, segments: &[&[u8]]) -> bool {
    match segments {
        [] => false,
        [one] => f.tree.k(n) == K::NameRef && f.text(n) == *one,
        [rest @ .., last] => {
            if f.tree.k(n) != K::DotQualified {
                return false;
            }
            let Some((r, s)) = qualified_parts(f, n) else { return false };
            f.tree.k(s) == K::NameRef && f.text(s) == *last && is_chain(f, r, rest)
        }
    }
}
