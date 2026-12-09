//! lint's `DateFormatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DateFormatDetector.kt`.
//! Issues:
//! - SimpleDateFormat: Implied locale in date format (kotlin-syntactic)
//! - WeekBasedYear: Week Based Year (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java).
//!
//! The calls: a constructor `SimpleDateFormat(…)` of `java.text` or `android.icu.text` (by import
//! or fully qualified), and `DateTimeFormatter.ofPattern(…)` (or `ofPattern` imported from it).
//!
//! SimpleDateFormat: the constructor lint resolved has no `java.util.Locale` parameter. With no or
//! one argument there is one candidate (no locale); with three (ICU only) none takes a `Locale`.
//! With two, the overload depends on the second argument's type, which greenlight takes from the
//! source where it is spelled out: `Locale.X`, `Locale(…)`, `Locale.getDefault(…)`,
//! `Locale.forLanguageTag(…)`, a variable or parameter declared `Locale` (no finding);
//! `DateFormatSymbols(…)`, `DateFormatSymbols.getInstance(…)`, `ULocale…` or a variable declared
//! with one of those types (a finding). Any other second argument is left out.
//!
//! WeekBasedYear: the first (String) argument is evaluated as lint's `evaluateToString` /
//! `ConstantEvaluator().allowUnknowns()` do. greenlight evaluates string literals (escapes decoded),
//! `+` concatenations and parentheses of them, and treats a reference to a parameter of an
//! enclosing function or lambda (without a default value) or a lambda's `it` as unknown, which
//! the evaluator drops from a concatenation or template (an argument that is nothing but unknowns
//! has no value). Anything else (a reference to a `val`, a call such as `.trimIndent()`) is left
//! out: lint follows such references into their initializers.
//!
//! The finding is at the week-year letters when the argument is a string template that UAST sees
//! as a single literal operand, else at the whole argument. lint measured: a template is one
//! operand when it holds only literal text and `\uXXXX` escapes; any other escape, a `$` (written
//! or as `$`), a template entry, or in a raw string a line break, a `"` or a backslash not
//! starting `\uXXXX`, splits it. Quirk kept: the letters' index in the *decoded* text is added to
//! the source offset of the literal's first character, so after a `\uXXXX` escape the range is
//! shifted left (lint's own `getRangeLocation(operand, index, …)`). lint also decodes `\uXXXX` in a
//! raw string, which Kotlin does not.

use crate::rules::lint::chrome_os_source::{call_start, report_visits, visit_count, names_one_of, resolve_local, type_is_one_of};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SIMPLE_DATE_FORMAT: RuleMeta = RuleMeta {
    id: "SimpleDateFormat",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WEEK_BASED_YEAR: RuleMeta = RuleMeta {
    id: "WeekBasedYear",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SIMPLE_DATE_FORMAT, &WEEK_BASED_YEAR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const DATE_FORMAT_MESSAGE: &str = "To get local formatting use `getDateInstance()`, `getDateTimeInstance()`, or `getTimeInstance()`, or use `new SimpleDateFormat(String template, Locale locale)` with for example `Locale.US` for ASCII dates.";

const JAVA_SDF: &str = "java.text.SimpleDateFormat";
const ICU_SDF: &str = "android.icu.text.SimpleDateFormat";
const LOCALE: &[&str] = &["java.util.Locale"];
const NOT_LOCALE: &[&str] = &["java.text.DateFormatSymbols", "android.icu.text.DateFormatSymbols", "android.icu.util.ULocale"];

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
        match callee_name(f, n) {
            Some(b"SimpleDateFormat") => {
                let Some(icu) = date_format_class(f, n) else { return };
                if f.tree.child(n, K::LambdaArgument).is_some() {
                    return;
                }
                let args: Vec<u32> = value_args(f, n).filter_map(|a| arg_expression(f, a)).collect();
                let report = match args.len() {
                    0 | 1 => Some(true),
                    2 => match arg_class(f, args[1]) {
                        Some(ArgClass::Locale) => Some(false),
                        Some(ArgClass::Other) => Some(true),
                        None => None,
                    },
                    3 if icu => Some(true),
                    _ => None,
                };
                if report == Some(true) {
                    report_visits(f, n, out, &SIMPLE_DATE_FORMAT, call_start(f, n), DATE_FORMAT_MESSAGE);
                }
                if let Some(&first) = args.first() {
                    check_week_year(f, first, out);
                }
            }
            Some(b"ofPattern") => {
                if !is_date_time_formatter_call(f, n) {
                    return;
                }
                if let Some(first) = value_args(f, n).next().and_then(|a| arg_expression(f, a)) {
                    check_week_year(f, first, out);
                }
            }
            _ => {}
        }
    }
}

