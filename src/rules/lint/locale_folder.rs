//! lint's `LocaleFolderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LocaleFolderDetector.java`.
//! Issues:
//! - LocaleFolder: Wrong locale name
//! - InvalidResourceFolder: Invalid Resource Folder
//! - UseAlpha2: Using 3-letter Codes
//! - WrongRegion: Suspicious Language/Region Combination
//! - GetLocales: Locale crash (Kotlin calls to `AssetManager.getLocales()` / `.locales`; library bytecode calls are not scanned)
//!
//! The detector is a `ResourceFolderScanner`: it looks at the *name* of every resource folder,
//! once, and reports at the folder (`Location.create(context.file)`, a location with no line).
//! The folders are the project's `FileKind::Dir` entries (empty folders included), and the
//! findings are made with `report_dir`.
//!
//! What a folder name means is decided by sdk-common's `FolderConfiguration`, `LocaleQualifier`
//! and `LocaleManager`, which are ported here (`folder_config` and the tables at the end of the
//! file) from the classes lint runs with, and compared with them over generated folder names.
//! `plurals.rs` and `locale_config.rs` use `folder_config` and the tables too.
//! (`translation.rs` has its own private copy of the parser, which only answers the language;
//! this one keeps region and script, which the messages here need. The two agree on that
//! detector's table of folder names: see the test `translation_folders`.)
//!
//! Where this would still differ from lint:
//! - folders of test source sets are not looked at (lint's resource folders are the variant's);
//!   which other source sets lint's variant has (`debug`, not `release`) is not known, so every
//!   other `res` folder is.
//! - letters and digits are taken to be ASCII where sdk-common asks `Character.isLetter` or
//!   `isDigit`; `aapt` accepts nothing else in a folder name.
//! - `GetLocales` checks Kotlin `AssetManager.getLocales()` / `.locales` calls (`minSdk < 21`)
//!   with 3-letter language folders; calls inside compiled library jars (`checkClass`) or implicit
//!   `this.locales` property reads are not reported.

use super::types::Typed;
use crate::engine::FileKind;
use crate::rules::prelude::*;
use std::borrow::Cow;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static LOCALE_FOLDER: RuleMeta = RuleMeta {
    id: "LocaleFolder",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_RESOURCE_FOLDER: RuleMeta = RuleMeta {
    id: "InvalidResourceFolder",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_ALPHA2: RuleMeta = RuleMeta {
    id: "UseAlpha2",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WRONG_REGION: RuleMeta = RuleMeta {
    id: "WrongRegion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GET_LOCALES: RuleMeta = RuleMeta {
    id: "GetLocales",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LOCALE_FOLDER, &INVALID_RESOURCE_FOLDER, &USE_ALPHA2, &WRONG_REGION, &GET_LOCALES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A call to `AssetManager.getLocales()` (or read of `.locales`).
const GET_LOCALES_CALL: u16 = 1;
const ASSET_MANAGER_FQ: &str = "android.content.res.AssetManager";

#[derive(Default)]
pub struct Check;

fn is_asset_manager_get_locales(cx: &mut Typed, callee: &super::types::Callee) -> bool {
    &*callee.sig.name == "getLocales"
        && callee.sig.params.is_empty()
        && (&*callee.sig.owner == ASSET_MANAGER_FQ || cx.is_subclass_of(&callee.sig.owner, ASSET_MANAGER_FQ))
}

fn call_location_offset(f: &KtFile, node: u32) -> u32 {
    let tree = f.tree;
    let mut at = node;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let matched = match tree.k(node) {
            K::Call => {
                let Some(name_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else { return };
                if f.text_str(name_node).trim_matches('`') != "getLocales" {
                    return;
                }
                cx.for_all_callees(node, |cx, callee| Some(is_asset_manager_get_locales(cx, callee))) == Some(true)
            }
            K::NameRef => {
                if f.text_str(node).trim_matches('`') != "locales" {
                    return;
                }
                let Some(callee) = cx.getter(node) else { return };
                is_asset_manager_get_locales(cx, &callee)
            }
            _ => false,
        };
        if matched {
            out.fact(GET_LOCALES_CALL, node, call_location_offset(f, node), b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // The folders named with BCP 47 (`b+…`), for the check lint makes after the last folder:
        // (module, folder entry, folder name).
        let mut bcp47: Vec<(u32, u32, &str)> = Vec::new();
        // Folders whose language code is 3+ chars (`threeLetterLocales`), per module:
        // (full path, folder name).
        let mut three_letter: HashMap<u32, Vec<(&str, &str)>> = HashMap::new();
        let want_get_locales = out.is_enabled(&GET_LOCALES) && !p.own(GET_LOCALES_CALL).is_empty();
        for (i, file) in p.files.iter().enumerate() {
            if file.kind != FileKind::Dir {
                continue;
            }
            let i = i as u32;
            let Some(folder) = resource_folder(&file.rel) else { continue };
            // A folder name with no qualifier has nothing to check.
            let Some(dash) = folder.find('-') else { continue };
            // lint only visits the folders `ResourceFolderType.getFolderType` knows, and only
            // those of the variant's source sets.
            if !FOLDER_TYPES.contains(&&folder[..dash]) || p.in_test_sources(i) {
                continue;
            }
            let config = folder_config(folder);
            if let Some(locale) = config.as_ref().and_then(|c| c.locale.as_ref()) {
                check_locale(locale, i, out);
                if want_get_locales && locale.language.len() >= 3 {
                    three_letter.entry(p.module(i)).or_default().push((&file.rel, folder));
                }
            }
            match &config {
                None => {
                    let message = match suggest_bcp47_correction(folder) {
                        Some(better) => format!("Invalid resource folder; did you mean `{better}` ?"),
                        None => "Invalid resource folder: make sure qualifiers appear in the correct order, are spelled correctly, etc.".to_string(),
                    };
                    report_folder(out, &INVALID_RESOURCE_FOLDER, i, message);
                }
                // `folderName.contains(BCP_47_PREFIX)`: as written, lower case only.
                Some(c) if c.locale.is_some() && folder.contains("b+") => bcp47.push((p.module(i), i, folder)),
                Some(_) => {}
            }
        }
        if !bcp47.is_empty() && p.min_sdk < 21 {
            same_language_scripts(p, &mut bcp47, out);
        }
        if want_get_locales && !three_letter.is_empty() {
            for folders in three_letter.values_mut() {
                folders.sort_by(|a, b| a.0.cmp(b.0));
            }
            let gradle = !p.modules.is_empty();
            for fact in p.own_lint_order(GET_LOCALES_CALL) {
                if gradle && p.in_test_sources(fact.file) {
                    continue;
                }
                let min_sdk = if p.modules.is_empty() {
                    Some(p.min_sdk)
                } else {
                    p.module_info(fact.file).and_then(|m| m.min_sdk).or_else(|| p.min_sdk_known.then_some(p.min_sdk))
                };
                let Some(min_sdk) = min_sdk.filter(|&sdk| sdk < 21) else { continue };
                let Some(folders) = three_letter.get(&p.module(fact.file)) else { continue };
                let names: Vec<&str> = folders.iter().map(|&(_, name)| name).collect();
                out.report(
                    &GET_LOCALES,
                    fact,
                    format!(
                        "The app will crash on platforms older than v21 (minSdkVersion is {min_sdk}) because `AssetManager#getLocales` is called and it contains one or more v21-style (3-letter or BCP47 locale) folders: {}",
                        names.join(", ")
                    ),
                );
            }
        }
    }
}

/// Where lint says `Location.create(context.file)` for a folder: the folder itself, with no line.
fn report_folder(out: &mut ProjectSink, issue: &'static RuleMeta, dir: u32, message: String) {
    out.report_dir(issue, dir, message);
}

/// `…/res/<folder>`: the folder's name.
fn resource_folder(dir: &str) -> Option<&str> {
    let (res, folder) = dir.rsplit_once('/')?;
    (res == "res" || res.ends_with("/res")).then_some(folder)
}

/// `ResourceFolderType`: the names a resource folder can start with.
const FOLDER_TYPES: [&str; 14] =
    ["anim", "animator", "color", "drawable", "font", "interpolator", "layout", "menu", "mipmap", "navigation", "raw", "transition", "values", "xml"];

/// What `checkFolder` says about a folder's locale.
fn check_locale(locale: &Locale, file: u32, out: &mut ProjectSink) {
    let language: &str = &locale.language;
    // Note: there is also fil ⇒ tl (lint's own note; it does not report it).
    let replace = match language {
        "he" => "iw",
        "id" => "in",
        "yi" => "ji",
        _ => "",
    };
    if !replace.is_empty() {
        report_folder(
            out,
            &LOCALE_FOLDER,
            file,
            format!("The locale folder \"`{language}`\" should be called \"`{replace}`\" instead; see the `java.util.Locale` documentation"),
        );
    }
    if language.len() == 3 {
        if let Some(alpha2) = language_alpha2(language) {
            report_folder(
                out,
                &USE_ALPHA2,
                file,
                format!("For compatibility, should use 2-letter language codes when available; use `{alpha2}` instead of `{language}`"),
            );
        }
    }
    let Some(region) = locale.region.as_deref() else { return };
    // A three-letter region can only come from `b+nl+ABW`, where `normalizeCase` has made it
    // lower case (it upper-cases two-letter segments only): lint's message says `abw`.
    if region.len() == 3 && !region.as_bytes()[0].is_ascii_digit() {
        if let Some(alpha2) = region_alpha2(&region.to_ascii_uppercase()) {
            report_folder(
                out,
                &USE_ALPHA2,
                file,
                format!("For compatibility, should use 2-letter region codes when available; use `{alpha2}` instead of `{region}`"),
            );
        }
    }
    if region.len() == 2 {
        let Some((primary, relevant)) = relevant_regions(language) else { return };
        if relevant.split(',').any(|r| r == region) || !is_valid_region_code(region) {
            return;
        }
        // `sortRegions`: the language's default region, then the others by code.
        let mut sorted: Vec<&str> = relevant.split(',').collect();
        sorted.sort_by(|a, b| (*a != primary).cmp(&(*b != primary)).then(a.cmp(b)));
        let mut suggestions = String::new();
        for code in sorted {
            if !suggestions.is_empty() {
                suggestions.push_str(", ");
            }
            suggestions.push_str(code);
            suggestions.push_str(" (");
            suggestions.push_str(region_name(code).unwrap_or("null"));
            suggestions.push(')');
        }
        report_folder(
            out,
            &WRONG_REGION,
            file,
            format!(
                "Suspicious language and region combination {language} ({}) with {region} ({}): language {language} is usually paired with: {suggestions}",
                language_name(language).unwrap_or("null"),
                region_name(region).unwrap_or("null"),
            ),
        );
    }
}

/// `suggestBcp47Correction`: the folder name an invalid one was probably meant to be, if it
/// looks like an attempt at a three-letter language or region.
fn suggest_bcp47_correction(folder: &str) -> Option<String> {
    let mut language: Option<String> = None;
    let mut region: Option<String> = None;
    for original in folder.split('-').skip(1) {
        let o = original.as_bytes();
        if language.is_some() {
            // Only look for a region.
            let segment = original.to_ascii_uppercase();
            if o.len() == 3 {
                if o[0] == b'r' && o[1].is_ascii_uppercase() && is_valid_region_code(&segment[1..]) {
                    region = Some(segment[1..].to_string());
                    break;
                } else if o[0].is_ascii_digit() || is_valid_region_code(&segment) {
                    region = Some(segment);
                }
            } else if o.len() == 4 && o[0] == b'r' && o[1].is_ascii_uppercase() && is_valid_region_code(&segment[1..]) {
                region = Some(segment[1..].to_string());
                break;
            }
        } else {
            let segment = original.to_ascii_lowercase();
            // "car" is a valid value for UI mode.
            if segment == "car" {
                return None;
            }
            if is_valid_language_code(&segment) {
                language = Some(segment);
            }
        }
    }
    let mut language = language?;
    if language.len() == 3 {
        if let Some(better) = language_alpha2(&language) {
            language = better.to_string();
        }
    }
    let mut suggestion = format!("b+{language}");
    if let Some(mut region) = region {
        if region.len() == 3 && !region.as_bytes()[0].is_ascii_digit() {
            if let Some(better) = region_alpha2(&region) {
                region = better.to_string();
            }
        }
        suggestion.push('+');
        suggestion.push_str(&region);
    }
    Some(suggestion)
}

/// `afterCheckRootProject`: before API 21 a locale's script is not looked at, so two folders
/// for one language (and region) that differ in script only are one folder there.
///
/// lint keeps one folder per folder *name* for the project it checks, which is a module.
///
/// Quirk kept: lint then maps each folder's configuration to its folder in a `HashMap`, so of
/// folders whose configurations are equal (`values-b+sr+Latn` and `drawable-b+sr+Latn`) one
/// stands for all of them: the last the map of folder names gives (`last_in_hash_order`). Such
/// folders count once each, all with that folder's name, even when no other script is there.
fn same_language_scripts(p: &Project, folders: &mut Vec<(u32, u32, &str)>, out: &mut ProjectSink) {
    // Of two source sets with a folder of one name, the one lint visits first.
    folders.sort_by(|a, b| (a.0, a.2, p.lint_rank(a.1)).cmp(&(b.0, b.2, p.lint_rank(b.1))));
    folders.dedup_by(|b, a| a.0 == b.0 && a.2 == b.2);
    // (module, language[_region], the locale's folder segment, folder entry, folder name)
    let mut candidates: Vec<(u32, String, String, u32, &str)> = Vec::new();
    for &(module, file, folder) in folders.iter() {
        let Some(config) = folder_config(folder) else { continue };
        let Some(locale) = &config.locale else { continue };
        // Only folders that say nothing but the locale count: lint leaves out those with a
        // `-v21` or later, and then those with any qualifier that is not the locale, which a
        // version is.
        if config.others {
            continue;
        }
        let mut key = locale.language.to_string();
        if let Some(region) = &locale.region {
            key.push('_');
            key.push_str(region);
        }
        candidates.push((module, key, locale.full(), file, folder));
    }
    // `Collections.sort(candidates)`: by the locale's folder segment.
    candidates.sort_by(|a, b| (a.0, &a.1, &a.2).cmp(&(b.0, &b.1, &b.2)));
    // `configToFile`: equal configurations (equal segments) are one key, the last folder put
    // there its value.
    for i in 0..candidates.len() {
        let mut j = i;
        while j + 1 < candidates.len() && candidates[j + 1].0 == candidates[i].0 && candidates[j + 1].2 == candidates[i].2 {
            j += 1;
        }
        if j > i {
            let module = candidates[i].0;
            let entries = folders.iter().filter(|f| f.0 == module).count();
            let winner = candidates[i..=j].iter().max_by_key(|c| last_in_hash_order(c.4, p.lint_rank(c.3), entries)).map(|c| (c.3, c.4));
            if let Some((file, folder)) = winner {
                for c in &mut candidates[i..=j] {
                    c.3 = file;
                    c.4 = folder;
                }
            }
        }
    }
    let mut i = 0;
    while i < candidates.len() {
        let mut j = i + 1;
        while j < candidates.len() && candidates[j].0 == candidates[i].0 && candidates[j].1 == candidates[i].1 {
            j += 1;
        }
        let group = &candidates[i..j];
        if group.len() > 1 {
            // The folders are named last first; the finding is at the first.
            let mut names = String::new();
            for c in group.iter().rev() {
                if !names.is_empty() {
                    names.push_str(", ");
                }
                names.push_str(c.4);
            }
            report_folder(
                out,
                &INVALID_RESOURCE_FOLDER,
                group[0].3,
                format!("Multiple locale folders for language `{}` map to a single folder in versions < API 21: {names}", group[0].1),
            );
        }
        i = j;
    }
}

/// Where a folder name comes in the iteration of a `java.util.HashMap` of `entries` folder names
/// put in lint's visiting order (`rank`): by bucket, then in the order put. (A bucket of 8 or
/// more names in a table of 64 or more becomes a tree, which can order it otherwise.)
fn last_in_hash_order(name: &str, rank: u32, entries: usize) -> (u32, u32) {
    // The table: 16 buckets, doubled whenever there are more names than three quarters of them.
    let mut buckets: usize = 16;
    while entries > buckets * 3 / 4 {
        buckets *= 2;
    }
    let h = name.encode_utf16().fold(0i32, |h, u| h.wrapping_mul(31).wrapping_add(u as i32)) as u32;
    ((h ^ (h >> 16)) & (buckets as u32 - 1), rank)
}

// --- sdk-common's FolderConfiguration ----------------------------------------------------------

/// A folder's `LocaleQualifier`.
pub(crate) struct Locale<'a> {
    /// Lower case.
    pub language: Cow<'a, str>,
    pub region: Option<Cow<'a, str>>,
    /// The BCP 47 segment (`b+sr+Latn`, case normalised) where that is what the qualifier is
    /// written as; `None` where it is written `language` or `language-rREGION`.
    bcp47: Option<String>,
}

impl Locale<'_> {
    /// `getFolderSegment()`: what `FolderConfiguration`s are ordered by.
    fn full(&self) -> String {
        match (&self.bcp47, &self.region) {
            (Some(full), _) => full.clone(),
            (None, Some(region)) => format!("{}-r{}", self.language, region),
            (None, None) => self.language.to_string(),
        }
    }

    /// `setRegionSegment("rUS")`: the segment after the language is its region.
    fn set_region_segment(&mut self, segment: &str) {
        self.region = Some(Cow::Owned(segment[1..].to_ascii_uppercase()));
        self.bcp47 = None;
    }
}

/// What a folder name's qualifiers say (`FolderConfiguration`), as far as lint's checks ask.
#[derive(Default)]
pub(crate) struct FolderConfig<'a> {
    pub locale: Option<Locale<'a>>,
    /// Whether there is any qualifier other than the locale (a `-v21` is one).
    pub others: bool,
}

/// `FolderConfiguration.getConfigForFolder`: the qualifiers of a folder name (`values-en-rUS`),
/// or `None` if they are not valid ones in a valid order. The folder's type is not looked at.
pub(crate) fn folder_config(folder: &str) -> Option<FolderConfig<'_>> {
    let mut segments = folder.split('-');
    segments.next();
    config_from_qualifiers(segments)
}

/// `FolderConfiguration.getConfigForQualifierString`: the same for qualifiers alone (`en-rUS`).
pub(crate) fn qualifier_config(qualifiers: &str) -> Option<FolderConfig<'_>> {
    if qualifiers.is_empty() {
        return Some(FolderConfig::default());
    }
    config_from_qualifiers(qualifiers.split('-'))
}

const QUALIFIERS: usize = 24;
const LOCALE: usize = 2;

/// `FolderConfiguration.getConfigFromQualifiers`. Each qualifier has its place in the order;
/// a segment is tried against the places from the last one used on. Segments are compared in
/// lower case, as there.
fn config_from_qualifiers<'a>(mut segments: impl Iterator<Item = &'a str>) -> Option<FolderConfig<'a>> {
    let mut config = FolderConfig::default();
    let mut index = 0;
    // Up to the locale: the mobile country and network codes, then the locale and its region.
    while let Some(mut segment) = segments.next() {
        if segment.is_empty() {
            return None;
        }
        while index < LOCALE && !check_qualifier(&mut config, index, segment) {
            index += 1;
        }
        if index != LOCALE {
            index += 1;
            continue;
        }
        let mut pending = true;
        if let Some(locale) = locale_qualifier(segment, true) {
            config.locale = Some(locale);
            index += 1;
            let Some(next) = segments.next() else { return Some(config) };
            if next.is_empty() {
                return None;
            }
            if is_region_segment(next) {
                if let Some(locale) = &mut config.locale {
                    locale.set_region_segment(next);
                }
                pending = false;
            } else {
                segment = next;
            }
        }
        if pending {
            // Quirk kept: this one segment is tried with `checkAndSet` alone, without the
            // exchange of wide colour gamut and HDR that `checkQualifier` allows below.
            while index < QUALIFIERS && !check_and_set(&mut config, index, segment) {
                index += 1;
            }
            if index == QUALIFIERS {
                return None;
            }
            index += 1;
        }
        break;
    }
    for segment in segments {
        if segment.is_empty() {
            return None;
        }
        while index < QUALIFIERS && !check_qualifier(&mut config, index, segment) {
            index += 1;
        }
        if index == QUALIFIERS {
            return None;
        }
        index += 1;
    }
    Some(config)
}

