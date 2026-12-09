//! lint's `OverrideConcreteDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/OverrideConcreteDetector.java`.
//! Issues:
//! - OverrideAbstract: Not overriding abstract methods on older platforms (kotlin-syntactic)
//!
//! lint visits every class that is a subtype of
//! `android.service.notification.NotificationListenerService` (object literals included) and is
//! not abstract (nor sealed). It takes the larger of the project's `minSdkVersion` and the API
//! level of the nearest enclosing element annotated with a target-API annotation (the class
//! itself, the classes and functions around it, the file); if that is 21 or more it stops. Then,
//! for `onNotificationPosted` and then `onNotificationRemoved`, it looks for a method of that name
//! in the class or its supertypes, not in `NotificationListenerService` itself, not abstract, with
//! exactly one parameter of type `StatusBarNotification`. The first name without one is reported
//! at the class's name (an object literal's `object` keyword): "Must override
//! `android.service.notification.NotificationListenerService.<name>(android.service.notification.StatusBarNotification)`:
//! Method was abstract until 21, and your `minSdkVersion` is <level>".
//!
//! Quirk kept: an extension function `StatusBarNotification.onNotificationPosted()` counts, its
//! receiver being the light method's one parameter.
//!
//! What greenlight decides from source: a supertype is `NotificationListenerService` by the file's
//! imports or spelled out in full, or a class of the project that is one, transitively, with the
//! methods of those classes (resolved in `finish` from facts, see `handler::Hierarchy`); the
//! target-API annotations `@RequiresApi(N)` / `@RequiresApi(api = N)` (androidx, the support
//! library or the platform's) and `@TargetApi(N)` with an integer literal, several on one
//! element combining to the largest.
//!
//! Not decided (greenlight does not report): a class under a target-API annotation whose level is
//! not an integer literal (`Build.VERSION_CODES.LOLLIPOP`, a constant), or under `@SdkSuppress`,
//! Robolectric's `@Config` or `@RequiresExtension`, which need constant evaluation and SDK
//! extension data; and a class whose hierarchy includes a library class other than
//! `NotificationListenerService` (its methods come from the classpath). Java sources are not
//! parsed by greenlight; this port is for Kotlin.

