//! lint's `LocaleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LocaleDetector.kt`.
//! Issues:
//! - ConstantLocale: Constant Locale (kotlin-syntactic)
//! - DefaultLocale: Implied default locale in case conversion (kotlin-syntactic)
//!
//! lint resolves each call to `toLowerCase`, `toUpperCase`, `format`, `getDefault`, `capitalize`
//! and `decapitalize` and looks at the class that declares it. lintel decides that from the call's
//! shape and the file's imports, for Kotlin sources (Java is not parsed):
//!
//! - `Locale.getDefault()` (`Locale` being `java.util.Locale` by import, a `*` import or the
//!   fully qualified name; or `getDefault()` imported from it), in the initializer of a static
//!   final field: a top-level `val`, a `val` of an `object` or companion object, an enum
//!   constant's arguments. lint looks for the nearest enclosing `UField` and stops at a method or
//!   a lambda; a `val`'s delegate expression belongs to its `$delegate` field, which is static
//!   final in the same places.
//! - `String.format(…)` on `String` (kotlin's `String.Companion.format`, or `java.lang.String`):
//!   the format is the first value argument; lint evaluates it with `ConstantEvaluator`. lintel
//!   evaluates string literals, their escapes, `${…}` around a constant string, and `+` of two
//!   constant strings. `"…".format(…)` never reports: kotlin's `String.format(vararg)` has no
//!   `String` parameter at index 1, which is where lint looks for the format.
//! - `toUpperCase()`, `toLowerCase()`, `capitalize()`, `decapitalize()` without a locale, on a
//!   receiver that is a string literal (so of type `String`).
//!
//! Not decided here (no findings, where lint may have some): a case conversion on a receiver whose
//! type is not spelled out (`s.toUpperCase()` is `String`'s or `Char`'s by the type of `s`), and a
//! format string that is a reference to a constant, or a constant expression other than the above
//! (`trimIndent()`, `"a" + 1`).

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

/// Issues of this detector that lintel does not report, with the reason for each.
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
        match name {
            b"getDefault" => constant_locale(f, n, out),
            b"format" => format(f, n, out),
            b"toUpperCase" | b"toLowerCase" | b"capitalize" | b"decapitalize" => case_conversion(f, n, name, out),
            _ => {}
        }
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

