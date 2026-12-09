//! lint's `AnnotationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AnnotationDetector.kt`.
//! Issues:
//! - SupportAnnotationUsage: Incorrect support annotation usage (kotlin-syntactic)
//! - ShiftFlags: Dangerous Flag Constant Declaration (kotlin-syntactic)
//! - LocalSuppress: @SuppressLint on invalid element (kotlin-syntactic)
//! - SwitchIntDef: Missing @IntDef in Switch (kotlin-semantic)
//! - UniqueConstants: Overlapping Enumeration Constants (kotlin-syntactic)
//! - UseRequiresApi: Use @RequiresApi instead of @TargetApi (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java). The detector visits every `UAnnotation`; greenlight walks
//! the file's annotation entries once (`kt_file`) and, for the few whose name can be one of the
//! annotations the detector knows, works out from the tree what UAST would hand the detector:
//!
//! - **Which annotation it is.** `UAnnotation.qualifiedName` comes from resolving the name; here
//!   it comes from the file's imports: an explicit import (or alias), else the file's own
//!   package, else the package of a `*` import. A simple name that Kotlin imports by default is
//!   not taken over by a `*` import (measured: `@IntRange` with `import androidx.annotation.*`,
//!   and `@Target` with `import java.lang.annotation.*`, are not reported), so `IntRange` and
//!   `Target` need an explicit import.
//! - **Where it sits, and how often lint sees it** (`annotation.uastParent`). Measured against
//!   lint 9.6 (K2 UAST): an annotation on a property without a backing field is not visited at
//!   all; one on an enum entry with a body is visited twice (the entry's field and its class);
//!   one on a primary constructor parameter is visited once, twice or three times depending on
//!   the `@Target`s of the annotation class in the library on the classpath (data classes add
//!   the `copy` parameter, some annotations land on the field as well). That last case is
//!   decidable only for the annotations measured here (`TargetApi`, `RestrictTo`,
//!   `VisibleForTesting`), so the other checks skip primary constructor parameters.
//! - **Types** (`checkTargetType`, `@CheckResult`, `@ReturnThis`): the declared Kotlin type,
//!   spelled out (`Int`, `String?`, `IntArray`, `Array<String>`, …), or the type of a literal
//!   initializer or expression body; never a guess. Anything else (classes, generics, inferred
//!   non-literal types) is left alone.
//! - **Constants** (`ConstantEvaluator`): literals, signs, parentheses, integer arithmetic, and
//!   `const val`s declared in the same file, found by Kotlin's scope rules (enclosing classes and
//!   their companions, then the file's top level). A name that could be declared elsewhere (an
//!   import, another file of the package, an inherited member) makes the check say nothing for
//!   that annotation, since lint, which can see it, might decide otherwise.
//!
//! LocalSuppress never reports on Kotlin: `checkSuppressAnnotation` wants the id as a
//! `ULiteralExpression`, and a Kotlin string is a `KotlinStringTemplateUPolyadicExpression`
//! (measured: `@SuppressLint("NewApi") val x = 1` is reported in Java, never in Kotlin). The port
//! is therefore exactly "no findings in Kotlin".

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SUPPORT_ANNOTATION_USAGE: RuleMeta = RuleMeta {
    id: "SupportAnnotationUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SHIFT_FLAGS: RuleMeta = RuleMeta {
    id: "ShiftFlags",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCAL_SUPPRESS: RuleMeta = RuleMeta {
    id: "LocalSuppress",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNIQUE_CONSTANTS: RuleMeta = RuleMeta {
    id: "UniqueConstants",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_REQUIRES_API: RuleMeta = RuleMeta {
    id: "UseRequiresApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SWITCH_INT_DEF: RuleMeta = RuleMeta {
    id: "SwitchIntDef",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &SUPPORT_ANNOTATION_USAGE,
    &SHIFT_FLAGS,
    &LOCAL_SUPPRESS,
    &UNIQUE_CONSTANTS,
    &USE_REQUIRES_API,
    &SWITCH_INT_DEF,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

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
        // Aliased imports are the only way an unknown simple name can be a known annotation.
        let mut aliases = false;
        for i in imports(f) {
            aliases |= i.alias.is_some();
        }
        let kinds = &f.tree;
        for n in 0..kinds.len() {
            if kinds.k(n) != K::AnnotationEntry {
                continue;
            }
            let Some(name) = simple_name(f, n) else { continue };
            if !aliases && !candidate(name) {
                continue;
            }
            let Some(ann) = resolve(f, n) else { continue };
            check(f, n, ann, out);
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn sem_node(&self, cx: &mut super::types::Typed, when_node: u32, out: &mut Sink) {
        if !out.is_enabled(&SWITCH_INT_DEF) {
            return;
        }
        check_switch_int_def(cx, when_node, out);
    }
}

// --- which annotation ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ann {
    TargetApi,
    JavaTarget,
    CheckResult,
    IntRange,
    FloatRange,
    Size,
    GravityInt,
    ColorInt,
    Dimension,
    Px,
    IntDef,
    LongDef,
    RequiresPermission,
    HalfFloat,
    Res,
    RestrictTo,
    VisibleForTesting,
    RequiresApi,
    EmptySuper,
    ReturnThis,
}

/// The androidx (and old support library) resource-type annotations: `type.endsWith("Res")`.
const RES: &[&[u8]] = &[
    b"AnimRes",
    b"AnimatorRes",
    b"AnyRes",
    b"ArrayRes",
    b"AttrRes",
    b"BoolRes",
    b"ColorRes",
    b"DimenRes",
    b"DrawableRes",
    b"FontRes",
    b"FractionRes",
    b"IdRes",
    b"IntegerRes",
    b"InterpolatorRes",
    b"LayoutRes",
    b"MenuRes",
    b"NavigationRes",
    b"PluralsRes",
    b"RawRes",
    b"StringRes",
    b"StyleRes",
    b"StyleableRes",
    b"TransitionRes",
    b"XmlRes",
];

fn androidx(simple: &[u8]) -> Option<Ann> {
    Some(match simple {
        b"CheckResult" => Ann::CheckResult,
        b"IntRange" => Ann::IntRange,
        b"FloatRange" => Ann::FloatRange,
        b"Size" => Ann::Size,
        b"GravityInt" => Ann::GravityInt,
        b"ColorInt" => Ann::ColorInt,
        b"Dimension" => Ann::Dimension,
        b"Px" => Ann::Px,
        b"IntDef" => Ann::IntDef,
        b"LongDef" => Ann::LongDef,
        b"RequiresPermission" => Ann::RequiresPermission,
        b"HalfFloat" => Ann::HalfFloat,
        b"RestrictTo" => Ann::RestrictTo,
        b"VisibleForTesting" => Ann::VisibleForTesting,
        b"RequiresApi" => Ann::RequiresApi,
        b"EmptySuper" => Ann::EmptySuper,
        b"ReturnThis" => Ann::ReturnThis,
        s if RES.contains(&s) => Ann::Res,
        _ => return None,
    })
}

/// The annotation a fully qualified name is, if the detector cares about it.
fn known(fq: &[u8]) -> Option<Ann> {
    match fq {
        b"android.annotation.TargetApi" => return Some(Ann::TargetApi),
        b"java.lang.annotation.Target" => return Some(Ann::JavaTarget),
        _ => {}
    }
    // `@ReturnThis`, `@EmptySuper` and `@OpenForTesting` are compared with the androidx name only.
    if let Some(s) = fq.strip_prefix(b"androidx.annotation.") {
        return androidx(s);
    }
    if let Some(s) = fq.strip_prefix(b"android.support.annotation.") {
        return androidx(s).filter(|a| !matches!(a, Ann::EmptySuper | Ann::ReturnThis));
    }
    None
}

/// Whether a simple name, as written, can be one of the known annotations.
fn candidate(s: &[u8]) -> bool {
    matches!(s, b"TargetApi" | b"Target") || androidx(s).is_some()
}

/// The last name of an annotation entry's type: `Target` of `@java.lang.annotation.Target`.
fn simple_name<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a [u8]> {
    let ty = f.tree.child(entry, K::TypeReference)?;
    let ut = f.tree.child(ty, K::UserType)?;
    let name = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last()?;
    Some(f.text(name))
}

/// What an annotation entry's name resolves to, going by the file's imports.
fn resolve(f: &KtFile, entry: u32) -> Option<Ann> {
    let ty = f.tree.child(entry, K::TypeReference)?;
    let ut = f.tree.child(ty, K::UserType)?;
    if f.tree.child(ut, K::TypeArgumentList).is_some() {
        return None;
    }
    if f.tree.child(ut, K::UserType).is_some() {
        // Qualified: the name as written.
        let mut fq = Vec::new();
        for t in f.tok_range(ut) {
            fq.extend_from_slice(f.tok_text(t));
        }
        return known(&fq);
    }
    let s = f.text(ut);
    let fq = resolve_simple(f, s)?;
    known(&fq)
}

/// Simple names Kotlin imports by default that collide with a known annotation: a `*` import does
/// not take them over, only an explicit one.
const DEFAULT_IMPORTED: &[&[u8]] = &[b"IntRange", b"Target"];

/// The fully qualified name a simple classifier name has in this file, if it is one the detector
/// knows (explicit import, then the file's package, then `*` imports).
fn resolve_simple(f: &KtFile, s: &[u8]) -> Option<Vec<u8>> {
    for i in imports(f) {
        if !i.star && i.local_name() == s {
            return Some(i.path.to_vec());
        }
    }
    if DEFAULT_IMPORTED.contains(&s) {
        return None;
    }
    let join = |pkg: &[u8]| {
        let mut v = pkg.to_vec();
        if !v.is_empty() {
            v.push(b'.');
        }
        v.extend_from_slice(s);
        v
    };
    let own = join(package_name(f));
    if known(&own).is_some() {
        return Some(own);
    }
    let mut found: Option<Vec<u8>> = None;
    for i in imports(f) {
        if i.star {
            let c = join(i.path);
            if known(&c).is_some() {
                if found.as_ref().is_some_and(|p| *p != c) {
                    return None; // ambiguous
                }
                found = Some(c);
            }
        }
    }
    found
}

/// Whether an annotation entry is `kotlin.annotation.Target` (what Kotlin's `@Target` means unless
/// something else is imported under that name).
fn is_kotlin_target(f: &KtFile, entry: u32) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return false };
    let Some(ut) = f.tree.child(ty, K::UserType) else { return false };
    if f.tree.child(ut, K::UserType).is_some() {
        let mut fq = Vec::new();
        for t in f.tok_range(ut) {
            fq.extend_from_slice(f.tok_text(t));
        }
        return fq == b"kotlin.annotation.Target";
    }
    let s = f.text(ut);
    for i in imports(f) {
        if !i.star && i.local_name() == s {
            return i.path == b"kotlin.annotation.Target";
        }
    }
    s == b"Target"
}

/// Whether an annotation entry is `kotlin.Deprecated` or `java.lang.Deprecated`.
fn is_deprecated_annotation(f: &KtFile, entry: u32) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return false };
    let Some(ut) = f.tree.child(ty, K::UserType) else { return false };
    if f.tree.child(ut, K::UserType).is_some() {
        let mut fq = Vec::new();
        for t in f.tok_range(ut) {
            fq.extend_from_slice(f.tok_text(t));
        }
        return fq == b"kotlin.Deprecated" || fq == b"java.lang.Deprecated";
    }
    let s = f.text(ut);
    for i in imports(f) {
        if !i.star && i.local_name() == s {
            return i.path == b"kotlin.Deprecated" || i.path == b"java.lang.Deprecated";
        }
    }
    s == b"Deprecated"
}

/// The use-site target of an annotation entry: `get` of `@get:Foo`.
fn use_site(f: &KtFile, entry: u32) -> Option<Soft> {
    let r = f.tok_range(entry);
    if r.len() >= 3 && f.tok(r.start + 1).kind == T::Ident && f.tok(r.start + 2).kind == T::Colon {
        return Some(f.tok(r.start + 1).soft());
    }
    None
}

// --- where it sits -------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ParamOf {
    /// A primary constructor's parameter; the class.
    Primary(u32),
    /// A named or anonymous function's, a secondary constructor's or a setter's parameter.
    Function,
    Lambda,
    Catch,
    For,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Site {
    File,
    /// An annotated expression.
    Expr,
    /// A named member or top-level function.
    Fun(u32),
    LocalFun(u32),
    /// A constructor and its class.
    Ctor(u32, u32),
    /// A class, interface or named object.
    Class(u32),
    EnumEntry(u32),
    /// A member or top-level property.
    Prop(u32),
    LocalProp(u32),
    /// A property accessor and its property.
    Accessor(u32, u32),
    Param(u32, ParamOf),
    Destructuring,
    /// Not visited by lint, or not worked out here.
    Unknown,
}