/// `Some(is_icu)` when a `SimpleDateFormat(…)` call constructs one of the two classes.
fn date_format_class(f: &KtFile, call: u32) -> Option<bool> {
    match f.tree.parent_of(call) {
        Some(p) if f.tree.k(p) == K::DotQualified && f.tree.last_child(p) == Some(call) => {
            let (recv, _) = qualified_parts(f, p)?;
            match f.text(recv) {
                b"java.text" => Some(false),
                b"android.icu.text" => Some(true),
                _ => None,
            }
        }
        Some(p) if f.tree.k(p) == K::SafeQualified && f.tree.last_child(p) == Some(call) => None,
        _ => {
            if refers_to(f, b"SimpleDateFormat", JAVA_SDF) {
                Some(false)
            } else if refers_to(f, b"SimpleDateFormat", ICU_SDF) {
                Some(true)
            } else {
                None
            }
        }
    }
}

fn is_date_time_formatter_call(f: &KtFile, call: u32) -> bool {
    match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(call) => {
            let Some((recv, _)) = qualified_parts(f, p) else { return false };
            match f.tree.k(recv) {
                K::NameRef => resolve_local(f, recv, f.text(recv)).is_none() && names_one_of(f, f.text(recv), &["java.time.format.DateTimeFormatter"]),
                K::DotQualified => f.text(recv) == b"java.time.format.DateTimeFormatter",
                _ => false,
            }
        }
        _ => refers_to(f, b"ofPattern", "java.time.format.DateTimeFormatter.ofPattern") && !declares_fun_around(f, call, b"ofPattern"),
    }
}

/// Whether a function of this name is declared around `at` (local or a member of an enclosing
/// class), which Kotlin prefers to an imported one.
fn declares_fun_around(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let mut cur = at;
    while let Some(p) = f.tree.parent_of(cur) {
        if matches!(f.tree.k(p), K::Block | K::ClassBody) && f.tree.children(p).any(|c| f.tree.k(c) == K::Fun && f.name(c) == Some(name)) {
            return true;
        }
        cur = p;
    }
    false
}

enum ArgClass {
    Locale,
    Other,
}

