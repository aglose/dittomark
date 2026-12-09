//! lint's `SdCardDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdCardDetector.kt`.
//! Issues:
//! - SdCardPath: Hardcoded reference to /sdcard (kotlin-syntactic)
//!
//! lint looks at every `ULiteralExpression` and reports one whose string value starts with an
//! SD card path (`/sdcard`, `/mnt/sdcard/`, `/system/media/sdcard`, `file://sdcard/`,
//! `file:///sdcard/`) or a private data path (`/data/data/`, `/data/user/`). Ported for Kotlin;
//! Java sources are not parsed by greenlight.
//!
//! What a literal is in Kotlin UAST (measured with lint 9.6):
//! - Each string literal is one *token* of a string template, not the whole template: `"$a/sdcard"`
//!   holds the literal `/sdcard`, reported where it starts (inside the quotes). The lexer cuts
//!   the literal text at every escape (`"\t/sdcard"`: `\t` and `/sdcard`; an escape alone is one
//!   character and never matches), at every template, at every lone `$`, and in a raw string at
//!   every line break, `"` and `\`. So `"/sd" + "card"` and `"/sd\ncard"` are not reported, and
//!   the second line of a raw string is a literal of its own.
//! - Which literals UAST visits at all, and how many times (lint reports twice what UAST visits
//!   twice), is mostly shared with `BidirectionalTextDetector`: see `visits` below and
//!   [`uast_visits`].

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SD_CARD_PATH: RuleMeta = RuleMeta {
    id: "SdCardPath",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SD_CARD_PATH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SDCARD_MESSAGE: &str = "Do not hardcode \"/sdcard/\"; use `Environment.getExternalStorageDirectory().getPath()` instead";
const DATA_MESSAGE: &str = "Do not hardcode \"`/data/`\"; use `Context.getFilesDir().getPath()` instead";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Rebuild the lexer's literal tokens, as BidirectionalTextDetector's port does, and test
        // each one as it ends.
        let mut run: Option<usize> = None;
        // Whether (and how often) UAST visits this template is the same for every literal in
        // it: decided once, at the first match.
        let mut times: Option<u32> = None;
        let mut end_run = |run: &mut Option<usize>, end: usize, out: &mut Sink| {
            let Some(start) = run.take() else { return };
            let Some(msg) = message(&f.src[start..end]) else { return };
            let times = *times.get_or_insert_with(|| match visits(f, n) {
                0 => 0,
                v => v * uast_visits(f, n),
            });
            for _ in 0..times {
                out.report(&SD_CARD_PATH, n, start as u32, msg);
            }
        };
        for c in f.tree.children(n) {
            let (cs, ce) = f.span(c);
            let (cs, ce) = (cs as usize, ce as usize);
            match f.tree.k(c) {
                K::LiteralStringEntry => {
                    for i in cs..ce {
                        if matches!(f.src[i], b'\n' | b'\r' | b'"' | b'\\' | b'$') {
                            end_run(&mut run, i, out);
                        } else if run.is_none() {
                            run = Some(i);
                        }
                    }
                }
                K::ShortTemplateEntry => {
                    end_run(&mut run, cs, out);
                    // greenlight's lexer takes every byte >= 0x80 for an identifier character; the
                    // Kotlin lexer ends `$name` at the first character that is not a letter,
                    // digit or `_`, and what follows is literal text.
                    let rest = kotlin_template_name_end(&f.src[cs..ce]);
                    if cs + rest < ce {
                        run = Some(cs + rest);
                    }
                }
                _ => end_run(&mut run, cs, out),
            }
        }
        let last_end = f.tree.last_child(n).map_or(0, |c| f.span(c).1 as usize);
        end_run(&mut run, last_end, out);
    }
}

/// The message for a literal's text, if lint reports it.
fn message(s: &[u8]) -> Option<&'static str> {
    match s.first() {
        Some(b'/' | b'f') => {}
        _ => return None,
    }
    if s.starts_with(b"/sdcard")
        || s.starts_with(b"/mnt/sdcard/")
        || s.starts_with(b"/system/media/sdcard")
        || s.starts_with(b"file://sdcard/")
        || s.starts_with(b"file:///sdcard/")
    {
        Some(SDCARD_MESSAGE)
    } else if s.starts_with(b"/data/data/") || s.starts_with(b"/data/user/") {
        Some(DATA_MESSAGE)
    } else {
        None
    }
}

/// The length of `$name` as the Kotlin lexer reads it in a template entry (`$` and a name of
/// letters, digits and `_` starting with a letter or `_`), or 1 for a lone `$`. (A copy of the
/// private helper in `bidirectional_text.rs`.)
fn kotlin_template_name_end(text: &[u8]) -> usize {
    let Ok(s) = std::str::from_utf8(text) else { return text.len() };
    let mut chars = s.char_indices().skip(1);
    match chars.next() {
        Some((_, '`')) => return text.len(),
        Some((_, c)) if c == '_' || java::is_letter(c) => {}
        _ => return 1,
    }
    for (i, c) in chars {
        if !(c == '_' || java::is_letter(c) || java::is_digit(c)) {
            return i;
        }
    }
    text.len()
}