fn site(f: &KtFile, entry: u32) -> Site {
    let Some(p) = f.tree.parent_of(entry) else { return Site::Unknown };
    match f.tree.k(p) {
        K::FileAnnotationList => return Site::File,
        K::Annotated => return Site::Expr,
        K::ModifierList => {}
        _ => return Site::Unknown,
    }
    let Some(decl) = f.tree.parent_of(p) else { return Site::Unknown };
    let parent_kind = f.tree.parent_of(decl).map(|g| f.tree.k(g));
    match f.tree.k(decl) {
        K::Fun => {
            if f.name(decl).is_none() {
                Site::Unknown
            } else if matches!(parent_kind, Some(K::File) | Some(K::ClassBody)) {
                Site::Fun(decl)
            } else {
                Site::LocalFun(decl)
            }
        }
        K::PrimaryConstructor => match f.tree.parent_of(decl) {
            Some(c) if f.tree.k(c) == K::Class => Site::Ctor(decl, c),
            _ => Site::Unknown,
        },
        K::SecondaryConstructor => match f.tree.ancestor(decl, &[K::Class, K::ObjectDeclaration]) {
            Some(c) if f.tree.k(c) == K::Class => Site::Ctor(decl, c),
            _ => Site::Unknown,
        },
        K::Class => Site::Class(decl),
        K::ObjectDeclaration => {
            if parent_kind == Some(K::ObjectLiteral) {
                Site::Unknown
            } else {
                Site::Class(decl)
            }
        }
        K::EnumEntry => Site::EnumEntry(decl),
        K::Property => {
            if matches!(parent_kind, Some(K::File) | Some(K::ClassBody)) {
                Site::Prop(decl)
            } else {
                Site::LocalProp(decl)
            }
        }
        K::PropertyAccessor => match f.tree.parent_of(decl) {
            Some(prop) if f.tree.k(prop) == K::Property && !is_local(f, prop) => Site::Accessor(decl, prop),
            _ => Site::Unknown,
        },
        K::ValueParameter => {
            let list = f.tree.parent_of(decl);
            let of = match list.map(|l| f.tree.k(l)) {
                Some(K::ValueParameterList) => {
                    let owner = list.and_then(|l| f.tree.parent_of(l));
                    match owner.map(|o| f.tree.k(o)) {
                        Some(K::PrimaryConstructor) => match owner.and_then(|o| f.tree.parent_of(o)) {
                            Some(c) if f.tree.k(c) == K::Class => ParamOf::Primary(c),
                            _ => ParamOf::Other,
                        },
                        Some(K::Fun) | Some(K::SecondaryConstructor) | Some(K::PropertyAccessor) => ParamOf::Function,
                        Some(K::FunctionLiteral) => ParamOf::Lambda,
                        Some(K::Catch) => ParamOf::Catch,
                        _ => ParamOf::Other,
                    }
                }
                Some(K::For) => ParamOf::For,
                _ => ParamOf::Other,
            };
            Site::Param(decl, of)
        }
        K::DestructuringDeclaration => Site::Destructuring,
        _ => Site::Unknown,
    }
}

fn is_var(f: &KtFile, decl: u32) -> bool {
    f.own_token(decl, T::Var).is_some()
}

fn has_val_or_var(f: &KtFile, param: u32) -> bool {
    f.own_token(param, T::Val).is_some() || f.own_token(param, T::Var).is_some()
}

/// The class or object whose body a member is declared in.
fn container(f: &KtFile, decl: u32) -> Option<u32> {
    let body = f.tree.parent_of(decl)?;
    if f.tree.k(body) != K::ClassBody {
        return None;
    }
    f.tree.parent_of(body)
}

fn in_interface(f: &KtFile, decl: u32) -> bool {
    container(f, decl).is_some_and(|c| f.tree.k(c) == K::Class && is_interface(f, c))
}

fn accessor(f: &KtFile, prop: u32, which: Soft) -> Option<u32> {
    f.tree.children(prop).find(|&c| f.tree.k(c) == K::PropertyAccessor && f.first_tok_soft_after_modifiers(c) == which)
}

trait AccessorKind {
    fn first_tok_soft_after_modifiers(&self, acc: u32) -> Soft;
}

impl AccessorKind for KtFile<'_> {
    /// `get` or `set`: the accessor's own soft keyword.
    fn first_tok_soft_after_modifiers(&self, acc: u32) -> Soft {
        let mut t = self.tree.tok_start[acc as usize];
        if let Some(m) = self.tree.child(acc, K::ModifierList) {
            t = self.tree.tok_end[m as usize];
        }
        if t < self.tree.tok_end[acc as usize] {
            self.tok(t).soft()
        } else {
            Soft::None
        }
    }
}

fn has_body(f: &KtFile, decl: u32) -> bool {
    f.tree.child(decl, K::Block).is_some() || f.own_token(decl, T::Eq).is_some()
}

/// Whether a member or top-level property has a backing field (a delegated one has `x$delegate`
/// instead, handled by the caller).
fn has_backing_field(f: &KtFile, prop: u32) -> bool {
    if f.has_modifier(prop, Soft::Abstract) || f.has_modifier(prop, Soft::Expect) || in_interface(f, prop) {
        return false;
    }
    if receiver_type(f, prop).is_some() || f.tree.child(prop, K::PropertyDelegate).is_some() {
        return false;
    }
    if initializer(f, prop).is_some() || f.has_modifier(prop, Soft::Lateinit) {
        return true;
    }
    let getter = accessor(f, prop, Soft::Get);
    let setter = accessor(f, prop, Soft::Set);
    if getter.map_or(true, |g| !has_body(f, g)) {
        return true;
    }
    if is_var(f, prop) && setter.map_or(true, |s| !has_body(f, s)) {
        return true;
    }
    // Custom accessors that use `field` but no initializer: measured, lint sees no field
    // (`val x: Int get() = field` is not reported; it does not compile either).
    false
}

/// The `@JvmName` a function or accessor is given (`us`: the use-site target it must carry, on a
/// property). `Err(())` when there is one whose name cannot be read here.
fn jvm_name<'a>(f: &KtFile<'a>, decl: u32, us: Option<Soft>) -> Result<Option<&'a [u8]>, ()> {
    for a in f.annotations(decl) {
        if use_site(f, a) != us || !is_jvm_name(f, a) {
            continue;
        }
        let e = args(f, a).next().and_then(|v| arg_expr(f, v)).ok_or(())?;
        return plain_string(f, deparenthesize(f, e)).map(Some).ok_or(());
    }
    Ok(None)
}

fn is_jvm_name(f: &KtFile, entry: u32) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return false };
    let Some(ut) = f.tree.child(ty, K::UserType) else { return false };
    if f.tree.child(ut, K::UserType).is_some() {
        let mut fq = Vec::new();
        for t in f.tok_range(ut) {
            fq.extend_from_slice(f.tok_text(t));
        }
        return fq == b"kotlin.jvm.JvmName";
    }
    let s = f.text(ut);
    for i in imports(f) {
        if !i.star && i.local_name() == s {
            return i.path == b"kotlin.jvm.JvmName";
        }
    }
    s == b"JvmName"
}

/// Kotlin's receiver_type helper works on functions; a property's receiver is the type before its
/// name too.
fn receiver_type(f: &KtFile, decl: u32) -> Option<u32> {
    let name = f.name_node(decl)?;
    f.tree.children(decl).find(|&c| c < name && f.tree.k(c) == K::TypeReference)
}

/// A getter (or setter) method exists for this property and is not private.
fn has_public_accessor(f: &KtFile, prop: u32, setter: bool) -> bool {
    if f.has_modifier(prop, Soft::Private) {
        return false;
    }
    if setter {
        if !is_var(f, prop) {
            return false;
        }
        if let Some(s) = accessor(f, prop, Soft::Set) {
            if f.has_modifier(s, Soft::Private) {
                return false;
            }
        }
    }
    true
}

/// `JvmAbi.startsWithIsPrefix`.
fn is_prefixed(name: &[u8]) -> bool {
    name.len() > 2 && name.starts_with(b"is") && !name[2].is_ascii_lowercase()
}

fn capitalize_ascii(name: &[u8]) -> String {
    let mut s = String::from_utf8_lossy(name).into_owned();
    if let Some(c) = s.get(0..1) {
        if c.as_bytes()[0].is_ascii_lowercase() {
            let up = c.to_ascii_uppercase();
            s.replace_range(0..1, &up);
        }
    }
    s
}

/// `JvmAbi.getterName` / `setterName`.
fn accessor_name(name: &[u8], setter: bool) -> String {
    if setter {
        if is_prefixed(name) {
            format!("set{}", String::from_utf8_lossy(&name[2..]))
        } else {
            format!("set{}", capitalize_ascii(name))
        }
    } else if is_prefixed(name) {
        String::from_utf8_lossy(name).into_owned()
    } else {
        format!("get{}", capitalize_ascii(name))
    }
}

/// How many times lint visits an annotation at this place, for the checks that do not care what
/// the annotation is attached to. `None`: not worked out (the caller says nothing).
fn visits(f: &KtFile, site: Site, us: Option<Soft>) -> Option<u8> {
    Some(match site {
        Site::File | Site::Expr | Site::Destructuring => 1,
        Site::Fun(_) | Site::LocalFun(_) | Site::Ctor(..) | Site::Class(_) | Site::LocalProp(_) => {
            if us.is_some() {
                return None;
            }
            1
        }
        Site::EnumEntry(e) => {
            if us.is_some() {
                return None;
            }
            if f.tree.child(e, K::ClassBody).is_some() {
                2
            } else {
                1
            }
        }
        Site::Prop(p) => match us {
            None | Some(Soft::Field) => {
                if f.tree.child(p, K::PropertyDelegate).is_some() {
                    if us.is_some() {
                        return None;
                    }
                    1
                } else if has_backing_field(f, p) {
                    1
                } else {
                    0
                }
            }
            Some(Soft::Get) if has_public_accessor(f, p, false) => 1,
            Some(Soft::Set) if has_public_accessor(f, p, true) => 1,
            _ => return None,
        },
        Site::Accessor(a, p) => {
            if us.is_some() {
                return None;
            }
            let setter = f.first_tok_soft_after_modifiers(a) == Soft::Set;
            if !has_public_accessor(f, p, setter) || f.has_modifier(a, Soft::Private) {
                return None;
            }
            1
        }
        Site::Param(_, of) => match of {
            ParamOf::Function | ParamOf::Catch | ParamOf::Lambda => {
                if us.is_some() && us != Some(Soft::Param) {
                    return None;
                }
                1
            }
            ParamOf::For => 0,
            ParamOf::Primary(_) | ParamOf::Other => return None,
        },
        Site::Unknown => return None,
    })
}

/// What `annotation.uastParent` is, for the checks that look at it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum UParent {
    /// A function (`UMethod`).
    Fun(u32),
    /// A constructor (`UMethod`, `isConstructor`) of a class.
    Ctor(u32),
    /// A property's getter or setter (`UMethod`).
    Getter(u32),
    Setter(u32),
    /// A field, local variable or parameter (`UVariable`) declared by this node.
    Variable(u32),
    Class,
    Other,
}

fn uast_parent(f: &KtFile, site: Site, us: Option<Soft>) -> Option<UParent> {
    Some(match site {
        Site::Fun(n) if us.is_none() => UParent::Fun(n),
        Site::Ctor(_, c) if us.is_none() => UParent::Ctor(c),
        Site::Class(_) if us.is_none() => UParent::Class,
        Site::Prop(p) => match us {
            None | Some(Soft::Field) => UParent::Variable(p),
            Some(Soft::Get) => UParent::Getter(p),
            Some(Soft::Set) => UParent::Setter(p),
            _ => return None,
        },
        Site::LocalProp(p) if us.is_none() => UParent::Variable(p),
        Site::Accessor(a, p) if us.is_none() => {
            if f.first_tok_soft_after_modifiers(a) == Soft::Set {
                UParent::Setter(p)
            } else {
                UParent::Getter(p)
            }
        }
        Site::Param(n, ParamOf::Function | ParamOf::Catch) if us.is_none() || us == Some(Soft::Param) => UParent::Variable(n),
        Site::File | Site::Expr | Site::LocalFun(_) | Site::Destructuring | Site::Param(_, ParamOf::Lambda) => UParent::Other,
        _ => return None,
    })
}

// --- the checks ----------------------------------------------------------------------------------