/// `checkQualifier`: wide colour gamut (11) and HDR (12) are accepted in either order.
fn check_qualifier(config: &mut FolderConfig, index: usize, segment: &str) -> bool {
    check_and_set(config, index, segment) || (index == 12 && check_and_set(config, 11, segment)) || (index == 11 && check_and_set(config, 12, segment))
}

fn is(segment: &str, values: &[&str]) -> bool {
    values.iter().any(|v| segment.eq_ignore_ascii_case(v))
}

/// A number written between a prefix and a suffix (`sw` 600 `dp`), if it fits an `int`.
fn number_between(segment: &str, prefix: &str, suffix: &str) -> Option<u32> {
    let s = segment.as_bytes();
    if s.len() <= prefix.len() + suffix.len()
        || !s[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
        || !s[s.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
    {
        return None;
    }
    int(&s[prefix.len()..s.len() - suffix.len()])
}

/// `Integer.parseInt` of what `\d+` matched.
fn int(digits: &[u8]) -> Option<u32> {
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut n: u64 = 0;
    for &d in digits {
        n = n * 10 + (d - b'0') as u64;
        if n > i32::MAX as u64 {
            return None;
        }
    }
    Some(n as u32)
}

/// `DEFAULT_QUALIFIERS[index].checkAndSet(segment, config)`: whether the segment is a value of
/// the qualifier with this place in the order.
fn check_and_set(config: &mut FolderConfig, index: usize, segment: &str) -> bool {
    let s = segment.as_bytes();
    let ok = match index {
        // mcc310
        0 => s.len() == 6 && number_between(segment, "mcc", "").is_some(),
        // mnc004
        1 => s.len() <= 6 && number_between(segment, "mnc", "").is_some(),
        // The locale is read where the order comes to it, with the segment after it.
        LOCALE => false,
        3 => is(segment, &["neuter", "feminine", "masculine"]),
        4 => is(segment, &["ldltr", "ldrtl"]),
        5 => number_between(segment, "sw", "dp").is_some(),
        6 => number_between(segment, "w", "dp").is_some(),
        7 => number_between(segment, "h", "dp").is_some(),
        8 => is(segment, &["small", "normal", "large", "xlarge"]),
        9 => is(segment, &["notlong", "long"]),
        10 => is(segment, &["notround", "round"]),
        11 => is(segment, &["widecg", "nowidecg"]),
        12 => is(segment, &["highdr", "lowdr"]),
        13 => is(segment, &["port", "land", "square"]),
        14 => is(segment, &["car", "desk", "television", "appliance", "watch", "vrheadset"]),
        15 => is(segment, &["notnight", "night"]),
        16 => is(segment, &["xxxhdpi", "xxhdpi", "xhdpi", "hdpi", "tvdpi", "mdpi", "ldpi", "anydpi", "nodpi"]) || number_between(segment, "", "dpi").is_some(),
        17 => is(segment, &["notouch", "stylus", "finger"]),
        18 => is(segment, &["keysexposed", "keyshidden", "keyssoft"]),
        19 => is(segment, &["nokeys", "qwerty", "12key"]),
        20 => is(segment, &["navexposed", "navhidden"]),
        21 => is(segment, &["nonav", "dpad", "trackball", "wheel"]),
        // 1280x800
        22 => match s.iter().position(|&b| b == b'x' || b == b'X') {
            Some(x) => int(&s[..x]).is_some() && int(&s[x + 1..]).is_some(),
            None => false,
        },
        // v21, v36.1
        23 => {
            if s.len() < 2 || !s[0].eq_ignore_ascii_case(&b'v') {
                return false;
            }
            let (major, minor) = match s.iter().position(|&b| b == b'.') {
                Some(dot) => (&s[1..dot], Some(&s[dot + 1..])),
                None => (&s[1..], None),
            };
            if minor.is_some_and(|m| m.is_empty() || !m.iter().all(u8::is_ascii_digit)) {
                return false;
            }
            int(major).is_some()
        }
        _ => false,
    };
    if ok {
        config.others = true;
    }
    ok
}

/// `LocaleQualifier.isRegionSegment`: `rUS`, or `r419`.
fn is_region_segment(segment: &str) -> bool {
    let s = segment.as_bytes();
    (s.len() == 3 || s.len() == 4)
        && (s[0] == b'r' || s[0] == b'R')
        && if s.len() == 3 { s[1].is_ascii_alphabetic() && s[2].is_ascii_alphabetic() } else { s[1..].iter().all(u8::is_ascii_digit) }
}

/// `LocaleQualifier.getQualifier` for one segment: `en`, `fil`, `b+sr+Latn`. A folder's segment
/// reaches it in lower case (`lowered`); the value of `tools:locale` as written.
pub(crate) fn locale_qualifier(segment: &str, lowered: bool) -> Option<Locale<'_>> {
    if segment.eq_ignore_ascii_case("car") {
        return None;
    }
    let s = segment.as_bytes();
    if s.len() >= 2 && s[1] == b'+' && (s[0] == b'b' || (lowered && s[0] == b'B')) {
        return if lowered { parse_bcp47(&segment.to_ascii_lowercase()) } else { parse_bcp47(segment) };
    }
    if (s.len() == 2 || s.len() == 3) && s.iter().all(u8::is_ascii_alphabetic) {
        let language = if s.iter().any(u8::is_ascii_uppercase) { Cow::Owned(segment.to_ascii_lowercase()) } else { Cow::Borrowed(segment) };
        return Some(Locale { language, region: None, bcp47: None });
    }
    None
}

/// `LocaleQualifier.parseBcp47`: `b+language[+Script][+REGION]`, anything after ignored.
fn parse_bcp47(segment: &str) -> Option<Locale<'static>> {
    let full = normalize_case(segment);
    let mut parts = full.split('+').peekable();
    parts.next();
    let language = parts.next()?;
    if language.len() < 2 || language.len() > 3 {
        return None;
    }
    let mut region = None;
    let mut script = None;
    if let Some(mut part) = parts.next() {
        if part.len() == 4 {
            script = Some(part);
            // Quirk kept: with nothing after the script, the script itself is what is then
            // asked whether it is a region (it is too long to be one).
            if let Some(next) = parts.next() {
                part = next;
            }
        } else if part.len() >= 5 {
            // A variant: the language alone.
            return Some(Locale { language: Cow::Owned(language.to_string()), region: None, bcp47: Some(full.to_string()) });
        }
        if part.len() == 2 || part.len() == 3 {
            region = Some(part);
        }
    }
    // What can be written the old way is taken to have been (`b+en+US` is `en-rUS`).
    let simple = script.is_none() && region.is_none_or(|r| r.len() == 2) && parts.peek().is_none();
    Some(Locale {
        language: Cow::Owned(language.to_string()),
        region: region.map(|r| Cow::Owned(r.to_string())),
        bcp47: if simple { None } else { Some(full.to_string()) },
    })
}

