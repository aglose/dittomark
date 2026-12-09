//! lint's `UnsafeBroadcastReceiverDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeBroadcastReceiverDetector.java`.
//! Issues:
//! - UnsafeProtectedBroadcastReceiver: Unsafe Protected BroadcastReceiver (xml-cross)
//! - UnprotectedSMSBroadcastReceiver: Unprotected SMS BroadcastReceiver (xml-local)
//!
//! `UnprotectedSMSBroadcastReceiver` is about the manifest alone. `UnsafeProtectedBroadcastReceiver`
//! joins the manifest (which receivers listen for a protected broadcast) with the code (what
//! their `onReceive` does): see `node`, `unchecked` and `finish` for how far that goes without
//! types. Java receivers are not seen: greenlight does not parse Java.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNSAFE_PROTECTED_BROADCAST_RECEIVER: RuleMeta = RuleMeta {
    id: "UnsafeProtectedBroadcastReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNPROTECTED_SMS_BROADCAST_RECEIVER: RuleMeta = RuleMeta {
    id: "UnprotectedSMSBroadcastReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_PROTECTED_BROADCAST_RECEIVER, &UNPROTECTED_SMS_BROADCAST_RECEIVER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

use super::relative_class_attribute::{module_namespace, note_namespace};

/// A `<receiver>` whose first intent filter names a protected broadcast: `a` its `android:name`,
/// `b` the manifest's `package`.
const RECEIVER: u16 = 1;
/// An `onReceive(Context, Intent)` of a named class that does not call `getAction`: `a` the
/// class's fully qualified name, `n` 1 if the body uses the intent.
const ON_RECEIVE: u16 = 2;

const UNCHECKED: &str = "This broadcast receiver declares an intent-filter for a protected broadcast action string, which can only be sent by the system, not third-party applications. However, the receiver's `onReceive` method does not appear to call `getAction` to ensure that the received Intent's action string matches the expected value, potentially making it possible for another actor to send a spoofed intent with no action string or a different action string and cause undesired behavior.";
// lint's two messages differ in more than the last sentences: this one has no backticks.
const UNCHECKED_BUT_USED: &str = "This broadcast receiver declares an intent-filter for a protected broadcast action string, which can only be sent by the system, not third-party applications. However, the receiver's onReceive method does not appear to call getAction to ensure that the received Intent's action string matches the expected value, potentially making it possible for another actor to send a spoofed intent with no action string or a different action string and cause undesired behavior. In this case, it is possible that the onReceive method passed the received Intent to another method that checked the action string. If so, this finding can safely be ignored.";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["receiver"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) != b"receiver" {
            return;
        }
        // Attributes by namespace, the DOM's values; elements by local name.
        let android = |e: u32, name: &[u8]| f.attr_uri(e, ANDROID_URI, name).map(|a| f.value(a)).unwrap_or_default();
        // Only the first `<intent-filter>` is looked at.
        let Some(filter) = f.children(e).find(|&c| local_name(f.name(c)) == b"intent-filter") else { return };
        // The receiver's permission, or failing that its parent's (the application's).
        let mut permission = android(e, b"permission");
        if permission.is_empty() {
            permission = f.parent(e).map(|p| android(p, b"permission")).unwrap_or_default();
        }
        let mut protected = false;
        for action in f.children(filter) {
            if local_name(f.name(action)) != b"action" {
                continue;
            }
            let name = android(action, b"name");
            if matches!(name.as_ref(), b"android.provider.Telephony.SMS_DELIVER" | b"android.provider.Telephony.SMS_RECEIVED")
                && permission.as_ref() != b"android.permission.BROADCAST_SMS"
            {
                // Once per such action: a receiver of both is reported twice.
                out.report(
                    &UNPROTECTED_SMS_BROADCAST_RECEIVER,
                    e,
                    f.elem(e).name_start,
                    "BroadcastReceivers that declare an intent-filter for `SMS_DELIVER` or `SMS_RECEIVED` must ensure that the caller has the `BROADCAST_SMS` permission, otherwise it is possible for malicious actors to spoof intents",
                );
            } else if is_protected_broadcast(&name) {
                protected = true;
            }
        }
        if protected {
            // `resolveManifestName`: the root's `package` (`getAttribute`), else the project's.
            let package = f.root().and_then(|r| f.attr(r, b"package")).map(|a| f.value(a)).unwrap_or_default();
            out.fact(RECEIVER, e, f.elem(e).start, &android(e, b"name"), &package, b"", 0);
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.name(n) != Some(b"onReceive") {
            return;
        }
        // lint is called for the classes that extend `BroadcastReceiver`, which takes resolving
        // supertypes; but only those the manifest names as a `<receiver>` are checked, and a
        // class named there is one. So every class's `onReceive(Context, Intent)` is noted here
        // and matched with the manifest in `finish`.
        let Some(class) = f.tree.parent_of(n).filter(|&b| f.tree.k(b) == K::ClassBody).and_then(|b| f.tree.parent_of(b)) else { return };
        if receiver_type(f, n).is_some() {
            return;
        }
        let mut params = value_params(f, n);
        let (Some(context), Some(intent), None) = (params.next(), params.next(), params.next()) else { return };
        if !is_type(f, context, "android.content.Context") || !is_type(f, intent, "android.content.Intent") {
            return;
        }
        let Some(body) = body_expression(f, n) else { return };
        let Some(intent_name) = f.name(intent) else { return };
        let Some(uses_intent) = unchecked(f, n, body, intent_name) else { return };
        // Anonymous and local classes have no qualified name: the manifest cannot name them.
        let Some(fq) = class_fq_name(f, class) else { return };
        let at = f.name_node(n).map(|name| f.span(name).0).unwrap_or(f.span(n).0);
        out.fact(ON_RECEIVE, n, at, &fq, b"", b"", uses_intent as u64);
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        note_namespace(f, n, out);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let methods = p.own(ON_RECEIVE);
        if methods.is_empty() {
            return;
        }
        // lint collects the receivers while it visits the manifests of the module it is
        // analysing and looks them up when it visits that module's classes: a receiver declared
        // in one module and implemented in another is not found.
        let mut receivers: Vec<(u32, Vec<u8>)> = Vec::new();
        for fact in p.own(RECEIVER) {
            let module = p.module(fact.file);
            let package = Some(p.s(fact.b)).filter(|b| !b.is_empty()).or_else(|| module_namespace(p, module));
            receivers.push((module, resolve_manifest_name(p.s(fact.a), package)));
        }
        for fact in methods {
            let module = p.module(fact.file);
            let class = p.s(fact.a);
            if receivers.iter().any(|(m, name)| *m == module && name == class) {
                out.report(&UNSAFE_PROTECTED_BROADCAST_RECEIVER, fact, if fact.n == 1 { UNCHECKED_BUT_USED } else { UNCHECKED });
            }
        }
    }
}

/// An element's DOM local name: its tag after the prefix.
fn local_name(tag: &[u8]) -> &[u8] {
    tag.iter().rposition(|&b| b == b':').map_or(tag, |i| &tag[i + 1..])
}

/// lint's `resolveManifestName`: the class a manifest element's `android:name` names. `$` becomes
/// `.`; a name that starts with a dot, or has none, is relative to the package (the manifest's
/// own `package`, else the project's namespace), when there is one.
pub(super) fn resolve_manifest_name(name: &[u8], package: Option<&[u8]>) -> Vec<u8> {
    let mut class: Vec<u8> = name.iter().map(|&b| if b == b'$' { b'.' } else { b }).collect();
    let relative = class.first() == Some(&b'.');
    if relative || !class.contains(&b'.') {
        if let Some(package) = package {
            let mut full = package.to_vec();
            if !relative {
                full.push(b'.');
            }
            full.append(&mut class);
            return full;
        }
    }
    class
}

