//! lint's `NonConstantResourceIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NonConstantResourceIdDetector.kt`.
//! Issues:
//! - NonConstantResourceId: Checks use of resource IDs in places requiring constants (kotlin-syntactic)
//!
//! What lint checks in Kotlin (its `switch` branch is for Java only):
//!
//! - the initializer of a `const val` that is not local (a `UField` lint's evaluator calls const),
//!   "in const fields";
//! - each attribute value of an annotation, "as annotation attributes". UAST gives one value per
//!   annotation parameter: a vararg parameter given two or more arguments becomes one array value,
//!   which is never a resource reference (measured), so which parameter is a vararg matters when
//!   an annotation has two or more positional arguments. greenlight then needs the annotation class
//!   declared in the same file; otherwise those arguments are skipped (see known gaps). Type-use
//!   annotations (`val v: @A(…) Int`), annotations on type parameters, and annotations nested in
//!   another's arguments are not visited by lint (measured).
//!
//! An expression is reported when it is a qualified reference `[pkg.]R.<type>.<name>` whose
//! `<type>` is a resource type's class name (`ResourceType.fromClassName`) and whose `R` is not
//! the framework's: spelled `android.R.…`, or a bare `R` that resolves to `android.R` (imported,
//! by name or with `android.*`, or a file in package `android`). An unresolved `R` (the app's R
//! class when lint runs without a build) has the empty package and counts. Safe calls
//! (`R.string?.x`) and backticked names count; anything else around it (parentheses, `as`, `!!`,
//! arithmetic, `this.`) does not.
//!
//! A simple name is followed to the initializer of what it resolves to when that is a Java
//! variable: a local variable, a function parameter (its default value), or a property that
//! compiles to a field which lint's resolve returns (`const`, `@JvmField`, or `private` without a
//! getter body); a property read through a getter is not followed (measured). At most three names
//! are followed (`depth < 3`). greenlight resolves names within the file only: locals and parameters
//! in scope before the use, members of the enclosing classes and their companions, then the
//! file's top-level properties; a name it cannot resolve in the file is not followed.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NON_CONSTANT_RESOURCE_ID: RuleMeta = RuleMeta {
    id: "NonConstantResourceId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NON_CONSTANT_RESOURCE_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `ResourceType.fromClassName` accepts these (layoutlib-api 32.6.0-alpha02).
const RESOURCE_CLASSES: &[&[u8]] = &[
    b"anim", b"animator", b"array", b"attr", b"bool", b"color", b"dimen", b"drawable", b"font", b"fraction", b"id",
    b"integer", b"interpolator", b"layout", b"menu", b"mipmap", b"navigation", b"plurals", b"raw", b"string", b"style",
    b"styleable", b"transition", b"xml",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property, K::AnnotationEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::Property {
            if !f.has_modifier(n, Soft::Const) || is_local(f, n) {
                return;
            }
            if let Some(init) = initializer(f, n) {
                check(f, init, "in const fields", out);
            }
            return;
        }
        annotation(f, n, out);
    }
}

fn check(f: &KtFile, e: u32, where_: &str, out: &mut Sink) {
    if is_app_resource(f, e, 0) {
        let msg = format!("Resource IDs will be non-final by default in Android Gradle Plugin version 8.0, avoid using them {where_}");
        out.report(&NON_CONSTANT_RESOURCE_ID, e, f.span(e).0, msg);
    }
}