/// How `normalizeCase` wants the segment that starts at `start` written: 0 lower case, 1 upper
/// case (a region of two letters), 2 capitalised (a script). The first segment is the language;
/// a segment after a one-letter one is an extension's.
fn bcp47_case(len: usize, first: bool, last_len: usize) -> u8 {
    if (len != 2 && len != 4) || first || last_len == 1 {
        0
    } else if len == 2 {
        1
    } else {
        2
    }
}

/// `LocaleQualifier.normalizeCase` of a `b+…` segment.
fn normalize_case(segment: &str) -> Cow<'_, str> {
    let s = segment.as_bytes();
    // `isNormalizedCase`: nothing to change. (Asked first, and it matters: what is rebuilt
    // below loses a `+` at the end.)
    let mut normalized = true;
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    out.extend_from_slice(b"b+");
    let (mut start, mut last_len) = (2, usize::MAX);
    while start < s.len() {
        if start != 2 {
            out.push(b'+');
        }
        let end = s[start..].iter().position(|&b| b == b'+').map_or(s.len(), |p| start + p);
        let case = bcp47_case(end - start, start == 2, last_len);
        for (i, &b) in s[start..end].iter().enumerate() {
            let upper = case == 1 || (case == 2 && i == 0);
            normalized &= if upper { !b.is_ascii_lowercase() } else { !b.is_ascii_uppercase() };
            out.push(if upper { b.to_ascii_uppercase() } else { b.to_ascii_lowercase() });
        }
        last_len = end - start;
        start = end + 1;
    }
    if normalized {
        return Cow::Borrowed(segment);
    }
    // Only ASCII letters were changed.
    Cow::Owned(String::from_utf8(out).unwrap_or_default())
}

// --- sdk-common's LocaleManager ----------------------------------------------------------------

fn language_entry(code: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    match code.len() {
        2 => LANGUAGES2.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &LANGUAGES[LANGUAGES2[i].1 as usize]),
        3 => LANGUAGES.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &LANGUAGES[i]),
        _ => None,
    }
}

fn region_entry(code: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    match code.len() {
        2 => REGIONS2.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &REGIONS[REGIONS2[i].1 as usize]),
        3 => REGIONS.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &REGIONS[i]),
        _ => None,
    }
}

/// `LocaleManager.getLanguageName`: of a two- or three-letter code, in lower case.
pub(crate) fn language_name(code: &str) -> Option<&'static str> {
    language_entry(code).map(|e| e.2)
}

/// `LocaleManager.getRegionName`: of a two- or three-character code, in upper case.
pub(crate) fn region_name(code: &str) -> Option<&'static str> {
    region_entry(code).map(|e| e.2)
}

fn is_valid_language_code(code: &str) -> bool {
    language_entry(code).is_some()
}

fn is_valid_region_code(code: &str) -> bool {
    region_entry(code).is_some()
}

/// `LocaleManager.getLanguageAlpha2`: the two-letter code for a three-letter one, if it has one.
fn language_alpha2(code: &str) -> Option<&'static str> {
    let entry = LANGUAGES.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &LANGUAGES[i])?;
    if entry.1.is_empty() {
        None
    } else {
        Some(entry.1)
    }
}

/// `LocaleManager.getRegionAlpha2`.
fn region_alpha2(code: &str) -> Option<&'static str> {
    let entry = REGIONS.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| &REGIONS[i])?;
    if entry.1.is_empty() {
        None
    } else {
        Some(entry.1)
    }
}

/// `getDefaultLanguageRegion` and `getRelevantRegions` (comma-separated), for the languages
/// `LocaleManager` has regions for.
fn relevant_regions(language: &str) -> Option<(&'static str, &'static str)> {
    let code = language_entry(language)?.0;
    LANGUAGE_REGIONS.binary_search_by(|e| e.0.cmp(code)).ok().map(|i| (LANGUAGE_REGIONS[i].1, LANGUAGE_REGIONS[i].2))
}