fn check(f: &KtFile, entry: u32, ann: Ann, out: &mut Sink) {
    let at = f.span(entry).0;
    let us = use_site(f, entry);
    let site = site(f, entry);
    let report = |out: &mut Sink, times: u8, msg: &str| {
        for _ in 0..times {
            out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, msg);
        }
    };
    match ann {
        Ann::TargetApi => use_requires_api(f, entry, site, us, out),
        Ann::JavaTarget => java_target(f, entry, site, us, out),
        Ann::IntDef | Ann::LongDef => {
            if site_is_class(site, us) {
                unique_values(f, entry, out);
                shift_flags(f, entry, out);
            }
        }
        Ann::RestrictTo | Ann::VisibleForTesting => {
            if let Site::Param(p, ParamOf::Primary(class)) = site {
                constructor_parameter(f, entry, ann, p, class, us, out);
                return;
            }
            if ann == Ann::RestrictTo {
                let Some(times) = visits(f, site, us) else { return };
                restrict_to(f, entry, site, times, out);
            }
        }
        _ => {
            let Some(times) = visits(f, site, us) else { return };
            if times == 0 {
                return;
            }
            let parent = uast_parent(f, site, us);
            match ann {
                Ann::CheckResult => {
                    if let Some(UParent::Fun(fun)) = parent {
                        if returns_void(f, fun) == Some(true) {
                            report(out, times, "@CheckResult should not be specified on `void` methods");
                        }
                    } else if let Some(UParent::Setter(_)) = parent {
                        report(out, times, "@CheckResult should not be specified on `void` methods");
                    }
                }
                Ann::IntRange | Ann::FloatRange => {
                    let int = ann == Ann::IntRange;
                    if int {
                        target_type(f, entry, parent, &["int", "long"], times, out);
                    } else {
                        target_type(f, entry, parent, &["float", "double"], times, out);
                    }
                    let order: &[&[u8]] = if int { &[b"from", b"to"] } else { &[b"from", b"to", b"fromInclusive", b"toInclusive"] };
                    let from = attr(f, entry, b"from", order);
                    let to = attr(f, entry, b"to", order);
                    let invalid = if int {
                        let Some(from) = long_or(f, from, i64::MIN) else { return };
                        let Some(to) = long_or(f, to, i64::MAX) else { return };
                        from > to
                    } else {
                        let Some(from) = double_or(f, from, f64::NEG_INFINITY) else { return };
                        let Some(to) = double_or(f, to, f64::INFINITY) else { return };
                        from > to
                    };
                    if invalid {
                        report(out, times, "Invalid range: the `from` attribute must be less than the `to` attribute");
                    }
                }
                Ann::Size => {
                    let order: &[&[u8]] = &[b"value", b"min", b"max", b"multiple"];
                    const UNSET: i64 = -42;
                    let Some(exact) = long_or(f, attr(f, entry, b"value", order), UNSET) else { return };
                    let Some(min) = long_or(f, attr(f, entry, b"min", order), i64::MIN) else { return };
                    let Some(max) = long_or(f, attr(f, entry, b"max", order), i64::MAX) else { return };
                    let Some(multiple) = long_or(f, attr(f, entry, b"multiple", order), 1) else { return };
                    if min > max {
                        report(out, times, "Invalid size range: the `min` attribute must be less than the `max` attribute");
                    } else if multiple < 1 {
                        report(out, times, "The size multiple must be at least 1");
                    } else if exact < 0 && exact != UNSET || min < 0 && min != i64::MIN {
                        report(out, times, "The size can't be negative");
                    }
                }
                Ann::GravityInt | Ann::ColorInt | Ann::Res => target_type(f, entry, parent, &["int", "long"], times, out),
                Ann::Dimension | Ann::Px => target_type(f, entry, parent, &["int", "long", "float", "double"], times, out),
                Ann::HalfFloat => target_type(f, entry, parent, &["short"], times, out),
                Ann::RequiresPermission => {
                    if matches!(parent, Some(UParent::Fun(_) | UParent::Ctor(_) | UParent::Getter(_) | UParent::Setter(_))) {
                        requires_permission(f, entry, times, out);
                    }
                }
                Ann::RequiresApi => {
                    if no_arguments(f, entry) {
                        report(out, times, "Must specify an API level");
                    }
                }
                Ann::EmptySuper => {
                    if let Some(UParent::Fun(fun)) = parent {
                        if is_final(f, fun) {
                            report(out, times, "`@EmptySuper` is pointless on a final method");
                        }
                    }
                }
                Ann::ReturnThis => {
                    if let Some(UParent::Fun(fun)) = parent {
                        let void_or_primitive = match returns_void(f, fun) {
                            Some(true) => true,
                            Some(false) => return_type(f, fun).and_then(|t| java_type(f, t, false)).is_some_and(|t| t.primitive),
                            None => false,
                        };
                        if void_or_primitive && !f.has_modifier(fun, Soft::Suspend) {
                            report(out, times, "`@ReturnThis` should not be specified on `void` or primitive methods");
                        }
                    } else if let Some(UParent::Setter(_)) = parent {
                        report(out, times, "`@ReturnThis` should not be specified on `void` or primitive methods");
                    }
                }
                _ => {}
            }
        }
    }
}

fn site_is_class(site: Site, us: Option<Soft>) -> bool {
    matches!(site, Site::Class(_)) && us.is_none()
}

fn args<'a>(f: &'a KtFile, entry: u32) -> impl Iterator<Item = u32> + 'a {
    let list = f.tree.child(entry, K::ValueArgumentList);
    list.into_iter().flat_map(move |l| f.tree.children(l)).filter(move |&c| f.tree.k(c) == K::ValueArgument)
}

fn no_arguments(f: &KtFile, entry: u32) -> bool {
    args(f, entry).next().is_none()
}

fn arg_name<'a>(f: &KtFile<'a>, arg: u32) -> Option<&'a [u8]> {
    f.tree.child(arg, K::ValueArgumentName).map(|n| f.text(n))
}

fn arg_expr(f: &KtFile, arg: u32) -> Option<u32> {
    f.tree.children(arg).find(|&c| f.tree.k(c) != K::ValueArgumentName)
}

/// `findDeclaredAttributeValue(name)`: a named argument, or the positional one in that place of
/// the annotation's parameters (`order`, as androidx declares them).
fn attr(f: &KtFile, entry: u32, name: &[u8], order: &[&[u8]]) -> Option<u32> {
    let mut i = 0;
    for a in args(f, entry) {
        match arg_name(f, a) {
            Some(n) => {
                if n == name {
                    return arg_expr(f, a);
                }
            }
            None => {
                if order.get(i) == Some(&name) {
                    return arg_expr(f, a);
                }
                i += 1;
            }
        }
    }
    None
}

// --- UseRequiresApi -------------------------------------------------------------------------------

fn use_requires_api(f: &KtFile, entry: u32, site: Site, us: Option<Soft>, out: &mut Sink) {
    // `annotation.attributeValues.firstOrNull()?.sourcePsi?.text`: the whole first argument.
    let value = args(f, entry).next().map(|a| f.text_str(a)).unwrap_or("");
    let base = format!("Use `@RequiresApi({value})` instead of `@TargetApi` to propagate the requirement");
    let callers = |name: &str| format!("{base} to callers of `{name}`");
    let accessors = |name: &str| format!("{base} to accessors of `{name}`");
    let users = |name: &str| format!("{base} to users of `{name}`");
    let name_of = |n: u32| String::from_utf8_lossy(f.name(n).unwrap_or(b"")).into_owned();
    let at = f.span(entry).0;
    let mut say = |msg: String| out.report(&USE_REQUIRES_API, entry, at, msg);
    // A property's getter or setter, unless lint would see a mangled (`internal`) or no method.
    let accessor_msg = |prop: u32, setter: bool| -> Option<String> {
        if !has_public_accessor(f, prop, setter) || f.has_modifier(prop, Soft::Internal) {
            return None;
        }
        // `@get:JvmName("…")` on the property, or `@JvmName` on the accessor itself.
        let which = if setter { Soft::Set } else { Soft::Get };
        let mut renamed = jvm_name(f, prop, Some(which)).ok()?;
        if renamed.is_none() {
            if let Some(acc) = accessor(f, prop, which) {
                renamed = jvm_name(f, acc, None).ok()?;
            }
        }
        if let Some(n) = renamed {
            return Some(callers(&String::from_utf8_lossy(n)));
        }
        Some(callers(&accessor_name(f.name(prop)?, setter)))
    };
    match site {
        Site::File | Site::Expr | Site::LocalFun(_) | Site::Param(_, ParamOf::Lambda) => {
            if us.is_none() || site == Site::File {
                say(base.clone());
            }
        }
        Site::Fun(n) => {
            // An internal function's JVM name is mangled with the module name.
            if us.is_none() && !f.has_modifier(n, Soft::Internal) {
                match jvm_name(f, n, None) {
                    Ok(Some(j)) => say(callers(&String::from_utf8_lossy(j))),
                    Ok(None) => say(callers(&name_of(n))),
                    Err(()) => {}
                }
            }
        }
        Site::Ctor(_, class) => {
            if us.is_none() {
                say(callers(&name_of(class)));
            }
        }
        Site::Class(c) => {
            if us.is_none() {
                let name = if f.name(c).is_none() && f.tree.k(c) == K::ObjectDeclaration { "Companion".to_string() } else { name_of(c) };
                say(users(&name));
            }
        }
        Site::EnumEntry(e) => {
            if us.is_none() {
                say(accessors(&name_of(e)));
                if f.tree.child(e, K::ClassBody).is_some() {
                    say(users(&name_of(e)));
                }
            }
        }
        Site::Prop(p) => match us {
            None | Some(Soft::Field) => {
                if f.tree.child(p, K::PropertyDelegate).is_some() {
                    if us.is_none() {
                        say(accessors(&format!("{}$delegate", name_of(p))));
                    }
                } else if has_backing_field(f, p) {
                    say(accessors(&name_of(p)));
                }
            }
            Some(Soft::Get) | Some(Soft::Set) => {
                if let Some(m) = accessor_msg(p, us == Some(Soft::Set)) {
                    say(m);
                }
            }
            _ => {}
        },
        Site::LocalProp(p) => {
            if us.is_none() {
                say(accessors(&name_of(p)));
            }
        }
        Site::Accessor(a, p) => {
            if us.is_none() && !f.has_modifier(a, Soft::Private) {
                if let Some(m) = accessor_msg(p, f.first_tok_soft_after_modifiers(a) == Soft::Set) {
                    say(m);
                }
            }
        }
        Site::Param(n, of) => match of {
            ParamOf::Function | ParamOf::Catch => {
                if us.is_none() || us == Some(Soft::Param) {
                    say(accessors(&name_of(n)));
                }
            }
            ParamOf::Primary(class) => {
                if is_annotation_class(f, class) {
                    return;
                }
                let data = f.has_modifier(class, Soft::Data);
                let prop = has_val_or_var(f, n);
                match us {
                    // On the constructor parameter, or the field: one visit either way (measured,
                    // also in data classes).
                    None => say(accessors(&name_of(n))),
                    Some(Soft::Param) if !data => say(accessors(&name_of(n))),
                    Some(Soft::Field) if prop => say(accessors(&name_of(n))),
                    Some(Soft::Get) | Some(Soft::Set) if prop => {
                        let setter = us == Some(Soft::Set);
                        if f.has_modifier(n, Soft::Private) || f.has_modifier(n, Soft::Internal) || setter && f.own_token(n, T::Var).is_none() {
                            return;
                        }
                        if let Some(name) = f.name(n) {
                            say(callers(&accessor_name(name, setter)));
                        }
                    }
                    _ => {}
                }
            }
            ParamOf::For | ParamOf::Lambda | ParamOf::Other => {}
        },
        Site::Destructuring | Site::Unknown => {}
    }
}

fn is_annotation_class(f: &KtFile, class: u32) -> bool {
    f.tree.k(class) == K::Class && f.has_modifier(class, Soft::Annotation)
}

// --- @java.lang.annotation.Target on Kotlin --------------------------------------------------------

fn java_target(f: &KtFile, entry: u32, site: Site, us: Option<Soft>, out: &mut Sink) {
    // The annotated declaration's own annotations decide; only classes and functions are worked
    // out (elsewhere UAST's field/accessor split decides which annotations are "all").
    let decl = match site {
        Site::Class(c) if us.is_none() => c,
        Site::Fun(n) if us.is_none() => n,
        _ => return,
    };
    let has_target = f.annotations(decl).any(|a| a != entry && is_kotlin_target(f, a));
    let msg = if has_target {
        "Do not use `@java.lang.annotation.Target` here; it will cause the annotation to not be allowed on **any** element types from Java"
    } else {
        "Use `@kotlin.annotation.Target`, not `@java.lang.annotation.Target` here; these targets will be ignored from Kotlin and the annotation will not be allowed on **any** element types from Java"
    };
    // At the name: the last identifier of the annotation's type.
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return };
    let Some(ut) = f.tree.child(ty, K::UserType) else { return };
    let Some(name) = f.tree.children(ut).filter(|&c| f.tree.k(c) == K::NameRef).last() else { return };
    out.report(&SUPPORT_ANNOTATION_USAGE, entry, f.span(name).0, msg);
}

// --- @RestrictTo / @VisibleForTesting --------------------------------------------------------------

