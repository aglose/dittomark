//! lint's `PermissionDetector`, for calls of methods that `@RequiresPermission` annotates.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PermissionDetector.kt`,
//! `PermissionRequirement.java` and `PermissionHolder.java`.
//! Issues:
//! - MissingPermission: Missing Permissions (kotlin-semantic)
//!
//! A check of the second pass (`types`). A call of a method that carries `@RequiresPermission`
//! (on itself or on a method it overrides; in a class file, the SDK's external annotations or the
//! project's source) gets two reports, each on its own condition:
//!
//! - "Missing permissions required by `Class.method`": the requirement (`value`, `anyOf`,
//!   `allOf`, `apis`, `conditional`) is not met by the `<uses-permission>`,
//!   `<uses-permission-sdk-23>` and `<uses-permission-sdk-m>` of the merged manifest. lint
//!   reads the main project's merged manifest; in its command-line layout that is the root
//!   `AndroidManifest.xml`. In a Gradle build the module's manifests, its local project
//!   dependencies' manifests, and its AAR library manifests from `.greenlight/model` are merged
//!   (respecting `tools:node="remove"` / `removeAll`); when the model or its library manifests
//!   are absent or incomplete, this half stays silent.
//! - "Call requires permission which may be rejected by user": a permission the requirement
//!   names is a runtime one (lint's list of the platform's, or a `<permission
//!   android:protectionLevel="dangerous">` of the manifest), the main project targets 23 or
//!   more, and the call is not guarded: no `catch (SecurityException)` around it (through
//!   lambdas, up to the file), no `@Throws` of it on the function, and no call named
//!   `check…Permission` or `enforce…Permission` before it in the function (lint's
//!   `CheckPermissionVisitor`: by name and place only).
//!
//! Silent where the answer is not known: a callee the resolver cannot name or whose overloads
//! disagree, a Java getter read as a property (not resolved yet), a requirement whose values are
//! not plain strings (constants in the project's own annotations), a function or class around
//! the call that carries `@RequiresPermission` itself (lint takes its permissions as held; its
//! values are not read here), a `catch` of a type the resolver cannot name (lint takes an
//! unresolved one as handling the exception), a requirement on `POST_NOTIFICATIONS` (lint asks
//! `NotificationPermissionDetector` whether the call is guarded), and permissions passed in an
//! argument (`@RequiresPermission` on a parameter: intents and content URIs, lint's
//! `PermissionFinder`), which are not ported.