/// The fully qualified name of a class or object, as lint's `UClass.qualifiedName` has it (nested
/// classes joined with dots); none for a class local to a function or an anonymous object.
pub(super) fn class_fq_name(f: &KtFile, class: u32) -> Option<Vec<u8>> {
    if !matches!(f.tree.k(class), K::Class | K::ObjectDeclaration) {
        return None;
    }
    let mut names: Vec<&[u8]> = vec![f.name(class)?];
    let mut p = f.tree.parent_of(class);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Class | K::ObjectDeclaration => names.push(f.name(a).unwrap_or(b"Companion")),
            K::ClassBody | K::File => {}
            _ => return None,
        }
        p = f.tree.parent_of(a);
    }
    let mut fq = package_name(f).to_vec();
    for name in names.iter().rev() {
        if !fq.is_empty() {
            fq.push(b'.');
        }
        fq.extend_from_slice(name);
    }
    Some(fq)
}

/// Whether a parameter's declared type is this class, nullable or not: by its simple name and the
/// file's imports, or written out in full.
fn is_type(f: &KtFile, param: u32, fq: &str) -> bool {
    let Some(ty) = declared_type(f, param) else { return false };
    let mut text = f.text(ty);
    while let [rest @ .., b'?'] = text {
        text = rest;
    }
    if text.contains(&b'.') {
        return text == fq.as_bytes();
    }
    refers_to(f, text, fq)
}

/// What lint's visitor finds in the body of `onReceive`: `None` if it calls `Intent.getAction`
/// (nothing to report), else whether it refers to the intent parameter at all.
///
/// lint resolves each call: `getAction()` on any `Intent`, anywhere in the body (inside a lambda
/// too), counts, and so does reading the `action` property, which is that call in Kotlin. Without
/// types, what is certain is `intent.action` and `intent.getAction()` on the parameter itself.
/// Any other mention of `action` or `getAction` that may be that call (on another receiver, or
/// with an implicit one as in `with(intent) { action }`) is taken to be it: greenlight then says
/// nothing where lint, knowing the type, might have reported.
fn unchecked(f: &KtFile, fun: u32, body: u32, intent: &[u8]) -> Option<bool> {
    let tree = f.tree;
    let mut uses_intent = false;
    let mut local_action = false;
    let mut bare_action = false;
    // The body itself, when it is the expression of `= …`, and everything inside it.
    for d in body..tree.end[body as usize] {
        match tree.k(d) {
            K::NameRef => {
                let text = f.text(d);
                let parent = tree.parent_of(d)?;
                // The name of a named argument is not a reference in lint's tree.
                if tree.k(parent) == K::ValueArgumentName {
                    continue;
                }
                // `x.name` or `x?.name`: the selector of a qualified expression (or its callee).
                let (selector, qualified) = match tree.k(parent) {
                    K::Call if tree.first_child(parent) == Some(d) => (parent, tree.parent_of(parent)?),
                    _ => (d, parent),
                };
                let is_selector = matches!(tree.k(qualified), K::DotQualified | K::SafeQualified) && tree.first_child(qualified) != Some(selector);
                if text == b"getAction" || text == b"action" {
                    let is_call = selector != d;
                    if (text == b"getAction") != is_call {
                        // `getAction` that is not called, or `action(…)`: not the getter.
                    } else if is_selector {
                        return None;
                    } else if is_call {
                        // `getAction()` with an implicit receiver.
                        return None;
                    } else {
                        bare_action = true;
                    }
                }
                if text == intent && !is_selector && !shadowed(f, fun, d, intent) {
                    uses_intent = true;
                }
            }
            K::Property | K::ValueParameter | K::DestructuringEntry if f.name(d) == Some(b"action") => local_action = true,
            _ => {}
        }
    }
    // A bare `action` is a local variable if the body declares one, else it may be the intent's
    // through an implicit receiver.
    if bare_action && !local_action {
        return None;
    }
    Some(uses_intent)
}

/// Whether a reference to `name` at `at`, inside `fun`, is to something declared nearer than the
/// function's parameter: a lambda's, a nested function's or a `catch`'s parameter, a loop
/// variable, a `when` subject, or a local variable declared earlier in an enclosing block.
fn shadowed(f: &KtFile, fun: u32, at: u32, name: &[u8]) -> bool {
    let tree = f.tree;
    let declares = |decl: u32| f.name(decl) == Some(name);
    let declares_in = |list: u32| {
        tree.children(list).any(|param| declares(param) || tree.children(param).any(|entry| tree.k(entry) == K::DestructuringEntry && declares(entry)))
    };
    let mut inner = at;
    let mut p = tree.parent_of(at);
    while let Some(a) = p {
        if a == fun {
            return false;
        }
        let hides = match tree.k(a) {
            K::FunctionLiteral | K::Fun | K::Catch => tree.child(a, K::ValueParameterList).is_some_and(declares_in),
            K::For => tree.k(inner) == K::Body && declares_in(a),
            K::When => tree.k(inner) != K::Property && tree.child(a, K::Property).is_some_and(declares),
            K::Block => tree.children(a).take_while(|&s| s < inner).any(|s| match tree.k(s) {
                K::Property => declares(s),
                K::DestructuringDeclaration => declares_in(s) || tree.children(s).any(|entry| tree.k(entry) == K::DestructuringEntry && declares(entry)),
                _ => false,
            }),
            _ => false,
        };
        if hides {
            return true;
        }
        inner = a;
        p = tree.parent_of(a);
    }
    false
}

/// lint's `BroadcastReceiverUtils.isProtectedBroadcast`.
fn is_protected_broadcast(action: &[u8]) -> bool {
    PROTECTED_BROADCASTS.binary_search_by(|known| known.as_bytes().cmp(action)).is_ok()
}