/// The class of a constructor's second argument, where the source spells it out.
fn arg_class(f: &KtFile, e: u32) -> Option<ArgClass> {
    let is = |name: &[u8], classes: &[&str]| names_one_of(f, name, classes);
    let classify = |name: &[u8]| {
        if is(name, LOCALE) {
            Some(ArgClass::Locale)
        } else if is(name, NOT_LOCALE) {
            Some(ArgClass::Other)
        } else {
            None
        }
    };
    match f.tree.k(e) {
        // A constructor call: `Locale("en")`, `DateFormatSymbols()`, `ULocale("en")`.
        K::Call => {
            let name = callee_name(f, e)?;
            if resolve_local(f, e, name).is_some() {
                return None;
            }
            classify(name)
        }
        // `Locale.US`, `Locale.getDefault()`, `DateFormatSymbols.getInstance()`, `ULocale.US`, or
        // the same fully qualified.
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            let class = match f.tree.k(recv) {
                K::NameRef if resolve_local(f, recv, f.text(recv)).is_none() => classify(f.text(recv))?,
                K::DotQualified => classify(f.text(recv))?,
                // `java.util.Locale("en")`
                _ => return None,
            };
            match f.tree.k(sel) {
                // Every static field of these classes is an instance of the class.
                K::NameRef => {
                    let s = f.text(sel);
                    // Locale's two `char` constants are not locales.
                    if s == b"PRIVATE_USE_EXTENSION" || s == b"UNICODE_LOCALE_EXTENSION" {
                        return None;
                    }
                    Some(class)
                }
                K::Call => match callee_name(f, sel)? {
                    b"getDefault" | b"forLanguageTag" | b"getInstance" => Some(class),
                    // A nested class's constructor (`Locale.Builder()`) is no locale.
                    _ => None,
                },
                _ => None,
            }
        }
        K::NameRef => {
            let d = resolve_local(f, e, f.text(e))?;
            if !matches!(f.tree.k(d), K::ValueParameter | K::Property) {
                return None;
            }
            let t = declared_type(f, d)?;
            if type_is_one_of(f, t, LOCALE) {
                Some(ArgClass::Locale)
            } else if type_is_one_of(f, t, NOT_LOCALE) {
                Some(ArgClass::Other)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// What lint's evaluator makes of an expression.
enum Value {
    Known(Vec<char>),
    /// A value lint cannot know (dropped from concatenations).
    Unknown,
}

fn check_week_year(f: &KtFile, arg: u32, out: &mut Sink) {
    let Some(Value::Known(format)) = evaluate(f, arg) else { return };
    if !format.contains(&'Y') {
        return;
    }
    let mut escaped = false;
    let mut week_year_start: Option<usize> = None;
    let mut have_date = false;
    let mut have_era_year = false;
    for (i, &c) in format.iter().enumerate() {
        if c == '\'' {
            escaped = !escaped;
        } else if c == 'M' || c == 'L' || c == 'd' {
            have_date = true;
        } else if c == 'y' || c == 'u' {
            have_era_year = true;
        } else if c == 'Y' && !escaped && week_year_start.is_none() {
            week_year_start = Some(i);
        }
    }
    let Some(index) = week_year_start else { return };
    if !have_date || have_era_year {
        return;
    }
    let mut end = index + 1;
    while end < format.len() && format[end] == 'Y' {
        end += 1;
    }
    let off = match single_operand_start(f, arg) {
        // The index in the decoded text, counted in characters from the literal's start.
        Some(start) => {
            let rest = std::str::from_utf8(&f.src[start as usize..]).unwrap_or("");
            start + rest.chars().take(index).map(|c| c.len_utf8() as u32).sum::<u32>()
        }
        None => f.span(arg).0,
    };
    let Some(k) = visit_count(f, arg) else { return };
    let digits: String = format[index..end].iter().collect();
    for _ in 0..k {
        out.report(&WEEK_BASED_YEAR, arg, off, format!("`DateFormat` character 'Y' in {digits} is the week-era-year; did you mean 'y'?"));
    }
}

/// The value lint's evaluator gives an argument, or `None` where greenlight cannot tell.
fn evaluate(f: &KtFile, e: u32) -> Option<Value> {
    match f.tree.k(e) {
        K::StringTemplate => {
            let raw = is_raw(f, e);
            let mut s = Vec::new();
            let mut any_known = false;
            let mut any = false;
            for entry in f.tree.children(e) {
                any = true;
                match f.tree.k(entry) {
                    K::LiteralStringEntry => {
                        any_known = true;
                        decode_literal(f.text(entry), raw, &mut s)?;
                    }
                    K::EscapeStringEntry => {
                        any_known = true;
                        s.push(decode_escape(f.text(entry))?);
                    }
                    K::ShortTemplateEntry | K::LongTemplateEntry => {
                        if f.tree.k(entry) == K::ShortTemplateEntry {
                            if !is_unknown_name(f, entry, short_template_name(f, entry)?) {
                                return None;
                            }
                        } else if let Value::Known(v) = evaluate(f, f.tree.first_child(entry)?)? {
                            any_known = true;
                            s.extend(v);
                        }
                    }
                    _ => return None,
                }
            }
            if !any || any_known {
                Some(Value::Known(s.into_iter().collect::<String>().chars().collect()))
            } else {
                Some(Value::Unknown)
            }
        }
        K::Binary => {
            if f.op_kind(e) != T::Plus {
                return None;
            }
            let l = f.tree.first_child(e)?;
            let r = f.tree.last_child(e)?;
            // `+` concatenates only when the left side is a String (a number or char adds).
            if matches!(f.tree.k(deparenthesize(f, l)), K::IntConst | K::CharConst) {
                return None;
            }
            match (evaluate(f, l)?, evaluate(f, r)?) {
                (Value::Known(mut a), Value::Known(b)) => {
                    a.extend(b);
                    Some(Value::Known(a))
                }
                (Value::Known(a), Value::Unknown) | (Value::Unknown, Value::Known(a)) => Some(Value::Known(a)),
                (Value::Unknown, Value::Unknown) => Some(Value::Unknown),
            }
        }
        K::Parenthesized => evaluate(f, f.tree.first_child(e)?),
        // `'$'`, `'\n'`
        K::CharConst => {
            let t = f.text(e);
            let inner = t.strip_prefix(b"'")?.strip_suffix(b"'")?;
            let c = if inner.starts_with(b"\\") { decode_escape(inner)? } else { std::str::from_utf8(inner).ok()?.chars().next()? };
            Some(Value::Known(vec![c]))
        }
        // A plain decimal `Int` (no `_`, suffix, or other base).
        K::IntConst => {
            let t = f.text(e);
            if t.is_empty() || !t.iter().all(u8::is_ascii_digit) || (t.len() > 1 && t[0] == b'0') || t.len() > 9 {
                return None;
            }
            Some(Value::Known(t.iter().map(|&b| b as char).collect()))
        }
        K::NameRef => is_unknown_name(f, e, f.text(e)).then_some(Value::Unknown),
        _ => None,
    }
}

/// `$name`: the name after the `$`.
fn short_template_name<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a [u8]> {
    let t = f.text(entry);
    let name = t.strip_prefix(b"$")?;
    if name.first() == Some(&b'`') || name == b"this" {
        return None;
    }
    Some(name)
}

/// Whether a name at `at` is a parameter of an enclosing function or lambda with no default
/// value (or a lambda's `it`): something lint's evaluator cannot know.
fn is_unknown_name(f: &KtFile, at: u32, name: &[u8]) -> bool {
    match resolve_local(f, at, name) {
        Some(d) => match f.tree.k(d) {
            K::FunctionLiteral => true,
            K::ValueParameter => {
                let list = f.tree.parent_of(d);
                let owner = list.and_then(|l| f.tree.parent_of(l)).map(|o| f.tree.k(o));
                matches!(owner, Some(K::Fun) | Some(K::FunctionLiteral)) && f.own_token(d, T::Eq).is_none()
            }
            _ => false,
        },
        None => false,
    }
}

fn is_raw(f: &KtFile, template: u32) -> bool {
    f.text(template).starts_with(b"\"\"\"")
}

/// Appends a literal entry's text; in a raw string lint decodes `\uXXXX` too, and any other
/// backslash is left out (greenlight does not know what lint makes of it).
fn decode_literal(text: &[u8], raw: bool, out: &mut Vec<char>) -> Option<()> {
    let s = std::str::from_utf8(text).ok()?;
    if !raw {
        out.extend(s.chars());
        return Some(());
    }
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if c == '\\' {
            let esc = s.get(i..i + 6)?;
            out.push(decode_escape(esc.as_bytes())?);
            for _ in 0..5 {
                it.next();
            }
        } else {
            out.push(c);
        }
    }
    Some(())
}

fn decode_escape(t: &[u8]) -> Option<char> {
    match t {
        b"\\t" => Some('\t'),
        b"\\b" => Some('\u{8}'),
        b"\\n" => Some('\n'),
        b"\\r" => Some('\r'),
        b"\\'" => Some('\''),
        b"\\\"" => Some('"'),
        b"\\\\" => Some('\\'),
        b"\\$" => Some('$'),
        _ if t.len() == 6 && t.starts_with(b"\\u") => {
            let v = u32::from_str_radix(std::str::from_utf8(&t[2..]).ok()?, 16).ok()?;
            char::from_u32(v)
        }
        _ => None,
    }
}

/// Where the literal starts when UAST sees the argument as a string template of one literal
/// operand (see the module comment); `None` when the finding goes at the whole argument.
fn single_operand_start(f: &KtFile, arg: u32) -> Option<u32> {
    if f.tree.k(arg) != K::StringTemplate {
        return None;
    }
    let raw = is_raw(f, arg);
    let mut start = None;
    for entry in f.tree.children(arg) {
        start.get_or_insert(f.span(entry).0);
        let t = f.text(entry);
        match f.tree.k(entry) {
            K::LiteralStringEntry => {
                if t.contains(&b'$') {
                    return None;
                }
                if raw {
                    if t.contains(&b'\n') || t.contains(&b'"') {
                        return None;
                    }
                    for (i, &b) in t.iter().enumerate() {
                        if b == b'\\' && t.get(i + 1) != Some(&b'u') {
                            return None;
                        }
                    }
                }
            }
            K::EscapeStringEntry => {
                if !t.starts_with(b"\\u") || decode_escape(t) == Some('$') {
                    return None;
                }
            }
            _ => return None,
        }
    }
    start
}