/// How many times UAST visits the string literals under `n` because of where they sit: 0, 1 or 2
/// (multiplied by [`uast_visits`]). Extends the private helper of `bidirectional_text.rs`,
/// measured again for this check:
/// - strings in a type's annotations and in a value class's `init` blocks are not in UAST;
/// - arguments of an annotation on a member or top-level property are visited when it lands on
///   the field or an accessor, not when it lands on the property;
/// - on a constructor's `val`/`var` parameter, an annotation with no use-site target lands on
///   the parameter and also on the property if its `@Target` allows that, else on the field if
///   allowed; it is visited once per landing on the parameter or field.
///
/// Where an annotation with no use-site target lands depends on the annotation class's
/// `@Target`: decided for an annotation class declared in this file (no `@Target`: Kotlin's
/// default, which allows the parameter and the property); otherwise taken as that default.
fn visits(f: &KtFile, n: u32) -> u32 {
    let mut ann = None;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::AnnotationEntry | K::Annotation => ann = Some(a),
            K::TypeReference if ann.is_some() => return 0,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    let Some(ann) = ann else {
        let init = f.tree.ancestor(n, &[K::ClassInitializer]);
        let class = init.and_then(|i| f.tree.parent_of(i)).and_then(|b| f.tree.parent_of(b));
        return u32::from(!class.is_some_and(|c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Value)));
    };
    let Some(list) = f.tree.parent_of(ann) else { return 1 };
    if f.tree.k(list) != K::ModifierList {
        return 1;
    }
    let Some(decl) = f.tree.parent_of(list) else { return 1 };
    let target = use_site(f, ann);
    let targets = || if f.tree.k(ann) == K::AnnotationEntry { declared_targets(f, ann) } else { None };
    match f.tree.k(decl) {
        K::TypeAlias | K::TypeParameter => 0,
        K::Property if !is_local(f, decl) => match target {
            Some(t) => u32::from(matches!(t, Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate)),
            // On the property if allowed (Kotlin's default allows it), else on the field.
            None => u32::from(targets().is_some_and(|t| !t.property && t.field)),
        },
        K::ValueParameter => match target {
            Some(Soft::Property) => 0,
            Some(_) => 1,
            None => {
                let is_property = f.own_token(decl, T::Val).is_some() || f.own_token(decl, T::Var).is_some();
                let in_constructor = f.tree.parent_of(decl).and_then(|l| f.tree.parent_of(l)).is_some_and(|c| f.tree.k(c) == K::PrimaryConstructor);
                match targets() {
                    Some(t) if is_property && in_constructor => {
                        if t.param {
                            1 + u32::from(!t.property && t.field)
                        } else {
                            u32::from(!t.property && t.field)
                        }
                    }
                    _ => 1,
                }
            }
        },
        _ => 1,
    }
}

/// What an annotation class's `@Target` allows, of what decides where an annotation lands.
struct Targets {
    param: bool,
    property: bool,
    field: bool,
}

/// The `@Target` of the annotation class an entry names, if that class is declared at the top of
/// this file (with no `@Target`, Kotlin's default: parameters, properties, fields and more).
fn declared_targets(f: &KtFile, entry: u32) -> Option<Targets> {
    let name = f.annotation_name(entry);
    let class = f.tree.children(0).find(|&c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Annotation) && f.name(c) == Some(name))?;
    let Some(target) = f.annotations(class).find(|&a| f.annotation_name(a) == b"Target") else {
        return Some(Targets { param: true, property: true, field: true });
    };
    let mut t = Targets { param: false, property: false, field: false };
    for arg in f.tree.descendants(target).filter(|&d| f.tree.k(d) == K::ValueArgument) {
        let Some(e) = arg_expression(f, arg) else { continue };
        let last = match f.tree.k(e) {
            K::DotQualified => f.tree.last_child(e).unwrap_or(e),
            _ => e,
        };
        match f.text(last) {
            b"VALUE_PARAMETER" => t.param = true,
            b"PROPERTY" => t.property = true,
            b"FIELD" => t.field = true,
            _ => {}
        }
    }
    Some(t)
}

/// The use-site target of an annotation entry or `@[…]` group: `field` of `@field:Ann`.
fn use_site(f: &KtFile, ann: u32) -> Option<Soft> {
    let r = f.tok_range(ann);
    if r.end - r.start < 3 || f.tok(r.start).kind != T::At {
        return None;
    }
    let name = f.tok(r.start + 1);
    if f.tok(r.start + 2).kind != T::Colon {
        return None;
    }
    match name.soft() {
        s @ (Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate | Soft::Property | Soft::Param | Soft::File | Soft::Receiver) => Some(s),
        _ => None,
    }
}