use super::handler::{class_offset, entry_type, names, supertype_entries, user_type_names, written_name, supertype_import, lexical, Lexical, Hierarchy};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static OVERRIDE_ABSTRACT: RuleMeta = RuleMeta {
    id: "OverrideAbstract",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&OVERRIDE_ABSTRACT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SERVICE: &str = "android.service.notification.NotificationListenerService";
const NOTIFICATION: &str = "android.service.notification.StatusBarNotification";
const METHODS: [&[u8]; 2] = [b"onNotificationPosted", b"onNotificationRemoved"];
const CONCRETE_IN: u32 = 21;
const REQUIRES_API: [&str; 3] = ["androidx.annotation.RequiresApi", "android.support.annotation.RequiresApi", "android.annotation.RequiresApi"];
const TARGET_API: &str = "android.annotation.TargetApi";
/// Other annotations lint takes an API level from, which greenlight does not evaluate.
const OTHER_TARGETS: [&[u8]; 3] = [b"SdkSuppress", b"Config", b"RequiresExtension"];

// Facts.
/// A class: a = its name relative to the package, b = the package, n = flags, and the target API
/// level from annotations in bits 16.. (0 if none).
const CLASS: u16 = 1;
/// A supertype as written (see `Hierarchy`); c = `class` when it may be a class.
const SUPER: u16 = 2;
/// A star import.
const STAR: u16 = 3;
/// A method that counts as overriding one of `METHODS`: a = its name, n = its class's offset.
const METHOD: u16 = 4;

const F_DIRECT: u64 = 1;
const F_LOCAL: u64 = 2;
/// Abstract, or under a target-API annotation greenlight cannot evaluate.
const F_SKIP: u64 = 4;
const TARGET_SHIFT: u32 = 16;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            if i.star {
                out.fact(STAR, i.node, f.span(i.node).0, i.path, b"", b"", 0);
            }
        }
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let off = class_offset(f, n);
        let interface = f.tree.k(n) == K::Class && is_interface(f, n);
        for m in members(f, n) {
            if f.tree.k(m) != K::Fun {
                continue;
            }
            let Some(name) = f.name(m) else { continue };
            if !METHODS.contains(&name) || f.has_modifier(m, Soft::Abstract) {
                continue;
            }
            // Not the light method lint looks for: `suspend` and context parameters add
            // parameters, an `internal` member's name is mangled, `@JvmName` renames it.
            if f.has_modifier(m, Soft::Suspend) || f.has_modifier(m, Soft::Internal) || f.has_annotation(m, &[b"JvmName"]) || f.tree.child(m, K::ModifierList).is_some_and(|l| f.tree.child(l, K::ContextReceiverList).is_some()) {
                continue;
            }
            if interface && f.tree.child(m, K::Block).is_none() && body_expression(f, m).is_none() {
                continue;
            }
            // The light method's parameters: the extension receiver first, then the value parameters.
            let receiver = receiver_type(f, m);
            let mut params = value_params(f, m);
            let first = match receiver {
                Some(r) => {
                    if params.next().is_some() {
                        continue;
                    }
                    r
                }
                None => {
                    let (Some(p), None) = (params.next(), params.next()) else { continue };
                    if f.has_modifier(p, Soft::Vararg) {
                        continue;
                    }
                    let Some(t) = declared_type(f, p) else { continue };
                    t
                }
            };
            if is_type(f, first, NOTIFICATION) {
                out.fact(METHOD, m, f.span(m).0, name, b"", b"", off as u64);
            }
        }

        // `NotificationListenerService` is a class: only a class with supertypes can extend it.
        if f.tree.child(n, K::SuperTypeList).is_none() {
            return;
        }
        let mut flags = 0;
        if f.has_modifier(n, Soft::Abstract) || f.has_modifier(n, Soft::Sealed) {
            flags |= F_SKIP;
        }
        let secondary = members(f, n).any(|m| f.tree.k(m) == K::SecondaryConstructor) && f.tree.child(n, K::PrimaryConstructor).is_none();
        for e in supertype_entries(f, n) {
            let Some(ty) = entry_type(f, e) else { continue };
            let Some((written, first)) = written_name(f, ty) else { continue };
            // A class nested in a class around it, or a local one, comes before the imports.
            let lex = lexical(f, n, first);
            let shadowed = !matches!(lex, Lexical::None);
            if !shadowed && names(f, e, SERVICE) {
                flags |= F_DIRECT;
                continue;
            }
            let import = supertype_import(f, lex, first);
            let may_be_class = f.tree.k(e) == K::SuperTypeCallEntry || (secondary && f.tree.k(e) == K::SuperTypeEntry);
            out.fact(SUPER, n, f.span(e).0, written, &import, if may_be_class { b"class" } else { b"" }, off as u64);
        }

        // The name relative to the package; the nearest target-API annotation.
        let mut local = f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral);
        let mut outer: Vec<&[u8]> = Vec::new();
        let mut target: Option<Option<u32>> = target_api(f, n);
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::Class | K::ObjectDeclaration => outer.push(f.name(a).unwrap_or(b"Companion")),
                K::Fun | K::Lambda | K::PropertyAccessor | K::Property | K::ClassInitializer | K::SecondaryConstructor | K::ObjectLiteral => local = true,
                _ => {}
            }
            // Every `UAnnotated` around it: a local function too (a variable to UAST), a
            // parameter (for a default value), an annotated expression (each measured).
            let annotated = matches!(
                f.tree.k(a),
                K::Fun | K::Class | K::ObjectDeclaration | K::Property | K::PropertyAccessor | K::SecondaryConstructor | K::ValueParameter
            );
            if target.is_none() && annotated {
                target = target_api(f, a);
            }
            if target.is_none() && f.tree.k(a) == K::Annotated {
                let entries = f.tree.children(a).flat_map(|e| match f.tree.k(e) {
                    K::AnnotationEntry => vec![e],
                    K::Annotation => f.tree.children(e).filter(|&x| f.tree.k(x) == K::AnnotationEntry).collect(),
                    _ => Vec::new(),
                });
                target = combine(f, entries);
            }
            p = f.tree.parent_of(a);
        }
        if target.is_none() {
            target = file_target_api(f);
        }
        if local {
            flags |= F_LOCAL;
        }
        match target {
            Some(None) => flags |= F_SKIP,
            Some(Some(level)) => flags |= (level as u64) << TARGET_SHIFT,
            None => {}
        }
        let own = f.name(n).unwrap_or(b"Companion");
        let mut relative = Vec::new();
        for o in outer.iter().rev() {
            relative.extend_from_slice(o);
            relative.push(b'.');
        }
        relative.extend_from_slice(own);
        out.fact(CLASS, n, off, &relative, package_name(f), b"", flags);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let classes = p.own(CLASS);
        if !classes.iter().any(|c| c.n & F_DIRECT != 0) {
            return;
        }
        let h = Hierarchy::new(p, classes, p.own(SUPER), p.own(STAR), F_LOCAL, None);
        let mut methods: std::collections::HashMap<(u32, u32), Vec<&Fact>> = std::collections::HashMap::new();
        for m in p.own(METHOD) {
            methods.entry((m.file, m.n as u32)).or_default().push(m);
        }
        let mut state = vec![0u8; classes.len()];
        for (i, c) in classes.iter().enumerate() {
            if c.n & F_SKIP != 0 || !h.reaches(i, F_DIRECT, &mut state) {
                continue;
            }
            let min_sdk = p.min_sdk.max((c.n >> TARGET_SHIFT) as u32);
            if min_sdk >= CONCRETE_IN {
                continue;
            }
            let chain = h.chain(i);
            // A library class in the hierarchy: its methods are not known.
            if chain.iter().any(|&k| h.supers[k].iter().any(|(t, tag)| t.is_none() && *tag == b"class")) {
                continue;
            }
            for name in METHODS {
                let found = chain.iter().any(|&k| methods.get(&(classes[k].file, classes[k].off)).is_some_and(|v| v.iter().any(|m| p.s(m.a) == name)));
                if !found {
                    let msg = format!(
                        "Must override `{SERVICE}.{}({NOTIFICATION})`: Method was abstract until {CONCRETE_IN}, and your `minSdkVersion` is {min_sdk}",
                        String::from_utf8_lossy(name)
                    );
                    out.report(&OVERRIDE_ABSTRACT, c, msg);
                    break;
                }
            }
        }
    }
}

