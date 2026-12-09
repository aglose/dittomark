//! lint's `CommunicationDeviceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CommunicationDeviceDetector.kt`.
//! Issues:
//! - SetAndClearCommunicationDevice: Clearing communication device (kotlin-semantic)
//!
//! Reports every unsuppressed `android.media.AudioManager.setCommunicationDevice(...)` call in an
//! application targeting API 31+ when `android.media.AudioManager.clearCommunicationDevice()` is
//! not called anywhere in the app or its dependencies.

use super::foreground_service_permission::{depends_on, target_of, CLI};
use super::types::Typed;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SET_AND_CLEAR_COMMUNICATION_DEVICE: RuleMeta = RuleMeta {
    id: "SetAndClearCommunicationDevice",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SET_AND_CLEAR_COMMUNICATION_DEVICE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "Must call `clearCommunicationDevice()` after `setCommunicationDevice()`";
const AUDIO_MANAGER: &str = "android.media.AudioManager";

const SET_CALL: u16 = 1;
const CLEAR_CALL: u16 = 2;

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

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        match f.text_str(callee_node).trim_matches('`') {
            "setCommunicationDevice" => {
                if cx.for_all_callees(call, |_, callee| Some(&*callee.sig.owner == AUDIO_MANAGER)) == Some(true) {
                    out.fact(SET_CALL, call, call_location_offset(f, call), b"", b"", b"", 0);
                }
            }
            "clearCommunicationDevice" => {
                let cancels = match cx.callees(call) {
                    Err(_) => true,
                    Ok(cands) if cands.is_empty() => true,
                    Ok(cands) => cands.iter().any(|c| &*c.sig.owner == AUDIO_MANAGER),
                };
                if cancels {
                    out.fact(CLEAR_CALL, call, f.span(call).0, b"", b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&SET_AND_CLEAR_COMMUNICATION_DEVICE) {
            return;
        }
        let sets = p.own(SET_CALL);
        if sets.is_empty() {
            return;
        }
        let clears = p.own(CLEAR_CALL);

        if p.modules.is_empty() {
            if p.android_library || p.has_java() || !target_of(p, CLI).is_some_and(|t| t >= 31) || !clears.is_empty() {
                return;
            }
            for f in sets {
                out.report(&SET_AND_CLEAR_COMMUNICATION_DEVICE, f, MSG);
            }
            return;
        }

        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            if !target_of(p, m).is_some_and(|t| t >= 31) {
                continue;
            }
            let java_in_scope = p.has_java_in_module(m)
                || (0..p.module_info.len() as u32).any(|d| d != m && depends_on(p, m, d) && p.has_java_in_module(d));
            if java_in_scope {
                continue;
            }
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };
            if clears.iter().any(|c| in_scope(c.file)) {
                continue;
            }
            for s in sets {
                if in_scope(s.file) {
                    out.report(&SET_AND_CLEAR_COMMUNICATION_DEVICE, s, MSG);
                }
            }
        }
    }
}