fn restrict_to(f: &KtFile, entry: u32, site: Site, times: u8, out: &mut Sink) {
    let at = f.span(entry).0;
    // `findDeclaredAttributeValue(ATTR_VALUE) ?: findDeclaredAttributeValue(null)`: the vararg.
    let value: Vec<u32> = args(f, entry).filter(|&a| arg_name(f, a).map_or(true, |n| n == b"value")).collect();
    if value.is_empty() {
        for _ in 0..times {
            out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, "Restrict to what? Expected at least one `RestrictTo.Scope` arguments.");
        }
        return;
    }
    if !matches!(site, Site::Class(_)) {
        return;
    }
    let subclasses = value.iter().any(|&a| f.tok_range(a).any(|t| f.tok(t).kind == T::Ident && contains(f.tok_text(t), b"SUBCLASSES")));
    if subclasses {
        for _ in 0..times {
            out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, "`RestrictTo.Scope.SUBCLASSES` should only be specified on methods and fields");
        }
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `checkConstructorParameter`, and what else lint reports for these two annotations on a
/// primary constructor parameter.
fn constructor_parameter(f: &KtFile, entry: u32, ann: Ann, param: u32, class: u32, us: Option<Soft>, out: &mut Sink) {
    if is_annotation_class(f, class) {
        return;
    }
    let data = f.has_modifier(class, Soft::Data);
    // Visits, measured: `@VisibleForTesting` (no @Target) lands on the parameter, and in a data
    // class on `copy`'s parameter too; `@RestrictTo` (no parameter target) on the field only.
    let times = match (ann, us) {
        (Ann::VisibleForTesting, None | Some(Soft::Param)) => {
            if data {
                2
            } else {
                1
            }
        }
        (Ann::RestrictTo, None) if has_val_or_var(f, param) => 1,
        _ => return,
    };
    let at = f.span(entry).0;
    if has_val_or_var(f, param) && !f.has_modifier(param, Soft::Private) {
        let name = if ann == Ann::RestrictTo { "RestrictTo" } else { "VisibleForTesting" };
        let msg = format!(
            "Did you mean `@get:{name}`? Without `get:` this annotates the constructor parameter itself instead of the associated getter."
        );
        for _ in 0..times {
            out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, msg.clone());
        }
    }
    if ann == Ann::RestrictTo {
        restrict_to(f, entry, Site::Unknown, times, out);
    }
}

// --- @RequiresPermission ---------------------------------------------------------------------------

fn requires_permission(f: &KtFile, entry: u32, times: u8, out: &mut Sink) {
    let order: &[&[u8]] = &[b"value", b"allOf", b"anyOf", b"conditional"];
    let mut set = 0;
    // `getAnnotationStringValue` / `getAnnotationStringValues`: an argument of these String
    // parameters is a constant in code that compiles, so it evaluates (to a string, or an array
    // of strings); only an empty array counts as not given.
    if attr(f, entry, b"value", order).is_some() {
        set += 1;
    }
    for name in [b"allOf".as_slice(), b"anyOf"] {
        if let Some(v) = attr(f, entry, name, order) {
            match string_values_set(f, deparenthesize(f, v)) {
                Some(true) => set += 1,
                Some(false) => {}
                None => return,
            }
        }
    }
    let at = f.span(entry).0;
    let msg = match set {
        0 => "For methods, permission annotation should specify one of `value`, `anyOf` or `allOf`",
        1 => return,
        _ => "Only specify one of `value`, `anyOf` or `allOf`",
    };
    for _ in 0..times {
        out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, msg);
    }
}

/// `getAnnotationStringValues(...) != null`, where it can be told.
fn string_values_set(f: &KtFile, v: u32) -> Option<bool> {
    match f.tree.k(v) {
        K::CollectionLiteral => Some(f.tree.children(v).next().is_some()),
        K::Call if callee_name(f, v) == Some(b"arrayOf") && value_args(f, v).next().is_some() => Some(true),
        _ => None,
    }
}

// --- types -----------------------------------------------------------------------------------------

/// A Java type as lint's `PsiType.canonicalText` spells it.
struct JType {
    /// The whole type: `int[]`, `java.lang.Integer`.
    canon: String,
    /// What `checkTargetType` compares: an array's deep component type.
    check: String,
    primitive: bool,
}

const PRIMITIVES: &[(&str, &str, &str, &str)] = &[
    // Kotlin, Java primitive, boxed, primitive array
    ("Int", "int", "java.lang.Integer", "IntArray"),
    ("Long", "long", "java.lang.Long", "LongArray"),
    ("Short", "short", "java.lang.Short", "ShortArray"),
    ("Byte", "byte", "java.lang.Byte", "ByteArray"),
    ("Float", "float", "java.lang.Float", "FloatArray"),
    ("Double", "double", "java.lang.Double", "DoubleArray"),
    ("Boolean", "boolean", "java.lang.Boolean", "BooleanArray"),
    ("Char", "char", "java.lang.Character", "CharArray"),
];

fn boxed(primitive: &str) -> Option<&'static str> {
    PRIMITIVES.iter().find(|p| p.1 == primitive).map(|p| p.2)
}

/// What a simple type name used in this file is: `Some(None)` the Kotlin built-in of that name,
/// `Some(Some(fqn))` a non-generic class declared in this file, `None` anything else (imported,
/// an alias, a local or generic class).
fn type_name(f: &KtFile, name: &[u8]) -> Option<Option<String>> {
    if imports(f).any(|i| !i.star && i.local_name() == name) {
        return None;
    }
    let mut class = None;
    for n in 0..f.tree.len() {
        match f.tree.k(n) {
            K::TypeAlias if f.name(n) == Some(name) => return None,
            K::Class | K::ObjectDeclaration if f.name(n) == Some(name) => {
                if class.is_some() || f.tree.child(n, K::TypeParameterList).is_some() {
                    return None;
                }
                class = Some(class_fqn(f, n)?);
            }
            _ => {}
        }
    }
    Some(class)
}

/// The Java type of a Kotlin type reference, for the types that are spelled out the same way
/// whatever the classpath: built-ins, `String`, `Any`, arrays of those. `ret`: in return position
/// (where `Unit` is `void`).
fn java_type(f: &KtFile, tr: u32, ret: bool) -> Option<JType> {
    let mut text = Vec::new();
    for t in f.tok_range(tr) {
        text.extend_from_slice(f.tok_text(t));
    }
    if f.tree.child(tr, K::ModifierList).is_some() {
        return None;
    }
    let mut p = TypeParser { s: &text, i: 0, f };
    let ty = p.parse(ret)?;
    if p.i != text.len() {
        return None;
    }
    Some(ty)
}

struct TypeParser<'a, 'f> {
    s: &'a [u8],
    i: usize,
    f: &'a KtFile<'f>,
}

impl TypeParser<'_, '_> {
    fn ident(&mut self) -> Option<&[u8]> {
        let start = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_') {
            self.i += 1;
        }
        if self.i == start {
            None
        } else {
            Some(&self.s[start..self.i])
        }
    }

    fn eat(&mut self, b: u8) -> bool {
        if self.s.get(self.i) == Some(&b) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    /// A (possibly `kotlin.`-qualified) simple name.
    fn name(&mut self) -> Option<(Vec<u8>, bool)> {
        let first = self.ident()?.to_vec();
        if first == b"kotlin" && self.eat(b'.') {
            let n = self.ident()?.to_vec();
            if self.s.get(self.i) == Some(&b'.') {
                return None;
            }
            return Some((n, true));
        }
        if self.s.get(self.i) == Some(&b'.') {
            return None;
        }
        Some((first, false))
    }

    fn parse(&mut self, ret: bool) -> Option<JType> {
        let (name, qualified) = self.name()?;
        if !qualified {
            if let Some(fqn) = type_name(self.f, &name)? {
                self.eat(b'?');
                return Some(JType { canon: fqn.clone(), check: fqn, primitive: false });
            }
        }
        let name = std::str::from_utf8(&name).ok()?.to_string();
        if name == "Array" {
            if !self.eat(b'<') {
                return None;
            }
            let elem = self.parse_elem()?;
            if !self.eat(b'>') {
                return None;
            }
            self.eat(b'?');
            return Some(JType { canon: format!("{}[]", elem.canon), check: elem.check, primitive: false });
        }
        let nullable = self.eat(b'?');
        if let Some(p) = PRIMITIVES.iter().find(|p| p.0 == name) {
            return Some(if nullable {
                JType { canon: p.2.into(), check: p.2.into(), primitive: false }
            } else {
                JType { canon: p.1.into(), check: p.1.into(), primitive: true }
            });
        }
        if let Some(p) = PRIMITIVES.iter().find(|p| p.3 == name) {
            return Some(JType { canon: format!("{}[]", p.1), check: p.1.into(), primitive: false });
        }
        match name.as_str() {
            "String" => Some(JType { canon: "java.lang.String".into(), check: "java.lang.String".into(), primitive: false }),
            "Any" => Some(JType { canon: "java.lang.Object".into(), check: "java.lang.Object".into(), primitive: false }),
            "Unit" if ret && !nullable => Some(JType { canon: "void".into(), check: "void".into(), primitive: true }),
            _ => None,
        }
    }

    /// An array's element type: boxed for built-ins.
    fn parse_elem(&mut self) -> Option<JType> {
        let save = self.i;
        let (name, _) = self.name()?;
        if name == b"out" || name == b"in" {
            return None;
        }
        self.i = save;
        let t = self.parse(false)?;
        if t.primitive {
            let b = boxed(&t.canon)?;
            return Some(JType { canon: b.into(), check: b.into(), primitive: false });
        }
        Some(t)
    }
}