/// Whether an expression is the dotted name `java.util.Locale` (each part a plain name).
fn is_dotted(f: &KtFile, mut n: u32, fq: &[u8]) -> bool {
    let mut rest = fq;
    loop {
        match f.tree.k(n) {
            K::NameRef => return f.text(n) == rest,
            K::DotQualified => {
                let Some((recv, sel)) = qualified_parts(f, n) else { return false };
                if f.tree.k(sel) != K::NameRef {
                    return false;
                }
                let last = f.text(sel);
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

/// `refers_to`, except that a class imported under an alias is not also visible under its own
/// name through a `*` import or its package (the Kotlin compiler hides it: `import java.util.*`
/// with `import java.util.Locale as L` leaves `Locale` unresolved, and lint reports nothing).
fn names(f: &KtFile, simple: &[u8], fq: &str) -> bool {
    if !refers_to(f, simple, fq) {
        return false;
    }
    if imported(f, simple).is_some() {
        return true;
    }
    !imports(f).any(|i| !i.star && i.alias.is_some() && i.path == fq.as_bytes())
}

/// Whether a receiver names the class `fq` (by simple name and imports, or spelled out).
fn names_class(f: &KtFile, recv: u32, fq: &str) -> bool {
    match f.tree.k(recv) {
        K::NameRef => names(f, f.text(recv), fq),
        K::DotQualified => is_dotted(f, recv, fq.as_bytes()),
        _ => false,
    }
}

// --- ConstantLocale ---------------------------------------------------------------------------

fn constant_locale(f: &KtFile, call: u32, out: &mut Sink) {
    // `Locale.getDefault()`; lint reports the call with its receiver.
    let at = match qualifier_of(f, call) {
        Some(q) => {
            if f.tree.k(q) != K::DotQualified || !names_class(f, f.tree.first_child(q).unwrap_or(q), "java.util.Locale") {
                return;
            }
            q
        }
        None => {
            if !names(f, b"getDefault", "java.util.Locale.getDefault") {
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

fn format(f: &KtFile, call: u32, out: &mut Sink) {
    let Some(q) = qualifier_of(f, call) else { return };
    if f.tree.k(q) != K::DotQualified {
        return;
    }
    let Some(recv) = f.tree.first_child(q) else { return };
    if !is_string_class(f, recv) {
        return;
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
    // `getCallLocation(call, includeReceiver = true, includeArguments = true)`.
    out.report(&DEFAULT_LOCALE, call, f.span(q).0, FORMAT_MESSAGE);
}

/// `String`, `kotlin.String`, `java.lang.String`, `String.Companion`, `kotlin.String.Companion`:
/// receivers whose `format` is `String.Companion.format` (kotlin's `StringsKt__StringsJVMKt`) or
/// `java.lang.String.format`, the two lint checks.
fn is_string_class(f: &KtFile, recv: u32) -> bool {
    match f.tree.k(recv) {
        K::NameRef => {
            f.text(recv) == b"String" && matches!(imported(f, b"String"), None | Some(b"kotlin.String") | Some(b"java.lang.String"))
        }
        K::DotQualified => {
            is_dotted(f, recv, b"kotlin.String")
                || is_dotted(f, recv, b"java.lang.String")
                || is_dotted(f, recv, b"kotlin.String.Companion")
                || match qualified_parts(f, recv) {
                    Some((r, s)) => f.text(s) == b"Companion" && f.tree.k(r) == K::NameRef && is_string_class(f, r),
                    None => false,
                }
        }
        _ => false,
    }
}

/// What lint's `ConstantEvaluator` makes of a format argument, where lintel can tell: a string
/// literal (escapes decoded), `${…}` around a constant string, `+` of two constant strings.
fn const_string(f: &KtFile, n: u32, out: &mut Vec<u8>) -> bool {
    match f.tree.k(n) {
        K::Parenthesized => match f.tree.last_child(n) {
            Some(c) => const_string(f, c, out),
            None => false,
        },
        K::StringTemplate => {
            for c in f.tree.children(n) {
                match f.tree.k(c) {
                    K::LiteralStringEntry => out.extend_from_slice(f.text(c)),
                    K::EscapeStringEntry => decode_escape(f.text(c), out),
                    K::LongTemplateEntry => {
                        let Some(e) = f.tree.first_child(c) else { return false };
                        if f.tree.k(e) != K::StringTemplate || !const_string(f, e, out) {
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
            is_string_valued(f, l) && is_string_valued(f, r) && const_string(f, l, out) && const_string(f, r, out)
        }
        _ => false,
    }
}

/// Whether a constant expression `const_string` accepts is a string (not a number added to one).
fn is_string_valued(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::StringTemplate | K::Binary => true,
        K::Parenthesized => f.tree.last_child(n).is_some_and(|c| is_string_valued(f, c)),
        _ => false,
    }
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

/// lint's `isLoggingParameter`: the nearest enclosing call has a one-letter name and is a method
/// of `android.util.Log`.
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
                        names(f, name, &fq)
                    }
                };
            }
            // Other call elements of UAST that are not `Log`'s methods.
            K::EnumEntry | K::SuperTypeCallEntry | K::ConstructorDelegationCall => return false,
            _ => {}
        }
    }
    false
}

// --- DefaultLocale: case conversion -----------------------------------------------------------

fn case_conversion(f: &KtFile, call: u32, name: &[u8], out: &mut Sink) {
    let Some(q) = qualifier_of(f, call) else { return };
    let Some(recv) = f.tree.first_child(q) else { return };
    // A string literal receiver: the call is `kotlin.text`'s extension on `String`.
    if f.tree.k(deparenthesize(f, recv)) != K::StringTemplate {
        return;
    }
    // Only the overload without a `Locale` (one parameter: the receiver).
    if value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some() {
        return;
    }
    let Some(callee) = f.tree.first_child(call) else { return };
    let name = String::from_utf8_lossy(name);
    out.report(
        &DEFAULT_LOCALE,
        call,
        f.span(callee).0,
        format!("Implicitly using the default locale is a common source of bugs: Use `{name}(Locale)` instead. For strings meant to be internal use `Locale.ROOT`, otherwise `Locale.getDefault()`."),
    );
}
