//! lint's `LocaleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LocaleDetector.kt`.
//! Issues:
//! - ConstantLocale: Constant Locale (kotlin-syntactic)
//! - DefaultLocale: Implied default locale in case conversion (kotlin-syntactic)
//!
//! lint resolves each call to `toLowerCase`, `toUpperCase`, `format`, `getDefault`, `capitalize`
//! and `decapitalize` and looks at the class that declares it (so a call through an import alias
//! counts, and the method's own name is what the message says). greenlight decides that from the
//! call's shape and the file's imports (`refers_to`), for Kotlin sources (Java is not parsed); a
//! name declared nearer than the imports (a local, a parameter, a function, class or property of
//! an enclosing class or its companion, a local class or function, the file's own top-level
//! declarations) is taken to be that declaration, as the compiler resolves it. Backticks are not
//! part of a name, except where lint compares the identifier's text (`getMethodName`).
//!
//! - `Locale.getDefault()` (`Locale` being `java.util.Locale`, or `getDefault()` imported from
//!   it), in the initializer of a static final field: a top-level `val`, a `val` of an `object` or
//!   companion object, an enum constant's arguments. lint looks for the nearest enclosing `UField`
//!   and stops at a method or a lambda; a `val`'s delegate expression belongs to its `$delegate`
//!   field, which is static final in the same places.
//! - `String.format(…)` on `String` (kotlin's `String.Companion.format`, or `java.lang.String`,
//!   also `?.` and an unqualified `format` imported from `java.lang.String`): the format is the
//!   first value argument, which lint evaluates with `ConstantEvaluator` (see `const_string` for
//!   what greenlight evaluates). `"…".format(…)` never reports: kotlin's `String.format(vararg)` has
//!   no `String` parameter at index 1, which is where lint looks for the format.
//! - `toUpperCase()`, `toLowerCase()`, `capitalize()`, `decapitalize()` without a locale, kotlin's
//!   extensions on a receiver whose type is `String` by its shape (see `is_string_typed`), and
//!   `java.lang.String`'s two methods on a receiver cast to it.
//!
//! Every finding is made as many times as Kotlin UAST visits the call (`uast_visits`: the default
//! value of a constructor property, the `init` blocks and superclass arguments of a class whose
//! parameters all have defaults, an object literal's superclass arguments). ConstantLocale's are
//! not: the second visit is inside a constructor, where lint stops looking for a field.
//!
//! Not decided here (no findings, where lint may have some): a case conversion on a receiver whose
//! type is inferred (`s.toUpperCase()` is `String`'s or `Char`'s by the type of `s`; `it`, an
//! implicit receiver, other calls' results), and a format that is a reference to a constant or a
//! variable (lint follows them). Not modelled: lint crashes on `trimMargin` with a blank prefix
//! and gives up the rest of that file (greenlight reports nothing for that call and goes on).

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::chrome_os_source::resolve_local;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CONSTANT_LOCALE: RuleMeta = RuleMeta {
    id: "ConstantLocale",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DEFAULT_LOCALE: RuleMeta = RuleMeta {
    id: "DefaultLocale",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CONSTANT_LOCALE, &DEFAULT_LOCALE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const FORMAT_MESSAGE: &str = "Implicitly using the default locale is a common source of bugs: Use `String.format(Locale, ...)` instead";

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
        let Some(name) = callee_name(f, n) else { return };
        match unq(name) {
            b"getDefault" => constant_locale(f, n, b"getDefault", out),
            b"format" => format(f, n, b"format", out),
            m @ (b"toUpperCase" | b"toLowerCase" | b"capitalize" | b"decapitalize") => case_conversion(f, n, name, m, out),
            _ => {}
        }
    }

    // A call through an import alias (`import java.util.Locale.getDefault as gd`): lint resolves
    // it to the method, whose name is what it checks. Files with such an import are rare, so
    // they are walked here rather than looking at the imports for every call.
    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let mut aliases: Vec<(&[u8], &'static [u8])> = Vec::new();
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            let method: &'static [u8] = match i.path {
                b"java.util.Locale.getDefault" => b"getDefault",
                b"kotlin.text.format" | b"java.lang.String.format" => b"format",
                b"kotlin.text.toUpperCase" => b"toUpperCase",
                b"kotlin.text.toLowerCase" => b"toLowerCase",
                b"kotlin.text.capitalize" => b"capitalize",
                b"kotlin.text.decapitalize" => b"decapitalize",
                _ => continue,
            };
            let alias = unq(alias);
            if !matches!(alias, b"getDefault" | b"format" | b"toUpperCase" | b"toLowerCase" | b"capitalize" | b"decapitalize") {
                aliases.push((alias, method));
            }
        }
        if aliases.is_empty() {
            return;
        }
        for n in 0..f.tree.len() {
            if f.tree.k(n) != K::Call {
                continue;
            }
            let Some(name) = callee_name(f, n) else { continue };
            let Some(&(_, method)) = aliases.iter().find(|(a, _)| *a == unq(name)) else { continue };
            match method {
                b"getDefault" => constant_locale(f, n, method, out),
                b"format" => format(f, n, method, out),
                _ => case_conversion(f, n, name, method, out),
            }
        }
    }
}