/// The ISO 639-2 languages `LocaleManager` knows, by code: (code, the two-letter code `getLanguageAlpha2` gives for it or "", name).
#[rustfmt::skip]
static LANGUAGES: &[(&str, &str, &str)] = &[
    ("aar", "aa", "Afar"), ("abk", "ab", "Abkhazian"), ("ace", "", "Achinese"), ("ach", "", "Acoli"), ("ada", "", "Adangme"),
    ("ady", "", "Adyghe; Adygei"), ("afa", "", "Afro-Asiatic languages"), ("afh", "", "Afrihili"), ("afr", "af", "Afrikaans"), ("ain", "", "Ainu"),
    ("aka", "ak", "Akan"), ("akk", "", "Akkadian"), ("ale", "", "Aleut"), ("alg", "", "Algonquian languages"), ("alt", "", "Southern Altai"),
    ("amh", "am", "Amharic"), ("ang", "", "English, Old (ca.450-1100)"), ("anp", "", "Angika"), ("apa", "", "Apache languages"),
    ("ara", "ar", "Arabic"), ("arc", "", "Official Aramaic (700-300 BCE); Imperial Aramaic (700-300 BCE)"), ("arg", "an", "Aragonese"),
    ("arn", "", "Mapudungun; Mapuche"), ("arp", "", "Arapaho"), ("art", "", "Artificial languages"), ("arw", "", "Arawak"),
    ("asm", "as", "Assamese"), ("ast", "", "Asturian; Bable; Leonese; Asturleonese"), ("ath", "", "Athapascan languages"),
    ("aus", "", "Australian languages"), ("ava", "av", "Avaric"), ("ave", "ae", "Avestan"), ("awa", "", "Awadhi"), ("aym", "ay", "Aymara"),
    ("aze", "az", "Azerbaijani"), ("bad", "", "Banda languages"), ("bai", "", "Bamileke languages"), ("bak", "ba", "Bashkir"),
    ("bal", "", "Baluchi"), ("bam", "bm", "Bambara"), ("ban", "", "Balinese"), ("bas", "", "Basa"), ("bat", "", "Baltic languages"),
    ("bej", "", "Beja; Bedawiyet"), ("bel", "be", "Belarusian"), ("bem", "", "Bemba"), ("ben", "bn", "Bangla"), ("ber", "", "Berber languages"),
    ("bho", "", "Bhojpuri"), ("bih", "bh", "Bihari languages"), ("bik", "", "Bikol"), ("bin", "", "Bini; Edo"), ("bis", "bi", "Bislama"),
    ("bla", "", "Siksika"), ("bnt", "", "Bantu languages"), ("bod", "bo", "Tibetan"), ("bos", "bs", "Bosnian"), ("bra", "", "Braj"),
    ("bre", "br", "Breton"), ("btk", "", "Batak languages"), ("bua", "", "Buriat"), ("bug", "", "Buginese"), ("bul", "bg", "Bulgarian"),
    ("byn", "", "Blin; Bilin"), ("cad", "", "Caddo"), ("cai", "", "Central American Indian languages"), ("car", "", "Galibi Carib"),
    ("cat", "ca", "Catalan"), ("cau", "", "Caucasian languages"), ("ceb", "", "Cebuano"), ("cel", "", "Celtic languages"), ("ces", "cs", "Czech"),
    ("cha", "ch", "Chamorro"), ("chb", "", "Chibcha"), ("che", "ce", "Chechen"), ("chg", "", "Chagatai"), ("chk", "", "Chuukese"),
    ("chm", "", "Mari"), ("chn", "", "Chinook jargon"), ("cho", "", "Choctaw"), ("chp", "", "Chipewyan; Dene Suline"), ("chr", "", "Cherokee"),
    ("chu", "cu", "Church Slavic; Old Slavonic; Church Slavonic; Old Bulgarian; Old Church Slavonic"), ("chv", "cv", "Chuvash"),
    ("chy", "", "Cheyenne"), ("cmc", "", "Chamic languages"), ("cnr", "", "Montenegrin"), ("cop", "", "Coptic"), ("cor", "kw", "Cornish"),
    ("cos", "co", "Corsican"), ("cpe", "", "Creoles and pidgins, English based"), ("cpf", "", "Creoles and pidgins, French-based"),
    ("cpp", "", "Creoles and pidgins, Portuguese-based"), ("cre", "cr", "Cree"), ("crh", "", "Crimean Tatar; Crimean Turkish"),
    ("crp", "", "Creoles and pidgins"), ("csb", "", "Kashubian"), ("cus", "", "Cushitic languages"), ("cym", "cy", "Welsh"), ("dak", "", "Dakota"),
    ("dan", "da", "Danish"), ("dar", "", "Dargwa"), ("day", "", "Land Dayak languages"), ("del", "", "Delaware"), ("den", "", "Slave (Athapascan)"),
    ("deu", "de", "German"), ("dgr", "", "Dogrib"), ("din", "", "Dinka"), ("div", "dv", "Divehi; Dhivehi; Maldivian"), ("doi", "", "Dogri"),
    ("dra", "", "Dravidian languages"), ("dsb", "", "Lower Sorbian"), ("dua", "", "Duala"), ("dum", "", "Dutch, Middle (ca.1050-1350)"),
    ("dyu", "", "Dyula"), ("dzo", "dz", "Dzongkha"), ("efi", "", "Efik"), ("egy", "", "Egyptian (Ancient)"), ("eka", "", "Ekajuk"),
    ("ell", "el", "Greek"), ("elx", "", "Elamite"), ("eng", "en", "English"), ("enm", "", "English, Middle (1100-1500)"), ("epo", "eo", "Esperanto"),
    ("est", "et", "Estonian"), ("eus", "eu", "Basque"), ("ewe", "ee", "Ewe"), ("ewo", "", "Ewondo"), ("fan", "", "Fang"), ("fao", "fo", "Faroese"),
    ("fas", "fa", "Persian"), ("fat", "", "Fanti"), ("fij", "fj", "Fijian"), ("fil", "", "Filipino; Pilipino"), ("fin", "fi", "Finnish"),
    ("fiu", "", "Finno-Ugrian languages"), ("fon", "", "Fon"), ("fra", "fr", "French"), ("frm", "", "French, Middle (ca.1400-1600)"),
    ("fro", "", "French, Old (842-ca.1400)"), ("frr", "", "Northern Frisian"), ("frs", "", "Eastern Frisian"), ("fry", "fy", "Western Frisian"),
    ("ful", "ff", "Fulah"), ("fur", "", "Friulian"), ("gaa", "", "Ga"), ("gay", "", "Gayo"), ("gba", "", "Gbaya"), ("gem", "", "Germanic languages"),
    ("gez", "", "Geez"), ("gil", "", "Gilbertese"), ("gla", "gd", "Scottish Gaelic"), ("gle", "ga", "Irish"), ("glg", "gl", "Galician"),
    ("glv", "gv", "Manx"), ("gmh", "", "German, Middle High (ca.1050-1500)"), ("goh", "", "German, Old High (ca.750-1050)"), ("gon", "", "Gondi"),
    ("gor", "", "Gorontalo"), ("got", "", "Gothic"), ("grb", "", "Grebo"), ("grc", "", "Greek, Ancient (to 1453)"), ("grn", "gn", "Guarani"),
    ("gsw", "", "Swiss German; Alemannic; Alsatian"), ("guj", "gu", "Gujarati"), ("gwi", "", "Gwich'in"), ("hai", "", "Haida"),
    ("hat", "ht", "Haitian; Haitian Creole"), ("hau", "ha", "Hausa"), ("haw", "", "Hawaiian"), ("heb", "iw", "Hebrew"), ("her", "hz", "Herero"),
    ("hil", "", "Hiligaynon"), ("him", "", "Himachali languages; Western Pahari languages"), ("hin", "hi", "Hindi"), ("hit", "", "Hittite"),
    ("hmn", "", "Hmong; Mong"), ("hmo", "ho", "Hiri Motu"), ("hrv", "hr", "Croatian"), ("hsb", "", "Upper Sorbian"), ("hun", "hu", "Hungarian"),
    ("hup", "", "Hupa"), ("hye", "hy", "Armenian"), ("iba", "", "Iban"), ("ibo", "ig", "Igbo"), ("ido", "io", "Ido"), ("iii", "ii", "Sichuan Yi"),
    ("ijo", "", "Ijo languages"), ("iku", "iu", "Inuktitut"), ("ile", "ie", "Interlingue; Occidental"), ("ilo", "", "Iloko"),
    ("ina", "ia", "Interlingua"), ("inc", "", "Indic languages"), ("ind", "in", "Indonesian"), ("ine", "", "Indo-European languages"),
    ("inh", "", "Ingush"), ("ipk", "ik", "Inupiaq"), ("ira", "", "Iranian languages"), ("iro", "", "Iroquoian languages"),
    ("isl", "is", "Icelandic"), ("ita", "it", "Italian"), ("jav", "jv", "Javanese"), ("jbo", "", "Lojban"), ("jpn", "ja", "Japanese"),
    ("jpr", "", "Judeo-Persian"), ("jrb", "", "Judeo-Arabic"), ("kaa", "", "Kara-Kalpak"), ("kab", "", "Kabyle"), ("kac", "", "Kachin; Jingpho"),
    ("kal", "kl", "Kalaallisut"), ("kam", "", "Kamba"), ("kan", "kn", "Kannada"), ("kar", "", "Karen languages"), ("kas", "ks", "Kashmiri"),
    ("kat", "ka", "Georgian"), ("kau", "kr", "Kanuri"), ("kaw", "", "Kawi"), ("kaz", "kk", "Kazakh"), ("kbd", "", "Kabardian"),
    ("kgp", "", "Kaingang"), ("kha", "", "Khasi"), ("khi", "", "Khoisan languages"), ("khm", "km", "Khmer"), ("kho", "", "Khotanese; Sakan"),
    ("kik", "ki", "Kikuyu"), ("kin", "rw", "Kinyarwanda"), ("kir", "ky", "Kyrgyz"), ("kmb", "", "Kimbundu"), ("kok", "", "Konkani"),
    ("kom", "kv", "Komi"), ("kon", "kg", "Kongo"), ("kor", "ko", "Korean"), ("kos", "", "Kosraean"), ("kpe", "", "Kpelle"),
    ("krc", "", "Karachay-Balkar"), ("krl", "", "Karelian"), ("kro", "", "Kru languages"), ("kru", "", "Kurukh"),
    ("kua", "kj", "Kuanyama; Kwanyama"), ("kum", "", "Kumyk"), ("kur", "ku", "Kurdish"), ("kut", "", "Kutenai"), ("lad", "", "Ladino"),
    ("lah", "", "Lahnda"), ("lam", "", "Lamba"), ("lao", "lo", "Lao"), ("lat", "la", "Latin"), ("lav", "lv", "Latvian"), ("lez", "", "Lezghian"),
    ("lim", "li", "Limburgan; Limburger; Limburgish"), ("lin", "ln", "Lingala"), ("lit", "lt", "Lithuanian"), ("lol", "", "Mongo"),
    ("loz", "", "Lozi"), ("lrc", "", "Northern Luri"), ("ltz", "lb", "Luxembourgish"), ("lua", "", "Luba-Lulua"), ("lub", "lu", "Luba-Katanga"),
    ("lug", "lg", "Ganda"), ("lui", "", "Luiseno"), ("lun", "", "Lunda"), ("luo", "", "Luo (Kenya and Tanzania)"), ("lus", "", "Lushai"),
    ("mad", "", "Madurese"), ("mag", "", "Magahi"), ("mah", "mh", "Marshallese"), ("mai", "", "Maithili"), ("mak", "", "Makasar"),
    ("mal", "ml", "Malayalam"), ("man", "", "Mandingo"), ("map", "", "Austronesian languages"), ("mar", "mr", "Marathi"), ("mas", "", "Masai"),
    ("mdf", "", "Moksha"), ("mdr", "", "Mandar"), ("men", "", "Mende"), ("mga", "", "Irish, Middle (900-1200)"), ("mic", "", "Mi'kmaq; Micmac"),
    ("min", "", "Minangkabau"), ("mis", "", "Uncoded languages"), ("mkd", "mk", "Macedonian"), ("mkh", "", "Mon-Khmer languages"),
    ("mlg", "mg", "Malagasy"), ("mlt", "mt", "Maltese"), ("mnc", "", "Manchu"), ("mni", "", "Manipuri"), ("mno", "", "Manobo languages"),
    ("moh", "", "Mohawk"), ("mon", "mn", "Mongolian"), ("mos", "", "Mossi"), ("mri", "mi", "Māori"), ("msa", "ms", "Malay"),
    ("mul", "", "Multiple languages"), ("mun", "", "Munda languages"), ("mus", "", "Creek"), ("mwl", "", "Mirandese"), ("mwr", "", "Marwari"),
    ("mya", "my", "Burmese"), ("myn", "", "Mayan languages"), ("myv", "", "Erzya"), ("mzn", "", "Mazanderani"), ("nah", "", "Nahuatl languages"),
    ("nai", "", "North American Indian languages"), ("nap", "", "Neapolitan"), ("nau", "na", "Nauru"), ("nav", "nv", "Navajo; Navaho"),
    ("nbl", "nr", "Ndebele, South; South Ndebele"), ("nde", "nd", "North Ndebele"), ("ndo", "ng", "Ndonga"),
    ("nds", "", "Low German; Low Saxon; German, Low; Saxon, Low"), ("nep", "ne", "Nepali"), ("new", "", "Nepal Bhasa; Newari"), ("nia", "", "Nias"),
    ("nic", "", "Niger-Kordofanian languages"), ("niu", "", "Niuean"), ("nld", "nl", "Dutch"), ("nno", "nn", "Norwegian Nynorsk"),
    ("nob", "nb", "Norwegian Bokmål"), ("nog", "", "Nogai"), ("non", "", "Norse, Old"), ("nor", "no", "Norwegian"), ("nqo", "", "N'Ko"),
    ("nso", "", "Pedi; Sepedi; Northern Sotho"), ("nub", "", "Nubian languages"), ("nwc", "", "Classical Newari; Old Newari; Classical Nepal Bhasa"),
    ("nya", "ny", "Chichewa; Chewa; Nyanja"), ("nym", "", "Nyamwezi"), ("nyn", "", "Nyankole"), ("nyo", "", "Nyoro"), ("nzi", "", "Nzima"),
    ("oci", "oc", "Occitan (post 1500)"), ("oji", "oj", "Ojibwa"), ("ori", "or", "Odia"), ("orm", "om", "Oromo"), ("osa", "", "Osage"),
    ("oss", "os", "Ossetic"), ("ota", "", "Turkish, Ottoman (1500-1928)"), ("oto", "", "Otomian languages"), ("paa", "", "Papuan languages"),
    ("pag", "", "Pangasinan"), ("pal", "", "Pahlavi"), ("pam", "", "Pampanga; Kapampangan"), ("pan", "pa", "Punjabi"), ("pap", "", "Papiamento"),
    ("pau", "", "Palauan"), ("pcm", "", "Nigerian Pidgin"), ("peo", "", "Persian, Old (ca.600-400 B.C.)"), ("phi", "", "Philippine languages"),
    ("phn", "", "Phoenician"), ("pli", "pi", "Pali"), ("pol", "pl", "Polish"), ("pon", "", "Pohnpeian"), ("por", "pt", "Portuguese"),
    ("pra", "", "Prakrit languages"), ("pro", "", "Provençal, Old (to 1500); Occitan, Old (to 1500)"), ("pus", "ps", "Pashto"),
    ("que", "qu", "Quechua"), ("raj", "", "Rajasthani"), ("rap", "", "Rapanui"), ("rar", "", "Rarotongan; Cook Islands Maori"),
    ("roa", "", "Romance languages"), ("roh", "rm", "Romansh"), ("rom", "", "Romany"), ("ron", "ro", "Romanian"), ("run", "rn", "Rundi"),
    ("rup", "", "Aromanian; Arumanian; Macedo-Romanian"), ("rus", "ru", "Russian"), ("sad", "", "Sandawe"), ("sag", "sg", "Sango"),
    ("sah", "", "Yakut"), ("sai", "", "South American Indian languages"), ("sal", "", "Salishan languages"), ("sam", "", "Samaritan Aramaic"),
    ("san", "sa", "Sanskrit"), ("sas", "", "Sasak"), ("sat", "", "Santali"), ("scn", "", "Sicilian"), ("sco", "", "Scots"), ("sel", "", "Selkup"),
    ("sem", "", "Semitic languages"), ("sga", "", "Irish, Old (to 900)"), ("sgn", "", "Sign Languages"), ("shn", "", "Shan"), ("sid", "", "Sidamo"),
    ("sin", "si", "Sinhala"), ("sio", "", "Siouan languages"), ("sit", "", "Sino-Tibetan languages"), ("sla", "", "Slavic languages"),
    ("slk", "sk", "Slovak"), ("slv", "sl", "Slovenian"), ("sma", "", "Southern Sami"), ("sme", "se", "Northern Sami"), ("smi", "", "Sami languages"),
    ("smj", "", "Lule Sami"), ("smn", "", "Inari Sami"), ("smo", "sm", "Samoan"), ("sms", "", "Skolt Sami"), ("sna", "sn", "Shona"),
    ("snd", "sd", "Sindhi"), ("snk", "", "Soninke"), ("sog", "", "Sogdian"), ("som", "so", "Somali"), ("son", "", "Songhai languages"),
    ("sot", "st", "Sotho, Southern"), ("spa", "es", "Spanish"), ("sqi", "sq", "Albanian"), ("srd", "sc", "Sardinian"), ("srn", "", "Sranan Tongo"),
    ("srp", "sr", "Serbian"), ("srr", "", "Serer"), ("ssa", "", "Nilo-Saharan languages"), ("ssw", "ss", "Swati"), ("suk", "", "Sukuma"),
    ("sun", "su", "Sundanese"), ("sus", "", "Susu"), ("sux", "", "Sumerian"), ("swa", "sw", "Swahili"), ("swe", "sv", "Swedish"),
    ("syc", "", "Classical Syriac"), ("syr", "", "Syriac"), ("tah", "ty", "Tahitian"), ("tai", "", "Tai languages"), ("tam", "ta", "Tamil"),
    ("tat", "tt", "Tatar"), ("tel", "te", "Telugu"), ("tem", "", "Timne"), ("ter", "", "Tereno"), ("tet", "", "Tetum"), ("tgk", "tg", "Tajik"),
    ("tgl", "tl", "Tagalog"), ("tha", "th", "Thai"), ("tig", "", "Tigre"), ("tir", "ti", "Tigrinya"), ("tiv", "", "Tiv"), ("tkl", "", "Tokelau"),
    ("tlh", "", "Klingon; tlhIngan-Hol"), ("tli", "", "Tlingit"), ("tmh", "", "Tamashek"), ("tog", "", "Tonga (Nyasa)"), ("ton", "to", "Tongan"),
    ("tpi", "", "Tok Pisin"), ("tsi", "", "Tsimshian"), ("tsn", "tn", "Tswana"), ("tso", "ts", "Tsonga"), ("tuk", "tk", "Turkmen"),
    ("tum", "", "Tumbuka"), ("tup", "", "Tupi languages"), ("tur", "tr", "Turkish"), ("tut", "", "Altaic languages"), ("tvl", "", "Tuvalu"),
    ("twi", "tw", "Twi"), ("tyv", "", "Tuvinian"), ("udm", "", "Udmurt"), ("uga", "", "Ugaritic"), ("uig", "ug", "Uyghur"),
    ("ukr", "uk", "Ukrainian"), ("umb", "", "Umbundu"), ("und", "", "Undetermined"), ("urd", "ur", "Urdu"), ("uzb", "uz", "Uzbek"),
    ("vai", "", "Vai"), ("ven", "ve", "Venda"), ("vie", "vi", "Vietnamese"), ("vol", "vo", "Volapük"), ("vot", "", "Votic"),
    ("wak", "", "Wakashan languages"), ("wal", "", "Wolaitta; Wolaytta"), ("war", "", "Waray"), ("was", "", "Washo"),
    ("wen", "", "Sorbian languages"), ("wln", "wa", "Walloon"), ("wol", "wo", "Wolof"), ("xal", "", "Kalmyk; Oirat"), ("xho", "xh", "Xhosa"),
    ("yao", "", "Yao"), ("yap", "", "Yapese"), ("yid", "ji", "Yiddish"), ("yor", "yo", "Yoruba"), ("ypk", "", "Yupik languages"),
    ("yrl", "", "Nheengatu"), ("zap", "", "Zapotec"), ("zbl", "", "Blissymbols; Blissymbolics; Bliss"), ("zen", "", "Zenaga"),
    ("zgh", "", "Standard Moroccan Tamazight"), ("zha", "za", "Zhuang; Chuang"), ("zho", "zh", "Chinese"), ("znd", "", "Zande languages"),
    ("zul", "zu", "Zulu"), ("zun", "", "Zuni"), ("zza", "", "Zaza; Dimili; Dimli; Kirdki; Kirmanjki; Zazaki"),
];