fn annotation(f: &KtFile, entry: u32, out: &mut Sink) {
    let Some(args) = f.tree.child(entry, K::ValueArgumentList) else { return };
    // Not visited: annotations on a type or a type parameter.
    let mut holder = f.tree.parent_of(entry);
    if holder.map(|h| f.tree.k(h)) == Some(K::Annotation) {
        holder = holder.and_then(|h| f.tree.parent_of(h));
    }
    if let Some(h) = holder {
        if f.tree.k(h) == K::ModifierList {
            if matches!(f.tree.parent_of(h).map(|p| f.tree.k(p)), Some(K::TypeReference) | Some(K::TypeParameter)) {
                return;
            }
        }
    }
    const WHERE: &str = "as annotation attributes";
    let args = || f.tree.children(args).filter(|&c| f.tree.k(c) == K::ValueArgument);
    let positional = args().filter(|&a| !is_named_arg(f, a)).count();
    let mut index = 0usize;
    // For two or more positional arguments, which parameter each goes to (and whether it is a
    // vararg) takes the annotation class.
    let mut params: Option<Option<Vec<bool>>> = None;
    let mut seen_named = false;
    for a in args() {
        let Some(e) = arg_expression(f, a) else { continue };
        if is_named_arg(f, a) {
            seen_named = true;
            check(f, e, WHERE, out);
            continue;
        }
        let i = index;
        index += 1;
        if positional == 1 {
            check(f, e, WHERE, out);
            continue;
        }
        if seen_named || !matches!(f.tree.k(e), K::NameRef | K::DotQualified | K::SafeQualified) {
            continue;
        }
        let Some(params) = params.get_or_insert_with(|| annotation_params(f, f.annotation_name(entry))) else { continue };
        // The vararg parameter takes every positional argument from its index on.
        let single = match params.iter().position(|&v| v) {
            Some(v) if i >= v => positional - v == 1,
            _ => i < params.len(),
        };
        if single {
            check(f, e, WHERE, out);
        }
    }
}

/// The vararg flags of the parameters of an annotation class declared in this file.
fn annotation_params(f: &KtFile, name: &[u8]) -> Option<Vec<bool>> {
    if imported(f, name).is_some() {
        return None;
    }
    let class = (0..f.tree.kind.len() as u32)
        .find(|&c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Annotation) && f.name(c) == Some(name))?;
    let ctor = f.tree.child(class, K::PrimaryConstructor);
    Some(match ctor {
        Some(c) => value_params(f, c).map(|p| f.has_modifier(p, Soft::Vararg)).collect(),
        None => Vec::new(),
    })
}