/// The type of a literal expression, as Kotlin infers it.
fn literal_type(f: &KtFile, e: u32) -> Option<JType> {
    let e = deparenthesize(f, e);
    let prim = |p: &str| Some(JType { canon: p.into(), check: p.into(), primitive: true });
    match f.tree.k(e) {
        K::IntConst => match parse_int(f.text(e))? {
            Num::I(_) => prim("int"),
            Num::L(_) => prim("long"),
            _ => None,
        },
        K::FloatConst => match parse_float(f.text(e))? {
            Num::F(_) => prim("float"),
            _ => prim("double"),
        },
        K::BoolConst => prim("boolean"),
        K::CharConst => prim("char"),
        K::StringTemplate => Some(JType { canon: "java.lang.String".into(), check: "java.lang.String".into(), primitive: false }),
        K::Null => Some(JType { canon: "java.lang.Void".into(), check: "java.lang.Void".into(), primitive: false }),
        K::Prefix => {
            let op = f.op_text(e);
            if op != b"-" && op != b"+" {
                return None;
            }
            let inner = f.tree.children(e).find(|&c| f.tree.k(c) != K::OperationRef)?;
            match f.tree.k(inner) {
                K::IntConst | K::FloatConst => literal_type(f, inner),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether a function's light method returns `void`; `None` if that takes inference.
fn returns_void(f: &KtFile, fun: u32) -> Option<bool> {
    if f.has_modifier(fun, Soft::Suspend) {
        return Some(false);
    }
    // An override's return type can be the boxed `Unit` of a generic super method.
    if f.has_modifier(fun, Soft::Override) {
        return None;
    }
    match return_type(f, fun) {
        Some(t) => Some(java_type(f, t, true).is_some_and(|t| t.canon == "void")),
        None => {
            if f.tree.child(fun, K::Block).is_some() || f.own_token(fun, T::Eq).is_none() {
                Some(true)
            } else {
                // An expression body: lint infers its type (`= println()` was not reported).
                body_expression(f, fun).and_then(|e| literal_type(f, e)).map(|_| false)
            }
        }
    }
}

/// `UMethod.isFinal` for a function.
fn is_final(f: &KtFile, fun: u32) -> bool {
    if in_interface(f, fun) || f.has_modifier(fun, Soft::Abstract) || f.has_modifier(fun, Soft::Open) {
        return false;
    }
    if f.has_modifier(fun, Soft::Override) {
        return f.has_modifier(fun, Soft::Final);
    }
    true
}

/// The fully qualified name of a non-local class.
fn class_fqn(f: &KtFile, class: u32) -> Option<String> {
    let mut parts = vec![f.name(class)?.to_vec()];
    let mut c = class;
    loop {
        let p = f.tree.parent_of(c)?;
        match f.tree.k(p) {
            K::File => break,
            K::ClassBody => {
                let outer = f.tree.parent_of(p)?;
                match f.tree.k(outer) {
                    K::Class | K::ObjectDeclaration => parts.push(f.name(outer).unwrap_or(b"Companion").to_vec()),
                    _ => return None,
                }
                c = outer;
            }
            _ => return None,
        }
    }
    let pkg = package_name(f);
    let mut s = String::new();
    if !pkg.is_empty() {
        s.push_str(std::str::from_utf8(pkg).ok()?);
        s.push('.');
    }
    for (i, p) in parts.iter().rev().enumerate() {
        if i > 0 {
            s.push('.');
        }
        s.push_str(std::str::from_utf8(p).ok()?);
    }
    Some(s)
}

/// The type `checkTargetType` would look at for this annotation's parent, if it can be told.
fn parent_type(f: &KtFile, parent: Option<UParent>) -> Option<JType> {
    match parent? {
        UParent::Fun(fun) => {
            if f.has_modifier(fun, Soft::Suspend) {
                return Some(JType { canon: "java.lang.Object".into(), check: "java.lang.Object".into(), primitive: false });
            }
            if let Some(t) = return_type(f, fun) {
                return java_type(f, t, true);
            }
            if f.tree.child(fun, K::Block).is_some() || f.own_token(fun, T::Eq).is_none() {
                return Some(JType { canon: "void".into(), check: "void".into(), primitive: true });
            }
            literal_type(f, body_expression(f, fun)?)
        }
        UParent::Ctor(class) => {
            // A generic class's type is its raw name (measured: `app.pkg.Gen`).
            let fqn = class_fqn(f, class)?;
            Some(JType { canon: fqn.clone(), check: fqn, primitive: false })
        }
        UParent::Setter(_) => Some(JType { canon: "void".into(), check: "void".into(), primitive: true }),
        UParent::Getter(p) | UParent::Variable(p) => {
            if f.tree.child(p, K::PropertyDelegate).is_some() {
                return None;
            }
            let vararg = f.tree.k(p) == K::ValueParameter && f.has_modifier(p, Soft::Vararg);
            match declared_type(f, p) {
                Some(t) => {
                    let t = java_type(f, t, false)?;
                    if vararg {
                        let elem = if t.primitive { t.canon.clone() } else { t.canon.clone() };
                        return Some(JType { canon: format!("{elem}[]"), check: t.check, primitive: false });
                    }
                    Some(t)
                }
                None => {
                    if f.tree.k(p) != K::Property {
                        return None;
                    }
                    literal_type(f, initializer(f, p)?)
                }
            }
        }
        UParent::Class | UParent::Other => None,
    }
}

fn target_type(f: &KtFile, entry: u32, parent: Option<UParent>, allowed: &[&str], times: u8, out: &mut Sink) {
    let Some(ty) = parent_type(f, parent) else { return };
    let name = ty.check.as_str();
    if allowed.contains(&name) {
        return;
    }
    if allowed.iter().any(|a| boxed(a) == Some(name)) {
        return;
    }
    let (t1, single) = (allowed[0], allowed.len() == 1);
    if matches!(name, "byte" | "java.lang.Byte" | "short" | "java.lang.Short") && (t1 == "int" || t1 == "long") {
        return;
    }
    if single && t1 == "int" && matches!(name, "long" | "java.lang.Long") {
        return;
    }
    if single && t1 == "long" && matches!(name, "int" | "java.lang.Integer") {
        return;
    }
    let expected = match allowed.len() {
        4 => format!("{}, {}, {}, or {}", allowed[0], allowed[1], allowed[2], allowed[3]),
        3 => format!("{}, {}, or {}", allowed[0], allowed[1], allowed[2]),
        2 => format!("{} or {}", allowed[0], allowed[1]),
        _ => t1.to_string(),
    };
    let shown = if ty.canon == "java.lang.String" { "String" } else { ty.canon.as_str() };
    let msg = format!("This annotation does not apply for type {shown}; expected {expected}");
    let at = f.span(entry).0;
    for _ in 0..times {
        out.report(&SUPPORT_ANNOTATION_USAGE, entry, at, msg.clone());
    }
}

// --- constants -------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Num {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
}

impl Num {
    fn as_long(self) -> i64 {
        match self {
            Num::I(v) => v as i64,
            Num::L(v) => v,
            Num::F(v) => v as i64,
            Num::D(v) => v as i64,
        }
    }

    fn as_double(self) -> f64 {
        match self {
            Num::I(v) => v as f64,
            Num::L(v) => v as f64,
            Num::F(v) => v as f64,
            Num::D(v) => v,
        }
    }

    fn integral(self) -> Option<i64> {
        match self {
            Num::I(v) => Some(v as i64),
            Num::L(v) => Some(v),
            _ => None,
        }
    }
}

/// A Kotlin integer literal: `Int` if it fits, else `Long` (or with an `L` suffix).
fn parse_int(text: &[u8]) -> Option<Num> {
    let mut t: Vec<u8> = text.iter().copied().filter(|&b| b != b'_').collect();
    let long = matches!(t.last(), Some(b'L') | Some(b'l'));
    if long {
        t.pop();
    }
    if matches!(t.last(), Some(b'u') | Some(b'U')) {
        return None;
    }
    let s = std::str::from_utf8(&t).ok()?;
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()?
    } else if let Some(b) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        u64::from_str_radix(b, 2).ok()?
    } else {
        s.parse::<u64>().ok()?
    };
    if !long && v <= i32::MAX as u64 {
        Some(Num::I(v as i32))
    } else if v <= i64::MAX as u64 {
        Some(Num::L(v as i64))
    } else {
        None
    }
}

fn parse_float(text: &[u8]) -> Option<Num> {
    let mut t: Vec<u8> = text.iter().copied().filter(|&b| b != b'_').collect();
    let float = matches!(t.last(), Some(b'f') | Some(b'F'));
    if float {
        t.pop();
    }
    let s = std::str::from_utf8(&t).ok()?;
    if float {
        Some(Num::F(s.parse::<f32>().ok()?))
    } else {
        Some(Num::D(s.parse::<f64>().ok()?))
    }
}

/// `ConstantEvaluator.evaluate`, for what can be decided from this file.
fn eval(f: &KtFile, e: u32, depth: u8) -> Option<Num> {
    if depth > 16 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_int(f.text(e)),
        K::FloatConst => parse_float(f.text(e)),
        K::Prefix => {
            let op = f.op_text(e);
            let inner = f.tree.children(e).find(|&c| f.tree.k(c) != K::OperationRef)?;
            let v = eval(f, inner, depth + 1)?;
            match op {
                b"+" => Some(v),
                b"-" => Some(match v {
                    Num::I(x) => Num::I(x.wrapping_neg()),
                    Num::L(x) => Num::L(x.wrapping_neg()),
                    Num::F(x) => Num::F(-x),
                    Num::D(x) => Num::D(-x),
                }),
                _ => None,
            }
        }
        K::Binary => {
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (l, r) = (kids.next()?, kids.next()?);
            let op = f.op_text(e);
            let (a, b) = (eval(f, l, depth + 1)?, eval(f, r, depth + 1)?);
            binary(op, a, b)
        }
        K::NameRef | K::DotQualified => match resolve_const(f, e)? {
            Res::Const(p) => eval(f, initializer(f, p)?, depth + 1),
        },
        _ => None,
    }
}

/// Integer arithmetic, as the JVM does it.
fn binary(op: &[u8], a: Num, b: Num) -> Option<Num> {
    let long = matches!(a, Num::L(_)) || matches!(b, Num::L(_));
    let (x, y) = (a.integral()?, b.integral()?);
    let shift = matches!(op, b"shl" | b"shr" | b"ushr");
    if shift {
        let n = y as u32;
        return Some(match a {
            Num::I(x) => Num::I(match op {
                b"shl" => x.wrapping_shl(n),
                b"shr" => x.wrapping_shr(n),
                _ => ((x as u32).wrapping_shr(n)) as i32,
            }),
            Num::L(x) => Num::L(match op {
                b"shl" => x.wrapping_shl(n),
                b"shr" => x.wrapping_shr(n),
                _ => ((x as u64).wrapping_shr(n)) as i64,
            }),
            _ => return None,
        });
    }
    let v = match op {
        b"+" => x.wrapping_add(y),
        b"-" => x.wrapping_sub(y),
        b"*" => x.wrapping_mul(y),
        b"/" => x.checked_div(y)?,
        b"%" => x.checked_rem(y)?,
        b"and" => x & y,
        b"or" => x | y,
        b"xor" => x ^ y,
        _ => return None,
    };
    Some(if long {
        Num::L(v)
    } else {
        let (x, y) = (x as i32, y as i32);
        Num::I(match op {
            b"+" => x.wrapping_add(y),
            b"-" => x.wrapping_sub(y),
            b"*" => x.wrapping_mul(y),
            b"/" => x.checked_div(y)?,
            b"%" => x.checked_rem(y)?,
            b"and" => x & y,
            b"or" => x | y,
            _ => x ^ y,
        })
    })
}

/// An optional attribute as a long (`getLongAttribute`): the default if absent, `None` if it is
/// there but cannot be evaluated here.
fn long_or(f: &KtFile, e: Option<u32>, default: i64) -> Option<i64> {
    match e {
        None => Some(default),
        Some(e) => eval(f, e, 0).map(Num::as_long),
    }
}

fn double_or(f: &KtFile, e: Option<u32>, default: f64) -> Option<f64> {
    match e {
        None => Some(default),
        Some(e) => eval(f, e, 0).map(Num::as_double),
    }
}

enum Res {
    /// A `const val` of this file.
    Const(u32),
}

/// What a name (or `A.B.name`) in an annotation argument refers to, when it is a `const val`
/// declared in this file and nothing elsewhere can be what the name means.
fn resolve_const(f: &KtFile, e: u32) -> Option<Res> {
    let mut parts = Vec::new();
    if !flatten(f, e, &mut parts) {
        return None;
    }
    let (last, quals) = parts.split_last()?;
    let mut scope = scopes(f, e)?;
    if quals.is_empty() {
        // Enclosing classes, innermost first: their members and companion members.
        for &c in &scope.classes {
            match member(f, c, last) {
                Found::Yes(p) => return as_const(f, p),
                Found::Other => return None,
                Found::No => {}
            }
            if f.tree.child(c, K::SuperTypeList).is_some() {
                return None; // could be inherited
            }
        }
        if imports(f).any(|i| !i.star && i.local_name() == *last) {
            return None;
        }
        return match top_level(f, last) {
            Found::Yes(p) => as_const(f, p),
            _ => None,
        };
    }
    // A qualifier: a classifier of the file, by its simple name.
    let first = quals[0];
    let mut cls = None;
    for &c in &scope.classes {
        if f.name(c) == Some(first) {
            cls = Some(c);
            break;
        }
        if let Some(n) = nested(f, c, first) {
            cls = Some(n);
            break;
        }
    }
    if cls.is_none() {
        if imports(f).any(|i| !i.star && i.local_name() == first) {
            return None;
        }
        cls = (0..f.tree.len()).find(|&n| {
            matches!(f.tree.k(n), K::Class | K::ObjectDeclaration) && is_top_level(f, n) && f.name(n) == Some(first)
        });
    }
    let mut cls = cls?;
    for q in &quals[1..] {
        cls = nested(f, cls, q)?;
    }
    scope.classes.clear();
    match member(f, cls, last) {
        Found::Yes(p) => as_const(f, p),
        _ => None,
    }
}

fn as_const(f: &KtFile, p: u32) -> Option<Res> {
    if f.has_modifier(p, Soft::Const) && initializer(f, p).is_some() {
        Some(Res::Const(p))
    } else {
        None
    }
}

/// `a.b.c` as its names; false for anything that is not a plain qualified name.
fn flatten<'a>(f: &KtFile<'a>, e: u32, out: &mut Vec<&'a [u8]>) -> bool {
    match f.tree.k(e) {
        K::NameRef => {
            out.push(f.text(e));
            true
        }
        K::DotQualified => {
            let Some((r, s)) = qualified_parts(f, e) else { return false };
            flatten(f, r, out) && f.tree.k(s) == K::NameRef && flatten(f, s, out)
        }
        _ => false,
    }
}

struct Scopes {
    /// Enclosing classes and objects, innermost first.
    classes: Vec<u32>,
}

/// The classes whose members a name used at `e` can see. `None` inside a function body (local
/// declarations) or anywhere this does not model.
fn scopes(f: &KtFile, e: u32) -> Option<Scopes> {
    let mut classes = Vec::new();
    let mut cur = match f.tree.ancestor(e, &[K::AnnotationEntry]) {
        Some(entry) => {
            let list = f.tree.parent_of(entry)?;
            let decl = match f.tree.k(list) {
                K::ModifierList => f.tree.parent_of(list)?,
                K::FileAnnotationList => return Some(Scopes { classes }),
                _ => return None,
            };
            // A declaration's annotations are resolved outside it (a class's too).
            f.tree.parent_of(decl)
        }
        None => {
            // A constant's initializer: the scope of the property.
            let prop = f.tree.parent_of(e)?;
            if f.tree.k(prop) != K::Property {
                return None;
            }
            f.tree.parent_of(prop)
        }
    };
    while let Some(c) = cur {
        match f.tree.k(c) {
            K::File => break,
            K::Class | K::ObjectDeclaration => classes.push(c),
            K::ClassBody => {}
            _ => return None,
        }
        cur = f.tree.parent_of(c);
    }
    Some(Scopes { classes })
}

enum Found {
    Yes(u32),
    /// Something else of that name (an enum entry, a nested class, a function…).
    Other,
    No,
}

/// A property of that name in a class or object (or its companion object).
fn member(f: &KtFile, c: u32, name: &[u8]) -> Found {
    let Some(body) = f.tree.child(c, K::ClassBody) else { return Found::No };
    let mut companion = None;
    for m in f.tree.children(body) {
        match f.tree.k(m) {
            K::Property if f.name(m) == Some(name) => return Found::Yes(m),
            K::EnumEntry if f.name(m) == Some(name) => return Found::Other,
            K::ObjectDeclaration if is_companion(f, m) => companion = Some(m),
            _ => {}
        }
    }
    if f.tree.k(c) == K::Class {
        if let Some(comp) = companion {
            if let Some(cb) = f.tree.child(comp, K::ClassBody) {
                for m in f.tree.children(cb) {
                    if f.tree.k(m) == K::Property && f.name(m) == Some(name) {
                        return Found::Yes(m);
                    }
                }
            }
            if f.tree.child(comp, K::SuperTypeList).is_some() {
                return Found::Other;
            }
        }
    }
    Found::No
}