/// Whether a type reference is the class `fq`, nullable or not.
fn is_type(f: &KtFile, mut t: u32, fq: &str) -> bool {
    if let Some(n) = f.tree.child(t, K::NullableType) {
        t = n;
    }
    f.tree.child(t, K::UserType).is_some_and(|u| f.tree.child(u, K::TypeArgumentList).is_none() && user_type_names(f, u, fq))
}

/// The API level a declaration's target-API annotations give: `None` if it has none,
/// `Some(None)` if greenlight cannot evaluate one of them.
fn target_api(f: &KtFile, decl: u32) -> Option<Option<u32>> {
    combine(f, f.annotations(decl))
}

/// The same for the file's annotations (`@file:RequiresApi(…)`).
fn file_target_api(f: &KtFile) -> Option<Option<u32>> {
    let list = f.tree.child(0, K::FileAnnotationList)?;
    combine(f, f.tree.descendants(list).filter(|&n| f.tree.k(n) == K::AnnotationEntry))
}

fn combine(f: &KtFile, entries: impl Iterator<Item = u32>) -> Option<Option<u32>> {
    let mut result: Option<Option<u32>> = None;
    for a in entries {
        let Some(level) = annotation_level(f, a) else { continue };
        result = Some(match (result, level) {
            (Some(None), _) | (_, None) => None,
            (Some(Some(x)), Some(y)) => Some(x.max(y)),
            (None, Some(y)) => Some(y),
        });
    }
    result
}

/// `None` if the entry is not a target-API annotation; `Some(level)` if it is, with the level
/// when it is an integer literal.
fn annotation_level(f: &KtFile, entry: u32) -> Option<Option<u32>> {
    let name = f.annotation_name(entry);
    let ty = f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType))?;
    let keys: &[&[u8]] = if name == b"RequiresApi" && REQUIRES_API.iter().any(|fq| user_type_names(f, ty, fq)) {
        &[b"value", b"api"]
    } else if name == b"TargetApi" && (user_type_names(f, ty, TARGET_API) || (f.tree.child(ty, K::UserType).is_none() && imported(f, b"TargetApi").is_none())) {
        // lint also accepts a `TargetApi` it cannot resolve (missing imports).
        &[b"value"]
    } else if OTHER_TARGETS.contains(&name) {
        return Some(None);
    } else {
        return None;
    };
    let list = f.tree.child(entry, K::ValueArgumentList);
    let mut args = list.map(|l| f.tree.children(l).filter(|&a| f.tree.k(a) == K::ValueArgument).collect::<Vec<_>>()).unwrap_or_default();
    if args.len() != 1 {
        return Some(None);
    }
    let a = args.remove(0);
    if let Some(n) = f.tree.child(a, K::ValueArgumentName) {
        if !keys.contains(&f.text(n)) {
            return Some(None);
        }
    }
    let Some(e) = arg_expression(f, a) else { return Some(None) };
    if f.tree.k(e) != K::IntConst {
        return Some(None);
    }
    let t = f.text(e);
    let digits: Vec<u8> = t.iter().copied().filter(|&c| c != b'_').collect();
    Some(std::str::from_utf8(&digits).ok().and_then(|s| s.parse::<u32>().ok()))
}
