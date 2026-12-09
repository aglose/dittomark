//! lint's `LocaleConfigDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LocaleConfigDetector.kt`.
//! Issues:
//! - UnusedTranslation: Unused Translation (xml-cross)
//!
//! An `android:localeConfig="@xml/name"` attribute (in the manifest, or in a file of an `xml`
//! folder) is checked against each file that defines `xml/name` in the same module: every
//! language of the module's resources (`getStringLocales`) that the file's
//! `android:name` attributes do not name (the part before a `-`) is reported at the attribute's
//! value, once per such file and per locale (`es` and `es-rMX` are two). Every resource counts,
//! not only strings (see `resource_locales`). The resources are the
//! module's own (lint's `PROJECT_ONLY`, as in a Gradle build's analysis); in lint's command-line
//! layout, the whole project's. A file that names no language is skipped, as lint does.

use super::locale_folder::{folder_config, language_name, qualifier_config, Locale};
use crate::rules::android::split_folder;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNUSED_TRANSLATION: RuleMeta = RuleMeta {
    id: "UnusedTranslation",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNUSED_TRANSLATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An `android:localeConfig` naming a project `xml` resource, noted at its element: `a` the
/// resource's name, `n` lint's line (high half) and column of the value.
const LOCALE_CONFIG: u16 = 1;
/// A file of an `xml` folder that names languages: `a` its resource name, `b` the languages
/// (`android:name` values up to a `-`), each followed by a `\n`.
const LANGUAGES: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Xml]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["localeConfig"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
            return;
        }
        let value = f.value(a);
        let Some(url) = parse_ref(&value) else { return };
        if url.ty != b"xml" || url.is_framework() || url.theme {
            return;
        }
        let (line, col) = f.value_line_col(a);
        out.fact(LOCALE_CONFIG, e, a.value_start, url.name, b"", b"", (line as u64) << 32 | col as u64);
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    /// `getConfigLanguages`: every start tag's `android:name`, up to its first `-`.
    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        // Only resources count: files of an `xml` folder whose qualifiers are valid.
        if f.kind != XmlKind::Xml || folder_config(f.folder()).is_none() {
            return;
        }
        let mut languages: Vec<u8> = Vec::new();
        for e in f.elems() {
            let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { continue };
            let name = f.value(a);
            if name.is_empty() {
                continue;
            }
            let language = name.iter().position(|&b| b == b'-').map_or(&name[..], |i| &name[..i]);
            languages.extend_from_slice(language);
            languages.push(b'\n');
        }
        if languages.is_empty() {
            return;
        }
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        out.fact(LANGUAGES, u32::MAX, 0, resource_name(file_name).as_bytes(), &languages, b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let refs = p.own(LOCALE_CONFIG);
        if refs.is_empty() {
            return;
        }
        let configs = p.own(LANGUAGES);
        for r in refs {
            if out.suppressed_at(&UNUSED_TRANSLATION, r) {
                continue;
            }
            let module = p.module(r.file);
            let name = p.s(r.a);
            let mut locales: Option<Vec<(String, String)>> = None;
            for config in configs.iter().filter(|c| p.module(c.file) == module && p.s(c.a) == name) {
                let locales = locales.get_or_insert_with(|| resource_locales(p, module));
                let declared = p.s(config.b);
                for (_, language) in locales.iter() {
                    if declared.split(|&b| b == b'\n').any(|d| d == language.as_bytes()) {
                        continue;
                    }
                    let desc = match language_name(language) {
                        Some(full) => format!("{language} ({full})"),
                        None => language.clone(),
                    };
                    out.report_at(
                        &UNUSED_TRANSLATION,
                        r.file,
                        (r.n >> 32) as u32,
                        r.n as u32,
                        format!("The language `{desc}` is present in this project, but not declared in the `localeConfig` resource"),
                    );
                }
            }
        }
    }
}

/// `getStringLocales()` of a module: the distinct locales (by folder segment) of its resources,
/// with each one's language. Quirk: the function means to visit only strings and plurals, but it
/// hands the repository a new visitor (`accept { visitor.visit(it) }`) whose
/// `shouldVisitResourceType` is the default, true: every resource counts, a colour in
/// `values-ja` or a drawable in `drawable-ja` too.
fn resource_locales(p: &Project, module: u32) -> Vec<(String, String)> {
    let mut locales: Vec<(String, String)> = Vec::new();
    let mut add = |config: &str| {
        let Some(locale) = qualifier_config(config).and_then(|c| c.locale) else { return };
        let key = locale_key(config, &locale);
        if !locales.iter().any(|(s, _)| *s == key) {
            locales.push((key, locale.language.to_string()));
        }
    };
    // The items of `values` folders.
    for def in p.core(core::RES_DEF) {
        if def.n & res_flags::FILE == 0 && p.files[def.file as usize].kind == FileKind::Xml(XmlKind::Values) && p.module(def.file) == module {
            add(p.str(def.c));
        }
    }
    // Files of the other resource folders, each a resource whatever it holds (an XML file that
    // does not parse too): every file of a folder of a known type other than `values`, unless it
    // is hidden (`.DS_Store`). A file in a `values` folder is not a resource.
    for (file, sf) in p.files.iter().enumerate() {
        let file = file as u32;
        if !matches!(sf.kind, FileKind::Asset | FileKind::Xml(_)) || matches!(sf.kind, FileKind::Xml(XmlKind::Values | XmlKind::Manifest)) || p.module(file) != module {
            continue;
        }
        let Some(dir) = p.dir_of(file) else { continue };
        let (name, folder) = (sf.rel.rsplit('/').next().unwrap_or(""), p.path(dir).rsplit('/').next().unwrap_or(""));
        let (ty, config) = split_folder(folder);
        if name.starts_with('.')
            || !matches!(ty, "anim" | "animator" | "color" | "drawable" | "font" | "interpolator" | "layout" | "menu" | "mipmap" | "navigation" | "raw" | "transition" | "xml")
        {
            continue;
        }
        add(config);
    }
    locales.sort();
    locales
}

/// What tells two folders' `LocaleQualifier`s apart: lint keeps them in a `TreeSet`, ordered by
/// `toString()`, the normalised segment (`getFull()`). That is `language` or `language-rREGION`
/// where the locale can be written so, whichever way it is (`en-rUS`, `en-rus` and `b+en+US` are
/// one locale), else the `b+` segment with its case normalised (`b+es+419`, `b+sr+Latn`: compared
/// here in lower case, which tells apart the same ones).
fn locale_key(config: &str, locale: &Locale) -> String {
    let bcp47 = config.split('-').find(|s| s.len() >= 2 && s.as_bytes()[1] == b'+' && s.as_bytes()[0].eq_ignore_ascii_case(&b'b'));
    if let Some(segment) = bcp47 {
        // `LocaleQualifier.parseBcp47`: a third part of one or two letters is a region (or
        // nothing); a script, a three-character region, a variant or more parts keep the `b+` form.
        let parts = segment.split('+').count();
        let simple = parts == 2 || (parts == 3 && segment.rsplit('+').next().is_some_and(|last| last.len() <= 2));
        if !simple {
            return segment.to_ascii_lowercase();
        }
    }
    match &locale.region {
        Some(region) => format!("{}-r{}", locale.language, region).to_ascii_lowercase(),
        None => locale.language.to_ascii_lowercase(),
    }
}