/// A nested class or object of that name (a companion by its name, or `Companion`).
fn nested(f: &KtFile, c: u32, name: &[u8]) -> Option<u32> {
    let body = f.tree.child(c, K::ClassBody)?;
    f.tree.children(body).find(|&m| {
        matches!(f.tree.k(m), K::Class | K::ObjectDeclaration)
            && (f.name(m) == Some(name) || f.name(m).is_none() && is_companion(f, m) && name == b"Companion")
    })
}

fn top_level(f: &KtFile, name: &[u8]) -> Found {
    for n in f.tree.children(0) {
        if f.tree.k(n) == K::Property && f.name(n) == Some(name) {
            return Found::Yes(n);
        }
    }
    Found::No
}

// --- UniqueConstants -----------------------------------------------------------------------------

/// The `@IntDef` / `@LongDef` values: the vararg's elements, or the array given as `value`.
/// `None` when they are not an array initializer lint can read.
fn typedef_values(f: &KtFile, entry: u32) -> Option<Vec<u32>> {
    let mut positional = Vec::new();
    for a in args(f, entry) {
        match arg_name(f, a) {
            Some(b"value") => {
                if f.own_token(a, T::Mul).is_some() {
                    return None;
                }
                let e = deparenthesize(f, arg_expr(f, a)?);
                if f.tree.k(e) != K::CollectionLiteral {
                    return None;
                }
                return Some(f.tree.children(e).collect());
            }
            Some(_) => {}
            None => {
                if f.own_token(a, T::Mul).is_some() {
                    return None;
                }
                positional.push(arg_expr(f, a)?);
            }
        }
    }
    if positional.is_empty() {
        None
    } else {
        Some(positional)
    }
}

/// `getAnnotationBooleanValue(node, "flag") == true`; `None` if it cannot be told.
fn flag(f: &KtFile, entry: u32) -> Option<bool> {
    for a in args(f, entry) {
        if arg_name(f, a) == Some(b"flag") {
            let e = deparenthesize(f, arg_expr(f, a)?);
            return match (f.tree.k(e), f.text(e)) {
                (K::BoolConst, b"true") => Some(true),
                (K::BoolConst, _) => Some(false),
                _ => None,
            };
        }
    }
    Some(false)
}

fn unique_values(f: &KtFile, entry: u32, out: &mut Sink) {
    let Some(values) = typedef_values(f, entry) else { return };
    // Every value must be known here: lint reports only the first repeat, and a value it can
    // evaluate but this file cannot show could be that one.
    let mut nums = Vec::with_capacity(values.len());
    for &v in &values {
        let Some(n) = eval(f, v, 0).and_then(Num::integral) else { return };
        nums.push(n);
    }
    for i in 0..values.len() {
        let Some(j) = (0..i).find(|&j| nums[j] == nums[i]) else { continue };
        let expression = deparenthesize(f, values[i]);
        let prev = values[j];
        let c1 = f.text_str(expression);
        let c2 = f.text_str(prev);
        let msg = if c1 == c2 {
            format!("Constant `{c1}` has already been included")
        } else {
            let mut value = nums[i].to_string();
            if matches!(f.tree.k(expression), K::NameRef | K::DotQualified) {
                if let Some(Res::Const(field)) = resolve_const(f, expression) {
                    let prev_field = if matches!(f.tree.k(prev), K::NameRef | K::DotQualified) {
                        match resolve_const(f, prev) {
                            Some(Res::Const(p)) => Some(p),
                            None => return,
                        }
                    } else {
                        None
                    };
                    if let Some(pf) = prev_field {
                        if f.name(field) == f.name(pf) {
                            return; // cls1.FIELD == cls2.FIELD: aliases
                        }
                    }
                    let init = initializer(f, field);
                    match init.map(|i| f.tree.k(i)) {
                        Some(K::IntConst | K::FloatConst | K::CharConst | K::BoolConst | K::StringTemplate | K::Null) => {
                            value = f.text_str(init.unwrap()).to_string();
                        }
                        Some(K::NameRef | K::DotQualified) if prev_field.is_some() => match resolve_const(f, init.unwrap()) {
                            Some(Res::Const(target)) if Some(target) == prev_field => return,
                            Some(_) => {}
                            None => return,
                        },
                        _ => {}
                    }
                    if let Some(pf) = prev_field {
                        if deprecated(f, field) != deprecated(f, pf) {
                            return;
                        }
                    }
                } else {
                    return;
                }
            }
            format!("Constants `{c1}` and `{c2}` specify the same exact value ({value}); this is usually a cut & paste or merge error")
        };
        out.report(&UNIQUE_CONSTANTS, entry, f.span(expression).0, msg);
        return;
    }
}

fn deprecated(f: &KtFile, prop: u32) -> bool {
    f.annotations(prop).any(|a| is_deprecated_annotation(f, a))
}

// --- ShiftFlags -----------------------------------------------------------------------------------

/// The one-bit constants `ensureUsingFlagStyle` would flag for this annotation, as (property,
/// literal) pairs, in order; `None` when it cannot be told here.
fn flag_candidates(f: &KtFile, entry: u32) -> Option<Vec<(u32, u32)>> {
    if !flag(f, entry)? {
        return Some(Vec::new());
    }
    let values = typedef_values(f, entry)?;
    if values.len() < 3 {
        return Some(Vec::new());
    }
    let mut found = Vec::new();
    for v in values {
        // Only references (a parenthesized one is not a `UReferenceExpression`).
        if !matches!(f.tree.k(v), K::NameRef | K::DotQualified) {
            continue;
        }
        let Res::Const(p) = resolve_const(f, v)?;
        let Some(init) = initializer(f, p) else { continue };
        let lit = deparenthesize(f, init);
        if f.tree.k(lit) != K::IntConst {
            continue; // not a literal (`-8` is a prefix expression)
        }
        let value = parse_int(f.text(lit))?.integral()?;
        if value.unsigned_abs() <= 1 {
            continue;
        }
        if value.count_ones() != 1 {
            return Some(Vec::new());
        }
        found.push((p, lit));
    }
    Some(found)
}

fn shift_flags(f: &KtFile, entry: u32, out: &mut Sink) {
    if flag(f, entry) != Some(true) {
        return;
    }
    // lint remembers the constants it has flagged for the whole run and stops at one it has seen;
    // replay the earlier flag typedefs of this file to know which those are.
    let mut warned: Vec<u32> = Vec::new();
    for n in 0..=entry {
        if f.tree.k(n) != K::AnnotationEntry || !matches!(resolve(f, n), Some(Ann::IntDef | Ann::LongDef)) {
            continue;
        }
        if !site_is_class(site(f, n), use_site(f, n)) {
            continue;
        }
        let Some(cands) = flag_candidates(f, n) else { return };
        for (p, lit) in cands {
            if warned.contains(&p) {
                break;
            }
            warned.push(p);
            if n == entry {
                let value = parse_int(f.text(lit)).and_then(Num::integral).unwrap_or(0);
                let msg = format!("Consider declaring this constant using 1 shl {} instead", value.trailing_zeros());
                out.report(&SHIFT_FLAGS, lit, f.span(lit).0, msg);
            }
        }
    }
}

// --- SwitchIntDef (Typed pass) -------------------------------------------------------------------

const SWITCH_INT_DEF_ANNS: &[&str] = &[
    "androidx.annotation.IntDef",
    "android.support.annotation.IntDef",
    "android.annotation.IntDef",
];

#[derive(Clone, Debug)]
struct SwitchConst {
    /// Canonical identity: `"owner_fq#NAME"` or `"file:<fi>#NAME"`.
    key: String,
    /// Owning class FQ name (for `computeFieldNames` comparison against enclosing class).
    owner_fq: String,
    /// Simple constant name.
    name: String,
    /// Constant integer value, if known.
    int_val: Option<i64>,
    /// Project declaration id, if declared in project source (used for alias resolution).
    proj_decl: Option<crate::sem::stub::DeclId>,
}

fn switch_facade_fq(pkg: &str, path: &str) -> String {
    let stem = std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("File");
    let mut chars = stem.chars();
    let cap = match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    };
    let facade = format!("{cap}Kt");
    if pkg.is_empty() {
        facade
    } else {
        format!("{pkg}.{facade}")
    }
}

fn switch_enclosing_class_fq(cx: &super::types::Typed, mut node: u32) -> String {
    let tree = cx.f.tree;
    while let Some(p) = tree.parent_of(node) {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration) {
            if let Some(d) = cx.sem.fs.decls.iter().find(|d| d.node == p) {
                if d.kind == crate::sem::stub::DeclKind::Companion && d.parent != crate::sem::stub::NONE {
                    return cx.sem.fs.decls[d.parent as usize].fq.to_string();
                }
                return d.fq.to_string();
            }
        }
        node = p;
    }
    switch_facade_fq(&cx.sem.fs.package, cx.f.path)
}

fn lib_field_int_value(cx: &super::types::Typed, owner_fq: &str, field_name: &str) -> Option<i64> {
    let lib = cx.sem.w.cp.class(owner_fq)?;
    let idx = lib.members.iter().position(|m| {
        matches!(m.kind, crate::classpath::CallableKind::Prop | crate::classpath::CallableKind::JavaField)
            && &*m.name == field_name
    })?;
    let anns = cx.sem.w.cp.class_anns(owner_fq)?;
    match anns.members.get(idx)?.as_ref()?.constant.as_ref()? {
        crate::classpath::Const::Int(v) => Some(*v),
        _ => None,
    }
}

fn proj_const_info(cx: &super::types::Typed, id: crate::sem::stub::DeclId) -> Option<SwitchConst> {
    use crate::sem::stub::{flag, DeclKind, NONE};
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    if decl.kind != DeclKind::Prop || decl.flags & flag::CONST == 0 {
        return None;
    }
    let owner_fq = if decl.parent != NONE {
        let parent = &fs.decls[decl.parent as usize];
        if parent.kind == DeclKind::Companion && parent.parent != NONE {
            fs.decls[parent.parent as usize].fq.to_string()
        } else {
            parent.fq.to_string()
        }
    } else if fs.file == cx.sem.fs.file {
        switch_facade_fq(&fs.package, cx.f.path)
    } else {
        return None;
    };
    let key = if decl.parent != NONE {
        format!("{owner_fq}#{}", decl.name)
    } else {
        format!("file:{}#{}", fs.file, decl.name)
    };
    let int_val = eval_proj_const_int(cx, id, 0);
    Some(SwitchConst {
        key,
        owner_fq,
        name: decl.name.to_string(),
        int_val,
        proj_decl: Some(id),
    })
}

fn eval_proj_const_int(cx: &super::types::Typed, id: crate::sem::stub::DeclId, depth: u8) -> Option<i64> {
    if depth > 6 {
        return None;
    }
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    if fs.file == cx.sem.fs.file {
        let init = initializer(cx.f, decl.node)?;
        return eval_int_expr(cx.f, init, 0);
    }
    let mut ws = crate::kotlin::KtWorkspace::default();
    ws.parse(&fs.src);
    let pf = KtFile::new("", &fs.src, &ws.lexed, &ws.tree);
    if decl.node >= pf.tree.len() {
        return None;
    }
    let init = initializer(&pf, decl.node)?;
    eval_int_expr(&pf, init, 0)
}

fn eval_int_expr(f: &KtFile, e: u32, depth: u8) -> Option<i64> {
    if depth > 8 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_int(f.text(e))?.integral(),
        K::Prefix => {
            let op = f.tree.child(e, K::OperationRef)?;
            let inner = f.tree.last_child(e)?;
            if inner == op {
                return None;
            }
            let v = eval_int_expr(f, inner, depth + 1)?;
            match f.text(op) {
                b"-" => v.checked_neg(),
                b"+" => Some(v),
                _ => None,
            }
        }
        K::Binary => {
            let op = f.tree.child(e, K::OperationRef)?;
            let mut ch = f.tree.children(e);
            let lhs = ch.next()?;
            let rhs = f.tree.last_child(e).filter(|&r| r != lhs && r != op)?;
            let l = eval_int_expr(f, lhs, depth + 1)?;
            let r = eval_int_expr(f, rhs, depth + 1)?;
            match f.text(op) {
                b"shl" => Some(l.wrapping_shl(r as u32)),
                b"shr" => Some(l.wrapping_shr(r as u32)),
                b"ushr" => Some(((l as u64).wrapping_shr(r as u32)) as i64),
                b"or" => Some(l | r),
                b"and" => Some(l & r),
                b"xor" => Some(l ^ r),
                b"+" => l.checked_add(r),
                b"-" => l.checked_sub(r),
                b"*" => l.checked_mul(r),
                _ => None,
            }
        }
        _ => None,
    }
}