use super::types::{Callee, Origin as From, Typed};
use crate::classpath::AnnValue;
use crate::rules::prelude::*;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static MISSING_PERMISSION: RuleMeta = RuleMeta {
    id: "MissingPermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_PERMISSION];

/// What this check leaves to lint, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ANNOTATIONS: &[&str] = &["RequiresPermission"];

/// `PERMISSION_ANNOTATION` in both of its names.
fn is_permission_annotation(fq: &str) -> bool {
    matches!(fq, "androidx.annotation.RequiresPermission" | "android.support.annotation.RequiresPermission")
}

/// `PermissionRequirement.REVOCABLE_PERMISSION_NAMES`, sorted as lint keeps it.
const REVOCABLE: &[&str] = &[
    "android.permission.ACCEPT_HANDOVER",
    "android.permission.ACCESS_BACKGROUND_LOCATION",
    "android.permission.ACCESS_COARSE_LOCATION",
    "android.permission.ACCESS_FINE_LOCATION",
    "android.permission.ACCESS_MEDIA_LOCATION",
    "android.permission.ACTIVITY_RECOGNITION",
    "android.permission.ANSWER_PHONE_CALLS",
    "android.permission.BLUETOOTH_ADVERTISE",
    "android.permission.BLUETOOTH_CONNECT",
    "android.permission.BLUETOOTH_SCAN",
    "android.permission.BODY_SENSORS",
    "android.permission.BODY_SENSORS_BACKGROUND",
    "android.permission.CALL_PHONE",
    "android.permission.CAMERA",
    "android.permission.NEARBY_WIFI_DEVICES",
    "android.permission.POST_NOTIFICATIONS",
    "android.permission.PROCESS_OUTGOING_CALLS",
    "android.permission.READ_CALENDAR",
    "android.permission.READ_CALL_LOG",
    "android.permission.READ_CELL_BROADCASTS",
    "android.permission.READ_CONTACTS",
    "android.permission.READ_EXTERNAL_STORAGE",
    "android.permission.READ_MEDIA_AUDIO",
    "android.permission.READ_MEDIA_IMAGES",
    "android.permission.READ_MEDIA_VIDEO",
    "android.permission.READ_MEDIA_VISUAL_USER_SELECTED",
    "android.permission.READ_PHONE_NUMBERS",
    "android.permission.READ_PHONE_STATE",
    "android.permission.READ_SMS",
    "android.permission.RECEIVE_MMS",
    "android.permission.RECEIVE_SMS",
    "android.permission.RECEIVE_WAP_PUSH",
    "android.permission.RECORD_AUDIO",
    "android.permission.SEND_SMS",
    "android.permission.USE_SIP",
    "android.permission.UWB_RANGING",
    "android.permission.WRITE_CALENDAR",
    "android.permission.WRITE_CALL_LOG",
    "android.permission.WRITE_CONTACTS",
    "android.permission.WRITE_EXTERNAL_STORAGE",
    "com.android.voicemail.permission.ADD_VOICEMAIL",
];

const POST_NOTIFICATIONS: &str = "android.permission.POST_NOTIFICATIONS";
const EXACT_ALARM: &str = "android.permission.SCHEDULE_EXACT_ALARM";

/// `PermissionDetector.TARGET_33_CONDITIONAL_PERMISSIONS`.
const TARGET_33_CONDITIONAL: &[&str] = &["android.permission.NEARBY_WIFI_DEVICES", "android.permission.BODY_SENSORS_BACKGROUND"];

/// What one `AndroidManifest.xml` declares for permissions and SDK levels.
#[derive(Debug, Default)]
pub struct ManifestPerms {
    pub permissions: Vec<Box<str>>,
    /// Permissions explicitly removed via `tools:node="remove"`.
    pub removed: Vec<Box<str>>,
    /// `<uses-permission tools:node="removeAll"/>`.
    pub remove_all: bool,
    /// `<permission>`s declared with `protectionLevel="dangerous"`.
    pub revocable: Vec<Box<str>>,
    pub min_sdk: Option<u32>,
    pub target_sdk: Option<u32>,
}

/// What the merged manifest says (`PermissionHolder.SetPermissionLookup`).
#[derive(Debug, Default)]
pub struct Held {
    pub permissions: Vec<Box<str>>,
    /// `<permission>`s declared with `protectionLevel="dangerous"`.
    pub revocable: Vec<Box<str>>,
}

/// Merged manifest permissions and module SDK levels for a Gradle module or CLI project.
#[derive(Debug, Default)]
pub struct GradleManifest {
    pub held: Held,
    pub min_sdk: Option<u32>,
    pub target_sdk: Option<u32>,
}

impl Held {
    pub(super) fn has(&self, name: &str) -> bool {
        self.permissions.iter().any(|p| &**p == name)
    }

    fn is_revocable(&self, name: &str) -> bool {
        self.revocable.iter().any(|p| &**p == name)
    }

    /// Parse one manifest's permission elements, `tools:node` removals, and `<uses-sdk>`.
    pub fn read_manifest(src: &[u8]) -> ManifestPerms {
        let mut doc = crate::xml::XmlDoc::default();
        doc.parse(src);
        let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
        let mut out = ManifestPerms::default();
        let Some(root) = f.root() else { return out };
        for e in f.children(root) {
            let name = || f.android(e, b"name").map(|a| String::from_utf8_lossy(&f.value(a)).into_owned()).filter(|n| !n.is_empty());
            match f.name(e) {
                b"uses-permission" | b"uses-permission-sdk-23" | b"uses-permission-sdk-m" => {
                    let tools_node = f.tools_attr(e, b"node").map(|a| f.value(a));
                    match tools_node.as_deref() {
                        Some(b"removeAll") => {
                            out.remove_all = true;
                        }
                        Some(b"remove") => {
                            if let Some(n) = name() {
                                out.removed.push(n.into());
                            }
                        }
                        _ => {
                            if let Some(n) = name() {
                                out.permissions.push(n.into());
                            }
                        }
                    }
                }
                b"permission" => {
                    let dangerous = f.android(e, b"protectionLevel").is_some_and(|a| {
                        let v = f.value(a);
                        v.split(|&b| b == b'|').any(|part| part.trim_ascii() == b"dangerous")
                    });
                    if let Some(n) = name().filter(|_| dangerous) {
                        out.revocable.push(n.into());
                    }
                }
                b"uses-sdk" => {
                    if out.min_sdk.is_none() {
                        out.min_sdk = f.android(e, b"minSdkVersion").and_then(|a| std::str::from_utf8(&f.value(a)).ok()?.trim().parse().ok());
                    }
                    if out.target_sdk.is_none() {
                        out.target_sdk = f.android(e, b"targetSdkVersion").and_then(|a| std::str::from_utf8(&f.value(a)).ok()?.trim().parse().ok());
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// `createManifestPermissionHolder` over a single manifest's text (CLI layout).
    pub fn read(src: &[u8]) -> Held {
        let p = Self::read_manifest(src);
        Held { permissions: p.permissions, revocable: p.revocable }
    }

    /// Merge main-module manifests with dependency (project + AAR library) manifests.
    /// `main_removals` are manifests whose `tools:node="remove"` / `removeAll` apply unconditionally
    /// (typically `src/main/AndroidManifest.xml`).
    pub fn merge(main_manifests: &[ManifestPerms], main_removals: &[&ManifestPerms], dep_manifests: &[ManifestPerms]) -> Held {
        let mut permissions: Vec<Box<str>> = Vec::new();
        let mut revocable: Vec<Box<str>> = Vec::new();
        let remove_all = main_removals.iter().any(|m| m.remove_all);
        let is_removed = |name: &str| main_removals.iter().any(|m| m.removed.iter().any(|r| &**r == name));

        for m in main_manifests {
            for p in &m.permissions {
                if !permissions.iter().any(|x| x == p) {
                    permissions.push(p.clone());
                }
            }
            for r in &m.revocable {
                if !revocable.iter().any(|x| x == r) {
                    revocable.push(r.clone());
                }
            }
        }
        for d in dep_manifests {
            if !remove_all {
                for p in &d.permissions {
                    if !is_removed(p) && !permissions.iter().any(|x| x == p) {
                        permissions.push(p.clone());
                    }
                }
            }
            for r in &d.revocable {
                if !revocable.iter().any(|x| x == r) {
                    revocable.push(r.clone());
                }
            }
        }
        Held { permissions, revocable }
    }

    /// Conservatively combine multiple main apps' held permissions for a shared library module:
    /// a permission is considered held if ANY app holds it (so missing-from-manifest never
    /// over-reports), and custom-revocable only if ALL apps declare it dangerous.
    pub fn union_conservative(all: &[Held]) -> Held {
        let mut permissions: Vec<Box<str>> = Vec::new();
        for h in all {
            for p in &h.permissions {
                if !permissions.iter().any(|x| x == p) {
                    permissions.push(p.clone());
                }
            }
        }
        let revocable = match all.first() {
            None => Vec::new(),
            Some(first) => first
                .revocable
                .iter()
                .filter(|r| all[1..].iter().all(|h| h.is_revocable(r)))
                .cloned()
                .collect(),
        };
        Held { permissions, revocable }
    }
}

/// The manifest's side of a requirement: what it holds, and the main project's SDK levels.
struct Levels<'h> {
    held: &'h Held,
    min_sdk: u32,
    target_sdk: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    And,
    Or,
}

/// `PermissionRequirement`: one permission, or several joined by one operator.
#[derive(Clone, Debug, PartialEq)]
struct Requirement {
    names: Vec<Box<str>>,
    /// `None` for one permission.
    op: Option<Op>,
    conditional: bool,
    first_api: u32,
    last_api: u32,
}

/// The strings of an annotation value: one, or an array of them. `None`: not plain strings.
fn strings(v: &AnnValue) -> Option<Vec<Box<str>>> {
    match v {
        AnnValue::Str(s) => Some(vec![s.clone()]),
        AnnValue::Array(items) => items.iter().map(|i| if let AnnValue::Str(s) = i { Some(s.clone()) } else { None }).collect(),
        _ => None,
    }
}

impl Requirement {
    /// `PermissionRequirement.create(annotation)`. `None`: a value is not known; `Some(None)`:
    /// lint's `NONE` (nothing required).
    fn create(ann: &crate::classpath::Ann) -> Option<Option<Requirement>> {
        let conditional = match ann.value("conditional") {
            None => false,
            Some(AnnValue::Bool(b)) => *b,
            Some(_) => return None,
        };
        let (mut first_api, mut last_api) = (1u32, u32::MAX);
        match ann.value("apis") {
            None => {}
            Some(AnnValue::Str(range)) => {
                if let Some(index) = range.find("..") {
                    // lint stops at the first number that does not parse, keeping what it has.
                    let (a, b) = (&range[..index], &range[index + 2..]);
                    let first_ok = if a.is_empty() {
                        true
                    } else if let Ok(n) = a.parse() {
                        first_api = n;
                        true
                    } else {
                        false
                    };
                    if first_ok && !b.is_empty() {
                        if let Ok(n) = b.parse() {
                            last_api = n;
                        }
                    }
                }
            }
            Some(_) => return None,
        }
        let make = |names: Vec<Box<str>>, op: Option<Op>| Some(Some(Requirement { names, op, conditional, first_api, last_api }));
        if let Some(v) = ann.value("value") {
            match v {
                AnnValue::Str(s) if !s.is_empty() => return make(vec![s.clone()], None),
                AnnValue::Str(_) => {}
                _ => return None,
            }
        }
        // An empty `anyOf` goes on to `allOf`; an empty `allOf` is `NONE`.
        for (key, op) in [("anyOf", Op::Or), ("allOf", Op::And)] {
            if let Some(v) = ann.value(key) {
                let names = strings(v)?;
                match names.len() {
                    0 => {}
                    1 => return make(names, None),
                    _ => return make(names, Some(op)),
                }
            }
        }
        Some(None)
    }

    fn applies_to(&self, l: &Levels) -> bool {
        l.min_sdk <= self.last_api && l.target_sdk >= self.first_api
    }

    /// `Single.isSatisfied` for one of the names.
    fn single_satisfied(&self, name: &str, l: &Levels) -> bool {
        l.held.has(name) || !self.applies_to(l)
    }

    fn is_satisfied(&self, l: &Levels) -> bool {
        match self.op {
            None => self.single_satisfied(&self.names[0], l),
            // Each child has the requirement's own API range, so `appliesTo` is the same for all.
            Some(Op::And) => self.names.iter().all(|n| self.single_satisfied(n, l) || !self.applies_to(l)),
            Some(Op::Or) => self.names.iter().any(|n| self.single_satisfied(n, l) || !self.applies_to(l)),
        }
    }

    fn missing(&self, l: &Levels) -> Vec<&str> {
        self.names.iter().filter(|n| !self.single_satisfied(n, l)).map(|n| &**n).collect()
    }

    /// `describeMissingPermissions`.
    fn describe_missing(&self, l: &Levels) -> String {
        let sep = match self.op {
            Some(Op::And) => " and ",
            _ => " or ",
        };
        self.missing(l).join(sep)
    }

    fn is_revocable(&self, held: &Held) -> bool {
        self.names.iter().any(|n| held.is_revocable(n) || REVOCABLE.binary_search(&&**n).is_ok())
    }

    fn contains(&self, name: &str) -> bool {
        self.names.iter().any(|n| &**n == name)
    }

    fn is_single(&self) -> bool {
        self.op.is_none()
    }
}

/// One report: whether it is the manifest half (else the runtime half), its message and whether
/// it is a warning.
type Report = (String, bool);

/// The function lint's `getParentOfType(UMethod)` finds for a node: a member, top-level or
/// object function, an accessor or a secondary constructor (a local function or a lambda is
/// not a `UMethod` in UAST). `None`: none.
fn enclosing_method(f: &KtFile, node: u32) -> Option<u32> {
    let tree = f.tree;
    let mut at = tree.parent_of(node)?;
    loop {
        match tree.k(at) {
            K::Fun => {
                if tree.parent_of(at).is_some_and(|p| matches!(tree.k(p), K::ClassBody | K::File)) {
                    return Some(at);
                }
            }
            K::PropertyAccessor | K::SecondaryConstructor => return Some(at),
            _ => {}
        }
        at = tree.parent_of(at)?;
    }
}

/// Whether a declaration (a function, an accessor, a class) carries an annotation whose simple
/// name is `RequiresPermission`, or one this check cannot read the name of.
fn carries_permission(f: &KtFile, decl: u32) -> bool {
    f.annotations(decl).any(|a| {
        let name = f.tree.child(a, K::TypeReference).map(|t| f.text_str(t)).unwrap_or("");
        name.rsplit('.').next().unwrap_or(name).trim() == "RequiresPermission"
    })
}

/// `getLocalPermissions` is not ported: `None` where it may find something (an annotation on the
/// method or its class), `Some(())` where it finds nothing.
fn no_local_permissions(f: &KtFile, method: Option<u32>) -> Option<()> {
    let Some(m) = method else { return Some(()) };
    let tree = f.tree;
    // An accessor's annotations are on its property, as Kotlin writes them (`@get:`) or on it.
    let mut decls = vec![m];
    if tree.k(m) == K::PropertyAccessor {
        decls.extend(tree.parent_of(m));
    }
    if decls.iter().any(|&d| carries_permission(f, d)) {
        return None;
    }
    // `getContainingUClass`: the nearest class or object around the method.
    let mut at = tree.parent_of(m);
    while let Some(a) = at {
        if matches!(tree.k(a), K::Class | K::ObjectDeclaration) {
            return (!carries_permission(f, a)).then_some(());
        }
        at = tree.parent_of(a);
    }
    Some(())
}

/// `handlesSecurityException`: a `catch` of `java.lang.SecurityException` in any `try` around the
/// node, or the method's `@Throws`. `None`: not known.
pub(super) fn handles_security_exception(cx: &mut Typed, node: u32, method: Option<u32>) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    let mut at = tree.parent_of(node);
    while let Some(a) = at {
        if tree.k(a) == K::Try {
            for c in tree.children(a).filter(|&c| tree.k(c) == K::Catch) {
                let ty = tree
                    .child(c, K::ValueParameterList)
                    .and_then(|l| tree.child(l, K::ValueParameter))
                    .and_then(|p| tree.child(p, K::TypeReference));
                let Some(ty) = ty else { return None };
                match crate::sem::ty::fq_of(&cx.sem.type_of_ref(ty)) {
                    Some("java.lang.SecurityException") => return Some(true),
                    Some(_) => {}
                    // lint takes a type it cannot resolve as handling the exception.
                    None => return None,
                }
            }
        }
        at = tree.parent_of(a);
    }
    // A Kotlin function's `@Throws` is its `throws` clause.
    if let Some(m) = method {
        if f.annotations(m).any(|a| {
            let name = tree.child(a, K::TypeReference).map(|t| f.text_str(t)).unwrap_or("");
            matches!(name.trim(), "Throws" | "kotlin.Throws" | "kotlin.jvm.Throws")
        }) {
            return None;
        }
    }
    Some(false)
}

/// `CheckPermissionVisitor`: a method call visited before `call` in the method (node ids are in
/// the tree's pre-order, as UAST's visitor goes) whose name starts with `check` or `enforce` and
/// ends with `Permission`.
fn checks_permission_before(f: &KtFile, method: u32, call: u32) -> bool {
    let tree = f.tree;
    tree.descendants(method).filter(|&n| n < call && tree.k(n) == K::Call).any(|n| {
        let Some(name) = tree.first_child(n).filter(|&c| tree.k(c) == K::NameRef) else { return false };
        let name = f.text_str(name).trim_matches('`');
        (name.starts_with("check") || name.starts_with("enforce")) && name.ends_with("Permission")
    })
}

/// The name lint gives the method in its message: the simple name of its class, a dot and its
/// own (`LocationManager.getLastKnownLocation`). `None`: not known (a top-level function, whose
/// class is its file's facade).
fn message_name(callee: &Callee) -> Option<String> {
    let sig = &callee.sig;
    if !sig.member || sig.owner.is_empty() {
        return None;
    }
    let class = sig.owner.rsplit('.').next().unwrap_or(&sig.owner);
    Some(format!("{class}.{}", sig.name))
}

/// What lint reports for a call of `callee` under the requirement of one annotation.
#[allow(clippy::too_many_arguments)]
fn reports_for(cx: &mut Typed, call: u32, callee: &Callee, r: &Requirement, levels: Option<&Levels>, manifest_known: bool, target_sdk: Option<u32>, out: &mut Vec<Report>) -> Option<()> {
    let sig = &callee.sig;
    let alarm = r.is_single() && &*r.names[0] == EXACT_ALARM && sig.member && &*sig.owner == "android.app.AlarmManager";
    if r.conditional && !alarm && !TARGET_33_CONDITIONAL.iter().any(|p| r.contains(p)) {
        return Some(());
    }
    if r.contains(POST_NOTIFICATIONS) {
        return None;
    }
    let f = cx.f;
    let method = enclosing_method(f, call);
    // The manifest half.
    if let Some(l) = levels.filter(|_| manifest_known) {
        if !r.is_satisfied(l) {
            no_local_permissions(f, method)?;
            let name = message_name(callee)?;
            let missing = r.missing(l);
            let mut skip = false;
            if name == "Builder.setPersisted" {
                // Only `setPersisted(false)` needs nothing.
                let args = cx.arguments(call, callee)?;
                let arg = args.first().map(|&(a, _)| a)?;
                match f.text_str(arg).trim() {
                    "false" => skip = true,
                    "true" => {}
                    _ => return None,
                }
            }
            if &*sig.name == "getAllCellInfo" && missing == ["android.permission.ACCESS_COARSE_LOCATION"] && l.held.has("android.permission.ACCESS_FINE_LOCATION") {
                skip = true;
            }
            if !skip {
                if alarm {
                    if l.target_sdk >= 31 {
                        out.push((
                            format!("Setting Exact alarms with `{}` requires the `SCHEDULE_EXACT_ALARM` permission or power exemption from user; it is intended for applications where the user knowingly schedules actions to happen at a precise time such as alarms, clocks, calendars, etc. Check out the javadoc on this permission to make sure your use case is valid.", sig.name),
                            true,
                        ));
                    }
                } else if r.conditional {
                    if missing.len() == 1 && TARGET_33_CONDITIONAL.contains(&missing[0]) && l.target_sdk >= 33 {
                        out.push((format!("Missing permissions required by {name}: {}", r.describe_missing(l)).replace("carrier privileges", "carrier privileges (see TelephonyManager#hasCarrierPrivileges)"), false));
                    }
                } else {
                    out.push((format!("Missing permissions required by {name}: {}", r.describe_missing(l)).replace("carrier privileges", "carrier privileges (see TelephonyManager#hasCarrierPrivileges)"), false));
                }
            }
        }
    } else if levels.is_none_or(|l| !r.is_satisfied(l)) {
        // Not known whether the manifest half reports: say nothing for this call.
        return None;
    }
    // The runtime half.
    let held_for_revocable = levels.map(|l| l.held);
    let revocable = match held_for_revocable {
        Some(h) if manifest_known => r.is_revocable(h),
        // Without the manifest: only lint's own list decides.
        _ => {
            if r.names.iter().any(|n| REVOCABLE.binary_search(&&**n).is_ok()) {
                true
            } else {
                return None;
            }
        }
    };
    if revocable && r.last_api >= 23 {
        let target = target_sdk?;
        if target < 23 {
            return Some(());
        }
        if handles_security_exception(cx, call, method)? {
            return Some(());
        }
        no_local_permissions(f, method)?;
        if method.is_some_and(|m| checks_permission_before(f, m, call)) {
            return Some(());
        }
        out.push(("Call requires permission which may be rejected by user: code should explicitly check to see if permission is available (with `checkPermission`) or explicitly handle a potential `SecurityException`".into(), false));
    }
    Some(())
}

/// Whether `callee` carries a `@RequiresPermission` annotation whose requirement mentions `perm`
/// (in `value`, `allOf`, or `anyOf`). Returns `None` when annotations cannot be decided.
pub(super) fn callee_requires_permission(cx: &mut Typed, callee: &Callee, perm: &str) -> Option<bool> {
    if callee.sig.kind != SigKind::Fun {
        return Some(false);
    }
    let context = cx.context(callee)?;
    if context.is_empty() {
        return Some(false);
    }
    let infos = cx.relevant(&context, ANNOTATIONS)?;
    for info in &infos {
        if !is_permission_annotation(info.fq()) {
            continue;
        }
        if let Some(req) = Requirement::create(&info.ann)? {
            if req.names.iter().any(|n| n.as_ref() == perm) {
                return Some(true);
            }
        }
    }
    Some(false)
}

/// What lint reports for a call of `callee`. `None`: not known.
fn asked(cx: &mut Typed, call: u32, written: &str, callee: &Callee, sdk: &Sdk) -> Option<Vec<Report>> {
    let sig = &callee.sig;
    if &*sig.name != written {
        return None;
    }
    match sig.kind {
        SigKind::Fun => {}
        SigKind::Ctor | SigKind::Prop => return None,
    }
    let context = cx.context(callee)?;
    if context.is_empty() {
        return Some(Vec::new());
    }
    let infos = cx.relevant(&context, ANNOTATIONS)?;
    let mut reqs = Vec::new();
    for info in &infos {
        if !is_permission_annotation(info.fq()) {
            if info.fq().ends_with(".RequiresPermission.Read") || info.fq().ends_with(".RequiresPermission.Write") {
                return None;
            }
            continue;
        }
        match info.origin {
            From::Method => {}
            // Around the method (its class, file, package): lint asks whether the call is an
            // intent (`checkParameterPermission`), which is not ported.
            _ => return None,
        }
        match Requirement::create(&info.ann)? {
            Some(r) => reqs.push(r),
            None => {}
        }
    }
    if reqs.is_empty() {
        return Some(Vec::new());
    }
    let manifest = cx.manifest_info();
    let gradle = cx.gradle();
    let (held, grad_min, grad_target) = match manifest.as_deref() {
        Some(m) => (Some(&m.held), m.min_sdk, m.target_sdk),
        None => (None, None, None),
    };
    // lint's unknown levels are 1 in its command-line layout (no `<uses-sdk>`); in a Gradle
    // build the configuration or model says them, or they are not known.
    let min_sdk = if gradle {
        if sdk.min_known { Some(sdk.min) } else { grad_min }
    } else {
        Some(sdk.min)
    };
    let target_sdk = if gradle {
        sdk.target.or(grad_target).or(min_sdk)
    } else {
        Some(sdk.target.unwrap_or(1))
    };
    let levels = match (held, min_sdk, target_sdk) {
        (Some(h), Some(min_sdk), Some(target_sdk)) => Some(Levels { held: h, min_sdk, target_sdk }),
        _ => None,
    };
    let manifest_known = held.is_some();
    let mut out = Vec::new();
    for r in &reqs {
        reports_for(cx, call, callee, r, levels.as_ref(), manifest_known, target_sdk, &mut out)?;
    }
    Some(out)
}

/// The main project's SDK levels, as the configuration states them.
#[derive(Default)]
struct Sdk {
    min: u32,
    min_known: bool,
    /// lint's `targetSdk`, with its fallback to the minSdkVersion.
    target: Option<u32>,
}

#[derive(Default)]
pub struct Check {
    sdk: Sdk,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.sdk = Sdk { min: cfg.min_sdk, min_known: cfg.min_sdk_known, target: cfg.target_sdk() };
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::DotQualified, K::SafeQualified]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let (call, reports) = if tree.k(node) == K::Call {
            let Some(callee) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else { return };
            let written = f.text_str(callee).trim_matches('`');
            if !cx.may_be_annotated(written, ANNOTATIONS) {
                return;
            }
            let Some(reports) = cx.for_all_callees(node, |cx, callee| asked(cx, node, written, callee, &self.sdk)) else { return };
            (node, reports)
        } else {
            // A Java getter read as a property: `cm.activeNetworkInfo`.
            let Some(sel) = tree.last_child(node).filter(|&c| tree.k(c) == K::NameRef) else { return };
            let name = f.text_str(sel).trim_matches('`');
            let getter = match name.as_bytes() {
                [b'i', b's', c, ..] if c.is_ascii_uppercase() => name.to_string(),
                [c, ..] if c.is_ascii_lowercase() => format!("get{}{}", (*c as char).to_ascii_uppercase(), &name[1..]),
                _ => return,
            };
            if !cx.may_be_annotated(&getter, ANNOTATIONS) {
                return;
            }
            let Some(callee) = cx.getter(sel) else { return };
            let Some(reports) = asked(cx, sel, &getter, &callee, &self.sdk) else { return };
            (sel, reports)
        };
        // lint's place for a call is its qualified expression's.
        let mut at = call;
        while let Some(p) = tree.parent_of(at) {
            if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
                at = p;
            } else {
                break;
            }
        }
        for (message, warning) in reports {
            out.report_with(&MISSING_PERMISSION, call, f.span(at).0, warning.then_some(Severity::Warning), message);
        }
    }
}
