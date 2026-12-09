//! lint's `PluralsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PluralsDetector.kt`.
//! Issues:
//! - UnusedQuantity: Unused quantity translations
//! - ImpliedQuantity: Implied Quantities
//! - MissingQuantity: Missing quantity translation
//!
//! The quantities a language uses come from lint's CLDR tables (`PluralsDatabase`), the phrases
//! in the messages from its `plural-examples.txt`, and the language of a file from its folder's
//! name as sdk-common's `FolderConfiguration` reads it (see `locale_folder.rs`), else from the
//! root element's `tools:locale`.
//!
//! The CLDR table is that of the project's `targetSdkVersion` (CLDR 36 up to API 30, 38 for 31
//! and 32, 41 for 33, 42 from 34 and when it is not known). The tables differ only for ca, es,
//! fr, he, it, iw, mt and pt, so only those languages wait for `finish`, where the target is
//! known (see `target_sdk`); every other plural is decided as it goes by.
//!
//! Where this can differ from lint: in a Gradle build greenlight knows a module's target only when
//! its build script states it with a literal (or `--target-sdk` / the configuration says it);
//! otherwise it takes CLDR 42, which is what lint gave Element X's libraries (no `targetSdk`)
//! and what every module targeting API 34 or later gets.

use super::locale_folder::{folder_config, language_name, locale_qualifier, qualifier_config};
use crate::rules::prelude::*;
use std::borrow::Cow;

pub const IMPLEMENTED: bool = true;