/// If a project `const val` is initialized directly from another constant reference
/// (`const val ALIAS_A = MODE_A`), return that referenced constant.
fn resolve_proj_alias_target(cx: &mut super::types::Typed, id: crate::sem::stub::DeclId) -> Option<SwitchConst> {
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    if fs.file == cx.sem.fs.file {
        let init = deparenthesize(cx.f, initializer(cx.f, decl.node)?);
        if matches!(cx.f.tree.k(init), K::NameRef | K::DotQualified) {
            return resolve_switch_const_expr(cx, init);
        }
        return None;
    }
    let mut ws = crate::kotlin::KtWorkspace::default();
    ws.parse(&fs.src);
    let pf = KtFile::new("", &fs.src, &ws.lexed, &ws.tree);
    if decl.node >= pf.tree.len() {
        return None;
    }
    let init = deparenthesize(&pf, initializer(&pf, decl.node)?);
    if !matches!(pf.tree.k(init), K::NameRef | K::DotQualified) {
        return None;
    }
    let raw = pf.text_str(init).trim().to_string();
    let owner_ctx = cx.sem.decl_ctx(id, false);
    resolve_int_def_expr_entry(cx, &raw, Some(&owner_ctx))
}

fn switch_lib_const(cx: &super::types::Typed, owner_fq: &str, name: &str) -> SwitchConst {
    SwitchConst {
        key: format!("{owner_fq}#{name}"),
        owner_fq: owner_fq.to_string(),
        name: name.to_string(),
        int_val: lib_field_int_value(cx, owner_fq, name),
        proj_decl: None,
    }
}

fn switch_resolve_classifier_fq(cx: &mut super::types::Typed, node: u32) -> Option<String> {
    let text = cx.f.text_str(node).trim();
    if cx.sem.class(text).is_some() {
        return Some(text.to_string());
    }
    if cx.f.tree.k(node) == K::NameRef {
        if let crate::sem::infer::Val::Classifier(fq) = cx.sem.resolve_value(node, text.as_bytes()) {
            return Some(fq.to_string());
        }
    }
    None
}

fn resolve_switch_const_expr(cx: &mut super::types::Typed, e: u32) -> Option<SwitchConst> {
    use crate::classpath::{callable_flags, CallableKind, ClassKind};
    use crate::sem::infer::Val;
    use crate::sem::stub::DeclKind;
    use crate::sem::{Cls, SigKind};

    let f = cx.f;
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Top(sigs) if sigs.len() == 1 => {
                    let s = &sigs[0];
                    s.decl.and_then(|id| proj_const_info(cx, id))
                }
                Val::Member(m) => {
                    if let Some(id) = m.sig.decl {
                        return proj_const_info(cx, id);
                    }
                    if m.sig.kind == SigKind::Prop && !m.sig.owner.is_empty() {
                        return Some(switch_lib_const(cx, &m.sig.owner, &m.sig.name));
                    }
                    None
                }
                _ => None,
            }
        }
        K::DotQualified => {
            let mut ch = f.tree.children(e);
            let recv = ch.next()?;
            let sel = ch.next()?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let field_name = f.text_str(sel).trim_matches('`');
            let owner_fq = switch_resolve_classifier_fq(cx, recv)?;
            match cx.sem.class(&owner_fq)? {
                Cls::Proj(cid) => {
                    let fs = &cx.sem.w.files[cid.0 as usize];
                    let cls = &fs.decls[cid.1 as usize];
                    for &child in &cls.children {
                        let d = &fs.decls[child as usize];
                        if d.kind == DeclKind::Prop && &*d.name == field_name {
                            return proj_const_info(cx, (cid.0, child));
                        }
                        if d.kind == DeclKind::Companion {
                            for &cc in &d.children {
                                let cd = &fs.decls[cc as usize];
                                if cd.kind == DeclKind::Prop && &*cd.name == field_name {
                                    return proj_const_info(cx, (cid.0, cc));
                                }
                            }
                        }
                    }
                    None
                }
                Cls::Lib(lib) => {
                    let has_const = lib.members.iter().any(|m| {
                        matches!(m.kind, CallableKind::Prop | CallableKind::JavaField)
                            && &*m.name == field_name
                            && (m.flags & callable_flags::STATIC != 0 || lib.kind == ClassKind::Object)
                    });
                    has_const.then(|| switch_lib_const(cx, &owner_fq, field_name))
                }
            }
        }
        _ => None,
    }
}

fn resolve_int_def_expr_entry(
    cx: &mut super::types::Typed,
    raw: &str,
    ctx: Option<&crate::sem::Ctx>,
) -> Option<SwitchConst> {
    use crate::sem::stub::{flag, DeclKind};
    use crate::sem::Cls;

    let raw = raw.trim();
    if let Some((owner, name)) = raw.rsplit_once('.') {
        let owner_fq = if cx.sem.class(owner).is_some() {
            owner.to_string()
        } else if let Some(c) = ctx {
            let t = cx.sem.resolve_text(owner, c);
            crate::sem::ty::fq_of(&t)?.to_string()
        } else {
            let pkg = cx.sem.fs.package.to_string();
            let cand = if pkg.is_empty() { owner.to_string() } else { format!("{pkg}.{owner}") };
            if cx.sem.class(&cand).is_some() {
                cand
            } else {
                return None;
            }
        };
        return match cx.sem.class(&owner_fq)? {
            Cls::Proj(cid) => {
                let fs = &cx.sem.w.files[cid.0 as usize];
                let cls = &fs.decls[cid.1 as usize];
                for &child in &cls.children {
                    let d = &fs.decls[child as usize];
                    if d.kind == DeclKind::Prop && &*d.name == name {
                        return proj_const_info(cx, (cid.0, child));
                    }
                    if d.kind == DeclKind::Companion {
                        for &cc in &d.children {
                            let cd = &fs.decls[cc as usize];
                            if cd.kind == DeclKind::Prop && &*cd.name == name {
                                return proj_const_info(cx, (cid.0, cc));
                            }
                        }
                    }
                }
                None
            }
            Cls::Lib(_) => Some(switch_lib_const(cx, &owner_fq, name)),
        };
    }

    // Unqualified constant name: check enclosing classes from `ctx` first, then project-wide unique match.
    if let Some(c) = ctx {
        for cls_fq in c.classes.iter().rev() {
            if let Some(cid) = cx.sem.w.classifier(cls_fq) {
                let fs = &cx.sem.w.files[cid.0 as usize];
                let cls = &fs.decls[cid.1 as usize];
                for &child in &cls.children {
                    let d = &fs.decls[child as usize];
                    if d.kind == DeclKind::Prop && d.flags & flag::CONST != 0 && &*d.name == raw {
                        return proj_const_info(cx, (cid.0, child));
                    }
                    if d.kind == DeclKind::Companion {
                        for &cc in &d.children {
                            let cd = &fs.decls[cc as usize];
                            if cd.kind == DeclKind::Prop && cd.flags & flag::CONST != 0 && &*cd.name == raw {
                                return proj_const_info(cx, (cid.0, cc));
                            }
                        }
                    }
                }
            }
        }
    }

    let mut found: Option<SwitchConst> = None;
    for (fi, fs) in cx.sem.w.files.iter().enumerate() {
        for (di, d) in fs.decls.iter().enumerate() {
            if d.kind == DeclKind::Prop && d.flags & flag::CONST != 0 && &*d.name == raw {
                let sc = proj_const_info(cx, (fi as u32, di as u32))?;
                if found.is_some() {
                    return None;
                }
                found = Some(sc);
            }
        }
    }
    found
}

fn expand_switch_ann_values(ann: &crate::classpath::Ann) -> Vec<crate::classpath::AnnValue> {
    use crate::classpath::AnnValue;
    let mut out = Vec::new();
    for (k, v) in &ann.values {
        if &**k == "value" || k.starts_with('#') {
            match v {
                AnnValue::Array(items) => out.extend(items.iter().cloned()),
                AnnValue::Expr(s) => {
                    let trimmed = s.trim();
                    let inner = trimmed
                        .strip_prefix('[')
                        .and_then(|t| t.strip_suffix(']'))
                        .or_else(|| {
                            trimmed
                                .strip_prefix("intArrayOf(")
                                .or_else(|| trimmed.strip_prefix("arrayOf("))
                                .and_then(|t| t.strip_suffix(')'))
                        });
                    if let Some(list) = inner {
                        for part in list.split(',') {
                            let p = part.trim();
                            if !p.is_empty() {
                                out.push(AnnValue::Expr(p.into()));
                            }
                        }
                    } else {
                        out.push(v.clone());
                    }
                }
                other => out.push(other.clone()),
            }
        }
    }
    out
}

fn parse_switch_int_def_ann(
    cx: &mut super::types::Typed,
    ann: &crate::classpath::Ann,
    ctx: Option<&crate::sem::Ctx>,
) -> Option<Vec<SwitchConst>> {
    use crate::classpath::AnnValue;
    if matches!(ann.value("open"), Some(AnnValue::Bool(true))) {
        return None;
    }
    let items = expand_switch_ann_values(ann);
    if items.is_empty() {
        return None;
    }
    let mut entries = Vec::with_capacity(items.len());
    for item in &items {
        let entry = match item {
            AnnValue::Ref(s) => {
                let (owner, name) = s.rsplit_once('.')?;
                switch_lib_const(cx, owner, name)
            }
            AnnValue::Expr(s) => resolve_int_def_expr_entry(cx, s, ctx)?,
            _ => return None,
        };
        entries.push(entry);
    }
    Some(entries)
}

fn parse_int_def_from_ast_entry(
    cx: &mut super::types::Typed,
    f: &KtFile,
    entry: u32,
    ctx: Option<&crate::sem::Ctx>,
) -> Option<Vec<SwitchConst>> {
    let mut raw_items: Vec<String> = Vec::new();
    if let Some(list) = f.tree.child(entry, K::ValueArgumentList) {
        for a in f.tree.children(list).filter(|&a| f.tree.k(a) == K::ValueArgument) {
            let arg_name = f.tree.child(a, K::ValueArgumentName).map(|n| f.text_str(n).trim_matches('`'));
            let Some(val_expr) = arg_expr(f, a) else { continue };
            let val_expr = deparenthesize(f, val_expr);
            match arg_name {
                Some("open") => {
                    if f.text_str(val_expr).trim() == "true" {
                        return None;
                    }
                }
                Some("flag") => {}
                None | Some("value") => {
                    let txt = f.text_str(val_expr).trim();
                    let inner = txt
                        .strip_prefix('[')
                        .and_then(|t| t.strip_suffix(']'))
                        .or_else(|| {
                            txt.strip_prefix("intArrayOf(")
                                .or_else(|| txt.strip_prefix("arrayOf("))
                                .and_then(|t| t.strip_suffix(')'))
                        });
                    if let Some(list_str) = inner {
                        for part in list_str.split(',') {
                            let p = part.trim();
                            if !p.is_empty() {
                                raw_items.push(p.to_string());
                            }
                        }
                    } else if !txt.is_empty() {
                        raw_items.push(txt.to_string());
                    }
                }
                _ => {}
            }
        }
    }
    if raw_items.is_empty() {
        return None;
    }
    let mut entries = Vec::with_capacity(raw_items.len());
    for raw in &raw_items {
        entries.push(resolve_int_def_expr_entry(cx, raw, ctx)?);
    }
    Some(entries)
}

fn find_int_def_on_annotation_class(cx: &mut super::types::Typed, ann_fq: &str) -> Option<Vec<SwitchConst>> {
    use crate::sem::stub::DeclKind;
    use crate::sem::Cls;
    match cx.sem.class(ann_fq)? {
        Cls::Proj(cid) => {
            let fs = &cx.sem.w.files[cid.0 as usize];
            let decl = &fs.decls[cid.1 as usize];
            if decl.kind != DeclKind::AnnotationClass {
                return None;
            }
            let decl_ctx = cx.sem.decl_ctx(cid, false);
            if fs.file == cx.sem.fs.file {
                for a in cx.f.annotations(decl.node) {
                    let Some(ty_ref) = cx.f.tree.child(a, K::TypeReference) else { continue };
                    let t = cx.sem.type_of_ref(ty_ref);
                    if crate::sem::ty::fq_of(&t).is_some_and(|fq| SWITCH_INT_DEF_ANNS.contains(&fq)) {
                        return parse_int_def_from_ast_entry(cx, cx.f, a, Some(&decl_ctx));
                    }
                }
                return None;
            }
            let src = fs.src.clone();
            let decl_node = decl.node;
            let mut ws = crate::kotlin::KtWorkspace::default();
            ws.parse(&src);
            let pf = KtFile::new("", &src, &ws.lexed, &ws.tree);
            if decl_node >= pf.tree.len() {
                return None;
            }
            for a in pf.annotations(decl_node) {
                let Some(ty_ref) = pf.tree.child(a, K::TypeReference) else { continue };
                let raw_name = pf.text_str(ty_ref).split('<').next().unwrap_or("").trim();
                let t = cx.sem.resolve_text(raw_name, &decl_ctx);
                if crate::sem::ty::fq_of(&t).is_some_and(|fq| SWITCH_INT_DEF_ANNS.contains(&fq)) {
                    return parse_int_def_from_ast_entry(cx, &pf, a, Some(&decl_ctx));
                }
            }
            None
        }
        Cls::Lib(_) => {
            let class_anns = cx.sem.w.cp.class_anns(ann_fq)?;
            for a in &class_anns.anns {
                if SWITCH_INT_DEF_ANNS.contains(&&*a.fq) {
                    return parse_switch_int_def_ann(cx, a, None);
                }
            }
            None
        }
    }
}

