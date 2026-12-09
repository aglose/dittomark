//! lint's `BinderGetCallingInMainThreadDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BinderGetCallingInMainThreadDetector.kt`.
//! Issues:
//! - BinderGetCallingInMainThread: Incorrect usage of getCallingUid() or getCallingPid() (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java). lint reports a call of
//! `android.os.Binder.getCallingUid()` / `getCallingPid()` whose containing `UMethod` is one of
//! `onCreate`, `onRestart`, `onStart` of an `android.app.Activity`; `onCreate`, `onBind`,
//! `onRebind` of an `android.app.Service`; `onAttach`, `onCreate`, `onCreateView`, `onStart`,
//! `onViewCreated` of an `android.app.Fragment` or `androidx.fragment.app.Fragment` (by name
//! only, any parameters), at the call with its receiver.
//!
//! The containing method is the nearest enclosing function or accessor of a class: lambdas and
//! local functions are not methods, so a call in them belongs to the function around them; a
//! property initializer belongs to whatever encloses its class; `init` blocks and constructor
//! parameters belong to the constructor (never reported). Top-level functions belong to the file
//! facade (never reported).
//!
//! What greenlight decides from source:
//! - the call is `Binder`'s: its receiver names `android.os.Binder` (by import or in full), or it
//!   has none and the file imports the function itself;
//! - the class inherits from one of those: a supertype written as one of them, or as one of their
//!   subclasses in the SDK (android-35) or in androidx activity, fragment, appcompat, core,
//!   lifecycle-service and Material (listed below, read from those libraries' class files), or a
//!   class declared in this file that does, at any depth.
//!
//! Not decided (lint reports, greenlight does not): a superclass declared in another file or in
//! another library, a call made through an implicit receiver.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_start, names_class, receiver};
use crate::rules::lint::web_view_client::extends_any;
use crate::rules::lint::wrong_constructor::jvm_name;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BINDER_GET_CALLING_IN_MAIN_THREAD: RuleMeta = RuleMeta {
    id: "BinderGetCallingInMainThread",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BINDER_GET_CALLING_IN_MAIN_THREAD];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `android.app.Activity` and its public subclasses in the SDK and androidx.
pub(super) const ACTIVITIES: &[&str] = &[
    "android.app.Activity",
    "android.accounts.AccountAuthenticatorActivity",
    "android.app.ActivityGroup",
    "android.app.AliasActivity",
    "android.app.ExpandableListActivity",
    "android.app.LauncherActivity",
    "android.app.ListActivity",
    "android.app.NativeActivity",
    "android.app.TabActivity",
    "android.preference.PreferenceActivity",
    "androidx.activity.ComponentActivity",
    "androidx.appcompat.app.AppCompatActivity",
    "androidx.core.app.ComponentActivity",
    "androidx.fragment.app.FragmentActivity",
];

/// `android.app.Service` and its public subclasses in the SDK and androidx.
pub(super) const SERVICES: &[&str] = &[
    "android.app.Service",
    "android.accessibilityservice.AccessibilityService",
    "android.adservices.ondevicepersonalization.IsolatedService",
    "android.app.IntentService",
    "android.app.admin.DeviceAdminService",
    "android.app.job.JobService",
    "android.companion.CompanionDeviceService",
    "android.inputmethodservice.AbstractInputMethodService",
    "android.inputmethodservice.InputMethodService",
    "android.location.SettingInjectorService",
    "android.media.MediaRoute2ProviderService",
    "android.media.MediaSession2Service",
    "android.media.midi.MidiDeviceService",
    "android.media.midi.MidiUmpDeviceService",
    "android.media.tv.TvInputService",
    "android.media.tv.interactive.TvInteractiveAppService",
    "android.net.VpnService",
    "android.nfc.cardemulation.HostApduService",
    "android.nfc.cardemulation.HostNfcFService",
    "android.nfc.cardemulation.OffHostApduService",
    "android.printservice.PrintService",
    "android.service.autofill.AutofillService",
    "android.service.carrier.CarrierMessagingClientService",
    "android.service.carrier.CarrierMessagingService",
    "android.service.carrier.CarrierService",
    "android.service.chooser.ChooserTargetService",
    "android.service.controls.ControlsProviderService",
    "android.service.credentials.CredentialProviderService",
    "android.service.dreams.DreamService",
    "android.service.media.CameraPrewarmService",
    "android.service.media.MediaBrowserService",
    "android.service.notification.ConditionProviderService",
    "android.service.notification.NotificationListenerService",
    "android.service.quickaccesswallet.QuickAccessWalletService",
    "android.service.quicksettings.TileService",
    "android.service.textservice.SpellCheckerService",
    "android.service.voice.VoiceInteractionService",
    "android.service.voice.VoiceInteractionSessionService",
    "android.service.vr.VrListenerService",
    "android.service.wallpaper.WallpaperService",
    "android.speech.RecognitionService",
    "android.speech.tts.TextToSpeechService",
    "android.telecom.CallRedirectionService",
    "android.telecom.CallScreeningService",
    "android.telecom.ConnectionService",
    "android.telecom.InCallService",
    "android.telephony.VisualVoicemailService",
    "android.widget.RemoteViewsService",
    "androidx.appcompat.app.AppLocalesMetadataHolderService",
    "androidx.core.app.JobIntentService",
    "androidx.core.app.NotificationCompatSideChannelService",
    "androidx.core.content.UnusedAppRestrictionsBackportService",
    "androidx.lifecycle.LifecycleService",
];