/// The ISO 639-1 languages `LocaleManager` knows, by code, each with the index of its entry in `LANGUAGES`.
#[rustfmt::skip]
static LANGUAGES2: &[(&str, u16)] = &[
    ("aa", 0), ("ab", 1), ("ae", 31), ("af", 8), ("ak", 10), ("am", 15), ("an", 21), ("ar", 19), ("as", 26), ("av", 30), ("ay", 33), ("az", 34),
    ("ba", 37), ("be", 44), ("bg", 62), ("bh", 49), ("bi", 52), ("bm", 39), ("bn", 46), ("bo", 55), ("br", 58), ("bs", 56), ("ca", 67), ("ce", 74),
    ("ch", 72), ("co", 89), ("cr", 93), ("cs", 71), ("cu", 82), ("cv", 83), ("cy", 98), ("da", 100), ("de", 105), ("dv", 108), ("dz", 115),
    ("ee", 126), ("el", 119), ("en", 121), ("eo", 123), ("es", 404), ("et", 124), ("eu", 125), ("fa", 130), ("ff", 143), ("fi", 134), ("fj", 132),
    ("fo", 129), ("fr", 137), ("fy", 142), ("ga", 152), ("gd", 151), ("gl", 153), ("gn", 162), ("gu", 164), ("gv", 154), ("ha", 168), ("he", 170),
    ("hi", 174), ("ho", 177), ("hr", 178), ("ht", 167), ("hu", 180), ("hy", 182), ("hz", 171), ("ia", 191), ("id", 193), ("ie", 189), ("ig", 184),
    ("ii", 186), ("ik", 196), ("in", 193), ("io", 185), ("is", 199), ("it", 200), ("iu", 188), ("iw", 170), ("ja", 203), ("ji", 476), ("jv", 201),
    ("ka", 214), ("kg", 230), ("ki", 224), ("kj", 238), ("kk", 217), ("kl", 209), ("km", 222), ("kn", 211), ("ko", 231), ("kr", 215), ("ks", 213),
    ("ku", 240), ("kv", 229), ("kw", 88), ("ky", 226), ("la", 246), ("lb", 255), ("lg", 258), ("li", 249), ("ln", 250), ("lo", 245), ("lt", 251),
    ("lu", 257), ("lv", 247), ("mg", 282), ("mh", 265), ("mi", 290), ("mk", 280), ("ml", 268), ("mn", 288), ("mr", 271), ("ms", 291), ("mt", 283),
    ("my", 297), ("na", 304), ("nb", 317), ("nd", 307), ("ne", 310), ("ng", 308), ("nl", 315), ("nn", 316), ("no", 320), ("nr", 306), ("nv", 305),
    ("ny", 325), ("oc", 330), ("oj", 331), ("om", 333), ("or", 332), ("os", 335), ("pa", 342), ("pi", 349), ("pl", 350), ("ps", 355), ("pt", 352),
    ("qu", 356), ("rm", 361), ("rn", 364), ("ro", 363), ("ru", 366), ("rw", 225), ("sa", 373), ("sc", 406), ("sd", 398), ("se", 391), ("sg", 368),
    ("si", 384), ("sk", 388), ("sl", 389), ("sm", 395), ("sn", 397), ("so", 401), ("sq", 405), ("sr", 408), ("ss", 411), ("st", 403), ("su", 413),
    ("sv", 417), ("sw", 416), ("ta", 422), ("te", 424), ("tg", 428), ("th", 430), ("ti", 432), ("tk", 444), ("tl", 429), ("tn", 442), ("to", 439),
    ("tr", 447), ("ts", 443), ("tt", 423), ("tw", 450), ("ty", 420), ("ug", 454), ("uk", 455), ("ur", 458), ("uz", 459), ("ve", 461), ("vi", 462),
    ("vo", 463), ("wa", 470), ("wo", 471), ("xh", 473), ("yi", 476), ("yo", 477), ("za", 484), ("zh", 485), ("zu", 487),
];