fn find_int_def_on_local_ast_decl(cx: &mut super::types::Typed, decl_node: u32) -> Option<Vec<SwitchConst>> {
    let f = cx.f;
    let anns: Vec<u32> = f.annotations(decl_node).collect();
    for a in anns {
        let Some(ty_ref) = f.tree.child(a, K::TypeReference) else { continue };
        let t = cx.sem.type_of_ref(ty_ref);
        let Some(fq) = crate::sem::ty::fq_of(&t).map(str::to_string) else { continue };
        if SWITCH_INT_DEF_ANNS.contains(&fq.as_str()) {
            return parse_int_def_from_ast_entry(cx, f, a, None);
        }
        if let Some(entries) = find_int_def_on_annotation_class(cx, &fq) {
            return Some(entries);
        }
    }
    None
}

fn find_int_def_on_proj_decl(cx: &mut super::types::Typed, id: crate::sem::stub::DeclId) -> Option<Vec<SwitchConst>> {
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl_node = fs.decls[id.1 as usize].node;
    if fs.file == cx.sem.fs.file {
        return find_int_def_on_local_ast_decl(cx, decl_node);
    }
    let decl_ctx = cx.sem.decl_ctx(id, false);
    let src = fs.src.clone();
    let mut ws = crate::kotlin::KtWorkspace::default();
    ws.parse(&src);
    let pf = KtFile::new("", &src, &ws.lexed, &ws.tree);
    if decl_node >= pf.tree.len() {
        return None;
    }
    for a in pf.annotations(decl_node) {
        let Some(ty_ref) = pf.tree.child(a, K::TypeReference) else { continue };
        let raw_name = pf.text_str(ty_ref).split('<').next().unwrap_or("").trim();
        let t = cx.sem.resolve_text(raw_name, &decl_ctx);
        let Some(fq) = crate::sem::ty::fq_of(&t).map(str::to_string) else { continue };
        if SWITCH_INT_DEF_ANNS.contains(&fq.as_str()) {
            return parse_int_def_from_ast_entry(cx, &pf, a, Some(&decl_ctx));
        }
        if let Some(entries) = find_int_def_on_annotation_class(cx, &fq) {
            return Some(entries);
        }
    }
    None
}

fn find_int_def_on_callee(cx: &mut super::types::Typed, callee: &super::types::Callee) -> Option<Vec<SwitchConst>> {
    let ctx = cx.context(callee)?;
    let infos = cx.relevant(&ctx, SWITCH_INT_DEF_ANNS)?;
    let info = infos.iter().find(|i| i.origin == super::types::Origin::Method)?;
    let decl_ctx = callee.sig.decl.map(|id| cx.sem.decl_ctx(id, false));
    parse_switch_int_def_ann(cx, &info.ann, decl_ctx.as_ref())
}

/// Find the local variable or value parameter declaration node that `name_ref` resolves to.
fn find_local_var_or_param(f: &KtFile, name_ref: u32) -> Option<u32> {
    let name = f.text_str(name_ref).trim_matches('`');
    let tree = f.tree;
    let mut cur = name_ref;
    while let Some(parent) = tree.parent_of(cur) {
        match tree.k(parent) {
            K::Block => {
                for stmt in tree.children(parent) {
                    if stmt >= cur {
                        break;
                    }
                    if tree.k(stmt) == K::Property && f.name_node(stmt).map(|n| f.text_str(n).trim_matches('`')) == Some(name) {
                        return Some(stmt);
                    }
                }
            }
            K::Fun | K::SecondaryConstructor | K::PropertyAccessor => {
                for p in value_params(f, parent) {
                    if f.name_node(p).map(|n| f.text_str(n).trim_matches('`')) == Some(name) {
                        return Some(p);
                    }
                }
                if !is_local(f, parent) {
                    break;
                }
            }
            K::Class | K::ObjectDeclaration | K::File => break,
            _ => {}
        }
        cur = parent;
    }
    None
}

/// Mirror `UastLintUtils.findLastAssignment` for a local variable `decl` before `usage`.
fn find_last_local_assignment(f: &KtFile, decl: u32, usage: u32) -> Option<u32> {
    let tree = f.tree;
    let name = f.name_node(decl).map(|n| f.text_str(n).trim_matches('`'))?;
    let mut last_rhs = initializer(f, decl);
    // Scan statements in the block containing `decl` up to `usage`.
    let block = tree.parent_of(decl).filter(|&b| tree.k(b) == K::Block)?;
    for stmt in tree.children(block) {
        if stmt <= decl {
            continue;
        }
        if stmt >= usage {
            break;
        }
        if tree.k(stmt) == K::Binary && f.op_kind(stmt) == T::Eq {
            let mut ch = tree.children(stmt);
            let lhs = ch.next();
            let op = tree.child(stmt, K::OperationRef);
            let rhs = tree.last_child(stmt).filter(|&r| Some(r) != lhs && Some(r) != op);
            if lhs.is_some_and(|l| tree.k(l) == K::NameRef && f.text_str(l).trim_matches('`') == name) {
                last_rhs = rhs;
            }
        }
    }
    last_rhs
}

fn find_int_def_for_expr(cx: &mut super::types::Typed, expr: u32, depth: u8) -> Option<Vec<SwitchConst>> {
    if depth > 6 {
        return None;
    }
    let f = cx.f;
    let tree = f.tree;
    match tree.k(expr) {
        K::Parenthesized => {
            let inner = tree.first_child(expr)?;
            find_int_def_for_expr(cx, inner, depth + 1)
        }
        K::BinaryWithType => {
            let operand = tree.first_child(expr)?;
            find_int_def_for_expr(cx, operand, depth + 1)
        }
        K::If => {
            for c in tree.children(expr) {
                if matches!(tree.k(c), K::Then | K::Else) {
                    let target = if tree.k(c) == K::Block {
                        tree.last_child(c)
                    } else if let Some(inner) = tree.first_child(c) {
                        if tree.k(inner) == K::Block {
                            tree.last_child(inner)
                        } else {
                            Some(inner)
                        }
                    } else {
                        None
                    };
                    if let Some(t) = target {
                        if let Some(found) = find_int_def_for_expr(cx, t, depth + 1) {
                            return Some(found);
                        }
                    }
                }
            }
            None
        }
        K::Call => {
            let callees = cx.callees(expr).ok()?;
            if callees.len() != 1 {
                return None;
            }
            find_int_def_on_callee(cx, &callees[0])
        }
        K::DotQualified | K::SafeQualified => {
            let sel = tree.last_child(expr)?;
            if tree.k(sel) == K::Call {
                return find_int_def_for_expr(cx, sel, depth + 1);
            }
            if tree.k(sel) == K::NameRef {
                if let Some(callee) = cx.getter(sel) {
                    return find_int_def_on_callee(cx, &callee);
                }
            }
            None
        }
        K::NameRef => {
            if let Some(local) = find_local_var_or_param(f, expr) {
                if let Some(found) = find_int_def_on_local_ast_decl(cx, local) {
                    return Some(found);
                }
                if tree.k(local) == K::Property {
                    if let Some(rhs) = find_last_local_assignment(f, local, expr) {
                        return find_int_def_for_expr(cx, rhs, depth + 1);
                    }
                }
                return None;
            }
            let name = f.text(expr);
            match cx.sem.resolve_value(expr, name) {
                crate::sem::infer::Val::Member(m) => {
                    if let Some(id) = m.sig.decl {
                        return find_int_def_on_proj_decl(cx, id);
                    }
                    None
                }
                crate::sem::infer::Val::Top(sigs) if sigs.len() == 1 => {
                    sigs[0].decl.and_then(|id| find_int_def_on_proj_decl(cx, id))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn compute_switch_field_names(enclosing_class_fq: &str, entries: &[SwitchConst]) -> Vec<String> {
    let mut names: Vec<String> = entries
        .iter()
        .map(|e| {
            if e.owner_fq == enclosing_class_fq {
                e.name.clone()
            } else {
                format!("{}.{}", e.owner_fq, e.name)
            }
        })
        .collect();
    names.sort();
    names
}

fn display_switch_constants(names: &[String]) -> String {
    names
        .iter()
        .map(|s| {
            let short = if let Some(dot1) = s.rfind('.') {
                if let Some(dot2) = s[..dot1].rfind('.') {
                    &s[dot2 + 1..]
                } else {
                    s.as_str()
                }
            } else {
                s.as_str()
            };
            format!("`{short}`")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn check_switch_int_def(cx: &mut super::types::Typed, when_node: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    // Subject expression is the child before the first `K::WhenEntry` (absent for `when { ... }`).
    let subject = tree
        .children(when_node)
        .take_while(|&c| tree.k(c) != K::WhenEntry)
        .find(|&c| is_expression(tree.k(c)) || tree.k(c) == K::Property);
    let Some(subject) = subject else { return };

    let (subject_expr, spec) = if tree.k(subject) == K::Property {
        let Some(init) = initializer(f, subject) else { return };
        let ty = cx.sem.type_of(init);
        if crate::sem::ty::fq_of(&ty) != Some("kotlin.Int") {
            return;
        }
        let spec = find_int_def_on_local_ast_decl(cx, subject).or_else(|| find_int_def_for_expr(cx, init, 0));
        (init, spec)
    } else {
        let ty = cx.sem.type_of(subject);
        if crate::sem::ty::fq_of(&ty) != Some("kotlin.Int") {
            return;
        }
        (subject, find_int_def_for_expr(cx, subject, 0))
    };
    let _ = subject_expr;
    let Some(allowed) = spec else { return };
    if allowed.is_empty() {
        return;
    }

    let enclosing_fq = switch_enclosing_class_fq(cx, when_node);
    let mut remaining = allowed.clone();
    let mut seen_values: Vec<i64> = Vec::new();
    let mut reported_literal = false;

    for entry in tree.children(when_node).filter(|&c| tree.k(c) == K::WhenEntry) {
        if reported_literal {
            break;
        }
        let mut has_cond = false;
        let mut expr_conds = Vec::new();
        for c in tree.children(entry) {
            match tree.k(c) {
                K::WhenConditionExpr => {
                    has_cond = true;
                    if let Some(e) = tree.first_child(c) {
                        expr_conds.push(e);
                    }
                }
                K::WhenConditionInRange | K::WhenConditionIsPattern => {
                    has_cond = true;
                }
                _ => {}
            }
        }
        if !has_cond {
            // `else -> ...`
            remaining.clear();
            continue;
        }

        for cond_expr in expr_conds {
            if reported_literal {
                break;
            }
            if tree.k(cond_expr) == K::IntConst {
                let names = compute_switch_field_names(&enclosing_fq, &allowed);
                out.report(
                    &SWITCH_INT_DEF,
                    cond_expr,
                    f.span(cond_expr).0,
                    format!("Don't use a constant here; expected one of: {}", display_switch_constants(&names)),
                );
                reported_literal = true;
                break;
            }
            if matches!(tree.k(cond_expr), K::NameRef | K::DotQualified) {
                let Some(mut resolved) = resolve_switch_const_expr(cx, cond_expr) else {
                    break;
                };
                let mut matched_idx = remaining.iter().position(|r| r.key == resolved.key);
                if matched_idx.is_none() {
                    if let Some(pid) = resolved.proj_decl {
                        if let Some(alias_target) = resolve_proj_alias_target(cx, pid) {
                            matched_idx = remaining.iter().position(|r| r.key == alias_target.key);
                            if matched_idx.is_some() {
                                resolved = alias_target;
                            }
                        }
                    }
                }
                if let Some(idx) = matched_idx {
                    let removed = remaining.remove(idx);
                    if let Some(v) = resolved.int_val.or(removed.int_val) {
                        seen_values.push(v);
                    }
                } else if allowed.iter().any(|a| a.key == resolved.key) {
                    // Duplicate case of an already-seen allowed constant.
                    break;
                } else {
                    let names = compute_switch_field_names(&enclosing_fq, &allowed);
                    out.report(
                        &SWITCH_INT_DEF,
                        cond_expr,
                        f.span(cond_expr).0,
                        format!("Unexpected constant; expected one of: {}", display_switch_constants(&names)),
                    );
                }
            }
        }
    }

    if !reported_literal && !remaining.is_empty() {
        remaining.retain(|r| r.int_val.map_or(true, |v| !seen_values.contains(&v)));
        if !remaining.is_empty() {
            let names = compute_switch_field_names(&enclosing_fq, &remaining);
            out.report(
                &SWITCH_INT_DEF,
                when_node,
                f.span(when_node).0,
                format!(
                    "Switch statement on an `int` with known associated constant missing case {}",
                    display_switch_constants(&names)
                ),
            );
        }
    }
}