/// A name as the compiler reads it: without the backticks that quote it.
fn unq(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// The qualified expression a call is the selector of (`Locale.getDefault()` for `getDefault()`).
fn qualifier_of(f: &KtFile, call: u32) -> Option<u32> {
    let p = f.tree.parent_of(call)?;
    if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(call) {
        Some(p)
    } else {
        None
    }
}

/// Whether an expression is the dotted name `java.util.Locale` (each part a plain name, quoted
/// or not).
fn is_dotted(f: &KtFile, mut n: u32, fq: &[u8]) -> bool {
    let mut rest = fq;
    loop {
        match f.tree.k(n) {
            K::NameRef => return unq(f.text(n)) == rest,
            K::DotQualified => {
                let Some((recv, sel)) = qualified_parts(f, n) else { return false };
                if f.tree.k(sel) != K::NameRef {
                    return false;
                }
                let last = unq(f.text(sel));
                if rest.len() <= last.len() + 1 || !rest.ends_with(last) || rest[rest.len() - last.len() - 1] != b'.' {
                    return false;
                }
                rest = &rest[..rest.len() - last.len() - 1];
                n = recv;
            }
            _ => return false,
        }
    }
}

/// Whether a receiver names the class `fq` (by simple name and imports, or spelled out).
fn names_class(f: &KtFile, recv: u32, fq: &str) -> bool {
    match f.tree.k(recv) {
        K::NameRef => {
            let t = unq(f.text(recv));
            refers_to(f, t, fq) && !class_shadowed(f, recv, t)
        }
        K::DotQualified => is_dotted(f, recv, fq.as_bytes()),
        _ => false,
    }
}

/// Whether a simple name used as a receiver means something declared nearer than the file's
/// imports, which the compiler (and so lint) picks instead: a local, parameter or property in
/// scope, a class, object or property of an enclosing class (or of its companion object), a local
/// class declared before it, or one of the file's own top-level declarations (its package, which
/// only an explicit import outranks). Supertypes' members are not seen.
fn class_shadowed(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let tree = f.tree;
    // A local or parameter; a class's property is left to `nearer`, which knows whether its
    // instance members are in scope.
    if let Some(d) = resolve_local(f, at, name) {
        let in_class = match tree.k(d) {
            K::Property => tree.parent_of(d).is_some_and(|p| tree.k(p) == K::ClassBody),
            K::ValueParameter => {
                (f.own_token(d, T::Val).is_some() || f.own_token(d, T::Var).is_some())
                    && tree.parent_of(d).and_then(|l| tree.parent_of(l)).is_some_and(|c| tree.k(c) == K::PrimaryConstructor)
            }
            _ => false,
        };
        if !in_class && (tree.k(d) != K::ValueParameter || ctor_param_in_scope(f, at, d)) {
            return true;
        }
    }
    let classifier = |d: u32| matches!(tree.k(d), K::Class | K::ObjectDeclaration | K::EnumEntry | K::TypeAlias) && f.name(d) == Some(name);
    let value = |d: u32| {
        classifier(d)
            || (tree.k(d) == K::Property && f.name(d) == Some(name))
            || (tree.k(d) == K::ValueParameter && f.name(d) == Some(name) && (f.own_token(d, T::Val).is_some() || f.own_token(d, T::Var).is_some()))
    };
    let explicit = imported(f, name).is_some();
    nearer(f, at, |m, instance| if instance { value(m) } else { classifier(m) }, |d| !explicit && value(d))
}

/// Whether a parameter `prm` that `resolve_local` found for `at` is in scope there. A primary
/// constructor's plain parameter is seen only in the class's header, property initializers and
/// `init` blocks (lambdas and local functions in them included), not in member functions,
/// accessors or nested declarations.
fn ctor_param_in_scope(f: &KtFile, at: u32, prm: u32) -> bool {
    let tree = f.tree;
    let Some(class) = tree.parent_of(prm).and_then(|l| tree.parent_of(l)).filter(|&c| tree.k(c) == K::PrimaryConstructor).and_then(|c| tree.parent_of(c)) else {
        return true;
    };
    let Some(body) = tree.child(class, K::ClassBody) else { return true };
    let mut child = at;
    let mut accessor = false;
    while let Some(p) = tree.parent_of(child) {
        if p == body {
            return match tree.k(child) {
                K::Property => !accessor,
                K::ClassInitializer => true,
                _ => false,
            };
        }
        if p == class {
            return true;
        }
        accessor |= tree.k(p) == K::PropertyAccessor && tree.parent_of(p).is_some_and(|q| tree.parent_of(q) == Some(body));
        child = p;
    }
    true
}

/// Walks the scopes around `at` outwards: blocks (their statements before it), class bodies and
/// the file. `member(d, instance)` asks about a declaration of an enclosing class body, where
/// `instance` says whether its instance members are in scope (not from a nested class or an
/// object inside it); the companion object's members are always asked as instance members.
/// `top(d)` asks about the file's own declarations, which only an explicit import outranks.
fn nearer(f: &KtFile, at: u32, member: impl Fn(u32, bool) -> bool, top: impl Fn(u32) -> bool) -> bool {
    let tree = f.tree;
    let mut instance = true;
    let mut child = at;
    while let Some(p) = tree.parent_of(child) {
        match tree.k(p) {
            K::Block => {
                if tree.children(p).take_while(|&s| s < child).any(|s| member(s, true)) {
                    return true;
                }
            }
            K::ClassBody => {
                // The primary constructor's `val`/`var` parameters are properties too.
                let ctor = tree.parent_of(p).and_then(|c| tree.child(c, K::PrimaryConstructor));
                if ctor.is_some_and(|c| value_params(f, c).any(|prm| member(prm, instance))) {
                    return true;
                }
                for m in tree.children(p) {
                    if member(m, instance) {
                        return true;
                    }
                    if tree.k(m) == K::ObjectDeclaration && is_companion(f, m) && members(f, m).any(|x| member(x, true)) {
                        return true;
                    }
                }
            }
            // A nested class or an object (not an object literal or a local class) does not see
            // the instance members of the classes around it.
            K::ObjectDeclaration | K::Class => {
                let parent = tree.parent_of(p).map(|g| tree.k(g));
                if parent == Some(K::ClassBody) && !(tree.k(p) == K::Class && f.has_modifier(p, Soft::Inner)) {
                    instance = false;
                }
            }
            K::File => return tree.children(p).any(&top),
            _ => {}
        }
        child = p;
    }
    false
}

/// Whether a function name called without an explicit receiver (`getDefault()`), or as an
/// extension (`"a".toUpperCase()` when `extension`), may mean a function declared nearer than the
/// file's imports: a local function declared before it, a function of an enclosing class (or of
/// its companion), or one of the file's own top-level functions (unless an explicit import of the
/// name outranks them). Which overload wins depends on types; any such function counts.
fn fun_shadowed(f: &KtFile, at: u32, name: &[u8], extension: bool) -> bool {
    let tree = f.tree;
    let declares = |d: u32| tree.k(d) == K::Fun && f.name(d) == Some(name) && (!extension || receiver_type(f, d).is_some());
    let explicit = imported(f, name).is_some();
    nearer(f, at, |m, instance| instance && declares(m), |d| !explicit && declares(d))
}

// --- ConstantLocale ---------------------------------------------------------------------------

/// `method` is the name the call resolves to (`getDefault`, also when called through an alias).
fn constant_locale(f: &KtFile, call: u32, method: &[u8], out: &mut Sink) {
    // `Locale.getDefault()`; lint reports the call with its receiver.
    let at = match qualifier_of(f, call) {
        Some(q) => {
            if f.tree.k(q) != K::DotQualified || !names_class(f, f.tree.first_child(q).unwrap_or(q), "java.util.Locale") {
                return;
            }
            q
        }
        None => {
            let name = unq(callee_name(f, call).unwrap_or(method));
            if !refers_to(f, name, "java.util.Locale.getDefault") || fun_shadowed(f, call, name, false) {
                return;
            }
            call
        }
    };
    // `getParentOfType<UField>(…, strict, UMethod, ULambdaExpression)`. In Kotlin's UAST an
    // `init` block is part of the primary constructor, a method: lint stops there too, even in an
    // object literal that initializes a static field.
    let mut n = call;
    while let Some(p) = f.tree.parent_of(n) {
        n = p;
        match f.tree.k(n) {
            K::Fun | K::Lambda | K::PropertyAccessor | K::SecondaryConstructor | K::PrimaryConstructor | K::ClassInitializer => return,
            // An enum constant is a static final field.
            K::EnumEntry => break,
            K::Property if !is_local(f, n) => {
                if static_final(f, n) {
                    break;
                }
                return;
            }
            K::File => return,
            _ => {}
        }
    }
    if f.tree.k(n) == K::File {
        return;
    }
    out.report(
        &CONSTANT_LOCALE,
        call,
        f.span(at).0,
        "Assigning `Locale.getDefault()` to a final static field is suspicious; this code will not work correctly if the user changes locale while the app is running",
    );
}

/// Whether a property's field is static and final: a `val` at the top level or in an `object`
/// (named or companion; the field of a companion's property is a static field of the outer class,
/// or of the companion for an interface).
fn static_final(f: &KtFile, prop: u32) -> bool {
    if f.own_token(prop, T::Var).is_some() {
        return false;
    }
    let Some(parent) = f.tree.parent_of(prop) else { return false };
    match f.tree.k(parent) {
        K::File => true,
        K::ClassBody => match f.tree.parent_of(parent) {
            Some(o) if f.tree.k(o) == K::ObjectDeclaration => {
                !matches!(f.tree.parent_of(o).map(|g| f.tree.k(g)), Some(K::ObjectLiteral))
            }
            _ => false,
        },
        _ => false,
    }
}

// --- DefaultLocale: String.format -------------------------------------------------------------

/// `String.format(…)` (kotlin's `String.Companion.format` or `java.lang.String.format`), or an
/// unqualified `format(…)` imported from `java.lang.String`.
fn format(f: &KtFile, call: u32, method: &[u8], out: &mut Sink) {
    let callee = callee_name(f, call).unwrap_or(method);
    match qualifier_of(f, call) {
        Some(q) => {
            let Some(recv) = f.tree.first_child(q) else { return };
            if !is_string_class(f, recv) {
                return;
            }
        }
        None => {
            let name = unq(callee);
            if !refers_to(f, name, "java.lang.String.format") || fun_shadowed(f, call, name, false) {
                return;
            }
        }
    }
    let Some(first) = value_args(f, call).next() else { return };
    let Some(expr) = arg_expression(f, first) else { return };
    let mut value = Vec::new();
    if !const_string(f, expr, &mut value) || !is_locale_specific(&value) {
        return;
    }
    if is_logging_parameter(f, call) {
        return;
    }
    if f.tree.ancestor(call, &[K::Throw]).is_some() {
        return;
    }
    // `getCallLocation(call, includeReceiver, includeArguments = true)`, with the receiver when
    // the call's method name is `format` as written (lint's `getMethodName` keeps backticks and
    // gives an alias).
    let at = match qualifier_of(f, call) {
        Some(q) if callee == b"format" => f.span(q).0,
        _ => f.span(call).0,
    };
    for _ in 0..uast_visits(f, call) {
        out.report(&DEFAULT_LOCALE, call, at, FORMAT_MESSAGE);
    }
}

/// `String`, `kotlin.String`, `java.lang.String`, `String.Companion`, `kotlin.String.Companion`
/// (or an import alias of either class): receivers whose `format` is `String.Companion.format`
/// (kotlin's `StringsKt__StringsJVMKt`) or `java.lang.String.format`, the two lint checks.
fn is_string_class(f: &KtFile, recv: u32) -> bool {
    match f.tree.k(recv) {
        K::NameRef => {
            let t = unq(f.text(recv));
            (refers_to(f, t, "kotlin.String") || refers_to(f, t, "java.lang.String")) && !class_shadowed(f, recv, t)
        }
        K::DotQualified => {
            is_dotted(f, recv, b"kotlin.String")
                || is_dotted(f, recv, b"java.lang.String")
                || is_dotted(f, recv, b"kotlin.String.Companion")
                || match qualified_parts(f, recv) {
                    Some((r, s)) => unq(f.text(s)) == b"Companion" && f.tree.k(r) == K::NameRef && is_string_class(f, r),
                    None => false,
                }
        }
        _ => false,
    }
}

/// What lint's `ConstantEvaluator` makes of a format argument, where greenlight can tell: a string
/// literal (escapes decoded) and its `${…}` entries, `+` of a string and a constant (the
/// compiler's constant folding, which lint falls back on: `"%" + 1` is `"%1"`, `"%" + 'd'` is
/// `"%d"`), and `trimIndent()` / `trimMargin()` of a constant string (lint evaluates those two by
/// name). Not: references to constants or variables, floating-point numbers.
fn const_string(f: &KtFile, n: u32, out: &mut Vec<u8>) -> bool {
    match f.tree.k(n) {
        K::Parenthesized => match f.tree.last_child(n) {
            Some(c) => const_string(f, c, out),
            None => false,
        },
        K::StringTemplate => {
            // A template of one `${…}` entry is that entry's value, which lint does not take for a
            // string unless it is one (`"${1}"` is the number 1).
            let single = f.tree.children(n).count() == 1;
            for c in f.tree.children(n) {
                match f.tree.k(c) {
                    K::LiteralStringEntry => out.extend_from_slice(f.text(c)),
                    K::EscapeStringEntry => decode_escape(f.text(c), out),
                    K::LongTemplateEntry => {
                        let Some(e) = f.tree.first_child(c) else { return false };
                        if single && !is_string_valued(f, e) {
                            return false;
                        }
                        if !const_piece(f, e, out) {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            true
        }
        K::Binary if f.op_kind(n) == T::Plus => {
            let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return false };
            const_string(f, l, out) && const_piece(f, r, out)
        }
        // `if (true) a else b` with a constant condition is that branch (lint evaluates it).
        K::If => {
            let part = |k: K| f.tree.child(n, k).and_then(|c| f.tree.first_child(c));
            let Some(cond) = part(K::Condition).map(|c| deparenthesize(f, c)) else { return false };
            if f.tree.k(cond) != K::BoolConst {
                return false;
            }
            match part(if f.text(cond) == b"true" { K::Then } else { K::Else }) {
                Some(b) => const_string(f, b, out),
                None => false,
            }
        }
        K::DotQualified | K::SafeQualified => {
            let Some((recv, sel)) = qualified_parts(f, n) else { return false };
            if f.tree.k(sel) != K::Call {
                return false;
            }
            let args: Vec<u32> = value_args(f, sel).collect();
            if f.tree.child(sel, K::LambdaArgument).is_some() {
                return false;
            }
            match callee_name(f, sel).map(unq) {
                Some(b"trimIndent") if args.is_empty() => {
                    let mut s = Vec::new();
                    if !const_string(f, recv, &mut s) {
                        return false;
                    }
                    reindent(&s, out, None)
                }
                Some(b"trimMargin") if args.len() <= 1 => {
                    let mut prefix = b"|".to_vec();
                    if let Some(&a) = args.first() {
                        prefix.clear();
                        let Some(e) = arg_expression(f, a) else { return false };
                        if !const_string(f, e, &mut prefix) {
                            return false;
                        }
                    }
                    let mut s = Vec::new();
                    if !const_string(f, recv, &mut s) {
                        return false;
                    }
                    reindent(&s, out, Some(&prefix))
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// A constant as `+` on a string or a `${…}` entry renders it: a string, a character, a boolean
/// or a number (see `number`).
fn const_piece(f: &KtFile, n: u32, out: &mut Vec<u8>) -> bool {
    match f.tree.k(n) {
        K::CharConst => {
            let t = f.text(n);
            if t.len() < 3 {
                return false;
            }
            let body = &t[1..t.len() - 1];
            if body.first() == Some(&b'\\') {
                decode_escape(body, out);
            } else {
                out.extend_from_slice(body);
            }
            true
        }
        K::BoolConst => {
            out.extend_from_slice(f.text(n));
            true
        }
        K::Parenthesized => match f.tree.last_child(n) {
            Some(c) => const_piece(f, c, out),
            None => false,
        },
        K::IntConst | K::FloatConst | K::Prefix | K::Binary if !is_string_valued(f, n) => match number(f, n) {
            Some(v) => {
                v.render(out);
                true
            }
            None => false,
        },
        _ => const_string(f, n, out),
    }
}

/// Whether an expression is one `const_string` evaluates (a string), as opposed to a number.
fn is_string_valued(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::StringTemplate | K::DotQualified | K::SafeQualified => true,
        K::Parenthesized => f.tree.last_child(n).is_some_and(|c| is_string_valued(f, c)),
        K::Binary if f.op_kind(n) == T::Plus => f.tree.first_child(n).is_some_and(|l| is_string_valued(f, l)),
        _ => false,
    }
}

/// A constant number as the compiler folds it (lint falls back on that for `"…" + n`).
#[derive(Clone, Copy)]
enum Num {
    Int(i32),
    Long(i64),
    /// `UInt` or `ULong`: only as a literal.
    Unsigned(u64),
    Float(f32),
    Double(f64),
}

impl Num {
    /// `toString()` as on the JVM.
    fn render(self, out: &mut Vec<u8>) {
        match self {
            Num::Int(v) => out.extend_from_slice(v.to_string().as_bytes()),
            Num::Long(v) => out.extend_from_slice(v.to_string().as_bytes()),
            Num::Unsigned(v) => out.extend_from_slice(v.to_string().as_bytes()),
            Num::Float(v) => java_float(format!("{:e}", v), v.abs() as f64, out),
            Num::Double(v) => java_float(format!("{:e}", v), v.abs(), out),
        }
    }
}

/// `Double.toString` / `Float.toString` (JDK 19 and later: the shortest decimal that reads back
/// as the value), from Rust's shortest scientific form `d.ddde±x`: plain between 10^-3 and 10^7,
/// else `d.dddE±x`, with at least one digit after the point.
fn java_float(sci: String, abs: f64, out: &mut Vec<u8>) {
    if sci.contains("inf") || sci.contains("NaN") {
        out.extend_from_slice(if sci.contains("NaN") { b"NaN" } else if sci.starts_with('-') { b"-Infinity" } else { b"Infinity" });
        return;
    }
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let (neg, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => (true, m),
        None => (false, mantissa),
    };
    let digits: Vec<u8> = mantissa.bytes().filter(|b| b.is_ascii_digit()).collect();
    if neg {
        out.push(b'-');
    }
    if abs == 0.0 {
        out.extend_from_slice(b"0.0");
        return;
    }
    if (1e-3..1e7).contains(&abs) {
        if exp >= 0 {
            let int_len = exp as usize + 1;
            for i in 0..int_len {
                out.push(*digits.get(i).unwrap_or(&b'0'));
            }
            out.push(b'.');
            if digits.len() > int_len {
                out.extend_from_slice(&digits[int_len..]);
            } else {
                out.push(b'0');
            }
        } else {
            out.extend_from_slice(b"0.");
            for _ in 0..(-exp - 1) {
                out.push(b'0');
            }
            out.extend_from_slice(&digits);
        }
    } else {
        out.push(digits[0]);
        out.push(b'.');
        if digits.len() > 1 {
            out.extend_from_slice(&digits[1..]);
        } else {
            out.push(b'0');
        }
        out.push(b'E');
        out.extend_from_slice(exp.to_string().as_bytes());
    }
}

/// A constant number: a literal, a negated one, or `+ - * / %` of integers (wrapping as the
/// compiler folds them; `Long` if either side is). Division by zero, and arithmetic on unsigned
/// or floating-point numbers, give no value.
fn number(f: &KtFile, n: u32) -> Option<Num> {
    match f.tree.k(n) {
        K::IntConst => int_literal(f.text(n)),
        K::FloatConst => {
            let t: String = std::str::from_utf8(f.text(n)).ok()?.chars().filter(|&c| c != '_').collect();
            match t.strip_suffix(['f', 'F']) {
                Some(v) => v.parse::<f32>().ok().map(Num::Float),
                None => t.parse::<f64>().ok().map(Num::Double),
            }
        }
        K::Parenthesized => number(f, f.tree.last_child(n)?),
        K::Prefix => {
            let v = number(f, f.tree.last_child(n)?)?;
            match f.op_kind(n) {
                T::Plus => Some(v),
                T::Minus => match v {
                    Num::Int(x) => Some(Num::Int(x.wrapping_neg())),
                    Num::Long(x) => Some(Num::Long(x.wrapping_neg())),
                    Num::Float(x) => Some(Num::Float(-x)),
                    Num::Double(x) => Some(Num::Double(-x)),
                    Num::Unsigned(_) => None,
                },
                _ => None,
            }
        }
        K::Binary => {
            let op = f.op_kind(n);
            let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (l, r) = (number(f, kids.next()?)?, number(f, kids.next()?)?);
            let wide = |v: Num| match v {
                Num::Int(x) => Some(x as i64),
                Num::Long(x) => Some(x),
                _ => None,
            };
            let long = matches!(l, Num::Long(_)) || matches!(r, Num::Long(_));
            let (a, b) = (wide(l)?, wide(r)?);
            if long {
                let v = match op {
                    T::Plus => a.wrapping_add(b),
                    T::Minus => a.wrapping_sub(b),
                    T::Mul => a.wrapping_mul(b),
                    T::Div if b != 0 => a.wrapping_div(b),
                    T::Perc if b != 0 => a.wrapping_rem(b),
                    _ => return None,
                };
                Some(Num::Long(v))
            } else {
                let (a, b) = (a as i32, b as i32);
                let v = match op {
                    T::Plus => a.wrapping_add(b),
                    T::Minus => a.wrapping_sub(b),
                    T::Mul => a.wrapping_mul(b),
                    T::Div if b != 0 => a.wrapping_div(b),
                    T::Perc if b != 0 => a.wrapping_rem(b),
                    _ => return None,
                };
                Some(Num::Int(v))
            }
        }
        _ => None,
    }
}

/// A Kotlin integer literal (`1_000`, `0x1F`, `0b101`, `7L`, `2u`): an `Int` if it fits, else a
/// `Long`; unsigned ones as their value.
fn int_literal(t: &[u8]) -> Option<Num> {
    let mut t = t;
    let mut long = false;
    if let Some(r) = t.strip_suffix(b"L") {
        t = r;
        long = true;
    }
    let mut unsigned = false;
    if let Some(r) = t.strip_suffix(b"u").or_else(|| t.strip_suffix(b"U")) {
        t = r;
        unsigned = true;
    }
    let (digits, radix) = match t {
        [b'0', b'x' | b'X', rest @ ..] => (rest, 16),
        [b'0', b'b' | b'B', rest @ ..] => (rest, 2),
        _ => (t, 10),
    };
    let mut v: u64 = 0;
    let mut any = false;
    for &b in digits {
        if b == b'_' {
            continue;
        }
        let d = (b as char).to_digit(radix)?;
        v = v.checked_mul(radix as u64)?.checked_add(d as u64)?;
        any = true;
    }
    if !any {
        return None;
    }
    if unsigned {
        return Some(Num::Unsigned(v));
    }
    if v > i64::MAX as u64 {
        return None;
    }
    if !long && v <= i32::MAX as u64 {
        Some(Num::Int(v as i32))
    } else {
        Some(Num::Long(v as i64))
    }
}

/// Kotlin's `String.trimIndent()` (`margin` None) or `trimMargin(margin)`: the lines (split at
/// `\r\n`, `\n`, `\r`), a blank first or last one dropped, each cut by the smallest indent of the
/// non-blank lines, or (`trimMargin`) from after the margin prefix that follows its leading white
/// space, a line without one kept as it is; joined with `\n`. A blank prefix makes Kotlin throw:
/// no value.
fn reindent(s: &[u8], out: &mut Vec<u8>, margin: Option<&[u8]>) -> bool {
    let Ok(text) = std::str::from_utf8(s) else { return false };
    if let Some(m) = margin {
        if std::str::from_utf8(m).map_or(true, |m| m.chars().all(java::kotlin_is_whitespace)) {
            return false;
        }
    }
    let mut lines = Vec::new();
    let mut rest = text;
    loop {
        match rest.find(['\r', '\n']) {
            Some(i) => {
                lines.push(&rest[..i]);
                let skip = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
                rest = &rest[i + skip..];
            }
            None => {
                lines.push(rest);
                break;
            }
        }
    }
    let blank = |l: &str| l.chars().all(java::kotlin_is_whitespace);
    let indent = |l: &str| l.chars().position(|c| !java::kotlin_is_whitespace(c)).unwrap_or(l.chars().count());
    let min = lines.iter().filter(|l| !blank(l)).map(|l| indent(l)).min().unwrap_or(0);
    let last = lines.len() - 1;
    let mut first = true;
    for (i, l) in lines.iter().enumerate() {
        if (i == 0 || i == last) && blank(l) {
            continue;
        }
        if !first {
            out.push(b'\n');
        }
        first = false;
        let cut: &str = match margin {
            None => l.char_indices().nth(min).map_or("", |(b, _)| &l[b..]),
            Some(m) => match l.char_indices().find(|&(_, c)| !java::kotlin_is_whitespace(c)) {
                Some((b, _)) if l.as_bytes()[b..].starts_with(m) => &l[b + m.len()..],
                _ => l,
            },
        };
        out.extend_from_slice(cut.as_bytes());
    }
    true
}

/// A Kotlin escape (`\n`, `\$`, `%`, …) as the characters it stands for.
fn decode_escape(e: &[u8], out: &mut Vec<u8>) {
    let c = match e.get(1) {
        Some(b't') => '\t',
        Some(b'b') => '\u{8}',
        Some(b'n') => '\n',
        Some(b'r') => '\r',
        Some(b'u') if e.len() >= 6 => {
            let hex = std::str::from_utf8(&e[2..6]).ok().and_then(|h| u32::from_str_radix(h, 16).ok());
            // A lone surrogate is no character on its own, and means nothing to a format.
            hex.and_then(char::from_u32).unwrap_or('\u{fffd}')
        }
        Some(&b) => b as char,
        None => return,
    };
    let mut buf = [0u8; 4];
    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
}
/// `StringFormatDetector.isLocaleSpecific`: some conversion of the format (lint's `FORMAT`
/// pattern `%(\d+\$)?([-+#, 0(<]*)?(\d+)?(\.\d+)?([tT])?([a-zA-Z%])`, skipping `%%`, `%n` and a
/// `%` after a backslash) is `d`, `e`, `E`, `f`, `g`, `G`, `t` or `T`. Group 6 is the character
/// after a `t`/`T` prefix when there is one (so `%tY` is not locale specific: a quirk kept).
fn is_locale_specific(s: &[u8]) -> bool {
    let mut from = 0;
    while let Some((start, end, conv)) = find_format(s, from) {
        if conv == b'%' || conv == b'n' {
            from = end;
        } else if start >= 1 && s[start - 1] == b'\\' {
            from = start + 1;
        } else {
            if matches!(conv, b'd' | b'e' | b'E' | b'f' | b'g' | b'G' | b't' | b'T') {
                return true;
            }
            from = end;
        }
    }
    false
}

/// `FORMAT.matcher(s).find(from)`: the start, end and conversion (group 6) of the first match.
fn find_format(s: &[u8], from: usize) -> Option<(usize, usize, u8)> {
    let n = s.len();
    let conv = |b: u8| b.is_ascii_alphabetic() || b == b'%';
    for at in from..n {
        if s[at] != b'%' {
            continue;
        }
        let mut i = at + 1;
        let mut j = i;
        while j < n && s[j].is_ascii_digit() {
            j += 1;
        }
        if j > i && j < n && s[j] == b'$' {
            i = j + 1;
        }
        while i < n && matches!(s[i], b'-' | b'+' | b'#' | b',' | b' ' | b'0' | b'(' | b'<') {
            i += 1;
        }
        while i < n && s[i].is_ascii_digit() {
            i += 1;
        }
        if i + 1 < n && s[i] == b'.' && s[i + 1].is_ascii_digit() {
            i += 2;
            while i < n && s[i].is_ascii_digit() {
                i += 1;
            }
        }
        if i >= n {
            continue;
        }
        if (s[i] == b't' || s[i] == b'T') && i + 1 < n && conv(s[i + 1]) {
            return Some((at, i + 2, s[i + 1]));
        }
        if conv(s[i]) {
            return Some((at, i + 1, s[i]));
        }
    }
    None
}

/// lint's `isLoggingParameter`: the nearest enclosing call has a one-letter name (as written,
/// backticks included) and is a method of `android.util.Log`.
fn is_logging_parameter(f: &KtFile, call: u32) -> bool {
    let mut n = call;
    while let Some(p) = f.tree.parent_of(n) {
        n = p;
        match f.tree.k(n) {
            K::Call => {
                let Some(name) = callee_name(f, n) else { return false };
                if name.len() != 1 {
                    return false;
                }
                return match qualifier_of(f, n) {
                    Some(q) => {
                        f.tree.k(q) == K::DotQualified && names_class(f, f.tree.first_child(q).unwrap_or(q), "android.util.Log")
                    }
                    None => {
                        let fq = format!("android.util.Log.{}", String::from_utf8_lossy(name));
                        refers_to(f, name, &fq) && !fun_shadowed(f, n, name, false)
                    }
                };
            }
            // Other call expressions of UAST, none of them `Log`'s methods.
            K::EnumEntry | K::SuperTypeCallEntry | K::ConstructorDelegationCall | K::ObjectLiteral => return false,
            _ => {}
        }
    }
    false
}

// --- DefaultLocale: case conversion -----------------------------------------------------------

/// `toUpperCase()`, `toLowerCase()`, `capitalize()`, `decapitalize()` without a locale: kotlin's
/// extensions on a receiver known to be a `String`, or `java.lang.String`'s methods on a receiver
/// cast to it. `callee` is the name as written, `method` the one it resolves to.
fn case_conversion(f: &KtFile, call: u32, callee: &[u8], method: &[u8], out: &mut Sink) {
    let Some(q) = qualifier_of(f, call) else { return };
    let Some(recv) = f.tree.first_child(q) else { return };
    // Only the overload without a `Locale` (kotlin's: one parameter, the receiver; Java's: none).
    if value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some() {
        return;
    }
    let java = is_java_string_cast(f, recv);
    if java {
        // `checkJavaToUpperLowerCase`: only `String`'s own two methods.
        if !matches!(unq(callee), b"toUpperCase" | b"toLowerCase") {
            return;
        }
    } else if !is_kotlin_case_call(f, call, callee) || !is_string_typed(f, recv) {
        return;
    }
    let Some(name_node) = f.tree.first_child(call) else { return };
    let name = String::from_utf8_lossy(method);
    let msg = format!("Implicitly using the default locale is a common source of bugs: Use `{name}(Locale)` instead. For strings meant to be internal use `Locale.ROOT`, otherwise `Locale.getDefault()`.");
    for _ in 0..uast_visits(f, call) {
        out.report(&DEFAULT_LOCALE, call, f.span(name_node).0, msg.clone());
    }
}

/// Whether a case-conversion call's name resolves to kotlin's extension (`kotlin.text.X`, through
/// the default imports, an explicit import or an alias), not to an extension declared nearer.
fn is_kotlin_case_call(f: &KtFile, call: u32, callee: &[u8]) -> bool {
    let name = unq(callee);
    let target = match name {
        b"toUpperCase" => "kotlin.text.toUpperCase",
        b"toLowerCase" => "kotlin.text.toLowerCase",
        b"capitalize" => "kotlin.text.capitalize",
        b"decapitalize" => "kotlin.text.decapitalize",
        _ => match imported(f, name) {
            Some(b"kotlin.text.toUpperCase") => "kotlin.text.toUpperCase",
            Some(b"kotlin.text.toLowerCase") => "kotlin.text.toLowerCase",
            Some(b"kotlin.text.capitalize") => "kotlin.text.capitalize",
            Some(b"kotlin.text.decapitalize") => "kotlin.text.decapitalize",
            _ => return false,
        },
    };
    refers_to(f, name, target) && !fun_shadowed(f, call, name, true)
}

/// Whether an expression's type is `String` by its shape: a string literal, `+` on a string, a
/// cast to `String`, or one of kotlin's case conversions of a string.
fn is_string_typed(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::StringTemplate => true,
        K::Parenthesized => f.tree.last_child(n).is_some_and(|c| is_string_typed(f, c)),
        K::Binary if f.op_kind(n) == T::Plus => f.tree.first_child(n).is_some_and(|l| is_string_typed(f, l)),
        K::BinaryWithType if f.op_kind(n) == T::As => cast_type(f, n).is_some_and(|t| {
            is_dotted_type(f, t, b"kotlin.String") || (f.tree.k(t) == K::NameRef && unq(f.text(t)) == b"String" && refers_to_type(f, b"String", "kotlin.String"))
        }),
        K::DotQualified | K::SafeQualified => {
            let Some((recv, sel)) = qualified_parts(f, n) else { return false };
            f.tree.k(sel) == K::Call
                && f.tree.child(sel, K::LambdaArgument).is_none()
                && callee_name(f, sel).is_some_and(|c| is_kotlin_case_call(f, sel, c))
                && is_string_typed(f, recv)
        }
        _ => false,
    }
}

/// Whether a receiver is a cast (`as` or `as?`, in parentheses) to `java.lang.String`.
fn is_java_string_cast(f: &KtFile, recv: u32) -> bool {
    let n = deparenthesize(f, recv);
    if f.tree.k(n) != K::BinaryWithType || !matches!(f.op_kind(n), T::As | T::AsSafe) {
        return false;
    }
    cast_type(f, n).is_some_and(|t| {
        is_dotted_type(f, t, b"java.lang.String") || (f.tree.k(t) == K::NameRef && refers_to_type(f, unq(f.text(t)), "java.lang.String"))
    })
}

/// The written type of a cast, as its innermost `UserType` chain's last node: the `NameRef` of a
/// simple type, or the `UserType` of a qualified one. Nullable and generic types are `None`.
fn cast_type(f: &KtFile, cast: u32) -> Option<u32> {
    let tr = f.tree.child(cast, K::TypeReference)?;
    let ut = f.tree.first_child(tr)?;
    if f.tree.k(ut) != K::UserType || f.tree.child(ut, K::TypeArgumentList).is_some() {
        return None;
    }
    let mut kids = f.tree.children(ut);
    let first = kids.next()?;
    match kids.next() {
        None if f.tree.k(first) == K::NameRef => Some(first),
        _ => Some(ut),
    }
}

/// Whether a `UserType` (or a single `NameRef`) spells `fq`.
fn is_dotted_type(f: &KtFile, mut n: u32, fq: &[u8]) -> bool {
    let mut rest = fq;
    loop {
        match f.tree.k(n) {
            K::NameRef => return unq(f.text(n)) == rest,
            K::UserType => {
                let mut kids = f.tree.children(n);
                let (Some(a), b) = (kids.next(), kids.next()) else { return false };
                let Some(b) = b else {
                    n = a;
                    continue;
                };
                if f.tree.k(b) != K::NameRef {
                    return false;
                }
                let last = unq(f.text(b));
                if rest.len() <= last.len() + 1 || !rest.ends_with(last) || rest[rest.len() - last.len() - 1] != b'.' {
                    return false;
                }
                rest = &rest[..rest.len() - last.len() - 1];
                n = a;
            }
            _ => return false,
        }
    }
}