/// The three-character regions `LocaleManager` knows (ISO 3166-1 alpha-3 and UN M.49), by code: (code, the two-letter code
/// `getRegionAlpha2` gives for it or "", name).
#[rustfmt::skip]
static REGIONS: &[(&str, &str, &str)] = &[
    ("001", "", "World"), ("002", "", "Africa"), ("004", "", "Afghanistan"), ("005", "", "South America"), ("008", "", "Albania"),
    ("009", "", "Oceania"), ("010", "", "Antarctica"), ("011", "", "Western Africa"), ("012", "", "Algeria"), ("013", "", "Central America"),
    ("014", "", "Eastern Africa"), ("015", "", "Northern Africa"), ("016", "", "American Samoa"), ("017", "", "Middle Africa"),
    ("018", "", "Southern Africa"), ("019", "", "Americas"), ("020", "", "Andorra"), ("021", "", "Northern America"), ("024", "", "Angola"),
    ("028", "", "Antigua and Barbuda"), ("029", "", "Caribbean"), ("030", "", "Eastern Asia"), ("031", "", "Azerbaijan"), ("032", "", "Argentina"),
    ("034", "", "Southern Asia"), ("035", "", "South-eastern Asia"), ("036", "", "Australia"), ("039", "", "Southern Europe"),
    ("040", "", "Austria"), ("044", "", "Bahamas"), ("048", "", "Bahrain"), ("050", "", "Bangladesh"), ("051", "", "Armenia"),
    ("052", "", "Barbados"), ("053", "", "Australia and New Zealand"), ("054", "", "Melanesia"), ("056", "", "Belgium"), ("057", "", "Micronesia"),
    ("060", "", "Bermuda"), ("061", "", "Polynesia"), ("064", "", "Bhutan"), ("068", "", "Bolivia (Plurinational State of)"),
    ("070", "", "Bosnia and Herzegovina"), ("072", "", "Botswana"), ("074", "", "Bouvet Island"), ("076", "", "Brazil"), ("084", "", "Belize"),
    ("086", "", "British Indian Ocean Territory"), ("090", "", "Solomon Islands"), ("092", "", "British Virgin Islands"),
    ("096", "", "Brunei Darussalam"), ("100", "", "Bulgaria"), ("104", "", "Myanmar"), ("108", "", "Burundi"), ("112", "", "Belarus"),
    ("116", "", "Cambodia"), ("120", "", "Cameroon"), ("124", "", "Canada"), ("132", "", "Cabo Verde"), ("136", "", "Cayman Islands"),
    ("140", "", "Central African Republic"), ("142", "", "Asia"), ("143", "", "Central Asia"), ("144", "", "Sri Lanka"), ("145", "", "Western Asia"),
    ("148", "", "Chad"), ("150", "", "Europe"), ("151", "", "Eastern Europe"), ("152", "", "Chile"), ("154", "", "Northern Europe"),
    ("155", "", "Western Europe"), ("156", "", "China"), ("162", "", "Christmas Island"), ("166", "", "Cocos (Keeling) Islands"),
    ("170", "", "Colombia"), ("174", "", "Comoros"), ("175", "", "Mayotte"), ("178", "", "Congo"), ("180", "", "Democratic Republic of the Congo"),
    ("184", "", "Cook Islands"), ("188", "", "Costa Rica"), ("191", "", "Croatia"), ("192", "", "Cuba"), ("196", "", "Cyprus"),
    ("202", "", "Sub-Saharan Africa"), ("203", "", "Czechia"), ("204", "", "Benin"), ("208", "", "Denmark"), ("212", "", "Dominica"),
    ("214", "", "Dominican Republic"), ("218", "", "Ecuador"), ("222", "", "El Salvador"), ("226", "", "Equatorial Guinea"), ("231", "", "Ethiopia"),
    ("232", "", "Eritrea"), ("233", "", "Estonia"), ("234", "", "Faroe Islands"), ("238", "", "Falkland Islands (Malvinas)"),
    ("239", "", "South Georgia and the South Sandwich Islands"), ("242", "", "Fiji"), ("246", "", "Finland"), ("248", "", "Åland Islands"),
    ("250", "", "France"), ("254", "", "French Guiana"), ("258", "", "French Polynesia"), ("260", "", "French Southern Territories"),
    ("262", "", "Djibouti"), ("266", "", "Gabon"), ("268", "", "Georgia"), ("270", "", "Gambia"), ("275", "", "State of Palestine"),
    ("276", "", "Germany"), ("288", "", "Ghana"), ("292", "", "Gibraltar"), ("296", "", "Kiribati"), ("300", "", "Greece"), ("304", "", "Greenland"),
    ("308", "", "Grenada"), ("312", "", "Guadeloupe"), ("316", "", "Guam"), ("320", "", "Guatemala"), ("324", "", "Guinea"), ("328", "", "Guyana"),
    ("332", "", "Haiti"), ("334", "", "Heard Island and McDonald Islands"), ("336", "", "Holy See"), ("340", "", "Honduras"),
    ("344", "", "China, Hong Kong Special Administrative Region"), ("348", "", "Hungary"), ("352", "", "Iceland"), ("356", "", "India"),
    ("360", "", "Indonesia"), ("364", "", "Iran (Islamic Republic of)"), ("368", "", "Iraq"), ("372", "", "Ireland"), ("376", "", "Israel"),
    ("380", "", "Italy"), ("384", "", "Côte d’Ivoire"), ("388", "", "Jamaica"), ("392", "", "Japan"), ("398", "", "Kazakhstan"),
    ("400", "", "Jordan"), ("404", "", "Kenya"), ("408", "", "Democratic People's Republic of Korea"), ("410", "", "Republic of Korea"),
    ("414", "", "Kuwait"), ("417", "", "Kyrgyzstan"), ("418", "", "Lao People's Democratic Republic"),
    ("419", "", "Latin America and the Caribbean"), ("422", "", "Lebanon"), ("426", "", "Lesotho"), ("428", "", "Latvia"), ("430", "", "Liberia"),
    ("434", "", "Libya"), ("438", "", "Liechtenstein"), ("440", "", "Lithuania"), ("442", "", "Luxembourg"),
    ("446", "", "China, Macao Special Administrative Region"), ("450", "", "Madagascar"), ("454", "", "Malawi"), ("458", "", "Malaysia"),
    ("462", "", "Maldives"), ("466", "", "Mali"), ("470", "", "Malta"), ("474", "", "Martinique"), ("478", "", "Mauritania"),
    ("480", "", "Mauritius"), ("484", "", "Mexico"), ("492", "", "Monaco"), ("496", "", "Mongolia"), ("498", "", "Republic of Moldova"),
    ("499", "", "Montenegro"), ("500", "", "Montserrat"), ("504", "", "Morocco"), ("508", "", "Mozambique"), ("512", "", "Oman"),
    ("516", "", "Namibia"), ("520", "", "Nauru"), ("524", "", "Nepal"), ("528", "", "Netherlands"), ("531", "", "Curaçao"), ("533", "", "Aruba"),
    ("534", "", "Sint Maarten (Dutch part)"), ("535", "", "Bonaire, Sint Eustatius and Saba"), ("540", "", "New Caledonia"), ("548", "", "Vanuatu"),
    ("554", "", "New Zealand"), ("558", "", "Nicaragua"), ("562", "", "Niger"), ("566", "", "Nigeria"), ("570", "", "Niue"),
    ("574", "", "Norfolk Island"), ("578", "", "Norway"), ("580", "", "Northern Mariana Islands"),
    ("581", "", "United States Minor Outlying Islands"), ("583", "", "Micronesia (Federated States of)"), ("584", "", "Marshall Islands"),
    ("585", "", "Palau"), ("586", "", "Pakistan"), ("591", "", "Panama"), ("598", "", "Papua New Guinea"), ("600", "", "Paraguay"),
    ("604", "", "Peru"), ("608", "", "Philippines"), ("612", "", "Pitcairn"), ("616", "", "Poland"), ("620", "", "Portugal"),
    ("624", "", "Guinea-Bissau"), ("626", "", "Timor-Leste"), ("630", "", "Puerto Rico"), ("634", "", "Qatar"), ("638", "", "Réunion"),
    ("642", "", "Romania"), ("643", "", "Russian Federation"), ("646", "", "Rwanda"), ("652", "", "Saint Barthélemy"), ("654", "", "Saint Helena"),
    ("659", "", "Saint Kitts and Nevis"), ("660", "", "Anguilla"), ("662", "", "Saint Lucia"), ("663", "", "Saint Martin (French Part)"),
    ("666", "", "Saint Pierre and Miquelon"), ("670", "", "Saint Vincent and the Grenadines"), ("674", "", "San Marino"),
    ("678", "", "Sao Tome and Principe"), ("680", "", "Sark"), ("682", "", "Saudi Arabia"), ("686", "", "Senegal"), ("688", "", "Serbia"),
    ("690", "", "Seychelles"), ("694", "", "Sierra Leone"), ("702", "", "Singapore"), ("703", "", "Slovakia"), ("704", "", "Viet Nam"),
    ("705", "", "Slovenia"), ("706", "", "Somalia"), ("710", "", "South Africa"), ("716", "", "Zimbabwe"), ("724", "", "Spain"),
    ("728", "", "South Sudan"), ("729", "", "Sudan"), ("732", "", "Western Sahara"), ("740", "", "Suriname"),
    ("744", "", "Svalbard and Jan Mayen Islands"), ("748", "", "Eswatini"), ("752", "", "Sweden"), ("756", "", "Switzerland"),
    ("760", "", "Syrian Arab Republic"), ("762", "", "Tajikistan"), ("764", "", "Thailand"), ("768", "", "Togo"), ("772", "", "Tokelau"),
    ("776", "", "Tonga"), ("780", "", "Trinidad and Tobago"), ("784", "", "United Arab Emirates"), ("788", "", "Tunisia"), ("792", "", "Türkiye"),
    ("795", "", "Turkmenistan"), ("796", "", "Turks and Caicos Islands"), ("798", "", "Tuvalu"), ("800", "", "Uganda"), ("804", "", "Ukraine"),
    ("807", "", "North Macedonia"), ("818", "", "Egypt"), ("826", "", "United Kingdom of Great Britain and Northern Ireland"),
    ("830", "", "Channel Islands"), ("831", "", "Guernsey"), ("832", "", "Jersey"), ("833", "", "Isle of Man"),
    ("834", "", "United Republic of Tanzania"), ("840", "", "United States of America"), ("850", "", "United States Virgin Islands"),
    ("854", "", "Burkina Faso"), ("858", "", "Uruguay"), ("860", "", "Uzbekistan"), ("862", "", "Venezuela (Bolivarian Republic of)"),
    ("876", "", "Wallis and Futuna Islands"), ("882", "", "Samoa"), ("887", "", "Yemen"), ("894", "", "Zambia"), ("ABW", "AW", "Aruba"),
    ("AFG", "AF", "Afghanistan"), ("AGO", "AO", "Angola"), ("AIA", "AI", "Anguilla"), ("ALA", "AX", "Åland Islands"), ("ALB", "AL", "Albania"),
    ("AND", "AD", "Andorra"), ("ARE", "AE", "United Arab Emirates"), ("ARG", "AR", "Argentina"), ("ARM", "AM", "Armenia"),
    ("ASM", "AS", "American Samoa"), ("ATA", "AQ", "Antarctica"), ("ATF", "TF", "French Southern Territories (the)"),
    ("ATG", "AG", "Antigua & Barbuda"), ("AUS", "AU", "Australia"), ("AUT", "AT", "Austria"), ("AZE", "AZ", "Azerbaijan"), ("BDI", "BI", "Burundi"),
    ("BEL", "BE", "Belgium"), ("BEN", "BJ", "Benin"), ("BES", "BQ", "Caribbean Netherlands"), ("BFA", "BF", "Burkina Faso"),
    ("BGD", "BD", "Bangladesh"), ("BGR", "BG", "Bulgaria"), ("BHR", "BH", "Bahrain"), ("BHS", "BS", "Bahamas"),
    ("BIH", "BA", "Bosnia & Herzegovina"), ("BLM", "BL", "St. Barthélemy"), ("BLR", "BY", "Belarus"), ("BLZ", "BZ", "Belize"),
    ("BMU", "BM", "Bermuda"), ("BOL", "BO", "Bolivia"), ("BRA", "BR", "Brazil"), ("BRB", "BB", "Barbados"), ("BRN", "BN", "Brunei"),
    ("BTN", "BT", "Bhutan"), ("BVT", "BV", "Bouvet Island"), ("BWA", "BW", "Botswana"), ("CAF", "CF", "Central African Republic"),
    ("CAN", "CA", "Canada"), ("CCK", "CC", "Cocos (Keeling) Islands"), ("CHE", "CH", "Switzerland"), ("CHL", "CL", "Chile"), ("CHN", "CN", "China"),
    ("CIV", "CI", "Côte d’Ivoire"), ("CMR", "CM", "Cameroon"), ("COD", "CD", "Congo - Kinshasa"), ("COG", "CG", "Congo - Brazzaville"),
    ("COK", "CK", "Cook Islands"), ("COL", "CO", "Colombia"), ("COM", "KM", "Comoros"), ("CPV", "CV", "Cape Verde"), ("CRI", "CR", "Costa Rica"),
    ("CUB", "CU", "Cuba"), ("CUW", "CW", "Curaçao"), ("CXR", "CX", "Christmas Island"), ("CYM", "KY", "Cayman Islands"), ("CYP", "CY", "Cyprus"),
    ("CZE", "CZ", "Czechia"), ("DEU", "DE", "Germany"), ("DGA", "DG", "Diego Garcia"), ("DJI", "DJ", "Djibouti"), ("DMA", "DM", "Dominica"),
    ("DNK", "DK", "Denmark"), ("DOM", "DO", "Dominican Republic"), ("DZA", "DZ", "Algeria"), ("ECU", "EC", "Ecuador"), ("EGY", "EG", "Egypt"),
    ("ERI", "ER", "Eritrea"), ("ESH", "EH", "Western Sahara"), ("ESP", "ES", "Spain"), ("EST", "EE", "Estonia"), ("ETH", "ET", "Ethiopia"),
    ("FIN", "FI", "Finland"), ("FJI", "FJ", "Fiji"), ("FLK", "FK", "Falkland Islands"), ("FRA", "FR", "France"), ("FRO", "FO", "Faroe Islands"),
    ("FSM", "FM", "Micronesia"), ("GAB", "GA", "Gabon"), ("GBR", "GB", "United Kingdom"), ("GEO", "GE", "Georgia"), ("GGY", "GG", "Guernsey"),
    ("GHA", "GH", "Ghana"), ("GIB", "GI", "Gibraltar"), ("GIN", "GN", "Guinea"), ("GLP", "GP", "Guadeloupe"), ("GMB", "GM", "Gambia"),
    ("GNB", "GW", "Guinea-Bissau"), ("GNQ", "GQ", "Equatorial Guinea"), ("GRC", "GR", "Greece"), ("GRD", "GD", "Grenada"),
    ("GRL", "GL", "Greenland"), ("GTM", "GT", "Guatemala"), ("GUF", "GF", "French Guiana"), ("GUM", "GU", "Guam"), ("GUY", "GY", "Guyana"),
    ("HKG", "HK", "Hong Kong SAR China"), ("HMD", "HM", "Heard Island and McDonald Islands"), ("HND", "HN", "Honduras"), ("HRV", "HR", "Croatia"),
    ("HTI", "HT", "Haiti"), ("HUN", "HU", "Hungary"), ("IDN", "ID", "Indonesia"), ("IMN", "IM", "Isle of Man"), ("IND", "IN", "India"),
    ("IOT", "IO", "British Indian Ocean Territory"), ("IRL", "IE", "Ireland"), ("IRN", "IR", "Iran"), ("IRQ", "IQ", "Iraq"),
    ("ISL", "IS", "Iceland"), ("ISR", "IL", "Israel"), ("ITA", "IT", "Italy"), ("JAM", "JM", "Jamaica"), ("JEY", "JE", "Jersey"),
    ("JOR", "JO", "Jordan"), ("JPN", "JP", "Japan"), ("KAZ", "KZ", "Kazakhstan"), ("KEN", "KE", "Kenya"), ("KGZ", "KG", "Kyrgyzstan"),
    ("KHM", "KH", "Cambodia"), ("KIR", "KI", "Kiribati"), ("KNA", "KN", "St. Kitts & Nevis"), ("KOR", "KR", "South Korea"), ("KWT", "KW", "Kuwait"),
    ("LAO", "LA", "Laos"), ("LBN", "LB", "Lebanon"), ("LBR", "LR", "Liberia"), ("LBY", "LY", "Libya"), ("LCA", "LC", "St. Lucia"),
    ("LIE", "LI", "Liechtenstein"), ("LKA", "LK", "Sri Lanka"), ("LSO", "LS", "Lesotho"), ("LTU", "LT", "Lithuania"), ("LUX", "LU", "Luxembourg"),
    ("LVA", "LV", "Latvia"), ("MAC", "MO", "Macao SAR China"), ("MAF", "MF", "St. Martin"), ("MAR", "MA", "Morocco"), ("MCO", "MC", "Monaco"),
    ("MDA", "MD", "Moldova"), ("MDG", "MG", "Madagascar"), ("MDV", "MV", "Maldives"), ("MEX", "MX", "Mexico"), ("MHL", "MH", "Marshall Islands"),
    ("MKD", "MK", "North Macedonia"), ("MLI", "ML", "Mali"), ("MLT", "MT", "Malta"), ("MMR", "MM", "Myanmar (Burma)"), ("MNE", "ME", "Montenegro"),
    ("MNG", "MN", "Mongolia"), ("MNP", "MP", "Northern Mariana Islands"), ("MOZ", "MZ", "Mozambique"), ("MRT", "MR", "Mauritania"),
    ("MSR", "MS", "Montserrat"), ("MTQ", "MQ", "Martinique"), ("MUS", "MU", "Mauritius"), ("MWI", "MW", "Malawi"), ("MYS", "MY", "Malaysia"),
    ("MYT", "YT", "Mayotte"), ("NAM", "NA", "Namibia"), ("NCL", "NC", "New Caledonia"), ("NER", "NE", "Niger"), ("NFK", "NF", "Norfolk Island"),
    ("NGA", "NG", "Nigeria"), ("NIC", "NI", "Nicaragua"), ("NIU", "NU", "Niue"), ("NLD", "NL", "Netherlands"), ("NOR", "NO", "Norway"),
    ("NPL", "NP", "Nepal"), ("NRU", "NR", "Nauru"), ("NZL", "NZ", "New Zealand"), ("OMN", "OM", "Oman"), ("PAK", "PK", "Pakistan"),
    ("PAN", "PA", "Panama"), ("PCN", "PN", "Pitcairn Islands"), ("PER", "PE", "Peru"), ("PHL", "PH", "Philippines"), ("PLW", "PW", "Palau"),
    ("PNG", "PG", "Papua New Guinea"), ("POL", "PL", "Poland"), ("PRI", "PR", "Puerto Rico"), ("PRK", "KP", "North Korea"),
    ("PRT", "PT", "Portugal"), ("PRY", "PY", "Paraguay"), ("PSE", "PS", "Palestinian Territories"), ("PYF", "PF", "French Polynesia"),
    ("QAT", "QA", "Qatar"), ("REU", "RE", "Réunion"), ("ROU", "RO", "Romania"), ("RUS", "RU", "Russia"), ("RWA", "RW", "Rwanda"),
    ("SAU", "SA", "Saudi Arabia"), ("SDN", "SD", "Sudan"), ("SEN", "SN", "Senegal"), ("SGP", "SG", "Singapore"),
    ("SGS", "GS", "South Georgia and the South Sandwich Islands"), ("SHN", "SH", "St. Helena"), ("SJM", "SJ", "Svalbard & Jan Mayen"),
    ("SLB", "SB", "Solomon Islands"), ("SLE", "SL", "Sierra Leone"), ("SLV", "SV", "El Salvador"), ("SMR", "SM", "San Marino"),
    ("SOM", "SO", "Somalia"), ("SPM", "PM", "St. Pierre & Miquelon"), ("SRB", "RS", "Serbia"), ("SSD", "SS", "South Sudan"),
    ("STP", "ST", "São Tomé & Príncipe"), ("SUR", "SR", "Suriname"), ("SVK", "SK", "Slovakia"), ("SVN", "SI", "Slovenia"), ("SWE", "SE", "Sweden"),
    ("SWZ", "SZ", "Eswatini"), ("SXM", "SX", "Sint Maarten"), ("SYC", "SC", "Seychelles"), ("SYR", "SY", "Syria"),
    ("TCA", "TC", "Turks & Caicos Islands"), ("TCD", "TD", "Chad"), ("TGO", "TG", "Togo"), ("THA", "TH", "Thailand"), ("TJK", "TJ", "Tajikistan"),
    ("TKL", "TK", "Tokelau"), ("TKM", "TM", "Turkmenistan"), ("TLS", "TL", "Timor-Leste"), ("TON", "TO", "Tonga"),
    ("TTO", "TT", "Trinidad & Tobago"), ("TUN", "TN", "Tunisia"), ("TUR", "TR", "Turkey"), ("TUV", "TV", "Tuvalu"), ("TWN", "TW", "Taiwan"),
    ("TZA", "TZ", "Tanzania"), ("UGA", "UG", "Uganda"), ("UKR", "UA", "Ukraine"), ("UMI", "UM", "U.S. Outlying Islands"), ("URY", "UY", "Uruguay"),
    ("USA", "US", "United States"), ("UZB", "UZ", "Uzbekistan"), ("VAT", "VA", "Vatican City"), ("VCT", "VC", "St. Vincent & Grenadines"),
    ("VEN", "VE", "Venezuela"), ("VGB", "VG", "British Virgin Islands"), ("VIR", "VI", "U.S. Virgin Islands"), ("VNM", "VN", "Vietnam"),
    ("VUT", "VU", "Vanuatu"), ("WLF", "WF", "Wallis & Futuna"), ("WSM", "WS", "Samoa"), ("XEA", "EA", "Ceuta & Melilla"),
    ("XIC", "IC", "Canary Islands"), ("XKK", "XK", "Kosovo"), ("YEM", "YE", "Yemen"), ("ZAF", "ZA", "South Africa"), ("ZMB", "ZM", "Zambia"),
    ("ZWE", "ZW", "Zimbabwe"),
];

