//! lint's `CredentialManagerSignInWithGoogleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerSignInWithGoogleDetector.kt`.
//! Issues:
//! - CredentialManagerSignInWithGoogle: Misuse of Sign in with Google API (kotlin-syntactic)
//!
//! lint notes every reference to the `:googleid` classes `GetGoogleIdOption` and
//! `GetSignInWithGoogleOption` (package `com.google.android.libraries.identity.googleid`), and
//! whether any call to `createFrom` of `GoogleIdTokenCredential` (or of its companion) exists
//! anywhere in the project. If none does, it reports every reference, at the name.
//!
//! A reference is a simple name in an expression: a receiver (`GetGoogleIdOption.Builder()`),
//! a constructor call's callee, the companion as a value, before `::class` or `::member`, or the
//! last segment of a fully qualified name. Types (`val o: GetGoogleIdOption`, `is …`), imports
//! and a constructor reference (`::GetGoogleIdOption`) are not references to UAST. An import
//! alias of either class counts too: lint matches the alias against the original name.
//!
//! What greenlight decides from source: a simple name refers to the class by the file's imports
//! (`refers_to`); a qualified one by being spelled out from the package. `createFrom` is the one
//! of `GoogleIdTokenCredential` when its receiver names that class (or its `Companion`) the same
//! way, or, called without a receiver, when the file imports the function itself or imports
//! `GoogleIdTokenCredential` (the implicit receiver of `with(GoogleIdTokenCredential) { … }`;
//! lint resolves it, greenlight takes the import as the sign, which can only make it report less).
//!
//! lint skips the report when the project it checks is a library module; greenlight has no build
//! model to tell, and reports. Java sources are not parsed by greenlight, so a `createFrom` call
//! made only from Java is not seen: this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CREDENTIAL_MANAGER_SIGN_IN_WITH_GOOGLE: RuleMeta = RuleMeta {
    id: "CredentialManagerSignInWithGoogle",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_MANAGER_SIGN_IN_WITH_GOOGLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PACKAGE: [&[u8]; 6] = [b"com", b"google", b"android", b"libraries", b"identity", b"googleid"];
const OPTIONS: [(&[u8], &str); 2] = [
    (b"GetGoogleIdOption", "com.google.android.libraries.identity.googleid.GetGoogleIdOption"),
    (b"GetSignInWithGoogleOption", "com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption"),
];
const CREDENTIAL: &str = "com.google.android.libraries.identity.googleid.GoogleIdTokenCredential";

/// A reference to one of the option classes.
const REF: u16 = 1;
/// A call to `GoogleIdTokenCredential.createFrom`.
const CREATE_FROM: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// References through an import alias of an option class.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            if !OPTIONS.iter().any(|(_, fq)| i.path == fq.as_bytes()) {
                continue;
            }
            for n in 0..f.tree.len() as u32 {
                if f.tree.k(n) == K::NameRef && f.text(n) == alias && is_reference(f, n) && !is_selector(f, n) {
                    out.fact(REF, n, f.span(n).0, b"", b"", b"", 0);
                }
            }
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::NameRef, K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Call {
            if callee_name(f, n) == Some(b"createFrom") && is_credential_create_from(f, n) {
                out.fact(CREATE_FROM, n, f.span(n).0, b"", b"", b"", 0);
            }
            return;
        }
        let text = f.text(n);
        let Some(&(_, fq)) = OPTIONS.iter().find(|(name, _)| *name == text) else { return };
        if !is_reference(f, n) {
            return;
        }
        let resolves = match qualifier(f, n) {
            Some(receiver) => is_chain(f, receiver, &PACKAGE),
            None => !is_selector(f, n) && refers_to(f, text, fq),
        };
        if resolves {
            out.fact(REF, n, f.span(n).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !p.own(CREATE_FROM).is_empty() {
            return;
        }
        for r in p.own(REF) {
            out.report(
                &CREDENTIAL_MANAGER_SIGN_IN_WITH_GOOGLE,
                r,
                "Use of `:googleid` classes without use of `GoogleIdTokenCredential.createFrom`",
            );
        }
    }
}

/// Whether a name is a reference expression to UAST: not part of a type, a constructor
/// reference's name, or an argument's name.
fn is_reference(f: &KtFile, n: u32) -> bool {
    let Some(parent) = f.tree.parent_of(n) else { return false };
    match f.tree.k(parent) {
        K::UserType | K::ValueArgumentName | K::LabelQualifier => false,
        // `::GetGoogleIdOption` names a constructor; `GetGoogleIdOption::createFrom` has a receiver.
        K::CallableRef => f.tree.last_child(parent) != Some(n),
        _ => true,
    }
}

/// The receiver of a qualified expression whose selector is `n`.
fn qualifier(f: &KtFile, n: u32) -> Option<u32> {
    let parent = f.tree.parent_of(n)?;
    if !matches!(f.tree.k(parent), K::DotQualified | K::SafeQualified) {
        return None;
    }
    let (receiver, selector) = qualified_parts(f, parent)?;
    (selector == n).then_some(receiver)
}

fn is_selector(f: &KtFile, n: u32) -> bool {
    qualifier(f, n).is_some()
}

/// Whether a `createFrom(…)` call is `GoogleIdTokenCredential[.Companion].createFrom`.
fn is_credential_create_from(f: &KtFile, call: u32) -> bool {
    let Some(receiver) = qualifier(f, call) else {
        return refers_to(f, b"createFrom", "com.google.android.libraries.identity.googleid.GoogleIdTokenCredential.Companion.createFrom")
            || refers_to(f, b"createFrom", "com.google.android.libraries.identity.googleid.GoogleIdTokenCredential.createFrom")
            || has_import(f, CREDENTIAL);
    };
    let receiver = match f.tree.k(receiver) {
        K::DotQualified => match qualified_parts(f, receiver) {
            Some((inner, sel)) if f.tree.k(sel) == K::NameRef && f.text(sel) == b"Companion" => inner,
            _ => receiver,
        },
        _ => receiver,
    };
    match f.tree.k(receiver) {
        K::NameRef => refers_to(f, f.text(receiver), CREDENTIAL),
        K::DotQualified => match qualified_parts(f, receiver) {
            Some((pkg, sel)) => f.tree.k(sel) == K::NameRef && f.text(sel) == b"GoogleIdTokenCredential" && is_chain(f, pkg, &PACKAGE),
            None => false,
        },
        _ => false,
    }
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
