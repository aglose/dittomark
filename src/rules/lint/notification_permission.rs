//! lint's `NotificationPermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NotificationPermissionDetector.kt`.
//! Issues:
//! - NotificationPermission: Notifications Without Permission (kotlin-semantic)
//!
//! Reports `notify(...)` calls resolving to `android.app.NotificationManager` or
//! `androidx.core.app.NotificationManagerCompat` when the main project is an application targeting
//! API 33+, the call is not guarded by `areNotificationsEnabled()` or an enclosing
//! `@RequiresPermission` covering `POST_NOTIFICATIONS`, and the merged manifest (including
//! `.greenlight/model` AAR library manifests in Gradle builds) does not declare
//! `android.permission.POST_NOTIFICATIONS`. Stays silent in Gradle builds when library manifests
//! are unavailable. (The bytecode `ClassScanner` half over library dependencies is not ported.)

use super::foreground_service_permission::{depends_on, target_of, CLI};
use super::permission::Held;
use super::types::{compute_gradle_manifest, Typed};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NOTIFICATION_PERMISSION: RuleMeta = RuleMeta {
    id: "NotificationPermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFICATION_PERMISSION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const NOTIFICATION_MANAGER: &str = "android.app.NotificationManager";
const NOTIFICATION_MANAGER_COMPAT: &str = "androidx.core.app.NotificationManagerCompat";
const POST_NOTIFICATIONS: &str = "android.permission.POST_NOTIFICATIONS";
const MSG: &str = "When targeting Android 13 or higher, posting a permission requires holding the `POST_NOTIFICATIONS` permission";

const NOTIFY_CALL: u16 = 1;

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

fn contains_are_notifications_enabled(f: &KtFile, node: u32) -> bool {
    f.tree
        .descendants(node)
        .any(|d| f.tree.k(d) == K::NameRef && f.text_str(d).trim_matches('`') == "areNotificationsEnabled")
}

/// Conservatively check whether `call` is guarded by an `areNotificationsEnabled()` check
/// (enclosing `if`, `&&`, `||`, or preceding early-exit `if` in a block, or via a local variable
/// initialized from `areNotificationsEnabled()`).
fn is_permission_checked(f: &KtFile, call: u32) -> bool {
    let tree = f.tree;
    let mut child = call;
    while let Some(parent) = tree.parent_of(child) {
        match tree.k(parent) {
            K::If => {
                if let Some(cond) = tree.first_child(parent) {
                    if cond != child && contains_are_notifications_enabled(f, cond) {
                        return true;
                    }
                }
            }
            K::Binary => {
                let kids: Vec<u32> = tree.children(parent).collect();
                if kids.len() == 3 && kids[2] == child {
                    let op = f.text_str(kids[1]).trim();
                    if matches!(op, "&&" | "||") && contains_are_notifications_enabled(f, kids[0]) {
                        return true;
                    }
                }
            }
            K::Block => {
                // Early exit: `if (!nm.areNotificationsEnabled()) return` (or throw/break/continue)
                // before `child` in the same block.
                for stmt in tree.children(parent) {
                    if stmt == child {
                        break;
                    }
                    if tree.k(stmt) == K::If && contains_are_notifications_enabled(f, stmt) {
                        let exits = tree
                            .descendants(stmt)
                            .any(|d| matches!(tree.k(d), K::Return | K::Throw | K::Break | K::Continue));
                        if exits {
                            return true;
                        }
                    }
                }
            }
            K::Fun | K::SecondaryConstructor => {
                // If the enclosing function mentions `areNotificationsEnabled` and also has an
                // enclosing `if` around `call`, a local boolean variable could carry the check.
                if contains_are_notifications_enabled(f, parent) {
                    let mut up = tree.parent_of(call);
                    while let Some(u) = up {
                        if u == parent {
                            break;
                        }
                        if tree.k(u) == K::If {
                            return true;
                        }
                        up = tree.parent_of(u);
                    }
                }
                break;
            }
            _ => {}
        }
        child = parent;
    }
    false
}

/// Whether any enclosing declaration carries `@RequiresPermission` mentioning `POST_NOTIFICATIONS`.
fn has_enclosing_requires_permission(f: &KtFile, mut node: u32) -> bool {
    let tree = f.tree;
    while let Some(p) = tree.parent_of(node) {
        if matches!(tree.k(p), K::Fun | K::Property | K::Class | K::ObjectDeclaration | K::SecondaryConstructor) {
            if let Some(mods) = tree.child(p, K::ModifierList) {
                for ann in tree.children(mods) {
                    if tree.k(ann) != K::AnnotationEntry {
                        continue;
                    }
                    let Some(ty_ref) = tree.descendants(ann).find(|&n| tree.k(n) == K::UserType) else {
                        continue;
                    };
                    let name = f.text_str(ty_ref).trim();
                    let simple = name.rsplit('.').next().unwrap_or(name);
                    if simple == "RequiresPermission" && f.text_str(ann).contains("POST_NOTIFICATIONS") {
                        return true;
                    }
                }
            }
        }
        node = p;
    }
    false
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
        if f.text_str(callee_node).trim_matches('`') != "notify" {
            return;
        }
        let matches_owner = cx.for_all_callees(call, |_, callee| {
            Some(matches!(&*callee.sig.owner, NOTIFICATION_MANAGER | NOTIFICATION_MANAGER_COMPAT))
        });
        if matches_owner != Some(true) {
            return;
        }
        if is_permission_checked(f, call) || has_enclosing_requires_permission(f, call) {
            return;
        }
        out.fact(NOTIFY_CALL, call, call_location_offset(f, call), b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&NOTIFICATION_PERMISSION) {
            return;
        }
        let calls = p.own(NOTIFY_CALL);
        if calls.is_empty() {
            return;
        }

        if p.modules.is_empty() {
            if p.android_library || !target_of(p, CLI).is_some_and(|t| t >= 33) {
                return;
            }
            let Ok(src) = std::fs::read(p.root.join("AndroidManifest.xml")) else { return };
            let held = Held::read(&src);
            if !held.has(POST_NOTIFICATIONS) {
                for c in calls {
                    out.report(&NOTIFICATION_PERMISSION, c, MSG);
                }
            }
            return;
        }

        let Some(model) = p.model.as_deref() else { return };
        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            if !target_of(p, m).is_some_and(|t| t >= 33) {
                continue;
            }
            let Some(dir) = p.modules.get(idx) else { continue };
            let Some(gm) = compute_gradle_manifest(&p.root, model, dir) else { continue };
            if gm.held.has(POST_NOTIFICATIONS) {
                continue;
            }
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };
            for c in calls {
                if in_scope(c.file) {
                    out.report(&NOTIFICATION_PERMISSION, c, MSG);
                }
            }
        }
    }
}