/// The ISO 3166-1 alpha-2 regions `LocaleManager` knows, by code, each with the index of its entry in `REGIONS`.
#[rustfmt::skip]
static REGIONS2: &[(&str, u16)] = &[
    ("AD", 286), ("AE", 287), ("AF", 281), ("AG", 293), ("AI", 283), ("AL", 285), ("AM", 289), ("AO", 282), ("AQ", 291), ("AR", 288), ("AS", 290),
    ("AT", 295), ("AU", 294), ("AW", 280), ("AX", 284), ("AZ", 296), ("BA", 306), ("BB", 313), ("BD", 302), ("BE", 298), ("BF", 301), ("BG", 303),
    ("BH", 304), ("BI", 297), ("BJ", 299), ("BL", 307), ("BM", 310), ("BN", 314), ("BO", 311), ("BQ", 300), ("BR", 312), ("BS", 305), ("BT", 315),
    ("BV", 316), ("BW", 317), ("BY", 308), ("BZ", 309), ("CA", 319), ("CC", 320), ("CD", 326), ("CF", 318), ("CG", 327), ("CH", 321), ("CI", 324),
    ("CK", 328), ("CL", 322), ("CM", 325), ("CN", 323), ("CO", 329), ("CR", 332), ("CU", 333), ("CV", 331), ("CW", 334), ("CX", 335), ("CY", 337),
    ("CZ", 338), ("DE", 339), ("DG", 340), ("DJ", 341), ("DK", 343), ("DM", 342), ("DO", 344), ("DZ", 345), ("EA", 526), ("EC", 346), ("EE", 351),
    ("EG", 347), ("EH", 349), ("ER", 348), ("ES", 350), ("ET", 352), ("FI", 353), ("FJ", 354), ("FK", 355), ("FM", 358), ("FO", 357), ("FR", 356),
    ("GA", 359), ("GB", 360), ("GD", 371), ("GE", 361), ("GF", 374), ("GG", 362), ("GH", 363), ("GI", 364), ("GL", 372), ("GM", 367), ("GN", 365),
    ("GP", 366), ("GQ", 369), ("GR", 370), ("GS", 476), ("GT", 373), ("GU", 375), ("GW", 368), ("GY", 376), ("HK", 377), ("HM", 378), ("HN", 379),
    ("HR", 380), ("HT", 381), ("HU", 382), ("IC", 527), ("ID", 383), ("IE", 387), ("IL", 391), ("IM", 384), ("IN", 385), ("IO", 386), ("IQ", 389),
    ("IR", 388), ("IS", 390), ("IT", 392), ("JE", 394), ("JM", 393), ("JO", 395), ("JP", 396), ("KE", 398), ("KG", 399), ("KH", 400), ("KI", 401),
    ("KM", 330), ("KN", 402), ("KP", 462), ("KR", 403), ("KW", 404), ("KY", 336), ("KZ", 397), ("LA", 405), ("LB", 406), ("LC", 409), ("LI", 410),
    ("LK", 411), ("LR", 407), ("LS", 412), ("LT", 413), ("LU", 414), ("LV", 415), ("LY", 408), ("MA", 418), ("MC", 419), ("MD", 420), ("ME", 429),
    ("MF", 417), ("MG", 421), ("MH", 424), ("MK", 425), ("ML", 426), ("MM", 428), ("MN", 430), ("MO", 416), ("MP", 431), ("MQ", 435), ("MR", 433),
    ("MS", 434), ("MT", 427), ("MU", 436), ("MV", 422), ("MW", 437), ("MX", 423), ("MY", 438), ("MZ", 432), ("NA", 440), ("NC", 441), ("NE", 442),
    ("NF", 443), ("NG", 444), ("NI", 445), ("NL", 447), ("NO", 448), ("NP", 449), ("NR", 450), ("NU", 446), ("NZ", 451), ("OM", 452), ("PA", 454),
    ("PE", 456), ("PF", 466), ("PG", 459), ("PH", 457), ("PK", 453), ("PL", 460), ("PM", 484), ("PN", 455), ("PR", 461), ("PS", 465), ("PT", 463),
    ("PW", 458), ("PY", 464), ("QA", 467), ("RE", 468), ("RO", 469), ("RS", 485), ("RU", 470), ("RW", 471), ("SA", 472), ("SB", 479), ("SC", 494),
    ("SD", 473), ("SE", 491), ("SG", 475), ("SH", 477), ("SI", 490), ("SJ", 478), ("SK", 489), ("SL", 480), ("SM", 482), ("SN", 474), ("SO", 483),
    ("SR", 488), ("SS", 486), ("ST", 487), ("SV", 481), ("SX", 493), ("SY", 495), ("SZ", 492), ("TC", 496), ("TD", 497), ("TF", 292), ("TG", 498),
    ("TH", 499), ("TJ", 500), ("TK", 501), ("TL", 503), ("TM", 502), ("TN", 506), ("TO", 504), ("TR", 507), ("TT", 505), ("TV", 508), ("TW", 509),
    ("TZ", 510), ("UA", 512), ("UG", 511), ("UM", 513), ("US", 515), ("UY", 514), ("UZ", 516), ("VA", 517), ("VC", 518), ("VE", 519), ("VG", 520),
    ("VI", 521), ("VN", 522), ("VU", 523), ("WF", 524), ("WS", 525), ("XK", 528), ("YE", 529), ("YT", 439), ("ZA", 530), ("ZM", 531), ("ZW", 532),
];