/// The actions only the system can send, as lint lists them (copied from the platform's
/// manifests), sorted.
static PROTECTED_BROADCASTS: &[&str] = &[
    "EventConditionProvider.EVALUATE",
    "NotificationHistoryDatabase.CLEANUP",
    "NotificationManagerService.TIMEOUT",
    "ScheduleConditionProvider.EVALUATE",
    "SnoozeHelper.EVALUATE",
    "action.cne.started",
    "android.accounts.LOGIN_ACCOUNTS_CHANGED",
    "android.accounts.action.ACCOUNT_REMOVED",
    "android.accounts.action.VISIBLE_ACCOUNTS_CHANGED",
    "android.app.action.ACTION_PASSWORD_CHANGED",
    "android.app.action.ACTION_PASSWORD_EXPIRING",
    "android.app.action.ACTION_PASSWORD_FAILED",
    "android.app.action.ACTION_PASSWORD_SUCCEEDED",
    "android.app.action.AFFILIATED_PROFILE_TRANSFER_OWNERSHIP_COMPLETE",
    "android.app.action.APPLICATION_DELEGATION_SCOPES_CHANGED",
    "android.app.action.APP_BLOCK_STATE_CHANGED",
    "android.app.action.AUTOMATIC_ZEN_RULE_STATUS_CHANGED",
    "android.app.action.BUGREPORT_FAILED",
    "android.app.action.BUGREPORT_SHARE",
    "android.app.action.BUGREPORT_SHARING_DECLINED",
    "android.app.action.CHOOSE_PRIVATE_KEY_ALIAS",
    "android.app.action.CLOSE_NOTIFICATION_HANDLER_PANEL",
    "android.app.action.COMPLIANCE_ACKNOWLEDGEMENT_REQUIRED",
    "android.app.action.CONSOLIDATED_NOTIFICATION_POLICY_CHANGED",
    "android.app.action.DEVICE_ADMIN_DISABLED",
    "android.app.action.DEVICE_ADMIN_DISABLE_REQUESTED",
    "android.app.action.DEVICE_ADMIN_ENABLED",
    "android.app.action.DEVICE_OWNER_CHANGED",
    "android.app.action.DEVICE_POLICY_CONSTANTS_CHANGED",
    "android.app.action.DEVICE_POLICY_MANAGER_STATE_CHANGED",
    "android.app.action.DEVICE_POLICY_RESOURCE_UPDATED",
    "android.app.action.ENTER_CAR_MODE",
    "android.app.action.ENTER_CAR_MODE_PRIORITIZED",
    "android.app.action.ENTER_DESK_MODE",
    "android.app.action.EXIT_CAR_MODE",
    "android.app.action.EXIT_CAR_MODE_PRIORITIZED",
    "android.app.action.EXIT_DESK_MODE",
    "android.app.action.INTERRUPTION_FILTER_CHANGED",
    "android.app.action.INTERRUPTION_FILTER_CHANGED_INTERNAL",
    "android.app.action.KEYGUARD_PRIVATE_NOTIFICATIONS_CHANGED",
    "android.app.action.LOCK_TASK_ENTERING",
    "android.app.action.LOCK_TASK_EXITING",
    "android.app.action.LOST_MODE_LOCATION_UPDATE",
    "android.app.action.MANAGED_PROFILE_PROVISIONED",
    "android.app.action.MANAGED_USER_CREATED",
    "android.app.action.NETWORK_LOGS_AVAILABLE",
    "android.app.action.NEXT_ALARM_CLOCK_CHANGED",
    "android.app.action.NOTIFICATION_CHANNEL_BLOCK_STATE_CHANGED",
    "android.app.action.NOTIFICATION_CHANNEL_GROUP_BLOCK_STATE_CHANGED",
    "android.app.action.NOTIFICATION_LISTENER_ENABLED_CHANGED",
    "android.app.action.NOTIFICATION_POLICY_ACCESS_GRANTED_CHANGED",
    "android.app.action.NOTIFICATION_POLICY_CHANGED",
    "android.app.action.NOTIFY_PENDING_SYSTEM_UPDATE",
    "android.app.action.PROFILE_OWNER_CHANGED",
    "android.app.action.PROVISIONING_COMPLETED",
    "android.app.action.RESET_PROTECTION_POLICY_CHANGED",
    "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED",
    "android.app.action.SECURITY_LOGS_AVAILABLE",
    "android.app.action.SHOW_DEVICE_MONITORING_DIALOG",
    "android.app.action.SHOW_NEW_USER_DISCLAIMER",
    "android.app.action.STATSD_STARTED",
    "android.app.action.SYSTEM_UPDATE_POLICY_CHANGED",
    "android.app.action.TRANSFER_OWNERSHIP_COMPLETE",
    "android.app.action.USER_ADDED",
    "android.app.action.USER_REMOVED",
    "android.app.action.USER_STARTED",
    "android.app.action.USER_STOPPED",
    "android.app.action.USER_SWITCHED",
    "android.app.admin.action.DEVICE_FINANCING_STATE_CHANGED",
    "android.app.admin.action.DEVICE_POLICY_CHANGED",
    "android.app.admin.action.DEVICE_POLICY_SET_RESULT",
    "android.app.backup.intent.CLEAR",
    "android.app.backup.intent.INIT",
    "android.appwidget.action.APPWIDGET_DELETED",
    "android.appwidget.action.APPWIDGET_DISABLED",
    "android.appwidget.action.APPWIDGET_ENABLED",
    "android.appwidget.action.APPWIDGET_ENABLE_AND_UPDATE",
    "android.appwidget.action.APPWIDGET_HOST_RESTORED",
    "android.appwidget.action.APPWIDGET_RESTORED",
    "android.appwidget.action.APPWIDGET_UPDATE_OPTIONS",
    "android.bluetooth.a2dp-sink.profile.action.AUDIO_CONFIG_CHANGED",
    "android.bluetooth.a2dp-sink.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.a2dp-sink.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.a2dp.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.a2dp.profile.action.CODEC_CONFIG_CHANGED",
    "android.bluetooth.a2dp.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.a2dp.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.action.AUTO_ON_STATE_CHANGED",
    "android.bluetooth.action.CSIS_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.CSIS_DEVICE_AVAILABLE",
    "android.bluetooth.action.CSIS_SET_MEMBER_AVAILABLE",
    "android.bluetooth.action.HAP_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_CONF_CHANGED",
    "android.bluetooth.action.LE_AUDIO_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_GROUP_NODE_STATUS_CHANGED",
    "android.bluetooth.action.LE_AUDIO_GROUP_STATUS_CHANGED",
    "android.bluetooth.action.TETHERING_STATE_CHANGED",
    "android.bluetooth.adapter.action.BLE_ACL_CONNECTED",
    "android.bluetooth.adapter.action.BLE_ACL_DISCONNECTED",
    "android.bluetooth.adapter.action.BLE_STATE_CHANGED",
    "android.bluetooth.adapter.action.BLUETOOTH_ADDRESS_CHANGED",
    "android.bluetooth.adapter.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.adapter.action.DISCOVERY_FINISHED",
    "android.bluetooth.adapter.action.DISCOVERY_STARTED",
    "android.bluetooth.adapter.action.LOCAL_NAME_CHANGED",
    "android.bluetooth.adapter.action.SCAN_MODE_CHANGED",
    "android.bluetooth.adapter.action.STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.BROWSE_CONNECTION_STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.FOLDER_LIST",
    "android.bluetooth.avrcp-controller.profile.action.TRACK_EVENT",
    "android.bluetooth.device.action.ACL_CONNECTED",
    "android.bluetooth.device.action.ACL_DISCONNECTED",
    "android.bluetooth.device.action.ACL_DISCONNECT_REQUESTED",
    "android.bluetooth.device.action.ALIAS_CHANGED",
    "android.bluetooth.device.action.BATTERY_LEVEL_CHANGED",
    "android.bluetooth.device.action.BOND_STATE_CHANGED",
    "android.bluetooth.device.action.CLASS_CHANGED",
    "android.bluetooth.device.action.CONNECTION_ACCESS_CANCEL",
    "android.bluetooth.device.action.CONNECTION_ACCESS_REPLY",
    "android.bluetooth.device.action.CONNECTION_ACCESS_REQUEST",
    "android.bluetooth.device.action.FOUND",
    "android.bluetooth.device.action.KEY_MISSING",
    "android.bluetooth.device.action.MAS_INSTANCE",
    "android.bluetooth.device.action.NAME_CHANGED",
    "android.bluetooth.device.action.NAME_FAILED",
    "android.bluetooth.device.action.PAIRING_CANCEL",
    "android.bluetooth.device.action.PAIRING_REQUEST",
    "android.bluetooth.device.action.REMOTE_ISSUE_OCCURRED",
    "android.bluetooth.device.action.SDP_RECORD",
    "android.bluetooth.device.action.UUID",
    "android.bluetooth.devicepicker.action.DEVICE_SELECTED",
    "android.bluetooth.devicepicker.action.LAUNCH",
    "android.bluetooth.headset.action.HF_INDICATORS_VALUE_CHANGED",
    "android.bluetooth.headset.action.VENDOR_SPECIFIC_HEADSET_EVENT",
    "android.bluetooth.headset.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.headset.profile.action.AUDIO_STATE_CHANGED",
    "android.bluetooth.headset.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.AG_CALL_CHANGED",
    "android.bluetooth.headsetclient.profile.action.AG_EVENT",
    "android.bluetooth.headsetclient.profile.action.AUDIO_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.LAST_VTAG",
    "android.bluetooth.headsetclient.profile.action.NETWORK_SERVICE_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.RESULT",
    "android.bluetooth.hearingaid.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.hearingaid.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.hearingaid.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.hiddevice.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.input.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.input.profile.action.HANDSHAKE",
    "android.bluetooth.input.profile.action.IDLE_TIME_CHANGED",
    "android.bluetooth.input.profile.action.PROTOCOL_MODE_CHANGED",
    "android.bluetooth.input.profile.action.REPORT",
    "android.bluetooth.input.profile.action.VIRTUAL_UNPLUG_STATUS",
    "android.bluetooth.intent.DISCOVERABLE_TIMEOUT",
    "android.bluetooth.map.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.mapmce.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_DELETED_STATUS_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_DELIVERED_SUCCESSFULLY",
    "android.bluetooth.mapmce.profile.action.MESSAGE_READ_STATUS_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_RECEIVED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_SENT_SUCCESSFULLY",
    "android.bluetooth.pan.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.pbap.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.pbapclient.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.sap.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.volume-control.profile.action.CONNECTION_STATE_CHANGED",
    "android.btopp.intent.action.ACCEPT",
    "android.btopp.intent.action.CONFIRM",
    "android.btopp.intent.action.DECLINE",
    "android.btopp.intent.action.HIDE",
    "android.btopp.intent.action.HIDE_COMPLETE",
    "android.btopp.intent.action.INCOMING_FILE_NOTIFICATION",
    "android.btopp.intent.action.LIST",
    "android.btopp.intent.action.OPEN",
    "android.btopp.intent.action.OPEN_INBOUND",
    "android.btopp.intent.action.OPEN_OUTBOUND",
    "android.btopp.intent.action.RETRY",
    "android.btopp.intent.action.STOP_HANDOVER_TRANSFER",
    "android.btopp.intent.action.TRANSFER_COMPLETE",
    "android.btopp.intent.action.USER_CONFIRMATION_TIMEOUT",
    "android.btopp.intent.action.WHITELIST_DEVICE",
    "android.companion.virtual.action.VIRTUAL_DEVICE_REMOVED",
    "android.content.action.PERMISSION_RESPONSE_RECEIVED",
    "android.content.action.REQUEST_PERMISSION",
    "android.content.jobscheduler.JOB_DEADLINE_EXPIRED",
    "android.content.jobscheduler.JOB_DELAY_EXPIRED",
    "android.content.pm.action.SESSION_COMMITTED",
    "android.content.pm.action.SESSION_UPDATED",
    "android.content.syncmanager.SYNC_ALARM",
    "android.hardware.display.action.WIFI_DISPLAY_STATUS_CHANGED",
    "android.hardware.hdmi.action.ON_ACTIVE_SOURCE_RECOVERED_DISMISS_UI",
    "android.hardware.hdmi.action.OSD_MESSAGE",
    "android.hardware.usb.action.USB_ACCESSORY_ATTACHED",
    "android.hardware.usb.action.USB_ACCESSORY_DETACHED",
    "android.hardware.usb.action.USB_ACCESSORY_HANDSHAKE",
    "android.hardware.usb.action.USB_DEVICE_ATTACHED",
    "android.hardware.usb.action.USB_DEVICE_DETACHED",
    "android.hardware.usb.action.USB_PORT_CHANGED",
    "android.hardware.usb.action.USB_PORT_COMPLIANCE_CHANGED",
    "android.hardware.usb.action.USB_STATE",
    "android.intent.action.ACTION_DEFAULT_DATA_SUBSCRIPTION_CHANGED",
    "android.intent.action.ACTION_DEFAULT_VOICE_SUBSCRIPTION_CHANGED",
    "android.intent.action.ACTION_IDLE_MAINTENANCE_END",
    "android.intent.action.ACTION_IDLE_MAINTENANCE_START",
    "android.intent.action.ACTION_MANAGED_ROAMING_IND",
    "android.intent.action.ACTION_MDN_STATE_CHANGED",
    "android.intent.action.ACTION_POWER_CONNECTED",
    "android.intent.action.ACTION_POWER_DISCONNECTED",
    "android.intent.action.ACTION_PREFERRED_ACTIVITY_CHANGED",
    "android.intent.action.ACTION_SET_RADIO_CAPABILITY_DONE",
    "android.intent.action.ACTION_SET_RADIO_CAPABILITY_FAILED",
    "android.intent.action.ACTION_SHUTDOWN",
    "android.intent.action.ACTION_UNSOL_RESPONSE_OEM_HOOK_RAW",
    "android.intent.action.ADVANCED_SETTINGS",
    "android.intent.action.AIRPLANE_MODE",
    "android.intent.action.ANR",
    "android.intent.action.ANY_DATA_STATE",
    "android.intent.action.APPLICATION_LOCALE_CHANGED",
    "android.intent.action.APPLICATION_RESTRICTIONS_CHANGED",
    "android.intent.action.BATTERY_CHANGED",
    "android.intent.action.BATTERY_LEVEL_CHANGED",
    "android.intent.action.BATTERY_LOW",
    "android.intent.action.BATTERY_OKAY",
    "android.intent.action.BOOT_COMPLETED",
    "android.intent.action.CALL",
    "android.intent.action.CALL_PRIVILEGED",
    "android.intent.action.CANCEL_ENABLE_ROLLBACK",
    "android.intent.action.CHARGING",
    "android.intent.action.CONFIGURATION_CHANGED",
    "android.intent.action.CONTENT_CHANGED",
    "android.intent.action.DATA_SMS_RECEIVED",
    "android.intent.action.DATA_STALL_DETECTED",
    "android.intent.action.DATE_CHANGED",
    "android.intent.action.DEVICE_CUSTOMIZATION_READY",
    "android.intent.action.DEVICE_LOCKED_CHANGED",
    "android.intent.action.DEVICE_STORAGE_FULL",
    "android.intent.action.DEVICE_STORAGE_LOW",
    "android.intent.action.DEVICE_STORAGE_NOT_FULL",
    "android.intent.action.DEVICE_STORAGE_OK",
    "android.intent.action.DISCHARGING",
    "android.intent.action.DISTRACTING_PACKAGES_CHANGED",
    "android.intent.action.DOCK_ACTIVE",
    "android.intent.action.DOCK_EVENT",
    "android.intent.action.DOCK_IDLE",
    "android.intent.action.DOMAINS_NEED_VERIFICATION",
    "android.intent.action.DREAMING_STARTED",
    "android.intent.action.DREAMING_STOPPED",
    "android.intent.action.DROPBOX_ENTRY_ADDED",
    "android.intent.action.DYNAMIC_SENSOR_CHANGED",
    "android.intent.action.EMERGENCY_CALLBACK_MODE_CHANGED",
    "android.intent.action.EMERGENCY_CALL_STATE_CHANGED",
    "android.intent.action.EXTERNAL_APPLICATIONS_AVAILABLE",
    "android.intent.action.EXTERNAL_APPLICATIONS_UNAVAILABLE",
    "android.intent.action.GET_RESTRICTION_ENTRIES",
    "android.intent.action.GLOBAL_BUTTON",
    "android.intent.action.HDMI_PLUGGED",
    "android.intent.action.HEADSET_PLUG",
    "android.intent.action.INCIDENT_REPORT_READY",
    "android.intent.action.INPUT_METHOD_CHANGED",
    "android.intent.action.INTENT_FILTER_NEEDS_VERIFICATION",
    "android.intent.action.LOCALE_CHANGED",
    "android.intent.action.LOCKED_BOOT_COMPLETED",
    "android.intent.action.MAIN_USER_LOCKSCREEN_KNOWLEDGE_FACTOR_CHANGED",
    "android.intent.action.MANAGED_PROFILE_ADDED",
    "android.intent.action.MANAGED_PROFILE_AVAILABLE",
    "android.intent.action.MANAGED_PROFILE_REMOVED",
    "android.intent.action.MANAGED_PROFILE_UNAVAILABLE",
    "android.intent.action.MANAGED_PROFILE_UNLOCKED",
    "android.intent.action.MASTER_CLEAR_NOTIFICATION",
    "android.intent.action.MEDIA_BAD_REMOVAL",
    "android.intent.action.MEDIA_CHECKING",
    "android.intent.action.MEDIA_EJECT",
    "android.intent.action.MEDIA_MOUNTED",
    "android.intent.action.MEDIA_NOFS",
    "android.intent.action.MEDIA_REMOVED",
    "android.intent.action.MEDIA_RESOURCE_GRANTED",
    "android.intent.action.MEDIA_SHARED",
    "android.intent.action.MEDIA_UNMOUNTABLE",
    "android.intent.action.MEDIA_UNMOUNTED",
    "android.intent.action.MEDIA_UNSHARED",
    "android.intent.action.MY_PACKAGE_REPLACED",
    "android.intent.action.MY_PACKAGE_SUSPENDED",
    "android.intent.action.MY_PACKAGE_UNSUSPENDED",
    "android.intent.action.NEW_OUTGOING_CALL",
    "android.intent.action.OVERLAY_ADDED",
    "android.intent.action.OVERLAY_CHANGED",
    "android.intent.action.OVERLAY_PRIORITY_CHANGED",
    "android.intent.action.OVERLAY_REMOVED",
    "android.intent.action.PACKAGES_SUSPENDED",
    "android.intent.action.PACKAGES_SUSPENSION_CHANGED",
    "android.intent.action.PACKAGES_UNSUSPENDED",
    "android.intent.action.PACKAGE_ADDED",
    "android.intent.action.PACKAGE_CHANGED",
    "android.intent.action.PACKAGE_DATA_CLEARED",
    "android.intent.action.PACKAGE_ENABLE_ROLLBACK",
    "android.intent.action.PACKAGE_FIRST_LAUNCH",
    "android.intent.action.PACKAGE_FULLY_LOADED",
    "android.intent.action.PACKAGE_FULLY_REMOVED",
    "android.intent.action.PACKAGE_INSTALL",
    "android.intent.action.PACKAGE_NEEDS_INTEGRITY_VERIFICATION",
    "android.intent.action.PACKAGE_NEEDS_VERIFICATION",
    "android.intent.action.PACKAGE_REMOVED",
    "android.intent.action.PACKAGE_REMOVED_INTERNAL",
    "android.intent.action.PACKAGE_REPLACED",
    "android.intent.action.PACKAGE_RESTARTED",
    "android.intent.action.PACKAGE_UNSTOPPED",
    "android.intent.action.PACKAGE_UNSUSPENDED_MANUALLY",
    "android.intent.action.PACKAGE_VERIFIED",
    "android.intent.action.PENDING_INCIDENT_REPORTS_CHANGED",
    "android.intent.action.PHONE_STATE",
    "android.intent.action.PRECISE_CALL_STATE",
    "android.intent.action.PRE_BOOT_COMPLETED",
    "android.intent.action.PROFILE_ACCESSIBLE",
    "android.intent.action.PROFILE_ADDED",
    "android.intent.action.PROFILE_AVAILABLE",
    "android.intent.action.PROFILE_INACCESSIBLE",
    "android.intent.action.PROFILE_REMOVED",
    "android.intent.action.PROFILE_UNAVAILABLE",
    "android.intent.action.PROXY_CHANGE",
    "android.intent.action.QUERY_PACKAGE_RESTART",
    "android.intent.action.RADIO_TECHNOLOGY",
    "android.intent.action.REBOOT",
    "android.intent.action.ROLLBACK_COMMITTED",
    "android.intent.action.SCREEN_OFF",
    "android.intent.action.SCREEN_ON",
    "android.intent.action.SERVICE_STATE",
    "android.intent.action.SHOW_FOREGROUND_SERVICE_MANAGER",
    "android.intent.action.SIG_STR",
    "android.intent.action.SIM_STATE_CHANGED",
    "android.intent.action.SPLIT_CONFIGURATION_CHANGED",
    "android.intent.action.SUBSCRIPTION_INFO_RECORD_ADDED",
    "android.intent.action.SUBSCRIPTION_PHONE_STATE",
    "android.intent.action.SUB_DEFAULT_CHANGED",
    "android.intent.action.THERMAL_EVENT",
    "android.intent.action.TIMEZONE_CHANGED",
    "android.intent.action.TIME_SET",
    "android.intent.action.TIME_TICK",
    "android.intent.action.TWILIGHT_CHANGED",
    "android.intent.action.UID_REMOVED",
    "android.intent.action.UNARCHIVE_PACKAGE",
    "android.intent.action.USER_ACTIVITY_NOTIFICATION",
    "android.intent.action.USER_ADDED",
    "android.intent.action.USER_BACKGROUND",
    "android.intent.action.USER_FOREGROUND",
    "android.intent.action.USER_INFO_CHANGED",
    "android.intent.action.USER_INITIALIZE",
    "android.intent.action.USER_PRESENT",
    "android.intent.action.USER_REMOVED",
    "android.intent.action.USER_STARTED",
    "android.intent.action.USER_STARTING",
    "android.intent.action.USER_STOPPED",
    "android.intent.action.USER_STOPPING",
    "android.intent.action.USER_SWITCHED",
    "android.intent.action.USER_UNLOCKED",
    "android.intent.action.WALLPAPER_CHANGED",
    "android.intent.action.internal_sim_state_changed",
    "android.internal.policy.action.BURN_IN_PROTECTION",
    "android.location.MODE_CHANGED",
    "android.location.PROVIDERS_CHANGED",
    "android.location.action.GNSS_CAPABILITIES_CHANGED",
    "android.media.ACTION_SCO_AUDIO_STATE_UPDATED",
    "android.media.AUDIO_BECOMING_NOISY",
    "android.media.INTERNAL_RINGER_MODE_CHANGED_ACTION",
    "android.media.MASTER_BALANCE_CHANGED_ACTION",
    "android.media.MASTER_MONO_CHANGED_ACTION",
    "android.media.MASTER_MUTE_CHANGED_ACTION",
    "android.media.MASTER_VOLUME_CHANGED_ACTION",
    "android.media.RINGER_MODE_CHANGED",
    "android.media.SCO_AUDIO_STATE_CHANGED",
    "android.media.STREAM_DEVICES_CHANGED_ACTION",
    "android.media.STREAM_MUTE_CHANGED_ACTION",
    "android.media.VIBRATE_SETTING_CHANGED",
    "android.media.VOLUME_CHANGED_ACTION",
    "android.media.action.HDMI_AUDIO_PLUG",
    "android.media.action.MICROPHONE_MUTE_CHANGED",
    "android.media.action.SPEAKERPHONE_STATE_CHANGED",
    "android.media.tv.action.CHANNEL_BROWSABLE_REQUESTED",
    "android.media.tv.action.PARENTAL_CONTROLS_ENABLED_CHANGED",
    "android.media.tv.action.PREVIEW_PROGRAM_ADDED_TO_WATCH_NEXT",
    "android.media.tv.action.PREVIEW_PROGRAM_BROWSABLE_DISABLED",
    "android.media.tv.action.WATCH_NEXT_PROGRAM_BROWSABLE_DISABLED",
    "android.net.ConnectivityService.action.PKT_CNT_SAMPLE_INTERVAL_ELAPSED",
    "android.net.action.CLEAR_DNS_CACHE",
    "android.net.conn.BACKGROUND_DATA_SETTING_CHANGED",
    "android.net.conn.CAPTIVE_PORTAL",
    "android.net.conn.CAPTIVE_PORTAL_TEST_COMPLETED",
    "android.net.conn.CONNECTIVITY_CHANGE",
    "android.net.conn.CONNECTIVITY_CHANGE_IMMEDIATE",
    "android.net.conn.CONNECTIVITY_CHANGE_SUPL",
    "android.net.conn.DATA_ACTIVITY_CHANGE",
    "android.net.conn.INET_CONDITION_ACTION",
    "android.net.conn.NETWORK_CONDITIONS_MEASURED",
    "android.net.conn.RESTRICT_BACKGROUND_CHANGED",
    "android.net.conn.TETHER_STATE_CHANGED",
    "android.net.nsd.STATE_CHANGED",
    "android.net.proxy.PAC_REFRESH",
    "android.net.scoring.SCORER_CHANGED",
    "android.net.scoring.SCORE_NETWORKS",
    "android.net.sip.SIP_SERVICE_UP",
    "android.net.sip.action.SIP_CALL_OPTION_CHANGED",
    "android.net.sip.action.SIP_INCOMING_CALL",
    "android.net.sip.action.SIP_REMOVE_PROFILE",
    "android.net.sip.action.SIP_SERVICE_UP",
    "android.net.sip.action.START_SIP",
    "android.net.wifi.CONFIGURED_NETWORKS_CHANGE",
    "android.net.wifi.LINK_CONFIGURATION_CHANGED",
    "android.net.wifi.PASSPOINT_ICON_RECEIVED",
    "android.net.wifi.RSSI_CHANGED",
    "android.net.wifi.SCAN_RESULTS",
    "android.net.wifi.STATE_CHANGE",
    "android.net.wifi.WIFI_AP_STATE_CHANGED",
    "android.net.wifi.WIFI_CREDENTIAL_CHANGED",
    "android.net.wifi.WIFI_STATE_CHANGED",
    "android.net.wifi.action.NETWORK_SETTINGS_RESET",
    "android.net.wifi.action.PASSPOINT_DEAUTH_IMMINENT",
    "android.net.wifi.action.PASSPOINT_ICON",
    "android.net.wifi.action.PASSPOINT_LAUNCH_OSU_VIEW",
    "android.net.wifi.action.PASSPOINT_OSU_PROVIDERS_LIST",
    "android.net.wifi.action.PASSPOINT_SUBSCRIPTION_REMEDIATION",
    "android.net.wifi.action.REFRESH_USER_PROVISIONING",
    "android.net.wifi.action.WIFI_NETWORK_SUGGESTION_POST_CONNECTION",
    "android.net.wifi.action.WIFI_SCAN_AVAILABILITY_CHANGED",
    "android.net.wifi.aware.action.WIFI_AWARE_RESOURCE_CHANGED",
    "android.net.wifi.aware.action.WIFI_AWARE_STATE_CHANGED",
    "android.net.wifi.p2p.CONNECTION_STATE_CHANGE",
    "android.net.wifi.p2p.DISCOVERY_STATE_CHANGE",
    "android.net.wifi.p2p.PEERS_CHANGED",
    "android.net.wifi.p2p.STATE_CHANGED",
    "android.net.wifi.p2p.THIS_DEVICE_CHANGED",
    "android.net.wifi.p2p.action.WIFI_P2P_PERSISTENT_GROUPS_CHANGED",
    "android.net.wifi.rtt.action.WIFI_RTT_STATE_CHANGED",
    "android.net.wifi.supplicant.CONNECTION_CHANGE",
    "android.net.wifi.supplicant.STATE_CHANGE",
    "android.nfc.action.ADAPTER_STATE_CHANGED",
    "android.nfc.action.PREFERRED_PAYMENT_CHANGED",
    "android.nfc.action.REQUIRE_UNLOCK_FOR_NFC",
    "android.nfc.action.TRANSACTION_DETECTED",
    "android.nfc.handover.intent.action.HANDOVER_SEND",
    "android.nfc.handover.intent.action.HANDOVER_SEND_MULTIPLE",
    "android.nfc.handover.intent.action.HANDOVER_STARTED",
    "android.nfc.handover.intent.action.TRANSFER_DONE",
    "android.nfc.handover.intent.action.TRANSFER_PROGRESS",
    "android.os.UpdateLock.UPDATE_LOCK_CHANGED",
    "android.os.action.ACTION_EFFECTS_SUPPRESSOR_CHANGED",
    "android.os.action.CHARGING",
    "android.os.action.DEVICE_IDLE_MODE_CHANGED",
    "android.os.action.DISCHARGING",
    "android.os.action.ENHANCED_DISCHARGE_PREDICTION_CHANGED",
    "android.os.action.LIGHT_DEVICE_IDLE_MODE_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_ENABLED_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_POLICY_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_PORTS_CHANGED",
    "android.os.action.POWER_SAVE_MODE_CHANGED",
    "android.os.action.POWER_SAVE_MODE_CHANGED_INTERNAL",
    "android.os.action.POWER_SAVE_TEMP_WHITELIST_CHANGED",
    "android.os.action.POWER_SAVE_WHITELIST_CHANGED",
    "android.os.action.SCREEN_BRIGHTNESS_BOOST_CHANGED",
    "android.os.action.SETTING_RESTORED",
    "android.os.action.USER_RESTRICTIONS_CHANGED",
    "android.os.storage.action.DISK_SCANNED",
    "android.os.storage.action.VOLUME_STATE_CHANGED",
    "android.permission.CLEAR_APP_GRANTED_URI_PERMISSIONS",
    "android.permission.GET_APP_GRANTED_URI_PERMISSIONS",
    "android.provider.Telephony.MMS_DOWNLOADED",
    "android.provider.Telephony.SECRET_CODE",
    "android.provider.Telephony.SIM_FULL",
    "android.provider.Telephony.SMS_CB_RECEIVED",
    "android.provider.Telephony.SMS_DELIVER",
    "android.provider.Telephony.SMS_RECEIVED",
    "android.provider.Telephony.SMS_REJECTED",
    "android.provider.Telephony.SMS_SERVICE_CATEGORY_PROGRAM_DATA_RECEIVED",
    "android.provider.Telephony.WAP_PUSH_DELIVER",
    "android.provider.Telephony.WAP_PUSH_RECEIVED",
    "android.provider.action.DEFAULT_SMS_PACKAGE_CHANGED",
    "android.provider.action.DEFAULT_SMS_PACKAGE_CHANGED_INTERNAL",
    "android.provider.action.SMS_EMERGENCY_CB_RECEIVED",
    "android.provider.action.SMS_MMS_DB_CREATED",
    "android.provider.action.SMS_MMS_DB_LOST",
    "android.safetycenter.action.REFRESH_SAFETY_SOURCES",
    "android.safetycenter.action.SAFETY_CENTER_ENABLED_CHANGED",
    "android.scheduling.action.REBOOT_READY",
    "android.se.omapi.action.SECURE_ELEMENT_STATE_CHANGED",
    "android.search.action.SEARCHABLES_CHANGED",
    "android.security.STORAGE_CHANGED",
    "android.security.action.KEYCHAIN_CHANGED",
    "android.security.action.KEY_ACCESS_CHANGED",
    "android.security.action.TRUST_STORE_CHANGED",
    "android.server.notification.action.DISABLE_NAS",
    "android.server.notification.action.ENABLE_NAS",
    "android.server.notification.action.LEARNMORE_NAS",
    "android.service.autofill.action.DELAYED_FILL",
    "android.settings.action.GRAYSCALE_CHANGED",
    "android.telecom.action.CURRENT_TTY_MODE_CHANGED",
    "android.telecom.action.DEFAULT_DIALER_CHANGED",
    "android.telecom.action.NUISANCE_CALL_STATUS_CHANGED",
    "android.telecom.action.PHONE_ACCOUNT_REGISTERED",
    "android.telecom.action.PHONE_ACCOUNT_UNREGISTERED",
    "android.telecom.action.POST_CALL",
    "android.telecom.action.SHOW_MISSED_CALLS_NOTIFICATION",
    "android.telephony.action.ANOMALY_REPORTED",
    "android.telephony.action.CARRIER_CONFIG_CHANGED",
    "android.telephony.action.CARRIER_SIGNAL_DEFAULT_NETWORK_AVAILABLE",
    "android.telephony.action.CARRIER_SIGNAL_PCO_VALUE",
    "android.telephony.action.CARRIER_SIGNAL_REDIRECTED",
    "android.telephony.action.CARRIER_SIGNAL_REQUEST_NETWORK_FAILED",
    "android.telephony.action.CARRIER_SIGNAL_RESET",
    "android.telephony.action.DEFAULT_SMS_SUBSCRIPTION_CHANGED",
    "android.telephony.action.DEFAULT_SUBSCRIPTION_CHANGED",
    "android.telephony.action.MULTI_SIM_CONFIG_CHANGED",
    "android.telephony.action.NETWORK_COUNTRY_CHANGED",
    "android.telephony.action.PRIMARY_SUBSCRIPTION_LIST_CHANGED",
    "android.telephony.action.SECRET_CODE",
    "android.telephony.action.SERVICE_PROVIDERS_UPDATED",
    "android.telephony.action.SHOW_NOTICE_ECM_BLOCK_OTHERS",
    "android.telephony.action.SHOW_VOICEMAIL_NOTIFICATION",
    "android.telephony.action.SIM_APPLICATION_STATE_CHANGED",
    "android.telephony.action.SIM_CARD_STATE_CHANGED",
    "android.telephony.action.SIM_SLOT_STATUS_CHANGED",
    "android.telephony.action.SUBSCRIPTION_CARRIER_IDENTITY_CHANGED",
    "android.telephony.action.SUBSCRIPTION_PLANS_CHANGED",
    "android.telephony.action.SUBSCRIPTION_SPECIFIC_CARRIER_IDENTITY_CHANGED",
    "android.telephony.action.TOGGLE_PROVISION",
    "android.telephony.euicc.action.OTA_STATUS_CHANGED",
    "android.telephony.ims.action.RCS_SINGLE_REGISTRATION_CAPABILITY_UPDATE",
    "android.telephony.ims.action.WFC_IMS_REGISTRATION_ERROR",
    "com.android.bluetooth.BluetoothMapContentObserver.action.MESSAGE_DELIVERY",
    "com.android.bluetooth.BluetoothMapContentObserver.action.MESSAGE_SENT",
    "com.android.bluetooth.btservice.action.ALARM_WAKEUP",
    "com.android.bluetooth.gatt.REFRESH_BATCHED_SCAN",
    "com.android.bluetooth.map.USER_CONFIRM_TIMEOUT",
    "com.android.bluetooth.pbap.authcancelled",
    "com.android.bluetooth.pbap.authchall",
    "com.android.bluetooth.pbap.authresponse",
    "com.android.bluetooth.pbap.userconfirmtimeout",
    "com.android.bluetooth.sap.USER_CONFIRM_TIMEOUT",
    "com.android.bluetooth.sap.action.DISCONNECT_ACTION",
    "com.android.cellbroadcastreceiver.GET_LATEST_CB_AREA_INFO",
    "com.android.content.pm.action.CAN_INTERACT_ACROSS_PROFILES_CHANGED",
    "com.android.ims.ACTION_PRESENCE_CHANGED",
    "com.android.ims.ACTION_PUBLISH_STATUS_CHANGED",
    "com.android.ims.ACTION_RCS_SERVICE_AVAILABLE",
    "com.android.ims.ACTION_RCS_SERVICE_DIED",
    "com.android.ims.ACTION_RCS_SERVICE_UNAVAILABLE",
    "com.android.ims.IMS_INCOMING_CALL",
    "com.android.ims.IMS_SERVICE_DOWN",
    "com.android.ims.IMS_SERVICE_UP",
    "com.android.ims.internal.uce.UCE_SERVICE_DOWN",
    "com.android.ims.internal.uce.UCE_SERVICE_UP",
    "com.android.imsconnection.DISCONNECTED",
    "com.android.intent.action.IMS_CONFIG_CHANGED",
    "com.android.intent.action.IMS_FEATURE_CHANGED",
    "com.android.intent.isim_refresh",
    "com.android.internal.action.EUICC_FACTORY_RESET",
    "com.android.internal.action.EUICC_REMOVE_INVISIBLE_SUBSCRIPTIONS",
    "com.android.internal.intent.action.BUGREPORT_REQUESTED",
    "com.android.internal.intent.action.FLASH_NOTIFICATION_START_PREVIEW",
    "com.android.internal.intent.action.FLASH_NOTIFICATION_STOP_PREVIEW",
    "com.android.internal.location.ALARM_TIMEOUT",
    "com.android.internal.location.ALARM_WAKEUP",
    "com.android.internal.provider.action.VOICEMAIL_SMS_RECEIVED",
    "com.android.internal.stk.alpha_notify",
    "com.android.internal.stk.command",
    "com.android.internal.stk.icc_status_change",
    "com.android.internal.stk.session_end",
    "com.android.internal.telephony.ACTION_CARRIER_CERTIFICATE_DOWNLOAD",
    "com.android.internal.telephony.ACTION_LINE1_NUMBER_ERROR_DETECTED",
    "com.android.internal.telephony.ACTION_TEST_OVERRIDE_CARRIER_ID",
    "com.android.internal.telephony.ACTION_VOWIFI_ENABLED",
    "com.android.internal.telephony.CARRIER_SIGNAL_DEFAULT_NETWORK_AVAILABLE",
    "com.android.internal.telephony.CARRIER_SIGNAL_PCO_VALUE",
    "com.android.internal.telephony.CARRIER_SIGNAL_REDIRECTED",
    "com.android.internal.telephony.CARRIER_SIGNAL_REQUEST_NETWORK_FAILED",
    "com.android.internal.telephony.CARRIER_SIGNAL_RESET",
    "com.android.internal.telephony.CARRIER_VVM_PACKAGE_INSTALLED",
    "com.android.internal.telephony.OPEN_DEFAULT_SMS_APP",
    "com.android.internal.telephony.PROVISION",
    "com.android.internal.telephony.action.COUNTRY_OVERRIDE",
    "com.android.internal.telephony.carrier_key_download_alarm",
    "com.android.internal.telephony.cat.SMS_DELIVERY_ACTION",
    "com.android.internal.telephony.cat.SMS_SENT_ACTION",
    "com.android.internal.telephony.data-restart-trysetup",
    "com.android.internal.telephony.data-stall",
    "com.android.internal.telephony.data.ACTION_RETRY",
    "com.android.internal.telephony.provisioning_apn_alarm",
    "com.android.nfc.action.LLCP_DOWN",
    "com.android.nfc.action.LLCP_UP",
    "com.android.nfc.cardemulation.action.CLOSE_TAP_DIALOG",
    "com.android.nfc.handover.action.ALLOW_CONNECT",
    "com.android.nfc.handover.action.CANCEL_HANDOVER_TRANSFER",
    "com.android.nfc.handover.action.DENY_CONNECT",
    "com.android.nfc.handover.action.TIMEOUT_CONNECT",
    "com.android.nfc_extras.action.AID_SELECTED",
    "com.android.nfc_extras.action.RF_FIELD_OFF_DETECTED",
    "com.android.nfc_extras.action.RF_FIELD_ON_DETECTED",
    "com.android.phone.SIP_ADD_PHONE",
    "com.android.phone.settings.CARRIER_PROVISIONING",
    "com.android.phone.settings.TRIGGER_CARRIER_PROVISIONING",
    "com.android.phone.vvm.ACTION_VISUAL_VOICEMAIL_SERVICE_EVENT",
    "com.android.phone.vvm.omtp.sms.REQUEST_SENT",
    "com.android.server.ACTION_EXPIRED_PASSWORD_NOTIFICATION",
    "com.android.server.ACTION_PROFILE_OFF_DEADLINE",
    "com.android.server.ACTION_TRIGGER_IDLE",
    "com.android.server.ACTION_TURN_PROFILE_ON_NOTIFICATION",
    "com.android.server.Wifi.action.TOGGLE_PNO",
    "com.android.server.WifiManager.action.DELAYED_DRIVER_STOP",
    "com.android.server.WifiManager.action.DEVICE_IDLE",
    "com.android.server.WifiManager.action.START_PNO",
    "com.android.server.WifiManager.action.START_SCAN",
    "com.android.server.action.NETWORK_STATS_POLL",
    "com.android.server.action.NETWORK_STATS_UPDATED",
    "com.android.server.action.REMOTE_BUGREPORT_SHARING_ACCEPTED",
    "com.android.server.action.REMOTE_BUGREPORT_SHARING_DECLINED",
    "com.android.server.action.RESET_TWILIGHT_AUTO",
    "com.android.server.action.UPDATE_TWILIGHT_STATE",
    "com.android.server.adb.WIRELESS_DEBUG_PAIRED_DEVICES",
    "com.android.server.adb.WIRELESS_DEBUG_PAIRING_RESULT",
    "com.android.server.adb.WIRELESS_DEBUG_STATUS",
    "com.android.server.am.DELETE_DUMPHEAP",
    "com.android.server.audio.action.CHECK_MUSIC_ACTIVE",
    "com.android.server.biometrics.face.ACTION_LOCKOUT_RESET",
    "com.android.server.biometrics.fingerprint.ACTION_LOCKOUT_RESET",
    "com.android.server.connectivity.tethering.PROVISIONING_RECHECK_ALARM",
    "com.android.server.connectivityservice.CONNECTED_TO_PROVISIONING_NETWORK_ACTION",
    "com.android.server.device_idle.STEP_IDLE_STATE",
    "com.android.server.device_idle.STEP_LIGHT_IDLE_STATE",
    "com.android.server.fingerprint.ACTION_LOCKOUT_RESET",
    "com.android.server.jobscheduler.FORCE_IDLE",
    "com.android.server.jobscheduler.GARAGE_MODE_OFF",
    "com.android.server.jobscheduler.GARAGE_MODE_ON",
    "com.android.server.jobscheduler.UNFORCE_IDLE",
    "com.android.server.net.action.SNOOZE_RAPID",
    "com.android.server.net.action.SNOOZE_WARNING",
    "com.android.server.notification.CountdownConditionProvider",
    "com.android.server.notification.TimeToLiveHelper",
    "com.android.server.pm.DISABLE_QUIET_MODE_AFTER_UNLOCK",
    "com.android.server.retaildemo.ACTION_RESET_DEMO",
    "com.android.server.stats.action.TRIGGER_COLLECTION",
    "com.android.server.telecom.intent.action.CALLS_ADD_ENTRY",
    "com.android.server.timedetector.NetworkTimeUpdateService.action.POLL",
    "com.android.server.usb.ACTION_OPEN_IN_APPS",
    "com.android.server.wifi.ACTION_SHOW_SET_RANDOMIZATION_DETAILS",
    "com.android.server.wifi.ConnectToNetworkNotification.CONNECT_TO_NETWORK",
    "com.android.server.wifi.ConnectToNetworkNotification.PICK_NETWORK_AFTER_FAILURE",
    "com.android.server.wifi.ConnectToNetworkNotification.PICK_WIFI_NETWORK",
    "com.android.server.wifi.ConnectToNetworkNotification.USER_DISMISSED_NOTIFICATION",
    "com.android.server.wifi.action.CarrierNetwork.USER_ALLOWED_CARRIER",
    "com.android.server.wifi.action.CarrierNetwork.USER_DISALLOWED_CARRIER",
    "com.android.server.wifi.action.CarrierNetwork.USER_DISMISSED",
    "com.android.server.wifi.action.NetworkSuggestion.USER_ALLOWED_APP",
    "com.android.server.wifi.action.NetworkSuggestion.USER_DISALLOWED_APP",
    "com.android.server.wifi.action.NetworkSuggestion.USER_DISMISSED",
    "com.android.server.wifi.wakeup.DISMISS_NOTIFICATION",
    "com.android.server.wifi.wakeup.OPEN_WIFI_PREFERENCES",
    "com.android.server.wifi.wakeup.OPEN_WIFI_SETTINGS",
    "com.android.server.wifi.wakeup.TURN_OFF_WIFI_WAKE",
    "com.android.server.wm.ACTION_REVOKE_SYSTEM_ALERT_WINDOW_PERMISSION",
    "com.android.settings.bluetooth.ACTION_DISMISS_PAIRING",
    "com.android.settings.location.MODE_CHANGING",
    "com.android.settings.network.DELETE_SUBSCRIPTION",
    "com.android.settings.network.SWITCH_TO_SUBSCRIPTION",
    "com.android.settings.wifi.action.NETWORK_REQUEST",
    "com.android.sync.SYNC_CONN_STATUS_CHANGED",
    "intent.action.ACTION_RF_BAND_INFO",
    "wifi_scan_available",
];
