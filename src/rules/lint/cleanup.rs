//! lint's `CleanupDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CleanupDetector.kt`.
//! Issues:
//! - Recycle: Missing `recycle()` calls (kotlin-semantic)
//! - CommitTransaction: Missing `commit()` calls (kotlin-semantic)
//! - CommitPrefEdits: Missing `commit()` on `SharedPreference` editor (kotlin-semantic)
//! - ApplySharedPref: Use `apply()` on `SharedPreferences` (kotlin-semantic)
//!
//! Tracks resource/transaction/editor creation calls intra-procedurally via `dataflow` to ensure
//! the corresponding cleanup (`recycle()`, `close()`, `closeWithError()`, `release()`, `start()`,
//! `use {}`, `commit*()`, `apply()`, `DialogFragment.show()`) is reached unless the value escapes.

use super::dataflow::{self, FlowState, TargetMethodSpec};
use super::deprecated_since_api::qualified_call_offset;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static RECYCLE: RuleMeta = RuleMeta {
    id: "Recycle",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static COMMIT_TRANSACTION: RuleMeta = RuleMeta {
    id: "CommitTransaction",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static COMMIT_PREF_EDITS: RuleMeta = RuleMeta {
    id: "CommitPrefEdits",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static APPLY_SHARED_PREF: RuleMeta = RuleMeta {
    id: "ApplySharedPref",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RECYCLE, &COMMIT_TRANSACTION, &COMMIT_PREF_EDITS, &APPLY_SHARED_PREF];

pub static UNPORTED: &[(&str, &str)] = &[];

const MOTION_EVENT_CLS: &str = "android.view.MotionEvent";
const PARCEL_CLS: &str = "android.os.Parcel";
const VELOCITY_TRACKER_CLS: &str = "android.view.VelocityTracker";
const TYPED_ARRAY_CLS: &str = "android.content.res.TypedArray";
const CONTEXT_CLS: &str = "android.content.Context";
const RESOURCES_CLS: &str = "android.content.res.Resources";
const CONTENT_PROVIDER_CLIENT_CLS: &str = "android.content.ContentProviderClient";
const CONTENT_RESOLVER_CLS: &str = "android.content.ContentResolver";
const CONTENT_PROVIDER_CLS: &str = "android.content.ContentProvider";
const SQLITE_DATABASE_CLS: &str = "android.database.sqlite.SQLiteDatabase";
const CURSOR_CLS: &str = "android.database.Cursor";
const ASSET_FILE_DESCRIPTOR_CLS: &str = "android.content.res.AssetFileDescriptor";
const PARCEL_FILE_DESCRIPTOR_CLS: &str = "android.os.ParcelFileDescriptor";
const CLOSEABLE_CLS: &str = "java.io.Closeable";
const FILE_INPUT_STREAM_CLS: &str = "java.io.FileInputStream";
const FILE_OUTPUT_STREAM_CLS: &str = "java.io.FileOutputStream";
const FILE_DESCRIPTOR_CLS: &str = "java.io.FileDescriptor";
const SURFACE_TEXTURE_CLS: &str = "android.graphics.SurfaceTexture";
const SURFACE_CLS: &str = "android.view.Surface";
const ANIMATOR_CLS: &str = "android.animation.Animator";
const VALUE_ANIMATOR_CLS: &str = "android.animation.ValueAnimator";
const OBJECT_ANIMATOR_CLS: &str = "android.animation.ObjectAnimator";
const ANIMATOR_SET_CLS: &str = "android.animation.AnimatorSet";

const SHARED_PREFERENCES_CLS: &str = "android.content.SharedPreferences";
const SHARED_PREFERENCES_EDITOR_CLS: &str = "android.content.SharedPreferences.Editor";

const FRAGMENT_MANAGER_CLASSES: &[&str] = &[
    "androidx.fragment.app.FragmentManager",
    "android.app.FragmentManager",
    "android.support.v4.app.FragmentManager",
];

const FRAGMENT_TRANSACTION_CLASSES: &[&str] = &[
    "androidx.fragment.app.FragmentTransaction",
    "android.app.FragmentTransaction",
    "android.support.v4.app.FragmentTransaction",
];

const DIALOG_FRAGMENT_CLASSES: &[&str] = &[
    "androidx.fragment.app.DialogFragment",
    "android.app.DialogFragment",
    "android.support.v4.app.DialogFragment",
];

#[derive(Default)]
pub struct Check;

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

fn call_name_offset(f: &KtFile, call: u32) -> u32 {
    f.tree
        .first_child(call)
        .filter(|&c| f.tree.k(c) == K::NameRef)
        .map_or_else(|| f.span(call).0, |c| f.span(c).0)
}

fn has_any_args(f: &KtFile, call: u32) -> bool {
    value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some()
}

fn arg_count(f: &KtFile, call: u32) -> usize {
    value_args(f, call).count() + usize::from(f.tree.child(call, K::LambdaArgument).is_some())
}

fn is_any_subclass(cx: &mut Typed, owner: &str, targets: &[&str]) -> bool {
    targets.iter().any(|t| cx.is_subclass_of(owner, t))
}

fn is_candidate_name(f: &KtFile, name: &[u8]) -> bool {
    matches!(
        name,
        b"beginTransaction"
            | b"edit"
            | b"obtain"
            | b"obtainNoHistory"
            | b"obtainStyledAttributes"
            | b"obtainAttributes"
            | b"obtainTypedArray"
            | b"acquireContentProviderClient"
            | b"acquireUnstableContentProviderClient"
            | b"query"
            | b"rawQuery"
            | b"queryWithFactory"
            | b"rawQueryWithFactory"
            | b"openAssetFile"
            | b"openAssetFileDescriptor"
            | b"openTypedAssetFile"
            | b"openTypedAssetFileDescriptor"
            | b"openInputStream"
            | b"openOutputStream"
            | b"openFile"
            | b"openFileDescriptor"
            | b"ofInt"
            | b"ofArgb"
            | b"ofFloat"
            | b"ofObject"
            | b"ofPropertyValuesHolder"
            | b"SurfaceTexture"
            | b"Surface"
            | b"ValueAnimator"
            | b"ObjectAnimator"
            | b"AnimatorSet"
    ) || (name.first().is_some_and(u8::is_ascii_uppercase) && has_ctor_alias(f, name))
}

fn has_ctor_alias(f: &KtFile, name: &[u8]) -> bool {
    imports(f).into_iter().any(|imp| {
        imp.alias == Some(name)
            && matches!(
                imp.path,
                b"android.graphics.SurfaceTexture"
                    | b"android.view.Surface"
                    | b"android.animation.ValueAnimator"
                    | b"android.animation.ObjectAnimator"
                    | b"android.animation.AnimatorSet"
            )
    })
}

fn is_super_or_this_ctor_call(f: &KtFile, call: u32) -> bool {
    let mut cur = f.tree.parent_of(call);
    while let Some(p) = cur {
        match f.tree.k(p) {
            K::SuperTypeCallEntry | K::ConstructorDelegationCall => return true,
            K::DotQualified | K::SafeQualified | K::Parenthesized => cur = f.tree.parent_of(p),
            _ => return false,
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CleanupKind {
    Transaction,
    SharedPrefEdit,
    Recycle {
        original_type: &'static str,
        recycle_names: &'static [&'static str],
    },
}

fn classify_call(cx: &mut Typed, call: u32) -> Option<CleanupKind> {
    let is_super = is_super_or_this_ctor_call(cx.f, call);
    cx.for_all_callees(call, |cx, callee| {
        let sig = &callee.sig;
        let owner = &*sig.owner;
        if sig.kind == SigKind::Ctor {
            if is_super {
                return None;
            }
            return match owner {
                SURFACE_TEXTURE_CLS => Some(CleanupKind::Recycle { original_type: SURFACE_TEXTURE_CLS, recycle_names: &["release"] }),
                SURFACE_CLS => Some(CleanupKind::Recycle { original_type: SURFACE_CLS, recycle_names: &["release"] }),
                VALUE_ANIMATOR_CLS => Some(CleanupKind::Recycle { original_type: VALUE_ANIMATOR_CLS, recycle_names: &["start"] }),
                OBJECT_ANIMATOR_CLS => Some(CleanupKind::Recycle { original_type: OBJECT_ANIMATOR_CLS, recycle_names: &["start"] }),
                ANIMATOR_SET_CLS => Some(CleanupKind::Recycle { original_type: ANIMATOR_SET_CLS, recycle_names: &["start"] }),
                _ => None,
            };
        }
        if sig.kind != SigKind::Fun {
            return None;
        }
        match &*sig.name {
            "beginTransaction" => {
                if is_any_subclass(cx, owner, FRAGMENT_MANAGER_CLASSES) {
                    Some(CleanupKind::Transaction)
                } else {
                    None
                }
            }
            "edit" => {
                if cx.is_subclass_of(owner, SHARED_PREFERENCES_CLS) && ty::fq_of(&sig.ret) == Some(SHARED_PREFERENCES_EDITOR_CLS) {
                    Some(CleanupKind::SharedPrefEdit)
                } else {
                    None
                }
            }
            "obtain" | "obtainNoHistory" => {
                if cx.is_subclass_of(owner, MOTION_EVENT_CLS) {
                    Some(CleanupKind::Recycle { original_type: MOTION_EVENT_CLS, recycle_names: &["recycle"] })
                } else if cx.is_subclass_of(owner, PARCEL_CLS) {
                    Some(CleanupKind::Recycle { original_type: PARCEL_CLS, recycle_names: &["recycle"] })
                } else if cx.is_subclass_of(owner, VELOCITY_TRACKER_CLS) {
                    Some(CleanupKind::Recycle { original_type: VELOCITY_TRACKER_CLS, recycle_names: &["recycle"] })
                } else {
                    None
                }
            }
            "obtainStyledAttributes" | "obtainAttributes" | "obtainTypedArray" => {
                if (cx.is_subclass_of(owner, CONTEXT_CLS) || cx.is_subclass_of(owner, RESOURCES_CLS))
                    && ty::fq_of(&sig.ret) == Some(TYPED_ARRAY_CLS)
                {
                    Some(CleanupKind::Recycle { original_type: TYPED_ARRAY_CLS, recycle_names: &["recycle"] })
                } else {
                    None
                }
            }
            "acquireContentProviderClient" | "acquireUnstableContentProviderClient" => {
                if cx.is_subclass_of(owner, CONTENT_RESOLVER_CLS) {
                    Some(CleanupKind::Recycle { original_type: CONTENT_PROVIDER_CLIENT_CLS, recycle_names: &["release", "close"] })
                } else {
                    None
                }
            }
            "query" | "rawQuery" | "queryWithFactory" | "rawQueryWithFactory" => {
                if cx.is_subclass_of(owner, SQLITE_DATABASE_CLS)
                    || cx.is_subclass_of(owner, CONTENT_RESOLVER_CLS)
                    || cx.is_subclass_of(owner, CONTENT_PROVIDER_CLS)
                    || cx.is_subclass_of(owner, CONTENT_PROVIDER_CLIENT_CLS)
                {
                    Some(CleanupKind::Recycle { original_type: CURSOR_CLS, recycle_names: &["close"] })
                } else {
                    None
                }
            }
            "openAssetFile" | "openAssetFileDescriptor" | "openTypedAssetFile" | "openTypedAssetFileDescriptor" => {
                if cx.is_subclass_of(owner, CONTENT_RESOLVER_CLS) || cx.is_subclass_of(owner, CONTENT_PROVIDER_CLIENT_CLS) {
                    Some(CleanupKind::Recycle { original_type: ASSET_FILE_DESCRIPTOR_CLS, recycle_names: &["close", "closeWithError"] })
                } else {
                    None
                }
            }
            "openFile" | "openFileDescriptor" => {
                if cx.is_subclass_of(owner, CONTENT_RESOLVER_CLS) || cx.is_subclass_of(owner, CONTENT_PROVIDER_CLIENT_CLS) {
                    Some(CleanupKind::Recycle { original_type: PARCEL_FILE_DESCRIPTOR_CLS, recycle_names: &["close", "closeWithError"] })
                } else {
                    None
                }
            }
            "openInputStream" | "openOutputStream" => {
                if cx.is_subclass_of(owner, CONTENT_RESOLVER_CLS) {
                    Some(CleanupKind::Recycle { original_type: CLOSEABLE_CLS, recycle_names: &["close"] })
                } else {
                    None
                }
            }
            "ofInt" | "ofArgb" | "ofFloat" | "ofObject" | "ofPropertyValuesHolder" => match ty::fq_of(&sig.ret) {
                Some(ANIMATOR_SET_CLS) => Some(CleanupKind::Recycle { original_type: ANIMATOR_SET_CLS, recycle_names: &["start"] }),
                Some(OBJECT_ANIMATOR_CLS | VALUE_ANIMATOR_CLS) => {
                    Some(CleanupKind::Recycle { original_type: ANIMATOR_CLS, recycle_names: &["start"] })
                }
                _ => None,
            },
            _ => None,
        }
    })
}

fn callable_ref_receiver_fq(cx: &mut Typed, cref: u32) -> Option<String> {
    let colon2 = cx.f.own_token(cref, T::ColonColon)?;
    let recv = cx
        .f
        .tree
        .children(cref)
        .find(|&c| cx.f.tree.tok_end[c as usize] <= colon2 && is_expression(cx.f.tree.k(c)))?;
    let t = cx.sem.type_of(recv);
    ty::fq_of(&t).map(str::to_string)
}

fn call_owners_match(cx: &mut Typed, call: u32, check: impl Fn(&mut Typed, &str) -> bool) -> Option<bool> {
    let Ok(callees) = cx.callees(call) else { return None };
    if callees.is_empty() {
        return None;
    }
    let mut agreed: Option<bool> = None;
    for c in &callees {
        let m = check(cx, &c.sig.owner);
        match agreed {
            None => agreed = Some(m),
            Some(prev) if prev != m => return None,
            _ => {}
        }
    }
    agreed
}

// --- Recycle ------------------------------------------------------------------------------------

struct RecycleSpec {
    original_type: &'static str,
    recycle_types: Vec<&'static str>,
    recycle_names: &'static [&'static str],
}

impl RecycleSpec {
    fn new(original_type: &'static str, recycle_names: &'static [&'static str]) -> Self {
        Self { original_type, recycle_types: vec![original_type], recycle_names }
    }

    fn add_type(&mut self, ty: &'static str) -> bool {
        if !self.recycle_types.contains(&ty) {
            self.recycle_types.push(ty);
        }
        true
    }
}

fn is_single_functional_arg(cx: &mut Typed, call: u32) -> bool {
    if arg_count(cx.f, call) != 1 {
        return false;
    }
    if cx.f.tree.child(call, K::LambdaArgument).is_some() {
        return true;
    }
    let Some(arg) = value_args(cx.f, call).next().and_then(|va| arg_expression(cx.f, va)) else {
        return false;
    };
    let inner = dataflow::skip_parens_down(cx.f, arg);
    if matches!(cx.f.tree.k(inner), K::Lambda | K::CallableRef) {
        return true;
    }
    let t = cx.sem.type_of(inner);
    ty::fn_parts(&t).is_some()
}

impl TargetMethodSpec for RecycleSpec {
    fn is_target_method_name(&self, name: &[u8]) -> bool {
        name == b"use" || self.recycle_names.iter().any(|r| r.as_bytes() == name)
    }

    fn is_target_method(&self, cx: &mut Typed, name: &[u8], call: Option<u32>, callable_ref: Option<u32>) -> Option<bool> {
        if name == b"use" {
            if let Some(c) = call {
                if is_single_functional_arg(cx, c) {
                    return Some(true);
                }
            }
            if !self.recycle_names.contains(&"use") {
                return Some(false);
            }
        }
        if let Some(c) = call {
            return call_owners_match(cx, c, |cx, owner| is_any_subclass(cx, owner, &self.recycle_types));
        }
        if let Some(cr) = callable_ref {
            let fq = callable_ref_receiver_fq(cx, cr)?;
            return Some(is_any_subclass(cx, &fq, &self.recycle_types));
        }
        None
    }

    fn suppress_argument(&mut self, cx: &mut Typed, call: u32, _arg: u32) -> bool {
        if self.recycle_types.contains(&SURFACE_TEXTURE_CLS) {
            if let Ok(callees) = cx.callees(call) {
                if !callees.is_empty() && callees.iter().all(|c| c.sig.kind == SigKind::Ctor && &*c.sig.owner == SURFACE_CLS) {
                    return true;
                }
            }
        }
        let Some(name) = callee_name(cx.f, call).map(unquote) else { return false };
        if name == b"obtain" {
            if let Ok(callees) = cx.callees(call) {
                if !callees.is_empty() && callees.iter().all(|c| &*c.sig.owner == MOTION_EVENT_CLS) {
                    return true;
                }
            }
        } else if name == b"source" || name == b"sink" || name == b"buffer" || name.ends_with(b"Source") || name.ends_with(b"Sink") {
            if let Ok(callees) = cx.callees(call) {
                if !callees.is_empty() && callees.iter().all(|c| &*c.sig.owner == "okio.Okio") {
                    return true;
                }
            }
        }
        false
    }

    fn returns_self(&mut self, cx: &mut Typed, call: u32, state: &mut FlowState) -> bool {
        if dataflow::default_returns_self(cx, call, self.ignore_copies(), state) {
            return true;
        }
        let Some(name) = callee_name(cx.f, call).map(unquote) else { return false };
        match self.original_type {
            ASSET_FILE_DESCRIPTOR_CLS => match name {
                b"getParcelFileDescriptor" => self.add_type(PARCEL_FILE_DESCRIPTOR_CLS),
                b"createInputStream" => self.add_type(FILE_INPUT_STREAM_CLS),
                b"createOutputStream" => self.add_type(FILE_OUTPUT_STREAM_CLS),
                b"getFileDescriptor" => self.add_type(FILE_DESCRIPTOR_CLS),
                _ => false,
            },
            PARCEL_FILE_DESCRIPTOR_CLS => match name {
                b"getFileDescriptor" => self.add_type(FILE_DESCRIPTOR_CLS),
                b"detachFd" => true,
                _ => false,
            },
            CLOSEABLE_CLS if name == b"source" || name == b"sink" => {
                cx.callees(call).is_ok_and(|cs| !cs.is_empty() && cs.iter().all(|c| &*c.sig.owner == "okio.Okio"))
            }
            _ => false,
        }
    }

    fn property_access(&mut self, cx: &mut Typed, qual: u32, _recv: u32, sel: u32, state: &mut FlowState) {
        let name = unquote(cx.f.text(sel));
        match self.original_type {
            ASSET_FILE_DESCRIPTOR_CLS => match name {
                b"parcelFileDescriptor" => {
                    self.add_type(PARCEL_FILE_DESCRIPTOR_CLS);
                    state.track_instance(qual);
                }
                b"fileDescriptor" => {
                    self.add_type(FILE_DESCRIPTOR_CLS);
                    state.track_instance(qual);
                }
                _ => {}
            },
            PARCEL_FILE_DESCRIPTOR_CLS => {
                if name == b"fileDescriptor" {
                    self.add_type(FILE_DESCRIPTOR_CLS);
                    state.track_instance(qual);
                }
            }
            _ => {}
        }
    }
}

fn check_recycled(cx: &mut Typed, call: u32, original_type: &'static str, recycle_names: &'static [&'static str], out: &mut Sink) {
    let Some(scope) = dataflow::enclosing_method(cx.f, call) else { return };
    let mut spec = RecycleSpec::new(original_type, recycle_names);
    let Some(res) = dataflow::is_missing_target(cx, scope, call, false, &mut spec) else { return };
    if !res.missing {
        return;
    }
    let ret_ty = cx.sem.type_of(call);
    let class_name = ty::fq_of(&ret_ty)
        .and_then(|fq| fq.rsplit('.').next())
        .unwrap_or_else(|| original_type.rsplit('.').next().unwrap_or(original_type));
    let recycle_name = recycle_names[0];
    let msg = if recycle_name == "recycle" {
        format!("This `{class_name}` should be recycled after use with `#recycle()`")
    } else if recycle_name == "start" {
        "This animation should be started with `#start()`".to_string()
    } else {
        format!("This `{class_name}` should be freed up after use with `#{recycle_name}()`")
    };
    out.report(&RECYCLE, call, call_name_offset(cx.f, call), msg);
}

// --- CommitTransaction --------------------------------------------------------------------------

struct TransactionSpec;

impl TargetMethodSpec for TransactionSpec {
    fn is_target_method_name(&self, name: &[u8]) -> bool {
        name == b"show" || name.starts_with(b"commit")
    }

    fn is_target_method(&self, cx: &mut Typed, name: &[u8], call: Option<u32>, callable_ref: Option<u32>) -> Option<bool> {
        let targets = match name {
            b"commit" | b"commitNow" | b"commitAllowingStateLoss" | b"commitNowAllowingStateLoss" => FRAGMENT_TRANSACTION_CLASSES,
            b"show" => DIALOG_FRAGMENT_CLASSES,
            _ => return Some(false),
        };
        if let Some(c) = call {
            return call_owners_match(cx, c, |cx, owner| is_any_subclass(cx, owner, targets));
        }
        if let Some(cr) = callable_ref {
            let fq = callable_ref_receiver_fq(cx, cr)?;
            return Some(is_any_subclass(cx, &fq, targets));
        }
        None
    }
}

fn check_transaction_commits(cx: &mut Typed, call: u32, out: &mut Sink) {
    let Some(scope) = dataflow::enclosing_method(cx.f, call) else { return };
    let mut spec = TransactionSpec;
    let Some(res) = dataflow::is_missing_target(cx, scope, call, false, &mut spec) else { return };
    if res.missing {
        out.report(&COMMIT_TRANSACTION, call, call_name_offset(cx.f, call), "This transaction should be completed with a `commit()` call");
    }
}

// --- CommitPrefEdits & ApplySharedPref ----------------------------------------------------------

struct EditorSpec;

impl TargetMethodSpec for EditorSpec {
    fn is_target_method_name(&self, name: &[u8]) -> bool {
        name == b"apply" || name == b"commit"
    }

    fn is_target_method(&self, cx: &mut Typed, name: &[u8], call: Option<u32>, callable_ref: Option<u32>) -> Option<bool> {
        if name != b"apply" && name != b"commit" {
            return Some(false);
        }
        if let Some(c) = call {
            return call_owners_match(cx, c, |cx, owner| cx.is_subclass_of(owner, SHARED_PREFERENCES_EDITOR_CLS));
        }
        if let Some(cr) = callable_ref {
            let fq = callable_ref_receiver_fq(cx, cr)?;
            return Some(cx.is_subclass_of(&fq, SHARED_PREFERENCES_EDITOR_CLS));
        }
        None
    }
}

fn should_suggest_apply(cx: &mut Typed, commit_call: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let mut curr = commit_call;
    let Some(mut parent) = tree.parent_of(curr) else { return false };
    loop {
        let climb = matches!(
            tree.k(parent),
            K::DotQualified | K::SafeQualified | K::Parenthesized | K::Labeled | K::Annotated
        );
        if !climb {
            break;
        }
        curr = parent;
        let Some(next) = tree.parent_of(curr) else { return false };
        parent = next;
    }

    match tree.k(parent) {
        K::ValueArgument
        | K::ValueArgumentList
        | K::Call
        | K::ConstructorDelegationCall
        | K::ArrayAccess
        | K::Property
        | K::Binary
        | K::Prefix
        | K::Postfix
        | K::Return
        | K::Fun
        | K::Condition
        | K::When
        | K::WhenConditionExpr
        | K::LongTemplateEntry => false,
        K::Block => {
            if tree.last_child(parent) != Some(curr) {
                return true;
            }
            let Some(holder) = tree.parent_of(parent) else { return true };
            // UAST wraps the last expression of every Kotlin lambda body in an implicit
            // `UReturnExpression`, which makes `suggestApplyIfApplicable` return false even for
            // `Unit`-returning lambdas like `prefs.edit().apply { commit() }`.
            tree.k(holder) != K::FunctionLiteral
        }
        // `UBinaryExpressionWithType` (`as`, `is`) is none of the parents lint treats as reading
        // the value.
        K::Then | K::Else | K::Body | K::Catch | K::Finally | K::WhenEntry | K::BinaryWithType | K::IsExpr => true,
        _ => false,
    }
}

fn check_editor_applied(cx: &mut Typed, call: u32, out: &mut Sink) {
    if has_any_args(cx.f, call) {
        return;
    }
    let Some(scope) = dataflow::enclosing_method(cx.f, call) else { return };
    let mut spec = EditorSpec;
    let Some(res) = dataflow::is_missing_target(cx, scope, call, false, &mut spec) else { return };
    if res.missing {
        out.report(
            &COMMIT_PREF_EDITS,
            call,
            qualified_call_offset(cx.f, call),
            "`SharedPreferences.edit()` without a corresponding `commit()` or `apply()` call",
        );
    } else if let Some(target) = res.target_reference {
        if out.is_enabled(&APPLY_SHARED_PREF)
            && cx.f.tree.k(target) == K::Call
            && callee_name(cx.f, target).map(unquote) == Some(b"commit")
            && should_suggest_apply(cx, target)
        {
            out.report(
                &APPLY_SHARED_PREF,
                target,
                call_name_offset(cx.f, target),
                "Consider using `apply()` instead; `commit` writes its data to persistent storage immediately, whereas `apply` will handle it in the background",
            );
        }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let Some(name) = callee_name(cx.f, call).map(unquote) else { return };
        if !is_candidate_name(cx.f, name) {
            return;
        }
        match name {
            b"beginTransaction" if !out.is_enabled(&COMMIT_TRANSACTION) => return,
            b"edit" if !out.is_enabled(&COMMIT_PREF_EDITS) && !out.is_enabled(&APPLY_SHARED_PREF) => return,
            b"beginTransaction" | b"edit" => {}
            _ if !out.is_enabled(&RECYCLE) => return,
            _ => {}
        }
        let Some(kind) = classify_call(cx, call) else { return };
        match kind {
            CleanupKind::Transaction => check_transaction_commits(cx, call, out),
            CleanupKind::SharedPrefEdit => check_editor_applied(cx, call, out),
            CleanupKind::Recycle { original_type, recycle_names } => check_recycled(cx, call, original_type, recycle_names, out),
        }
    }
}