/// The regions a language is usually spoken in (`LocaleManager.getRelevantRegions`), by ISO 639-2 code, in the order `LocaleManager`
/// lists them, and the region `getDefaultLanguageRegion` gives.
#[rustfmt::skip]
static LANGUAGE_REGIONS: &[(&str, &str, &str)] = &[
    ("afr", "NA", "NA,ZA"),
    ("ara", "AE", "AE,BH,KM,DJ,DZ,EG,ER,EH,IQ,IL,JO,KW,LB,LY,MA,MR,OM,PS,QA,SA,SD,SO,SS,SY,TD,TN,YE"),
    ("ben", "BD", "BD,IN"),
    ("bod", "CN", "CN,IN"),
    ("cat", "AD", "AD,ES,FR,IT"),
    ("dan", "DK", "DK,GL"),
    ("deu", "DE", "DE,AT,BE,CH,IT,LI,LU"),
    ("ell", "CY", "CY,GR"),
    ("eng", "AI", "AI,AE,AS,AG,AU,AT,BI,BE,BS,BZ,BM,BB,BW,CA,CC,CH,CM,CK,CX,KY,CY,DE,DG,DM,DK,ER,FI,FJ,FK,FM,GB,GG,GH,GI,GM,GD,GU,GY,HK,IM,IN,IO,IE,IL,JM,JE,KE,KI,KN,LR,LC,LS,MO,MG,MV,MH,MT,MP,MS,MU,MW,MY,NA,NF,NG,NU,NL,NR,NZ,PK,PN,PH,PW,PG,PR,RW,SD,SG,SH,SB,SL,SS,SI,SE,SZ,SX,SC,TC,TK,TO,TT,TV,TZ,UG,UM,US,VC,VG,VI,VU,WS,ZA,ZM,ZW"),
    ("ewe", "GH", "GH,TG"),
    ("fao", "DK", "DK,FO"),
    ("fas", "AF", "AF,IR"),
    ("fra", "FR", "FR,BI,BE,BJ,BF,BL,CF,CA,CH,CI,CM,CD,CG,KM,DJ,DZ,GA,GN,GP,GQ,GF,HT,LU,MF,MA,MC,MG,ML,MR,MQ,MU,YT,NC,NE,PF,RE,RW,SN,PM,SC,SY,TD,TG,TN,VU,WF"),
    ("ful", "BF", "BF,CM,GH,GN,GM,GW,LR,MR,NE,NG,SN,SL"),
    ("gle", "GB", "GB,IE"),
    ("hau", "GH", "GH,NE,NG"),
    ("hrv", "HR", "HR,BA"),
    ("ita", "IT", "IT,CH,SM,VA"),
    ("kor", "KR", "KR,KP"),
    ("lin", "AO", "AO,CF,CD,CG"),
    ("lrc", "IR", "IR,IQ"),
    ("msa", "BN", "BN,ID,MY,SG"),
    ("nep", "IN", "IN,NP"),
    ("nld", "NL", "NL,AW,BE,BQ,CW,SR,SX"),
    ("nob", "NO", "NO,SJ"),
    ("orm", "ET", "ET,KE"),
    ("oss", "GE", "GE,RU"),
    ("pan", "IN", "IN,PK"),
    ("por", "AO", "AO,BR,CH,CV,GW,GQ,LU,MO,MZ,PT,ST,TL"),
    ("pus", "AF", "AF,PK"),
    ("que", "BO", "BO,EC,PE"),
    ("ron", "MD", "MD,RO"),
    ("rus", "RU", "RU,BY,KZ,KG,MD,UA"),
    ("sme", "FI", "FI,NO,SE"),
    ("snd", "IN", "IN,PK"),
    ("som", "SO", "SO,DJ,ET,KE"),
    ("spa", "AR", "AR,BZ,BO,BR,CL,CO,CR,CU,DO,EC,ES,GQ,GT,HN,MX,NI,PA,PE,PH,PR,PY,SV,UY,US,VE,EA,IC"),
    ("sqi", "AL", "AL,MK,XK"),
    ("srp", "BA", "BA,ME,RS,XK"),
    ("swa", "CD", "CD,KE,TZ,UG"),
    ("swe", "SE", "SE,AX,FI"),
    ("tam", "IN", "IN,LK,MY,SG"),
    ("tir", "ER", "ER,ET"),
    ("tur", "TR", "TR,CY"),
    ("urd", "IN", "IN,PK"),
    ("uzb", "UZ", "UZ,AF"),
    ("yor", "BJ", "BJ,NG"),
    ("yrl", "BR", "BR,CO,VE"),
    ("zho", "CN", "CN,HK,MO,SG,TW"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// (language, region, folder segment, has other qualifiers) of a folder name, as sdk-common's
    /// `FolderConfiguration.getConfigForFolder` gave them when run on the same names.
    fn config(folder: &str) -> Option<(String, String, String, bool)> {
        let c = folder_config(folder)?;
        Some(match &c.locale {
            Some(l) => (l.language.to_string(), l.region.as_deref().unwrap_or("").to_string(), l.full(), c.others),
            None => (String::new(), String::new(), String::new(), c.others),
        })
    }

    fn some(language: &str, region: &str, full: &str, others: bool) -> Option<(String, String, String, bool)> {
        Some((language.to_string(), region.to_string(), full.to_string(), others))
    }

    #[test]
    fn folder_configurations() {
        assert_eq!(config("values"), some("", "", "", false));
        assert_eq!(config("values-en"), some("en", "", "en", false));
        assert_eq!(config("values-en-rUS"), some("en", "US", "en-rUS", false));
        // The region is whatever follows an `r`, in any case.
        assert_eq!(config("values-EN-rus"), some("en", "US", "en-rUS", false));
        assert_eq!(config("values-en-r419"), some("en", "419", "en-r419", false));
        assert_eq!(config("values-fil"), some("fil", "", "fil", false));
        assert_eq!(config("values-foo"), some("foo", "", "foo", false));
        assert_eq!(config("values-mcc310-mnc004-en-rUS-land"), some("en", "US", "en-rUS", true));
        assert_eq!(config("values-night"), some("", "", "", true));
        assert_eq!(config("values-car"), some("", "", "", true));
        assert_eq!(config("values-v36.1"), some("", "", "", true));
        assert_eq!(config("values-b+sr+Latn"), some("sr", "", "b+sr+Latn", false));
        assert_eq!(config("values-b+sr+latn+rs"), some("sr", "RS", "b+sr+Latn+RS", false));
        assert_eq!(config("values-b+sr+Latn-rUS"), some("sr", "US", "sr-rUS", false));
        assert_eq!(config("values-b+EN+us"), some("en", "US", "en-rUS", false));
        assert_eq!(config("values-b+en+US+"), some("en", "US", "en-rUS", false));
        assert_eq!(config("values-b+es+419"), some("es", "419", "b+es+419", false));
        // A three-letter region is left in lower case.
        assert_eq!(config("values-b+nl+ABW"), some("nl", "abw", "b+nl+abw", false));
        assert_eq!(config("values-b+en+a+us"), some("en", "", "b+en+a+us", false));
        assert_eq!(config("values-widecg-highdr"), some("", "", "", true));
        assert_eq!(config("values-highdr-widecg"), None);
        assert_eq!(config("values-en-highdr-widecg"), None);
        assert_eq!(config("values-en-foo"), None);
        assert_eq!(config("values-nl-rABW"), None);
        assert_eq!(config("values-v21-en"), None);
        assert_eq!(config("values-EN-ruSA"), None);
        assert_eq!(config("values-sw99999999999dp"), None);
        assert_eq!(config("values--en"), None);
        assert_eq!(config("values-en-"), None);
    }

    /// The table `translation.rs` checked its own parser against (sdk-common 32.6.0): whether a
    /// name is a configuration, and the language of its locale. This parser must agree.
    #[test]
    fn translation_folders() {
        let cases: &[(&str, bool, Option<&str>)] = &[
            ("values", true, None),
            ("values-fr", true, Some("fr")),
            ("values-fr-rCA", true, Some("fr")),
            ("values-fr-r419", true, Some("fr")),
            ("values-EN", true, Some("en")),
            ("values-fil", true, Some("fil")),
            ("values-car", true, None),
            ("values-b+sr+Latn", true, Some("sr")),
            ("values-b+zh+Hans+CN", true, Some("zh")),
            ("values-b+e", false, None),
            ("values-b+12", true, Some("12")),
            ("values-mcc310-mnc004-en", true, Some("en")),
            ("values-mnc004-mcc310", false, None),
            ("values-en-land", true, Some("en")),
            ("values-land-en", false, None),
            ("values-land", true, None),
            ("values-night", true, None),
            ("values-v21", true, None),
            ("values-v36.1", true, None),
            ("values-hdpi", true, None),
            ("values-hdpi-v21", true, None),
            ("values-v21-hdpi", false, None),
            ("values-240dpi", true, None),
            ("values-sw600dp", true, None),
            ("values-sw600dp-v21", true, None),
            ("values-widecg-highdr", true, None),
            ("values-highdr-widecg", false, None),
            ("values-highdr-lowdr", false, None),
            ("values-en--land", false, None),
            ("values-", false, None),
            ("values-foo", true, Some("foo")),
            ("values-__", false, None),
            ("values-v99999999999", false, None),
            ("values-1024x768", true, None),
            ("values-en-feminine", true, Some("en")),
            ("values-feminine-en", false, None),
            ("values-en-rUS-rUS", false, None),
            ("values-rUS", true, Some("rus")),
            ("values-b+en-rUS", true, Some("en")),
            ("values-en-b+sr+Latn", false, None),
        ];
        for &(folder, valid, lang) in cases {
            let cfg = folder_config(folder);
            assert_eq!(cfg.is_some(), valid, "{folder}");
            let got = cfg.as_ref().and_then(|c| c.locale.as_ref()).map(|l| l.language.to_string());
            assert_eq!(got.as_deref(), lang, "{folder}");
        }
    }

    #[test]
    fn suggestions() {
        assert_eq!(suggest_bcp47_correction("values-en-foo").as_deref(), Some("b+en"));
        assert_eq!(suggest_bcp47_correction("values-nl-rABW").as_deref(), Some("b+nl+AW"));
        assert_eq!(suggest_bcp47_correction("values-en-419").as_deref(), Some("b+en+419"));
        assert_eq!(suggest_bcp47_correction("values-eng-usa").as_deref(), Some("b+en+US"));
        assert_eq!(suggest_bcp47_correction("values-v21-en").as_deref(), Some("b+en"));
        assert_eq!(suggest_bcp47_correction("values-car-foo"), None);
        assert_eq!(suggest_bcp47_correction("values-v21-night"), None);
    }
}