pub static UNUSED_QUANTITY: RuleMeta = RuleMeta {
    id: "UnusedQuantity",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static IMPLIED_QUANTITY: RuleMeta = RuleMeta {
    id: "ImpliedQuantity",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_QUANTITY: RuleMeta = RuleMeta {
    id: "MissingQuantity",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNUSED_QUANTITY, &IMPLIED_QUANTITY, &MISSING_QUANTITY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `Project.getTargetSdk()` when the project does not say.
const TARGET_SDK_UNKNOWN: i32 = -1;

/// A `<plurals>` of a language whose quantities depend on the CLDR table: `a` the language, `n`
/// the quantities it defines (`FLAG_*`).
const DEFERRED: u16 = 1;

#[derive(Default)]
pub struct Check;

// `PluralsDatabase.FLAG_*`: the quantities a language uses, and those that more than one number
// takes.
const FLAG_ZERO: u8 = 1 << 0;
const FLAG_ONE: u8 = 1 << 1;
const FLAG_TWO: u8 = 1 << 2;
const FLAG_FEW: u8 = 1 << 3;
const FLAG_MANY: u8 = 1 << 4;
const FLAG_MULTIPLE_ZERO: u8 = 1 << 5;
const FLAG_MULTIPLE_ONE: u8 = 1 << 6;
const FLAG_MULTIPLE_TWO: u8 = 1 << 7;
const QUANTITY_FLAGS: u8 = FLAG_ZERO | FLAG_ONE | FLAG_TWO | FLAG_FEW | FLAG_MANY;

/// The quantities in the order of lint's `Quantity` enum, which is the order its messages list
/// them in (`other` is not in the tables). The index is the one into an `EXAMPLES` entry.
const QUANTITIES_IN_ORDER: [(&str, u8); 5] = [("few", FLAG_FEW), ("many", FLAG_MANY), ("one", FLAG_ONE), ("two", FLAG_TWO), ("zero", FLAG_ZERO)];

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["plurals"]
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(DEFERRED) {
            let Ok(language) = std::str::from_utf8(p.s(fact.a)) else { continue };
            let Some(flags) = plural_flags(target_sdk(p, fact.file), language) else { continue };
            report_quantities(language, flags & QUANTITY_FLAGS, fact.n as u8, |issue, severity, msg| out.report_with(issue, fact, severity, msg));
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if !f.elem(e).has_child_elems {
            out.report_elem(&MISSING_QUANTITY, f, e, "There should be at least one quantity string in this `<plural>` definition");
            return;
        }
        let Some(language) = language_of_file(f) else { return };
        let language: &str = &language;
        // A language lint has no plural rules for is not checked. Which quantities are relevant
        // can depend on the target SDK, but not whether more than one number takes the `zero`,
        // `one` or `two` form, nor the numbers that do (the same in every table lint has).
        let Some(flags) = plural_flags(TARGET_SDK_UNKNOWN, language) else { return };
        let mut defined = 0u8;
        for item in f.children(e) {
            // `tagName`: the name as written, prefix included.
            if f.name(item) != b"item" {
                continue;
            }
            // `getAttribute`: by the name as written, decoded.
            let quantity = match f.value_of(item, b"quantity").as_deref() {
                Some(b"zero") => FLAG_ZERO,
                Some(b"one") => FLAG_ONE,
                Some(b"two") => FLAG_TWO,
                Some(b"few") => FLAG_FEW,
                Some(b"many") => FLAG_MANY,
                // `other` is not stored in the database.
                _ => continue,
            };
            defined |= quantity;
            // `hasMultipleValuesForQuantity`.
            let multiple = match quantity {
                FLAG_ZERO => FLAG_MULTIPLE_ZERO,
                FLAG_ONE => FLAG_MULTIPLE_ONE,
                FLAG_TWO => FLAG_MULTIPLE_TWO,
                _ => 0,
            };
            if flags & multiple != 0 && !have_formatting_parameter(f, item) {
                let (name, example) = match quantity {
                    FLAG_ZERO => ("zero", integer_examples(language).map(|x| x.1)),
                    FLAG_ONE => ("one", integer_examples(language).map(|x| x.2)),
                    _ => ("two", integer_examples(language).map(|x| x.3)),
                };
                let append = match example {
                    Some(example) if !example.is_empty() => format!(" ({example})"),
                    _ => String::new(),
                };
                out.report_elem(
                    &IMPLIED_QUANTITY,
                    f,
                    item,
                    format!(
                        "The quantity `'{name}'` matches more than one specific number in this locale{append}, but the message did not include a formatting argument (such as `%d`). This is usually an internationalization error. See full issue explanation for more."
                    ),
                );
            }
        }
        if TABLE_DEPENDENT.contains(&language) {
            out.fact(DEFERRED, e, f.doc.elems[e as usize].start, language.as_bytes(), b"", b"", defined as u64);
            return;
        }
        report_quantities(language, flags & QUANTITY_FLAGS, defined, |issue, severity, msg| {
            out.report_with(issue, e, f.doc.elems[e as usize].start, severity, msg)
        });
    }
}

/// The languages whose quantities differ between the CLDR tables lint has.
const TABLE_DEPENDENT: [&str; 8] = ["ca", "es", "fr", "he", "it", "iw", "mt", "pt"];

/// lint's `project.targetSdk` for a file, as far as greenlight can know it. In lint's command-line
/// layout (no Gradle build): the stated one (the configuration, `--target-sdk`, the root
/// manifest's `targetSdkVersion`), else the `minSdkVersion`, which lint takes as the target when
/// there is no other. In a Gradle build: the module's `targetSdk` as its build script states it,
/// else the stated one, else not known (the latest table). A module's `minSdk` is not its target
/// there: Element X's libraries say `minSdk = 24` and no `targetSdk`, and lint gave them CLDR 42.
fn target_sdk(p: &Project, file: u32) -> i32 {
    let level = if p.modules.is_empty() {
        p.target_sdk.or(if p.min_sdk_known { Some(p.min_sdk) } else { None })
    } else {
        p.module_info(file).and_then(|m| m.target_sdk).or(p.target_sdk)
    };
    level.map_or(TARGET_SDK_UNKNOWN, |t| t as i32)
}

/// The MissingQuantity and UnusedQuantity findings of a `<plurals>` that defines the quantities
/// `defined`, for a language that uses `relevant`.
fn report_quantities(language: &str, relevant: u8, defined: u8, mut report: impl FnMut(&'static RuleMeta, Option<Severity>, String)) {
    if relevant == defined {
        return;
    }
    let missing = relevant & !defined;
    if missing != 0 {
        let examples = EXAMPLES.binary_search_by(|x| x.0.cmp(language)).ok().map(|i| &EXAMPLES[i].1);
        let mut list = String::new();
        for (i, (name, flag)) in QUANTITIES_IN_ORDER.iter().enumerate() {
            if missing & flag == 0 {
                continue;
            }
            if !list.is_empty() {
                list.push_str(", ");
            }
            list.push('`');
            list.push_str(name);
            list.push('`');
            if let Some(example) = examples.map(|x| x[i]).filter(|x| !x.is_empty()) {
                list.push_str(" (e.g. \"");
                list.push_str(example);
                list.push_str("\")");
            }
        }
        let noun = if missing.count_ones() == 1 { "quantity" } else { "quantities" };
        // lint makes it a warning when the language used none of the missing quantities in
        // its oldest table, CLDR 36 (which has every language the others have).
        let oldest = plural_flags(0, language).unwrap_or(0);
        let severity = if missing & oldest == 0 { Some(Severity::Warning) } else { None };
        report(
            &MISSING_QUANTITY,
            severity,
            format!("For locale {} the following {noun} should also be defined: {list}", language_description(language)),
        );
    }
    let extra = defined & !relevant;
    if extra != 0 {
        // `Quantity.formatSet` sorts the names, which is the enum's order.
        let mut list = String::new();
        for (name, flag) in QUANTITIES_IN_ORDER {
            if extra & flag == 0 {
                continue;
            }
            if !list.is_empty() {
                list.push_str(", ");
            }
            list.push('`');
            list.push_str(name);
            list.push('`');
        }
        report(&UNUSED_QUANTITY, None, format!("For language {} the following quantities are not relevant: {list}", language_description(language)));
    }
}

/// `getLocale(context)`'s language: that of the folder's locale qualifier, else that of the root
/// element's `tools:locale`.
fn language_of_file<'a>(f: &XmlFile<'a>) -> Option<Cow<'a, str>> {
    let folder = f.folder();
    // A folder name that is not a valid configuration says nothing, like one with no locale.
    if folder.contains('-') {
        if let Some(locale) = folder_config(folder).and_then(|c| c.locale) {
            return Some(locale.language);
        }
    }
    // `getAttributeNS(TOOLS_URI, "locale")`: by the namespace, whatever its prefix; decoded.
    let value = f.value(f.tools_attr(f.root()?, b"locale")?);
    let locale = std::str::from_utf8(&value).ok()?;
    if locale.is_empty() {
        return None;
    }
    let language = if !locale.contains('-') { locale_qualifier(locale, false).map(|l| l.language) } else { qualifier_config(locale)?.locale.map(|l| l.language) };
    Some(Cow::Owned(language?.into_owned()))
}

/// `PluralsDatabase[targetSdk]` and its flags for a language: `None` for a language it does not
/// have.
fn plural_flags(target_sdk: i32, language: &str) -> Option<u8> {
    let latest = CLDR42[CLDR42.binary_search_by(|x| x.0.cmp(language)).ok()?].1;
    // API 30 has CLDR 36, 31 and 32 have 38, 33 has 41; anything older is given the oldest
    // table, anything newer or unknown the latest.
    let older: &[(&str, u8)] = match target_sdk {
        30 => CLDR36,
        31 | 32 => CLDR38,
        33 => CLDR41,
        TARGET_SDK_UNKNOWN => &[],
        v if v < 30 => CLDR36,
        _ => &[],
    };
    Some(older.iter().find(|x| x.0 == language).map_or(latest, |x| x.1))
}

fn integer_examples(language: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    INTEGER_EXAMPLES.binary_search_by(|x| x.0.cmp(language)).ok().map(|i| &INTEGER_EXAMPLES[i])
}

/// `TranslationDetector.getLanguageDescription` of a language code: `"cs" (Czech)`.
fn language_description(language: &str) -> String {
    match language_name(language) {
        Some(name) => format!("\"{language}\" ({name})"),
        None => format!("\"{language}\""),
    }
}

/// `haveFormattingParameter`: whether any text or CDATA node of the item, or of an element
/// inside it, has a formatting argument (`%d`, `%1$s`) or a `TextUtils.expandTemplate` one (`^1`).
/// Each node is asked alone, so an argument split by a comment or a tag is not one (a processing
/// instruction does not split a text node in lint's DOM).
fn have_formatting_parameter(f: &XmlFile, e: u32) -> bool {
    for n in f.text_nodes(e) {
        let text = f.node_value(&n);
        if contains_expand_template(&text) || (text.contains(&b'%') && has_format_argument(&text)) {
            return true;
        }
    }
    f.children(e).any(|c| have_formatting_parameter(f, c))
}

/// `containsExpandTemplate`: a `^` with a digit after it, by `Char.isDigit` (any Unicode decimal
/// digit of the BMP; a supplementary character's first UTF-16 unit is not a digit).
fn contains_expand_template(text: &[u8]) -> bool {
    let mut i = 0;
    while let Some(p) = text[i..].iter().position(|&b| b == b'^') {
        let next = i + p + 1;
        if next < text.len() {
            let c = &text[next..];
            if c[0].is_ascii_digit() {
                return true;
            }
            if c[0] >= 0x80 {
                let len = match c[0] {
                    0xc0..=0xdf => 2,
                    0xe0..=0xef => 3,
                    _ => 0,
                };
                if let Some(ch) = c.get(..len).and_then(|b| std::str::from_utf8(b).ok()).and_then(|s| s.chars().next()) {
                    if java::is_digit(ch) {
                        return true;
                    }
                }
            }
        }
        i = next;
    }
    false
}

/// `StringFormatDetector.getFormatArgumentCount(text, null) >= 1`: whether the text has a
/// `java.util.Formatter` argument, by lint's pattern
/// `%(\d+\$)?([-+#, 0(<]*)?(\d+)?(\.\d+)?([tT])?([a-zA-Z%])`.
fn has_format_argument(s: &[u8]) -> bool {
    let digits = |mut i: usize| {
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let conversion = |i: usize| i < s.len() && (s[i].is_ascii_alphabetic() || s[i] == b'%');
    let mut index = 0;
    while index < s.len() {
        if s[index] != b'%' {
            index += 1;
            continue;
        }
        let start = index;
        let mut i = start + 1;
        // The argument's index: `1$`.
        let mut number: Option<&[u8]> = None;
        let after = digits(i);
        if after > i && after < s.len() && s[after] == b'$' {
            number = Some(&s[i..after]);
            i = after + 1;
        }
        // Flags, width, precision.
        while i < s.len() && b"-+#, 0(<".contains(&s[i]) {
            i += 1;
        }
        i = digits(i);
        if i + 1 < s.len() && s[i] == b'.' && s[i + 1].is_ascii_digit() {
            i = digits(i + 1);
        }
        // The conversion, after the `t` of a date or time one if there is something after it.
        let at = if i < s.len() && (s[i] == b't' || s[i] == b'T') && conversion(i + 1) { i + 1 } else { i };
        if !conversion(at) {
            index = start + 1;
            continue;
        }
        if s[at] == b'%' || s[at] == b'n' {
            // A literal `%`, a line break.
            index = at + 1;
        } else if start > 0 && s[start - 1] == b'\\' {
            // Escaped.
            index = start + 1;
        } else {
            // Arguments with no index are numbered from 1; `%0$s` is argument 0, which does not
            // make the count 1.
            if number.is_none_or(|n| n.iter().any(|&d| d != b'0')) {
                return true;
            }
            index = at + 1;
        }
    }
    false
}

/// CLDR 42 (`CLDR42Database`): the languages lint has plural rules for, by code, each with the quantities it uses and whether more than
/// one number takes its `zero`, `one` or `two` form (the `FLAG_*` bits).
#[rustfmt::skip]
static CLDR42: &[(&str, u8)] = &[
    ("af", 0x02), ("ak", 0x42), ("am", 0x42), ("an", 0x02), ("ar", 0x1f), ("as", 0x42), ("az", 0x02), ("be", 0x5a), ("bg", 0x02), ("bm", 0x00),
    ("bn", 0x42), ("bo", 0x00), ("br", 0xde), ("bs", 0x4a), ("ca", 0x12), ("ce", 0x02), ("cs", 0x1a), ("cy", 0x1f), ("da", 0x02), ("de", 0x02),
    ("dv", 0x02), ("dz", 0x00), ("ee", 0x02), ("el", 0x02), ("en", 0x02), ("eo", 0x02), ("es", 0x12), ("et", 0x02), ("eu", 0x02), ("fa", 0x42),
    ("ff", 0x42), ("fi", 0x02), ("fo", 0x02), ("fr", 0x52), ("fy", 0x02), ("ga", 0x1e), ("gd", 0xce), ("gl", 0x02), ("gu", 0x42), ("gv", 0xde),
    ("ha", 0x02), ("he", 0x06), ("hi", 0x42), ("hr", 0x4a), ("hu", 0x02), ("hy", 0x42), ("ia", 0x02), ("id", 0x00), ("ig", 0x00), ("ii", 0x00),
    ("in", 0x00), ("io", 0x02), ("is", 0x42), ("it", 0x12), ("iu", 0x06), ("iw", 0x06), ("ja", 0x00), ("ji", 0x02), ("jv", 0x00), ("ka", 0x02),
    ("kk", 0x02), ("kl", 0x02), ("km", 0x00), ("kn", 0x42), ("ko", 0x00), ("ks", 0x02), ("ku", 0x02), ("kw", 0x9f), ("ky", 0x02), ("lb", 0x02),
    ("lg", 0x02), ("ln", 0x42), ("lo", 0x00), ("lt", 0x5a), ("lv", 0x63), ("mg", 0x42), ("mk", 0x42), ("ml", 0x02), ("mn", 0x02), ("mr", 0x02),
    ("ms", 0x00), ("mt", 0x1e), ("my", 0x00), ("nb", 0x02), ("nd", 0x02), ("ne", 0x02), ("nl", 0x02), ("nn", 0x02), ("no", 0x02), ("nr", 0x02),
    ("ny", 0x02), ("om", 0x02), ("or", 0x02), ("os", 0x02), ("pa", 0x42), ("pl", 0x1a), ("ps", 0x02), ("pt", 0x52), ("rm", 0x02), ("ro", 0x0a),
    ("ru", 0x5a), ("sc", 0x02), ("sd", 0x02), ("se", 0x06), ("sg", 0x00), ("si", 0x42), ("sk", 0x1a), ("sl", 0xce), ("sn", 0x02), ("so", 0x02),
    ("sq", 0x02), ("sr", 0x4a), ("ss", 0x02), ("st", 0x02), ("su", 0x00), ("sv", 0x02), ("sw", 0x02), ("ta", 0x02), ("te", 0x02), ("th", 0x00),
    ("ti", 0x42), ("tk", 0x02), ("tl", 0x42), ("tn", 0x02), ("to", 0x00), ("tr", 0x02), ("ts", 0x02), ("ug", 0x02), ("uk", 0x5a), ("ur", 0x02),
    ("uz", 0x02), ("ve", 0x02), ("vi", 0x00), ("vo", 0x02), ("wa", 0x42), ("wo", 0x00), ("xh", 0x02), ("yi", 0x02), ("yo", 0x00), ("zh", 0x00),
    ("zu", 0x42),
];

/// Where CLDR 36 differs from CLDR 42.
static CLDR36: &[(&str, u8)] = &[("ca", 0x02), ("es", 0x02), ("fr", 0x42), ("he", 0x16), ("it", 0x02), ("iw", 0x16), ("mt", 0x1a), ("pt", 0x42)];

/// Where CLDR 38 differs from CLDR 42.
static CLDR38: &[(&str, u8)] = &[("ca", 0x02), ("es", 0x02), ("he", 0x16), ("it", 0x02), ("iw", 0x16), ("mt", 0x1a), ("pt", 0x42)];

/// Where CLDR 41 differs from CLDR 42.
static CLDR41: &[(&str, u8)] = &[("ca", 0x02), ("he", 0x16), ("iw", 0x16), ("mt", 0x1a)];

/// The numbers that take a language's `zero`, `one` and `two` forms, where more than one does (`findIntegerExamples`): (language, zero, one,
/// two), "" for none. The same in every CLDR version lint carries.
#[rustfmt::skip]
static INTEGER_EXAMPLES: &[(&str, &str, &str, &str)] = &[
    ("ak", "", "0, 1", ""),
    ("am", "", "0, 1", ""),
    ("as", "", "0, 1", ""),
    ("be", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("bn", "", "0, 1", ""),
    ("br", "", "1, 21, 31, 41, 51, 61, 81, 101, 1001, …", "2, 22, 32, 42, 52, 62, 82, 102, 1002, …"),
    ("bs", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("fa", "", "0, 1", ""),
    ("ff", "", "0, 1", ""),
    ("fr", "", "0, 1", ""),
    ("gd", "", "1, 11", "2, 12"),
    ("gu", "", "0, 1", ""),
    ("gv", "", "1, 11, 21, 31, 41, 51, 61, 71, 101, 1001, …", "2, 12, 22, 32, 42, 52, 62, 72, 102, 1002, …"),
    ("hi", "", "0, 1", ""),
    ("hr", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("hy", "", "0, 1", ""),
    ("is", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("kn", "", "0, 1", ""),
    ("kw", "", "", "2, 22, 42, 62, 82, 102, 122, 142, 1000, 10000, 100000, …"),
    ("ln", "", "0, 1", ""),
    ("lt", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("lv", "0, 10~20, 30, 40, 50, 60, 100, 1000, 10000, 100000, 1000000, …", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("mg", "", "0, 1", ""),
    ("mk", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("pa", "", "0, 1", ""),
    ("pt", "", "0, 1", ""),
    ("ru", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("si", "", "0, 1", ""),
    ("sl", "", "1, 101, 201, 301, 401, 501, 601, 701, 1001, …", "2, 102, 202, 302, 402, 502, 602, 702, 1002, …"),
    ("sr", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("ti", "", "0, 1", ""),
    ("tl", "", "0~3, 5, 7, 8, 10~13, 15, 17, 18, 20, 21, 100, 1000, 10000, 100000, 1000000, …", ""),
    ("uk", "", "1, 21, 31, 41, 51, 61, 71, 81, 101, 1001, …", ""),
    ("wa", "", "0, 1", ""),
    ("zu", "", "0, 1", ""),
];

/// `plural-examples.txt`, read as `PluralExamplesLookup` reads it: per language, a phrase in its few, many, one, two and zero form with the
/// number filled in (the number alone where the file has no phrase), "" where the file has no entry for the form.
#[rustfmt::skip]
static EXAMPLES: &[(&str, [&str; 5])] = &[
    ("af", ["", "", "1 dag", "", ""]),
    ("ak", ["", "", "da 1", "", ""]),
    ("am", ["", "", "1 ቀን", "", ""]),
    ("ar", ["3", "11", "1", "2", "0"]),
    ("as", ["", "", "আপোনালৈ 1 টা বাৰ্তা আহিছে;আপুনিসেইটোপঢ়িব বিচাৰেনে?", "", ""]),
    ("asa", ["", "", "1", "", ""]),
    ("ast", ["", "", "1 día", "", ""]),
    ("az", ["", "", "Alış-veriş katınızda 1 X var. Almaq istəyirsiniz?", "", ""]),
    ("be", ["з 2 кніг за 2 дні", "з 5 кніг за 5 дзён", "з 1 кнігі за 1 дзень", "", ""]),
    ("bem", ["", "", "1", "", ""]),
    ("bez", ["", "", "1", "", ""]),
    ("bg", ["", "", "1 ден", "", ""]),
    ("bm", ["", "", "", "", ""]),
    ("bn", ["", "", "সসে 1টি আপেল খেল, সেটা ভাল", "", ""]),
    ("bo", ["", "", "", "", ""]),
    ("br", ["3 cʼhi-error", "1000000 a chas", "1 cʼhi", "2 gi", ""]),
    ("brx", ["", "", "1", "", ""]),
    ("bs", ["2 dana", "", "1 dan", "", ""]),
    ("ca", ["", "", "1 dia", "", ""]),
    ("ce", ["", "", "1", "", ""]),
    ("cgg", ["", "", "1", "", ""]),
    ("chr", ["", "", "1 ᎢᎦ", "", ""]),
    ("ckb", ["", "", "1", "", ""]),
    ("cs", ["2 dny", "10.0 dne", "1 den", "", ""]),
    ("cy", ["3 chi, 3 cath", "6 chi, 6 chath", "1 ci, 1 gath", "2 gi, 2 gath", "0 cŵn, 0 cathod"]),
    ("da", ["", "", "1 dag", "", ""]),
    ("de", ["", "", "1 Tag", "", ""]),
    ("dsb", ["3", "", "1", "2", ""]),
    ("dz", ["", "", "", "", ""]),
    ("ee", ["", "", "1", "", ""]),
    ("el", ["", "", "1 ημέρα", "", ""]),
    ("en", ["", "", "1 day", "", ""]),
    ("eo", ["", "", "1", "", ""]),
    ("es", ["", "", "1", "", ""]),
    ("et", ["", "", "1 ööpäev", "", ""]),
    ("eu", ["", "", "1 lagun etorri da", "", ""]),
    ("fa", ["", "", "1", "", ""]),
    ("ff", ["", "", "1", "", ""]),
    ("fi", ["", "", "1 päivä", "", ""]),
    ("fil", ["", "", "5 mansanas", "", ""]),
    ("fo", ["", "", "1 dag", "", ""]),
    ("fr", ["", "1000000 de jours", "1 jour", "", ""]),
    ("fur", ["", "", "1", "", ""]),
    ("fy", ["", "", "1", "", ""]),
    ("ga", ["3 cinn, 3 huaire, 3 chat, 3 éan, 3 bhróg", "7 gcinn, 7 n-uaire, 7 gcat, 7 n-éan, 7 mbróg", "1 cheann, 1 uair, 1 chat, 1 éan, 1 bhróg", "2 cheann, 2 uair, 2 chat, 2 éan, 2 bhróig", ""]),
    ("gd", ["3 brògan", "", "1 bhròg", "2 bhròig", ""]),
    ("gl", ["", "", "1 día", "", ""]),
    ("gsw", ["", "", "1", "", ""]),
    ("gu", ["", "", "1 કિલોગ્રામ", "", ""]),
    ("gv", ["20 thunnag", "", "", "", ""]),
    ("ha", ["", "", "rana 1", "", ""]),
    ("haw", ["", "", "1", "", ""]),
    ("hi", ["", "", "1 घंटा", "", ""]),
    ("hr", ["2 dana", "", "1 dan", "", ""]),
    ("hsb", ["3", "", "1", "2", ""]),
    ("hu", ["", "", "A kosár tartalma", "", ""]),
    ("hy", ["", "", "այդ 1 ժամը", "", ""]),
    ("ig", ["", "", "", "", ""]),
    ("ii", ["", "", "", "", ""]),
    ("in", ["", "", "", "", ""]),
    ("is", ["", "", "1 dagur", "", ""]),
    ("it", ["", "", "1 giorno", "", ""]),
    ("iw", ["", "20 שנה", "שנה", "שנתיים", ""]),
    ("ja", ["", "", "", "", ""]),
    ("jgo", ["", "", "1", "", ""]),
    ("ji", ["", "", "1 day", "", ""]),
    ("jmc", ["", "", "1", "", ""]),
    ("ka", ["", "", "კალათში 1 X-ია. შეიძენთ მას?", "", ""]),
    ("kab", ["", "", "1", "", ""]),
    ("kde", ["", "", "", "", ""]),
    ("kea", ["", "", "", "", ""]),
    ("kk", ["", "", "Cебетте 1 Х бар. Ол сіздікі ме?", "", ""]),
    ("kkj", ["", "", "1", "", ""]),
    ("kl", ["", "", "1 Ulloq", "", ""]),
    ("km", ["", "", "", "", ""]),
    ("kn", ["", "", "1 ದಿನ", "", ""]),
    ("ko", ["", "", "", "", ""]),
    ("ks", ["", "", "1", "", ""]),
    ("ksb", ["", "", "1", "", ""]),
    ("ksh", ["", "", "1", "", "0"]),
    ("kw", ["3", "21", "1", "2", "0"]),
    ("ky", ["", "", "Себетте 1 Х бар. Аны аласызбы?", "", ""]),
    ("lag", ["", "", "1", "", "0"]),
    ("lb", ["", "", "1", "", ""]),
    ("lg", ["", "", "1", "", ""]),
    ("lkt", ["", "", "", "", ""]),
    ("ln", ["", "", "1", "", ""]),
    ("lo", ["", "", "", "", ""]),
    ("lt", ["2 obuoliai", "1.1 obuolio", "1 obuolys", "", ""]),
    ("lv", ["", "", "1 diennakts", "", "0 diennakšu"]),
    ("mas", ["", "", "1", "", ""]),
    ("mg", ["", "", "1", "", ""]),
    ("mgo", ["", "", "1", "", ""]),
    ("mk", ["", "", "1 ден", "", ""]),
    ("ml", ["", "", "1 വ്യക്തി", "", ""]),
    ("mn", ["", "", "Картанд 1 Х байна. Үүнийг авах уу?", "", ""]),
    ("mr", ["", "", "1 घर", "", ""]),
    ("ms", ["", "", "", "", ""]),
    ("mt", ["2", "11", "1", "", ""]),
    ("my", ["", "", "", "", ""]),
    ("naq", ["", "", "1", "2", ""]),
    ("nb", ["", "", "1 dag", "", ""]),
    ("nd", ["", "", "1", "", ""]),
    ("ne", ["", "", "तपाईँसँग 1 निम्तो छ", "", ""]),
    ("nl", ["", "", "1 dag", "", ""]),
    ("nn", ["", "", "1 dag", "", ""]),
    ("nnh", ["", "", "1", "", ""]),
    ("no", ["", "", "1 dag", "", ""]),
    ("nyn", ["", "", "1", "", ""]),
    ("om", ["", "", "1", "", ""]),
    ("or", ["", "", "1 ଦିନ", "", ""]),
    ("os", ["", "", "1", "", ""]),
    ("pa", ["", "", "1 ਘੰਟਾ", "", ""]),
    ("pl", ["2 miesiące", "5 miesięcy", "1 miesiąc", "", ""]),
    ("prg", ["", "", "1 day", "", "0"]),
    ("ps", ["", "", "1 ورځ", "", ""]),
    ("pt", ["", "", "1", "", ""]),
    ("rm", ["", "", "1 di", "", ""]),
    ("ro", ["2 zile", "", "1 zi", "", ""]),
    ("rof", ["", "", "1", "", ""]),
    ("ru", ["из 2 книг за 2 дня", "из 5 книг за 5 дней", "из 1 книги за 1 день", "", ""]),
    ("rwk", ["", "", "1", "", ""]),
    ("sah", ["", "", "", "", ""]),
    ("saq", ["", "", "1", "", ""]),
    ("sd", ["", "", "1 ڪتاب", "", ""]),
    ("se", ["", "", "1", "2", ""]),
    ("seh", ["", "", "1", "", ""]),
    ("ses", ["", "", "", "", ""]),
    ("sg", ["", "", "", "", ""]),
    ("shi", ["2", "", "1", "", ""]),
    ("si", ["", "", "1 පොතක් ඇත. එය කියවීමි.", "", ""]),
    ("sk", ["2 dni", "10.0 dňa", "1 deň", "", ""]),
    ("sl", ["3 dnevi", "", "1 dan", "2 dneva", ""]),
    ("smn", ["", "", "1", "2", ""]),
    ("sn", ["", "", "1", "", ""]),
    ("so", ["", "", "1 maalin", "", ""]),
    ("sq", ["", "", "1 libër", "", ""]),
    ("sr", ["2 sata", "", "1 sat", "", ""]),
    ("sv", ["", "", "om 1 dag", "", ""]),
    ("sw", ["", "", "siku 1 iliyopita", "", ""]),
    ("ta", ["", "", "1", "", ""]),
    ("te", ["", "", "1 రోజు", "", ""]),
    ("teo", ["", "", "1", "", ""]),
    ("th", ["", "", "", "", ""]),
    ("ti", ["", "", "1", "", ""]),
    ("tk", ["", "", "1 gün", "", ""]),
    ("to", ["", "", "", "", ""]),
    ("tr", ["", "", "Sepetinizde 1 X var. Bunu almak istiyor musunuz?", "", ""]),
    ("tzm", ["", "", "1", "", ""]),
    ("ug", ["", "", "1 كىتاب", "", ""]),
    ("uk", ["2 дні", "5 днів", "1 день", "", ""]),
    ("ur", ["", "", "1", "", ""]),
    ("uz", ["", "", "1", "", ""]),
    ("vi", ["", "", "", "", ""]),
    ("vo", ["", "", "1 day", "", ""]),
    ("vun", ["", "", "1", "", ""]),
    ("wae", ["", "", "1", "", ""]),
    ("wo", ["", "", "", "", ""]),
    ("xog", ["", "", "1", "", ""]),
    ("yo", ["", "", "", "", ""]),
    ("yue", ["", "", "", "", ""]),
    ("zh", ["", "", "", "", ""]),
    ("zu", ["", "", "1 usuku", "", ""]),
];