/// `expressionReceiverIsRClass`: a reference to an app resource, directly or through up to three
/// names that resolve to variables.
fn is_app_resource(f: &KtFile, e: u32, depth: u32) -> bool {
    match f.tree.k(e) {
        K::NameRef => {
            if depth < 3 {
                if let Some(init) = resolve_initializer(f, e) {
                    return is_app_resource(f, init, depth + 1);
                }
            }
            false
        }
        K::DotQualified | K::SafeQualified => {
            // asQualifiedPath: every segment a simple name; then `…R.<type>.<name>`.
            let Some((rest, name)) = qualified_parts(f, e) else { return false };
            if f.tree.k(name) != K::NameRef || !matches!(f.tree.k(rest), K::DotQualified | K::SafeQualified) {
                return false;
            }
            let Some((r, ty)) = qualified_parts(f, rest) else { return false };
            if f.tree.k(ty) != K::NameRef || !RESOURCE_CLASSES.contains(&unquote(f.text(ty))) {
                return false;
            }
            match f.tree.k(r) {
                // `R.type.name`: the framework's when `R` resolves to `android.R`.
                K::NameRef => unquote(f.text(r)) == b"R" && !refers_to(f, b"R", "android.R"),
                // `pkg.R.type.name`: the package is the path before `R`.
                K::DotQualified | K::SafeQualified => {
                    let Some((pkg, rn)) = qualified_parts(f, r) else { return false };
                    f.tree.k(rn) == K::NameRef
                        && unquote(f.text(rn)) == b"R"
                        && is_name_chain(f, pkg)
                        && !(f.tree.k(pkg) == K::NameRef && unquote(f.text(pkg)) == b"android")
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// `a.b.c`: simple names joined by `.` (or `?.`).
fn is_name_chain(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::NameRef => true,
        K::DotQualified | K::SafeQualified => {
            qualified_parts(f, e).is_some_and(|(r, s)| f.tree.k(s) == K::NameRef && is_name_chain(f, r))
        }
        _ => false,
    }
}

fn unquote(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// What a simple name resolves to, when lint's resolve gives a Java variable with an initializer:
/// that initializer. `None` when it resolves to anything else or greenlight cannot tell.
fn resolve_initializer(f: &KtFile, use_: u32) -> Option<u32> {
    let name = unquote(f.text(use_));
    let mut child = use_;
    let mut cur = f.tree.parent_of(use_);
    while let Some(a) = cur {
        match f.tree.k(a) {
            K::Block => {
                // Local declarations before the statement that holds the use.
                let mut found = None;
                for s in f.tree.children(a) {
                    if s >= child {
                        break;
                    }
                    match f.tree.k(s) {
                        K::Property if f.name(s) == Some(name) => found = Some(Some(s)),
                        K::DestructuringDeclaration => {
                            if f.tree.children(s).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)) {
                                found = Some(None);
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(p) = found {
                    return p.and_then(|p| initializer(f, p));
                }
            }
            K::FunctionLiteral => {
                let mut params = value_params(f, a).peekable();
                if params.peek().is_none() {
                    if f.tree.child(a, K::ValueParameterList).is_none() && name == b"it" {
                        return None;
                    }
                } else if params.any(|p| declares(f, p, name)) {
                    return None;
                }
            }
            // A declaration's own annotations are resolved outside it.
            K::Fun if f.tree.k(child) != K::ModifierList => {
                if let Some(p) = value_params(f, a).find(|&p| f.name(p) == Some(name)) {
                    // A parameter's default value is its initializer.
                    let eq = f.own_token(p, T::Eq)?;
                    return f.tree.children(p).find(|&c| f.tree.tok_start[c as usize] > eq && is_expression(f.tree.k(c)));
                }
            }
            K::For | K::Catch => {
                if f.tree.children(a).any(|p| declares(f, p, name))
                    || f.tree.child(a, K::ValueParameterList).is_some_and(|l| f.tree.children(l).any(|p| declares(f, p, name)))
                {
                    return None;
                }
            }
            K::Class | K::ObjectDeclaration if f.tree.k(child) != K::ModifierList => {
                if let Some(ctor) = f.tree.child(a, K::PrimaryConstructor) {
                    if value_params(f, ctor).any(|p| f.name(p) == Some(name)) {
                        return None;
                    }
                }
                if let Some(body) = f.tree.child(a, K::ClassBody) {
                    if let Some(p) = member_property(f, body, name) {
                        return field_initializer(f, p);
                    }
                    // Companion objects' members are in scope in the class.
                    for c in f.tree.children(body) {
                        if f.tree.k(c) == K::ObjectDeclaration && is_companion(f, c) {
                            if let Some(p) = f.tree.child(c, K::ClassBody).and_then(|b| member_property(f, b, name)) {
                                return field_initializer(f, p);
                            }
                        }
                    }
                }
                // An inherited member could be the one: greenlight cannot see supertypes.
                if f.tree.child(a, K::SuperTypeList).is_some() {
                    return None;
                }
            }
            K::File => {
                if imported(f, name).is_some() {
                    return None;
                }
                let p = f.tree.children(a).find(|&c| f.tree.k(c) == K::Property && f.name(c) == Some(name))?;
                return field_initializer(f, p);
            }
            _ => {}
        }
        child = a;
        cur = f.tree.parent_of(a);
    }
    None
}

fn declares(f: &KtFile, p: u32, name: &[u8]) -> bool {
    match f.tree.k(p) {
        K::ValueParameter => f.name(p) == Some(name) || f.tree.children(p).any(|d| declares(f, d, name)),
        K::DestructuringDeclaration => f.tree.children(p).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name)),
        _ => false,
    }
}

fn member_property(f: &KtFile, body: u32, name: &[u8]) -> Option<u32> {
    f.tree.children(body).find(|&c| f.tree.k(c) == K::Property && f.name(c) == Some(name))
}

/// The initializer of a member or top-level property that lint resolves to its field: `const`,
/// `@JvmField`, or `private` with no getter body. Others resolve to their getter.
fn field_initializer(f: &KtFile, p: u32) -> Option<u32> {
    let field = f.has_modifier(p, Soft::Const)
        || f.has_annotation(p, &[b"JvmField"])
        || f.has_modifier(p, Soft::Private) && !getter_has_body(f, p);
    if field {
        initializer(f, p)
    } else {
        None
    }
}

fn getter_has_body(f: &KtFile, p: u32) -> bool {
    f.tree.children(p).any(|a| {
        if f.tree.k(a) != K::PropertyAccessor {
            return false;
        }
        // The keyword comes after the accessor's modifiers.
        let kw = match f.tree.child(a, K::ModifierList) {
            Some(list) => f.tree.tok_end[list as usize],
            None => f.tree.tok_start[a as usize],
        };
        f.tok(kw).soft() == Soft::Get && (f.own_token(a, T::Eq).is_some() || f.tree.child(a, K::Block).is_some())
    })
}
