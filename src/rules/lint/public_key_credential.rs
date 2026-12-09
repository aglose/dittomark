//! lint's `PublicKeyCredentialDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PublicKeyCredentialDetector.kt`.
//! Issues:
//! - PublicKeyCredential: Creating public key credential (kotlin-semantic)
//!
//! Reports constructor calls of `androidx.credentials.CreatePublicKeyCredentialRequest` when the
//! module depends on `androidx.credentials:credentials-play-services-auth` (via `.greenlight/model`
//! `Model::depends_on`), the main project's `minSdk < 28`, and the call is not guarded by an API
//! 28+ version check (`api::effective_min_at`). Stays silent without `.greenlight/model` or when
//! the dependency/SDK level is unknown.

use super::api::effective_min_at;
use super::foreground_service_permission::{mains, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static PUBLIC_KEY_CREDENTIAL: RuleMeta = RuleMeta {
    id: "PublicKeyCredential",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PUBLIC_KEY_CREDENTIAL];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CREATE_REQ_FQ: &str = "androidx.credentials.CreatePublicKeyCredentialRequest";
const PLAY_AUTH_ARTIFACT: &str = "androidx.credentials:credentials-play-services-auth";
const MSG: &str = "PublicKeyCredential is only supported from Android 9 (API level 28) and higher";

const CREATE_CRED_CALL: u16 = 1;

#[derive(Default)]
pub struct Check;

fn call_location_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn min_of(p: &Project, main: u32) -> Option<u32> {
    if main == CLI {
        return Some(if p.min_sdk_known { p.min_sdk } else { 1 });
    }
    p.module_info
        .get(main as usize)
        .and_then(|mi| mi.min_sdk)
        .or_else(|| p.min_sdk_known.then_some(p.min_sdk))
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let has_alias = tree
            .child(0, K::ImportList)
            .is_some_and(|l| tree.children(l).any(|d| tree.child(d, K::Name).is_some()));
        if !has_alias && f.text_str(callee_node).trim_matches('`') != "CreatePublicKeyCredentialRequest" {
            return;
        }
        let is_ctor = cx.for_all_callees(call, |_, callee| {
            Some(callee.sig.kind == SigKind::Ctor && &*callee.sig.owner == CREATE_REQ_FQ)
        });
        if is_ctor != Some(true) {
            return;
        }
        let Some(eff) = effective_min_at(f, call, 1) else { return };
        if eff >= 28 {
            return;
        }
        out.fact(CREATE_CRED_CALL, call, call_location_offset(f, call), b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&PUBLIC_KEY_CREDENTIAL) || p.modules.is_empty() {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        for fact in p.own(CREATE_CRED_CALL) {
            if p.in_test_sources(fact.file) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(dir) = p.modules.get(m as usize) else { continue };
            if model.depends_on(dir, PLAY_AUTH_ARTIFACT) != Some(true) {
                continue;
            }
            if min_of(p, mains(p, fact.file)[0]).is_some_and(|min| min < 28) {
                out.report(&PUBLIC_KEY_CREDENTIAL, fact, MSG);
            }
        }
    }
}