/// `android.app.Fragment` and its public subclasses in the SDK.
const FRAMEWORK_FRAGMENTS: &[&str] = &[
    "android.app.Fragment",
    "android.app.DialogFragment",
    "android.app.ListFragment",
    "android.preference.PreferenceFragment",
    "android.webkit.WebViewFragment",
];

/// `androidx.fragment.app.Fragment` and its public subclasses in androidx and Material.
const ANDROIDX_FRAGMENTS: &[&str] = &[
    "androidx.fragment.app.Fragment",
    "androidx.appcompat.app.AppCompatDialogFragment",
    "androidx.fragment.app.DialogFragment",
    "androidx.fragment.app.ListFragment",
    "com.google.android.material.bottomsheet.BottomSheetDialogFragment",
    "com.google.android.material.datepicker.MaterialCalendar",
    "com.google.android.material.datepicker.MaterialDatePicker",
    "com.google.android.material.datepicker.MaterialTextInputPicker",
    "com.google.android.material.timepicker.MaterialTimePicker",
];

/// `DISALLOWED_METHODS_LIST`, in lint's order.
const DISALLOWED: &[(&[&str], &[&[u8]])] = &[
    (ACTIVITIES, &[b"onCreate", b"onRestart", b"onStart"]),
    (SERVICES, &[b"onCreate", b"onBind", b"onRebind"]),
    (FRAMEWORK_FRAGMENTS, &[b"onAttach", b"onCreate", b"onCreateView", b"onStart", b"onViewCreated"]),
    (ANDROIDX_FRAGMENTS, &[b"onAttach", b"onCreate", b"onCreateView", b"onStart", b"onViewCreated"]),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(callee) = callee_name(f, n) else { return };
        // The method lint resolves: `Binder.getCallingUid()` / `getCallingPid()` (no parameters).
        let method = match receiver(f, n) {
            Some(r) => {
                if !matches!(callee, b"getCallingUid" | b"getCallingPid") || !names_class(f, r, "android.os.Binder") {
                    return;
                }
                callee
            }
            // Imported by name, or under an alias (looked for only when the name is not one of them).
            None if !matches!(callee, b"getCallingUid" | b"getCallingPid") && !imports(f).any(|i| i.alias.is_some()) => return,
            None => match imported(f, callee) {
                Some(b"android.os.Binder.getCallingUid") => b"getCallingUid".as_slice(),
                Some(b"android.os.Binder.getCallingPid") => b"getCallingPid".as_slice(),
                _ => return,
            },
        };
        if value_args(f, n).next().is_some() || f.tree.child(n, K::LambdaArgument).is_some() {
            return;
        }
        let Some(fun) = containing_method(f, n) else { return };
        let Some(class) = f.tree.parent_of(fun).filter(|&b| f.tree.k(b) == K::ClassBody).and_then(|b| f.tree.parent_of(b)) else { return };
        let name = match jvm_name(f, fun, None) {
            Some(s) => s.into_bytes(),
            None => {
                if f.has_modifier(fun, Soft::Internal) && !f.has_annotation(fun, &[b"PublishedApi"]) {
                    return;
                }
                match f.name(fun) {
                    Some(s) => s.to_vec(),
                    None => return,
                }
            }
        };
        for (classes, names) in DISALLOWED {
            if names.contains(&name.as_slice()) && extends_any(f, class, classes) {
                let msg = format!("Binder.{}() should not be used inside {}()", String::from_utf8_lossy(method), String::from_utf8_lossy(&name));
                let at = call_start(f, n);
                for _ in 1..uast_visits(f, n) {
                    out.report(&BINDER_GET_CALLING_IN_MAIN_THREAD, n, at, msg.clone());
                }
                out.report(&BINDER_GET_CALLING_IN_MAIN_THREAD, n, at, msg);
                return;
            }
        }
    }
}

/// `getContainingUMethod()` when it is a function of a class: the nearest enclosing function
/// that is not local. `None` for a constructor (an `init` block, a constructor's parameters or
/// body), an accessor (whose `getX` / `setX` names are never in the lists) and top-level code.
fn containing_method(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Fun if !is_local(f, a) => return Some(a),
            K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor | K::PrimaryConstructor => return None,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    None
}
