//! lint's `TranslationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TranslationDetector.kt`.
//! Issues:
//! - ExtraTranslation: a string (or string array) defined only in non-default folders
//! - MissingTranslation: a string or plural not translated to every language of the module
//! - MissingDefaultResource: any other resource defined only in non-default folders
//! - Untranslatable: a `translatable="false"` string that is translated anyway
//!
//! The detector runs in lint's batch mode, in two passes over a module's resource folders. The
//! first collects, in the order the folders and files are visited: the names each resource type
//! has in default folders and in the others, the languages of the `values` folders, which
//! languages each string is translated to, and which strings are not translatable. The second
//! reports. Here each file notes its resources as facts while it goes by, and `finish` replays the
//! first pass over them in lint's visiting order (`Project::lint_rank`: each resource folder,
//! empty or not, before its files) before reporting.
//!
//! What lint does that is easy to take for a mistake, and is reproduced:
//! - A folder is a default folder when its qualifiers are only a density and/or a version
//!   (`values-v21`, `drawable-hdpi`); everything else, valid configuration or not, is not.
//! - Every `values` folder lint visits counts its language, also one that is empty or holds
//!   only files lint cannot parse (`checkFolder` comes before, and without, the files).
//! - A string counts as translated to *n* languages by the size of the set of languages it was
//!   seen in, and that set also holds the "language" of folders without one (`values-land` adds
//!   the empty language) and of `tools:locale`. A string is missing translations only if that
//!   size is below the number of languages of the module, so a copy in `values-land` hides one
//!   missing translation.
//! - The languages in the message are in the iteration order of a `java.util.HashSet<String>`.
//! - `Untranslatable` is reported only in folders whose name has a two-letter language or a
//!   `b+` locale (`getLocaleAndRegion`): never in `values-fil`. Suppressing `ExtraTranslation`,
//!   its former id, suppresses it too (the detector asks `isSuppressed(EXTRA)` itself).
//! - A translation of a string that is non-translatable "elsewhere" is reported only if the
//!   `translatable="false"` declaration was visited first.
//! - A file whose root says `translatable="false"`, or named `donottranslate*` or
//!   `analytics.xml`, is skipped entirely: it defines no base names either.
//! - Without a `name` attribute, an XML file that is a resource is reported at its root tag: at
//!   the `<` if the whole element is on one line, else at the tag's name.
//! - lint makes its second pass when a string lacks translations (and `MissingTranslation` is
//!   on) or a resource lacks a default. A file that reports on its own in either pass (a folder
//!   marked non-translatable, an element without a name) is reported twice then.
//! - Each of those two conditions asks for the second pass separately, and lint's driver then
//!   lists the detector twice among the binary-resource scanners (the XML scanners go through a
//!   set): a non-XML file without a default is reported twice when both hold.
//!
//! What lint knows from the build and dittomark does not: the variant's `resourceConfigurations`
//! (lint then only asks for those languages), and which source sets belong to the variant it
//! analyses (here every `res` folder of a module's non-test source sets is taken together).

use crate::engine::FileKind;
use crate::rules::prelude::*;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static EXTRA_TRANSLATION: RuleMeta = RuleMeta {
    id: "ExtraTranslation",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_TRANSLATION: RuleMeta = RuleMeta {
    id: "MissingTranslation",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_DEFAULT_RESOURCE: RuleMeta = RuleMeta {
    id: "MissingDefaultResource",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static UNTRANSLATABLE: RuleMeta = RuleMeta {
    id: "Untranslatable",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXTRA_TRANSLATION, &MISSING_TRANSLATION, &MISSING_DEFAULT_RESOURCE, &UNTRANSLATABLE];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The resource folder types the detector visits: all of them (dittomark's `Other` is a folder lint
/// does not take for a resource folder).
static KINDS: &[XmlKind] = &[
    XmlKind::Layout,
    XmlKind::Values,
    XmlKind::Drawable,
    XmlKind::Mipmap,
    XmlKind::Menu,
    XmlKind::Xml,
    XmlKind::Navigation,
    XmlKind::Color,
    XmlKind::Anim,
    XmlKind::Animator,
    XmlKind::Transition,
    XmlKind::Font,
    XmlKind::Raw,
    XmlKind::Interpolator,
];

// --- facts ------------------------------------------------------------------------------------

/// A resource XML file was visited. For a values file `a` is its `tools:locale`. For a file that
/// is itself a resource (`layout-land/main.xml`) the fact is placed where lint reports it.
const FILE: u16 = 1;
/// A values file defines a resource: `a` its type, `b` its name as a field of `R`.
const DEF: u16 = 2;
/// Something a file reports on its own in every pass lint makes over the module: `a` the
/// message, `n` one of `UNTRANSLATABLE_FOLDER`, `MISSING_NAME`.
const AGAIN: u16 = 3;
/// A string marked `translatable="false"` in a translated folder (reported in the first pass
/// only): `a` the message.
const LOCAL: u16 = 4;

/// `FILE`: a values file whose `<resources>` are read.
const VALUES: u64 = 1;
/// `FILE`: the file is a resource by its name.
const RESOURCE: u64 = 2;
/// `DEF`: a string or a plural.
const STR: u64 = 1;
/// `DEF`: has a `translatable` attribute that is not `true`.
const NOT_TRANSLATABLE: u64 = 2;
/// `DEF`: written as `<string-array>`.
const STRING_ARRAY: u64 = 4;
/// `AGAIN`: a non-translatable folder in a translated one (`Untranslatable`).
const UNTRANSLATABLE_FOLDER: u64 = 1;
/// `AGAIN`: an element without a `name` (`MissingTranslation`).
const MISSING_NAME: u64 = 0;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        KINDS
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        let folder = f.folder();
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        // The file is noted whatever it holds: lint visits it in its folder.
        if file_name.starts_with("donottranslate") || file_name == "analytics.xml" {
            out.fact(FILE, root, 0, b"", b"", b"", 0);
            return;
        }
        // `getAttributeNode("translatable")`: by its name as written, the DOM's value.
        if let Some(t) = f.attr(root, b"translatable") {
            if f.value(t).as_ref() == b"false" {
                if folder != "values" && has_locale_and_region(folder) {
                    if let Some(lang) = folder_language(folder) {
                        let msg = format!(
                            "This resource folder is marked as non-translatable yet is in a translated resource folder ({})",
                            describe(lang.as_str())
                        );
                        out.fact(AGAIN, root, t.name_start, msg.as_bytes(), b"", b"", UNTRANSLATABLE_FOLDER);
                    }
                }
                out.fact(FILE, root, 0, b"", b"", b"", 0);
                return;
            }
        }
        if f.kind != XmlKind::Values {
            if f.kind == XmlKind::Mipmap {
                out.fact(FILE, root, 0, b"", b"", b"", 0);
                return;
            }
            // `getElementLocation(root, attribute = "name")`: the attribute; without one, the
            // element as `getElementLocation(root)` places it.
            let at = match f.attr(root, b"name") {
                Some(a) => a.name_start,
                None => f.element_location(root),
            };
            out.fact(FILE, root, at, b"", b"", b"", RESOURCE);
            return;
        }
        if f.name(root) != b"resources" {
            out.fact(FILE, root, 0, b"", b"", b"", 0);
            return;
        }
        // `getAttributeNS(TOOLS_URI, "locale")`, whatever prefix the file binds it to.
        let locale = f.tools_attr(root, b"locale").map(|a| (a, f.value(a))).filter(|(_, v)| !is_blank(v));
        if let Some((a, v)) = &locale {
            if let Some(lang) = folder_language(folder) {
                let declared = v.split(|&b| b == b'-').next().unwrap_or(v);
                if lang.as_str().as_bytes() != declared {
                    // `getValueLocation`: on the attribute name's line.
                    let (line, col) = f.value_line_col(a);
                    out.report_line_col(
                        &MISSING_TRANSLATION,
                        root,
                        line,
                        col,
                        format!(
                            "Suspicious `tools:locale` declaration of language `{}`; the parent folder `{folder}` implies language {}",
                            String::from_utf8_lossy(declared),
                            lang.as_str()
                        ),
                    );
                }
            }
        }
        out.fact(FILE, root, 0, locale.as_ref().map_or(&b""[..], |(_, v)| v), b"", b"", VALUES);
        // What the folder's name says, worked out for the first element that needs it.
        let mut folder_cfg: Option<Folder> = None;
        for c in f.children(root) {
            let Some(ty) = element_type(f, c) else { continue };
            let Some(name) = f.attr(c, b"name") else {
                let msg = format!("Missing `name` attribute in `<{}>` declaration", f.name_str(c));
                out.fact(AGAIN, c, f.elem(c).start, msg.as_bytes(), b"", b"", MISSING_NAME);
                continue;
            };
            let original = f.value(name);
            if is_blank(&original) || matches!(ty.as_ref(), b"mipmap" | b"style" | b"styleable") {
                continue;
            }
            let field = field_name(&original);
            let mut flags = 0;
            if ty.as_ref() == b"string" || ty.as_ref() == b"plurals" {
                flags |= STR;
                if let Some(t) = f.attr(c, b"translatable") {
                    // Kotlin's `toBoolean`: anything but `true`, whatever its case, is false.
                    if !f.value(t).eq_ignore_ascii_case(b"true") {
                        flags |= NOT_TRANSLATABLE;
                        let cfg = folder_cfg.get_or_insert_with(|| Folder::of(folder));
                        if !cfg.default && cfg.locale_and_region {
                            if let Some(lang) = cfg.lang {
                                let msg = format!(
                                    "The resource string \"{}\" is marked as translatable=\"false\", but is translated to {} here",
                                    String::from_utf8_lossy(&field),
                                    describe(lang.as_str())
                                );
                                out.fact(LOCAL, c, t.name_start, msg.as_bytes(), b"", b"", 0);
                            }
                        }
                    }
                }
            } else if ty.as_ref() == b"array" && f.name(c) == b"string-array" {
                flags |= STRING_ARRAY;
            }
            out.fact(DEF, c, name.name_start, &ty, &field, b"", flags);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let files = p.own(FILE);
        let defs = p.own(DEF);
        let mut entries: Vec<Entry> = Vec::with_capacity(files.len());
        // Only a folder with qualifiers can hold a translation, count a language or lack a
        // default.
        let mut qualified = false;
        for fact in files {
            // lint's resource folders are the variant's, not its tests'.
            if p.in_test_sources(fact.file) {
                continue;
            }
            let Some((root, folder, name)) = split_res_path(p.path(fact.file)) else { continue };
            let lo = defs.partition_point(|d| d.file < fact.file);
            let hi = lo + defs[lo..].partition_point(|d| d.file == fact.file);
            qualified |= folder.contains('-');
            entries.push(Entry { rank: p.lint_rank(fact.file), root, folder, name, file: fact.file, what: What::Xml(fact, lo, hi), info: 0, default_lang: None });
        }
        for (i, file) in p.files.iter().enumerate() {
            let i = i as u32;
            let (what, split) = match file.kind {
                // A resource folder, empty or not: `checkFolder`.
                FileKind::Dir => (What::Dir, file.rel.rsplit_once('/').map(|(root, folder)| (root, folder, ""))),
                // Not XML: what lint hands to `checkBinaryResource`.
                FileKind::Asset => (What::Binary, split_res_path(&file.rel)),
                _ => continue,
            };
            let Some((root, folder, name)) = split else { continue };
            if !(root == "res" || root.ends_with("/res")) || !is_folder_type(split_folder(folder).0) || p.in_test_sources(i) {
                continue;
            }
            qualified |= folder.contains('-');
            entries.push(Entry { rank: p.lint_rank(i), root, folder, name, file: i, what, info: 0, default_lang: None });
        }
        // The modules lint goes through a second time.
        let mut second_pass: Vec<u32> = Vec::new();
        if qualified {
            self.replay(p, out, entries, &mut second_pass);
        }
        // What a file reports on its own: once in the first pass, and once more in the second.
        for fact in p.own(LOCAL) {
            if !out.suppressed_at(&EXTRA_TRANSLATION, fact) {
                out.report(&UNTRANSLATABLE, fact, p.str(fact.a));
            }
        }
        for fact in p.own(AGAIN) {
            let (issue, extra) = match fact.n {
                UNTRANSLATABLE_FOLDER => (&UNTRANSLATABLE, true),
                _ => (&MISSING_TRANSLATION, false),
            };
            if extra && out.suppressed_at(&EXTRA_TRANSLATION, fact) {
                continue;
            }
            let times = if second_pass.contains(&p.module(fact.file)) { 2 } else { 1 };
            for _ in 0..times {
                out.report(issue, fact, p.str(fact.a));
            }
        }
    }
}

impl Check {
    /// lint's first pass over the resource folders and files, module by module, and the
    /// reports at its end; notes the modules that get a second pass.
    fn replay<'p>(&self, p: &'p Project, out: &mut ProjectSink, mut entries: Vec<Entry<'p>>, second_pass: &mut Vec<u32>) {
        let defs = p.own(DEF);
        // lint's order: module by module, a module's resource roots as its build lists them,
        // in each the folders by name, each before its files, and those by name.
        entries.sort_unstable_by_key(|e| e.rank);

        // Every language there is, so that the languages of a string are a row of bits.
        let mut langs: Vec<Lang> = vec![Lang::NONE];
        let mut folders: Vec<Folder> = Vec::new();
        for i in 0..entries.len() {
            let new = i == 0 || {
                let (a, b) = (&entries[i - 1], &entries[i]);
                (a.root, a.folder) != (b.root, b.folder) || p.module(a.file) != p.module(b.file)
            };
            if new {
                let mut info = Folder::of(entries[i].folder);
                info.lang_id = info.lang.map(|l| intern(&mut langs, l));
                folders.push(info);
            }
            let e = &mut entries[i];
            e.info = folders.len() as u32 - 1;
            if let What::Xml(fact, ..) = e.what {
                let locale = p.str(fact.a);
                if !locale.is_empty() {
                    e.default_lang = qualifiers_language(locale).map(|l| intern(&mut langs, l));
                }
            }
        }

        let mut st = State::new(langs.len().div_ceil(64));
        let missing_enabled = out.is_enabled(&MISSING_TRANSLATION);
        let mut i = 0;
        while i < entries.len() {
            let module = p.module(entries[i].file);
            st.clear();
            let mut last_folder = u32::MAX;
            while i < entries.len() && p.module(entries[i].file) == module {
                let e = &entries[i];
                i += 1;
                let folder = &folders[e.info as usize];
                let ty = split_folder(e.folder).0;
                if e.info != last_folder {
                    last_folder = e.info;
                    // `checkFolder`: the languages of the module are those of its values folders.
                    if ty == "values" {
                        if let Some(l) = folder.lang_id {
                            st.add_language(l, &langs);
                        }
                    }
                }
                let (fact, lo, hi) = match e.what {
                    What::Dir => continue,
                    What::Binary => {
                        // Images, and anything in `raw` or `font` (since lint 9.6; the lint 9.4
                        // of the SDK's command-line tools skips fonts).
                        if ty != "values" && ty != "mipmap" && (ty == "raw" || ty == "font" || is_bitmap(e.name)) {
                            st.resource(folder.default, Res { ty: ty.as_bytes(), name: resource_name(e.name).as_bytes(), folder: e.folder, at: At::File(e.file) });
                        }
                        continue;
                    }
                    What::Xml(fact, lo, hi) => (fact, lo, hi),
                };
                if fact.n & RESOURCE != 0 {
                    st.resource(folder.default, Res { ty: ty.as_bytes(), name: resource_name(e.name).as_bytes(), folder: e.folder, at: At::Fact(fact) });
                    continue;
                }
                for def in &defs[lo..hi] {
                    let name = p.s(def.b);
                    st.resource(folder.default, Res { ty: p.s(def.a), name, folder: e.folder, at: At::Fact(def) });
                    if def.n & STR == 0 {
                        continue;
                    }
                    let fixed = def.n & NOT_TRANSLATABLE != 0 || is_service_key(name);
                    if folder.default {
                        st.base_strings.push(def);
                        if let Some(l) = e.default_lang {
                            st.translated(name, l);
                        }
                        if fixed {
                            st.not_translatable.insert(name);
                        }
                        continue;
                    }
                    if fixed {
                        st.not_translatable.insert(name);
                        continue;
                    }
                    if folder.locale_and_region && st.not_translatable.contains(name) && !out.suppressed_at(&EXTRA_TRANSLATION, def) {
                        if let Some(lang) = folder.lang {
                            out.report(
                                &UNTRANSLATABLE,
                                def,
                                format!(
                                    "The resource string \"{}\" has been marked as translatable=\"false\" elsewhere (usually in the `values` folder), but is translated to {} here",
                                    String::from_utf8_lossy(name),
                                    describe(lang.as_str())
                                ),
                            );
                        }
                    }
                    st.translated(name, folder.lang_id.or(e.default_lang).unwrap_or(0));
                }
            }
            if st.report(p, out, &langs, missing_enabled) {
                second_pass.push(module);
            }
        }
    }
}

/// A resource file or folder, with its place in lint's visiting order.
struct Entry<'p> {
    rank: u32,
    /// The path of its `res` directory.
    root: &'p str,
    folder: &'p str,
    /// The file's name (empty for a folder).
    name: &'p str,
    file: u32,
    what: What<'p>,
    /// Its folder, as an index into the folders met.
    info: u32,
    /// The language of its `tools:locale`.
    default_lang: Option<u16>,
}

enum What<'p> {
    /// A resource folder.
    Dir,
    /// A file that is not XML.
    Binary,
    /// An XML file: its `FILE` fact and its `DEF` facts, as a range of them all.
    Xml(&'p Fact, usize, usize),
}

/// A resource, and where to report it.
struct Res<'p> {
    ty: &'p [u8],
    name: &'p [u8],
    folder: &'p str,
    at: At<'p>,
}

enum At<'p> {
    Fact(&'p Fact),
    File(u32),
}

/// What the detector's fields hold while it goes through one module.
struct State<'p> {
    /// `baseNames`: the resources of default folders, by type and name.
    base: HashSet<(&'p [u8], &'p [u8]), Fast>,
    /// The resources of the other folders (`nonBaseNames`, with where each was).
    other: Vec<Res<'p>>,
    /// The strings and plurals of default folders, in order.
    base_strings: Vec<&'p Fact>,
    /// `nonTranslatable`.
    not_translatable: HashSet<&'p [u8], Fast>,
    /// `translations`: for each name a row of `words` words in `bits`, one bit per language.
    rows: HashMap<&'p [u8], u32, Fast>,
    bits: Vec<u64>,
    words: usize,
    /// `pendingLocales`, in the order they were added, and the size of the set's hash table.
    languages: Vec<u16>,
    table: u32,
}

impl<'p> State<'p> {
    fn new(words: usize) -> State<'p> {
        State {
            base: HashSet::default(),
            other: Vec::new(),
            base_strings: Vec::new(),
            not_translatable: HashSet::default(),
            rows: HashMap::default(),
            bits: Vec::new(),
            words,
            languages: Vec::new(),
            table: 16,
        }
    }

    fn clear(&mut self) {
        self.base.clear();
        self.other.clear();
        self.base_strings.clear();
        self.not_translatable.clear();
        self.rows.clear();
        self.bits.clear();
        self.languages.clear();
        self.table = 16;
    }

    fn resource(&mut self, default: bool, res: Res<'p>) {
        if default {
            self.base.insert((res.ty, res.name));
        } else {
            self.other.push(res);
        }
    }

    fn translated(&mut self, name: &'p [u8], lang: u16) {
        let next = self.rows.len() as u32;
        let row = *self.rows.entry(name).or_insert(next) as usize;
        if row == next as usize {
            self.bits.resize(self.bits.len() + self.words, 0);
        }
        self.bits[row * self.words + lang as usize / 64] |= 1 << (lang % 64);
    }

    /// `HashSet.add`. What matters of the set is the order Java iterates it in: by bucket, and
    /// within a bucket by insertion; so the languages are kept as they were added, with the size
    /// of the table. The table doubles when it is three quarters full, and also when a ninth
    /// entry lands in one bucket of a table smaller than 64 (`treeifyBin`). Larger tables turn
    /// such a bucket into a tree, whose order is not reproduced here (it takes nine colliding
    /// languages among fifty or more).
    fn add_language(&mut self, lang: u16, langs: &[Lang]) {
        if self.languages.contains(&lang) {
            return;
        }
        let bucket = |l: u16| langs[l as usize].java_hash() & (self.table - 1);
        let mine = bucket(lang);
        let same = self.languages.iter().filter(|&&l| bucket(l) == mine).count();
        self.languages.push(lang);
        if same >= 8 && self.table < 64 {
            self.table *= 2;
        }
        if self.languages.len() as u32 > self.table / 4 * 3 {
            self.table *= 2;
        }
    }

    /// The end of the first pass (`afterCheckRootProject`), and the second: missing translations
    /// and resources without a default. Returns whether lint makes the second pass.
    fn report(&self, p: &Project, out: &mut ProjectSink, langs: &[Lang], missing_enabled: bool) -> bool {
        // `processMissingTranslations` goes through the base names of every resource type, not
        // only strings: a dimension is as "untranslated" as a string to it, and is enough to ask
        // for the second pass, though only strings and plurals are reported.
        let mut missing_pass = false;
        if missing_enabled && !self.rows.is_empty() && !self.languages.is_empty() {
            let count = self.languages.len() as u32;
            missing_pass = self.base.iter().any(|&(_, name)| self.translations(name) < count && !self.not_translatable.contains(name));
            // The languages as the set iterates them (the sort is stable).
            let mut languages = self.languages.clone();
            languages.sort_by_key(|&l| langs[l as usize].java_hash() & (self.table - 1));
            let none = vec![0u64; self.words];
            for &def in &self.base_strings {
                let name = p.s(def.b);
                let row = match self.rows.get(name) {
                    Some(&r) => &self.bits[r as usize * self.words..(r as usize + 1) * self.words],
                    None => &none[..],
                };
                // The size of the set of languages, whichever they are: see the module comment.
                let translated: u32 = row.iter().map(|w| w.count_ones()).sum();
                if translated >= count || self.not_translatable.contains(name) {
                    continue;
                }
                let has = |l: u16| row[l as usize / 64] & (1 << (l % 64)) != 0;
                let missing = languages.iter().filter(|&&l| !has(l)).count();
                let separator = if missing == 2 { " or " } else { ", " };
                let mut msg = format!("\"{}\" is not translated in ", String::from_utf8_lossy(name));
                let mut first = true;
                for &l in languages.iter().filter(|&&l| !has(l)) {
                    if !first {
                        msg.push_str(separator);
                    }
                    first = false;
                    msg.push_str(&describe(langs[l as usize].as_str()));
                }
                out.report(&MISSING_TRANSLATION, def, msg);
            }
        }
        // `processExtraTranslations`.
        let extra_pass = self.other.iter().any(|res| !self.base.contains(&(res.ty, res.name)));
        // Each `requestRepeat` lists the detector once more for the second pass: the binary
        // resource scanners are a list, so a non-XML file is visited, and reported, once for each.
        let binary_times = missing_pass as u32 + extra_pass as u32;
        for res in &self.other {
            if self.base.contains(&(res.ty, res.name)) {
                continue;
            }
            let name = String::from_utf8_lossy(res.name);
            let folder = res.folder;
            let msg = match res.ty {
                b"string" => format!("\"{name}\" is translated here but not found in default locale"),
                b"drawable" => format!(
                    "The drawable \"{name}\" in {folder} has no declaration in the base `drawable` folder or in a `drawable-`*density*`dpi` folder; this can lead to crashes when the drawable is queried in a configuration that does not match this qualifier"
                ),
                ty => format!(
                    "The {} \"{name}\" in {folder} has no declaration in the base `{}` folder; this can lead to crashes when the resource is queried in a configuration that does not match this qualifier",
                    String::from_utf8_lossy(ty),
                    split_folder(folder).0
                ),
            };
            match res.at {
                At::Fact(fact) => {
                    // Strings and string arrays keep the older id. (A file's fact has no such flag.)
                    let issue = if res.ty == b"string" || fact.n & STRING_ARRAY != 0 { &EXTRA_TRANSLATION } else { &MISSING_DEFAULT_RESOURCE };
                    out.report(issue, fact, msg);
                }
                At::File(file) => {
                    for _ in 1..binary_times {
                        out.report_file(&MISSING_DEFAULT_RESOURCE, file, msg.clone());
                    }
                    out.report_file(&MISSING_DEFAULT_RESOURCE, file, msg);
                }
            }
        }
        missing_pass || extra_pass
    }

    /// How many languages a name was seen in.
    fn translations(&self, name: &[u8]) -> u32 {
        match self.rows.get(name) {
            Some(&r) => self.bits[r as usize * self.words..(r as usize + 1) * self.words].iter().map(|w| w.count_ones()).sum(),
            None => 0,
        }
    }
}

// --- what a path says -------------------------------------------------------------------------

/// `…/res/values-fr/strings.xml` as (`…/res`, `values-fr`, `strings.xml`).
fn split_res_path(path: &str) -> Option<(&str, &str, &str)> {
    let (dir, name) = path.rsplit_once('/')?;
    let (root, folder) = dir.rsplit_once('/')?;
    (root == "res" || root.ends_with("/res")).then_some((root, folder, name))
}

/// `ResourceFolderType.getTypeByName`.
fn is_folder_type(ty: &str) -> bool {
    matches!(ty, "anim" | "animator" | "color" | "drawable" | "font" | "interpolator" | "layout" | "menu" | "mipmap" | "navigation" | "raw" | "transition" | "values" | "xml")
}

/// `SdkUtils.isBitmapFile`.
fn is_bitmap(name: &str) -> bool {
    let n = name.as_bytes();
    [&b".png"[..], b".gif", b".jpeg", b".jpg", b".bmp", b".webp", b".avif"].iter().any(|ext| n.len() >= ext.len() && n[n.len() - ext.len()..].eq_ignore_ascii_case(ext))
}

/// `SdkUtils.isServiceKey`, and the two names the detector adds: keys of developer services,
/// which are never expected to be translated.
fn is_service_key(name: &[u8]) -> bool {
    matches!(
        name,
        b"gcm_defaultSenderId"
            | b"google_app_id"
            | b"google_api_key"
            | b"google_storage_bucket"
            | b"ga_trackingID"
            | b"default_web_client_id"
            | b"firebase_database_url"
            | b"google_crash_reporting_api_key"
            | b"google_maps_key"
            | b"google_maps_key_instructions"
    )
}

/// Kotlin's `isBlank`: every character `Char.isWhitespace`.
fn is_blank(v: &[u8]) -> bool {
    v.iter().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)) || std::str::from_utf8(v).is_ok_and(|s| s.chars().all(java::kotlin_is_whitespace))
}

/// `ResourceType.fromXmlTag` for a child of `<resources>`, less the types the detector skips
/// before it looks at the name (`id`, `public`, `aapt`): the type's name.
fn element_type<'a>(f: &XmlFile<'a>, e: u32) -> Option<Cow<'a, [u8]>> {
    let tag = f.name(e);
    // The tag's local name.
    let tag = match tag.iter().position(|&b| b == b':') {
        Some(i) => &tag[i + 1..],
        None => tag,
    };
    Some(Cow::Borrowed(match tag {
        // `TAG_NAMES`: the real types' names and `string-array` / `integer-array`, with
        // `declare-styleable`, `overlayable` and `macro`.
        b"anim" | b"animator" | b"array" | b"attr" | b"bool" | b"color" | b"dimen" | b"drawable" | b"font" | b"fraction" | b"integer" | b"interpolator" | b"layout"
        | b"menu" | b"mipmap" | b"navigation" | b"plurals" | b"raw" | b"string" | b"style" | b"transition" | b"xml" | b"overlayable" | b"macro" => tag,
        b"string-array" | b"integer-array" => b"array",
        b"declare-styleable" => b"styleable",
        // `<item type="…">`: the type is a class of `R` (`ResourceType.fromClassName`).
        b"item" => {
            let ty = f.value(f.attr(e, b"type")?);
            return match ty.as_ref() {
                b"anim" | b"animator" | b"array" | b"attr" | b"bool" | b"color" | b"dimen" | b"drawable" | b"font" | b"fraction" | b"integer" | b"interpolator"
                | b"layout" | b"menu" | b"mipmap" | b"navigation" | b"plurals" | b"raw" | b"string" | b"style" | b"styleable" | b"transition" | b"xml" => Some(ty),
                _ => None,
            };
        }
        _ => return None,
    }))
}

// --- languages --------------------------------------------------------------------------------

/// A language code: two or three letters.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Lang {
    len: u8,
    bytes: [u8; 12],
}

impl Lang {
    /// The language of a folder that has none.
    const NONE: Lang = Lang { len: 0, bytes: [0; 12] };

    fn new(s: &str) -> Option<Lang> {
        let mut bytes = [0; 12];
        bytes.get_mut(..s.len())?.copy_from_slice(s.as_bytes());
        Some(Lang { len: s.len() as u8, bytes })
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }

    /// `String.hashCode`, spread as `java.util.HashMap` spreads it.
    fn java_hash(&self) -> u32 {
        let h = self.as_str().encode_utf16().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32));
        h ^ (h >> 16)
    }
}

fn intern(langs: &mut Vec<Lang>, lang: Lang) -> u16 {
    match langs.iter().position(|l| *l == lang) {
        Some(i) => i as u16,
        None => {
            langs.push(lang);
            langs.len() as u16 - 1
        }
    }
}

/// `TranslationDetector.getLanguageDescription`: `"fr" (French)`, or just `"xx"` for a code lint
/// has no name for.
fn describe(lang: &str) -> String {
    match LANGUAGES.binary_search_by(|(code, _)| (*code).cmp(lang)) {
        Ok(i) => format!("\"{lang}\" ({})", LANGUAGES[i].1),
        Err(_) => format!("\"{lang}\""),
    }
}

// --- folder configurations --------------------------------------------------------------------

/// What the detector asks of a folder's name.
struct Folder {
    /// `isDefaultFolder`: a valid configuration with no qualifier but density and version.
    default: bool,
    /// `getLocaleAndRegion(name) != null`.
    locale_and_region: bool,
    /// `getLanguageTagFromFolder`.
    lang: Option<Lang>,
    lang_id: Option<u16>,
}

impl Folder {
    fn of(folder: &str) -> Folder {
        let cfg = folder_config(folder);
        Folder { default: cfg.as_ref().is_some_and(|c| c.plain), locale_and_region: has_locale_and_region(folder), lang: cfg.and_then(|c| c.lang), lang_id: None }
    }
}

/// `getLanguageTagFromFolder`: the language of a folder's locale qualifier.
fn folder_language(folder: &str) -> Option<Lang> {
    folder_config(folder)?.lang
}

/// `getLanguageTagFromQualifiers`: the same for a qualifier string, which is what lint takes a
/// `tools:locale` for (`en`, `en-rGB`; `en-GB` is not one, and gives no language).
fn qualifiers_language(qualifiers: &str) -> Option<Lang> {
    if qualifiers.is_empty() {
        return None;
    }
    parse_config(qualifiers.split('-'))?.lang
}

/// lint's `getLocaleAndRegion(folder) != null`. The function looks for a two-letter lower-case
/// qualifier or one starting `b+`, so a three-letter language (`values-fil`) is not a locale to
/// it.
fn has_locale_and_region(folder: &str) -> bool {
    folder.contains('-')
        && folder.split('-').any(|q| {
            let b = q.as_bytes();
            (b.len() == 2 && b[0].is_ascii_lowercase() && b[1].is_ascii_lowercase()) || q.starts_with("b+")
        })
}

/// A parsed `FolderConfiguration`, as far as the detector looks at one.
struct Config {
    /// The language of its locale qualifier.
    lang: Option<Lang>,
    /// No qualifier other than density and version.
    plain: bool,
}

/// `FolderConfiguration.getConfigForFolder`: `None` for a name that is not a valid configuration.
fn folder_config(folder: &str) -> Option<Config> {
    let mut segments = folder.split('-');
    segments.next();
    parse_config(segments)
}

/// The number of qualifier kinds, in the order a folder name must list them.
const QUALIFIERS: usize = 24;
const LOCALE: usize = 2;
const WIDE_COLOR_GAMUT: usize = 11;
const HIGH_DYNAMIC_RANGE: usize = 12;
const DENSITY: usize = 16;
const VERSION: usize = 23;

/// `FolderConfiguration.getConfigFromQualifiers`: each segment must be a qualifier of a later
/// kind than the one before it. The segment after a language may be its region (`rUS`), and the
/// two colour qualifiers may come in either order.
fn parse_config<'a>(mut segments: impl Iterator<Item = &'a str>) -> Option<Config> {
    let mut cfg = Config { lang: None, plain: true };
    let mut kind = 0;
    // Up to the locale: country and network codes.
    loop {
        let Some(raw) = segments.next() else { return Some(cfg) };
        if raw.is_empty() {
            return None;
        }
        let mut seg = lower(raw);
        while kind < LOCALE && !check_either(kind, &seg, &mut cfg) {
            kind += 1;
        }
        if kind != LOCALE {
            kind += 1;
            continue;
        }
        if check(LOCALE, &seg, &mut cfg) {
            kind += 1;
            let Some(next) = segments.next() else { return Some(cfg) };
            if next.is_empty() {
                return None;
            }
            if is_region(next) {
                break;
            }
            seg = lower(next);
        }
        while kind < QUALIFIERS && !check(kind, &seg, &mut cfg) {
            kind += 1;
        }
        if kind == QUALIFIERS {
            return None;
        }
        kind += 1;
        break;
    }
    for raw in segments {
        if raw.is_empty() {
            return None;
        }
        let seg = lower(raw);
        while kind < QUALIFIERS && !check_either(kind, &seg, &mut cfg) {
            kind += 1;
        }
        if kind == QUALIFIERS {
            return None;
        }
        kind += 1;
    }
    Some(cfg)
}

/// `String.toLowerCase(Locale.US)`, which a segment goes through before it is matched.
fn lower(seg: &str) -> Cow<'_, str> {
    if seg.chars().any(char::is_uppercase) {
        Cow::Owned(seg.to_lowercase())
    } else {
        Cow::Borrowed(seg)
    }
}

/// `FolderConfiguration.checkQualifier`: the wide-colour-gamut and HDR qualifiers stand in for
/// each other.
fn check_either(kind: usize, seg: &str, cfg: &mut Config) -> bool {
    check(kind, seg, cfg)
        || (kind == HIGH_DYNAMIC_RANGE && check(WIDE_COLOR_GAMUT, seg, cfg))
        || (kind == WIDE_COLOR_GAMUT && check(HIGH_DYNAMIC_RANGE, seg, cfg))
}

/// `ResourceQualifier.checkAndSet` of the qualifier kind at this position.
fn check(kind: usize, s: &str, cfg: &mut Config) -> bool {
    let ok = match kind {
        0 => s.strip_prefix("mcc").is_some_and(|d| d.len() == 3 && int(d)),
        1 => s.strip_prefix("mnc").is_some_and(|d| d.len() <= 3 && int(d)),
        LOCALE => match locale(s) {
            Some(lang) => {
                cfg.lang = Some(lang);
                true
            }
            None => false,
        },
        3 => matches!(s, "neuter" | "feminine" | "masculine"),
        4 => matches!(s, "ldltr" | "ldrtl"),
        5 => s.strip_prefix("sw").and_then(|r| r.strip_suffix("dp")).is_some_and(int),
        6 => s.strip_prefix('w').and_then(|r| r.strip_suffix("dp")).is_some_and(int),
        7 => s.strip_prefix('h').and_then(|r| r.strip_suffix("dp")).is_some_and(int),
        8 => matches!(s, "small" | "normal" | "large" | "xlarge"),
        9 => matches!(s, "notlong" | "long"),
        10 => matches!(s, "notround" | "round"),
        WIDE_COLOR_GAMUT => matches!(s, "widecg" | "nowidecg"),
        HIGH_DYNAMIC_RANGE => matches!(s, "highdr" | "lowdr"),
        13 => matches!(s, "port" | "land" | "square"),
        14 => matches!(s, "car" | "desk" | "television" | "appliance" | "watch" | "vrheadset"),
        15 => matches!(s, "notnight" | "night"),
        DENSITY => matches!(s, "xxxhdpi" | "xxhdpi" | "xhdpi" | "hdpi" | "tvdpi" | "mdpi" | "ldpi" | "anydpi" | "nodpi") || s.strip_suffix("dpi").is_some_and(int),
        17 => matches!(s, "notouch" | "stylus" | "finger"),
        18 => matches!(s, "keysexposed" | "keyshidden" | "keyssoft"),
        19 => matches!(s, "nokeys" | "qwerty" | "12key"),
        20 => matches!(s, "navexposed" | "navhidden"),
        21 => matches!(s, "nonav" | "dpad" | "trackball" | "wheel"),
        22 => s.split_once('x').is_some_and(|(w, h)| int(w) && int(h)),
        // `v21`, and with a minor version `v36.1`.
        _ => s.strip_prefix('v').is_some_and(|v| match v.split_once('.') {
            Some((major, minor)) => int(major) && !minor.is_empty() && minor.bytes().all(|b| b.is_ascii_digit()),
            None => int(v),
        }),
    };
    if ok && kind != DENSITY && kind != VERSION {
        cfg.plain = false;
    }
    ok
}

/// `\d+` that `Integer.parseInt` accepts.
fn int(digits: &str) -> bool {
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<i32>().is_ok()
}

/// `LocaleQualifier.getQualifier` for one (lower-case) segment: a language of two or three
/// letters other than `car` (a UI mode), or a BCP 47 tag `b+language[+script][+region]…`, whose
/// language need only be two or three characters long.
fn locale(s: &str) -> Option<Lang> {
    if s == "car" {
        return None;
    }
    if let Some(tag) = s.strip_prefix("b+") {
        let lang = tag.split('+').next().unwrap_or(tag);
        return if matches!(lang.encode_utf16().count(), 2 | 3) { Lang::new(lang) } else { None };
    }
    if matches!(s.encode_utf16().count(), 2 | 3) && s.chars().all(char::is_alphabetic) {
        Lang::new(s)
    } else {
        None
    }
}

/// `LocaleQualifier.isRegionSegment`: `rUS`, `r419`, in the case it is written in.
fn is_region(s: &str) -> bool {
    let c: Vec<char> = s.chars().take(5).collect();
    matches!(c.first(), Some('r' | 'R'))
        && ((c.len() == 3 && c[1].is_alphabetic() && c[2].is_alphabetic()) || (c.len() == 4 && c[1..].iter().all(|d| d.is_numeric())))
}

/// A hasher for byte-string keys (FNV-1a): the names are short and there are many of them.
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf29ce484222325)
    }
}

impl std::hash::Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
}

type Fast = std::hash::BuildHasherDefault<Fnv>;

/// `LocaleManager.getLanguageName`: the names of the ISO 639-1 and 639-2 language codes, as
/// lint's messages spell them. Sorted by code.
static LANGUAGES: &[(&str, &str)] = &[
    ("aa", "Afar"), ("ab", "Abkhazian"), ("ace", "Achinese"), ("ach", "Acoli"), ("ada", "Adangme"), ("ady", "Adyghe; Adygei"), ("ae", "Avestan"),
    ("af", "Afrikaans"), ("afa", "Afro-Asiatic languages"), ("afh", "Afrihili"), ("ain", "Ainu"), ("ak", "Akan"), ("akk", "Akkadian"),
    ("ale", "Aleut"), ("alg", "Algonquian languages"), ("alt", "Southern Altai"), ("am", "Amharic"), ("an", "Aragonese"),
    ("ang", "English, Old (ca.450-1100)"), ("anp", "Angika"), ("apa", "Apache languages"), ("ar", "Arabic"),
    ("arc", "Official Aramaic (700-300 BCE); Imperial Aramaic (700-300 BCE)"), ("arn", "Mapudungun; Mapuche"), ("arp", "Arapaho"),
    ("art", "Artificial languages"), ("arw", "Arawak"), ("as", "Assamese"), ("ast", "Asturian; Bable; Leonese; Asturleonese"),
    ("ath", "Athapascan languages"), ("aus", "Australian languages"), ("av", "Avaric"), ("awa", "Awadhi"), ("ay", "Aymara"), ("az", "Azerbaijani"),
    ("ba", "Bashkir"), ("bad", "Banda languages"), ("bai", "Bamileke languages"), ("bal", "Baluchi"), ("ban", "Balinese"), ("bas", "Basa"),
    ("bat", "Baltic languages"), ("be", "Belarusian"), ("bej", "Beja; Bedawiyet"), ("bem", "Bemba"), ("ber", "Berber languages"), ("bg", "Bulgarian"),
    ("bh", "Bihari languages"), ("bho", "Bhojpuri"), ("bi", "Bislama"), ("bik", "Bikol"), ("bin", "Bini; Edo"), ("bla", "Siksika"), ("bm", "Bambara"),
    ("bn", "Bangla"), ("bnt", "Bantu languages"), ("bo", "Tibetan"), ("br", "Breton"), ("bra", "Braj"), ("bs", "Bosnian"), ("btk", "Batak languages"),
    ("bua", "Buriat"), ("bug", "Buginese"), ("byn", "Blin; Bilin"), ("ca", "Catalan"), ("cad", "Caddo"), ("cai", "Central American Indian languages"),
    ("car", "Galibi Carib"), ("cau", "Caucasian languages"), ("ce", "Chechen"), ("ceb", "Cebuano"), ("cel", "Celtic languages"), ("ch", "Chamorro"),
    ("chb", "Chibcha"), ("chg", "Chagatai"), ("chk", "Chuukese"), ("chm", "Mari"), ("chn", "Chinook jargon"), ("cho", "Choctaw"),
    ("chp", "Chipewyan; Dene Suline"), ("chr", "Cherokee"), ("chy", "Cheyenne"), ("cmc", "Chamic languages"), ("cnr", "Montenegrin"),
    ("co", "Corsican"), ("cop", "Coptic"), ("cpe", "Creoles and pidgins, English based"), ("cpf", "Creoles and pidgins, French-based"),
    ("cpp", "Creoles and pidgins, Portuguese-based"), ("cr", "Cree"), ("crh", "Crimean Tatar; Crimean Turkish"), ("crp", "Creoles and pidgins"),
    ("cs", "Czech"), ("csb", "Kashubian"), ("cu", "Church Slavic; Old Slavonic; Church Slavonic; Old Bulgarian; Old Church Slavonic"),
    ("cus", "Cushitic languages"), ("cv", "Chuvash"), ("cy", "Welsh"), ("da", "Danish"), ("dak", "Dakota"), ("dar", "Dargwa"),
    ("day", "Land Dayak languages"), ("de", "German"), ("del", "Delaware"), ("den", "Slave (Athapascan)"), ("dgr", "Dogrib"), ("din", "Dinka"),
    ("doi", "Dogri"), ("dra", "Dravidian languages"), ("dsb", "Lower Sorbian"), ("dua", "Duala"), ("dum", "Dutch, Middle (ca.1050-1350)"),
    ("dv", "Divehi; Dhivehi; Maldivian"), ("dyu", "Dyula"), ("dz", "Dzongkha"), ("ee", "Ewe"), ("efi", "Efik"), ("egy", "Egyptian (Ancient)"),
    ("eka", "Ekajuk"), ("el", "Greek"), ("elx", "Elamite"), ("en", "English"), ("enm", "English, Middle (1100-1500)"), ("eo", "Esperanto"),
    ("es", "Spanish"), ("et", "Estonian"), ("eu", "Basque"), ("ewo", "Ewondo"), ("fa", "Persian"), ("fan", "Fang"), ("fat", "Fanti"), ("ff", "Fulah"),
    ("fi", "Finnish"), ("fil", "Filipino; Pilipino"), ("fiu", "Finno-Ugrian languages"), ("fj", "Fijian"), ("fo", "Faroese"), ("fon", "Fon"),
    ("fr", "French"), ("frm", "French, Middle (ca.1400-1600)"), ("fro", "French, Old (842-ca.1400)"), ("frr", "Northern Frisian"),
    ("frs", "Eastern Frisian"), ("fur", "Friulian"), ("fy", "Western Frisian"), ("ga", "Irish"), ("gaa", "Ga"), ("gay", "Gayo"), ("gba", "Gbaya"),
    ("gd", "Scottish Gaelic"), ("gem", "Germanic languages"), ("gez", "Geez"), ("gil", "Gilbertese"), ("gl", "Galician"),
    ("gmh", "German, Middle High (ca.1050-1500)"), ("gn", "Guarani"), ("goh", "German, Old High (ca.750-1050)"), ("gon", "Gondi"),
    ("gor", "Gorontalo"), ("got", "Gothic"), ("grb", "Grebo"), ("grc", "Greek, Ancient (to 1453)"), ("gsw", "Swiss German; Alemannic; Alsatian"),
    ("gu", "Gujarati"), ("gv", "Manx"), ("gwi", "Gwich'in"), ("ha", "Hausa"), ("hai", "Haida"), ("haw", "Hawaiian"), ("hi", "Hindi"),
    ("hil", "Hiligaynon"), ("him", "Himachali languages; Western Pahari languages"), ("hit", "Hittite"), ("hmn", "Hmong; Mong"), ("ho", "Hiri Motu"),
    ("hr", "Croatian"), ("hsb", "Upper Sorbian"), ("ht", "Haitian; Haitian Creole"), ("hu", "Hungarian"), ("hup", "Hupa"), ("hy", "Armenian"),
    ("hz", "Herero"), ("ia", "Interlingua"), ("iba", "Iban"), ("ie", "Interlingue; Occidental"), ("ig", "Igbo"), ("ii", "Sichuan Yi"),
    ("ijo", "Ijo languages"), ("ik", "Inupiaq"), ("ilo", "Iloko"), ("in", "Indonesian"), ("inc", "Indic languages"),
    ("ine", "Indo-European languages"), ("inh", "Ingush"), ("io", "Ido"), ("ira", "Iranian languages"), ("iro", "Iroquoian languages"),
    ("is", "Icelandic"), ("it", "Italian"), ("iu", "Inuktitut"), ("iw", "Hebrew"), ("ja", "Japanese"), ("jbo", "Lojban"), ("ji", "Yiddish"),
    ("jpr", "Judeo-Persian"), ("jrb", "Judeo-Arabic"), ("jv", "Javanese"), ("ka", "Georgian"), ("kaa", "Kara-Kalpak"), ("kab", "Kabyle"),
    ("kac", "Kachin; Jingpho"), ("kam", "Kamba"), ("kar", "Karen languages"), ("kaw", "Kawi"), ("kbd", "Kabardian"), ("kg", "Kongo"),
    ("kgp", "Kaingang"), ("kha", "Khasi"), ("khi", "Khoisan languages"), ("kho", "Khotanese; Sakan"), ("ki", "Kikuyu"), ("kj", "Kuanyama; Kwanyama"),
    ("kk", "Kazakh"), ("kl", "Kalaallisut"), ("km", "Khmer"), ("kmb", "Kimbundu"), ("kn", "Kannada"), ("ko", "Korean"), ("kok", "Konkani"),
    ("kos", "Kosraean"), ("kpe", "Kpelle"), ("kr", "Kanuri"), ("krc", "Karachay-Balkar"), ("krl", "Karelian"), ("kro", "Kru languages"),
    ("kru", "Kurukh"), ("ks", "Kashmiri"), ("ku", "Kurdish"), ("kum", "Kumyk"), ("kut", "Kutenai"), ("kv", "Komi"), ("kw", "Cornish"),
    ("ky", "Kyrgyz"), ("la", "Latin"), ("lad", "Ladino"), ("lah", "Lahnda"), ("lam", "Lamba"), ("lb", "Luxembourgish"), ("lez", "Lezghian"),
    ("lg", "Ganda"), ("li", "Limburgan; Limburger; Limburgish"), ("ln", "Lingala"), ("lo", "Lao"), ("lol", "Mongo"), ("loz", "Lozi"),
    ("lrc", "Northern Luri"), ("lt", "Lithuanian"), ("lu", "Luba-Katanga"), ("lua", "Luba-Lulua"), ("lui", "Luiseno"), ("lun", "Lunda"),
    ("luo", "Luo (Kenya and Tanzania)"), ("lus", "Lushai"), ("lv", "Latvian"), ("mad", "Madurese"), ("mag", "Magahi"), ("mai", "Maithili"),
    ("mak", "Makasar"), ("man", "Mandingo"), ("map", "Austronesian languages"), ("mas", "Masai"), ("mdf", "Moksha"), ("mdr", "Mandar"),
    ("men", "Mende"), ("mg", "Malagasy"), ("mga", "Irish, Middle (900-1200)"), ("mh", "Marshallese"), ("mi", "Māori"), ("mic", "Mi'kmaq; Micmac"),
    ("min", "Minangkabau"), ("mis", "Uncoded languages"), ("mk", "Macedonian"), ("mkh", "Mon-Khmer languages"), ("ml", "Malayalam"),
    ("mn", "Mongolian"), ("mnc", "Manchu"), ("mni", "Manipuri"), ("mno", "Manobo languages"), ("moh", "Mohawk"), ("mos", "Mossi"), ("mr", "Marathi"),
    ("ms", "Malay"), ("mt", "Maltese"), ("mul", "Multiple languages"), ("mun", "Munda languages"), ("mus", "Creek"), ("mwl", "Mirandese"),
    ("mwr", "Marwari"), ("my", "Burmese"), ("myn", "Mayan languages"), ("myv", "Erzya"), ("mzn", "Mazanderani"), ("na", "Nauru"),
    ("nah", "Nahuatl languages"), ("nai", "North American Indian languages"), ("nap", "Neapolitan"), ("nb", "Norwegian Bokmål"),
    ("nd", "North Ndebele"), ("nds", "Low German; Low Saxon; German, Low; Saxon, Low"), ("ne", "Nepali"), ("new", "Nepal Bhasa; Newari"),
    ("ng", "Ndonga"), ("nia", "Nias"), ("nic", "Niger-Kordofanian languages"), ("niu", "Niuean"), ("nl", "Dutch"), ("nn", "Norwegian Nynorsk"),
    ("no", "Norwegian"), ("nog", "Nogai"), ("non", "Norse, Old"), ("nqo", "N'Ko"), ("nr", "Ndebele, South; South Ndebele"),
    ("nso", "Pedi; Sepedi; Northern Sotho"), ("nub", "Nubian languages"), ("nv", "Navajo; Navaho"),
    ("nwc", "Classical Newari; Old Newari; Classical Nepal Bhasa"), ("ny", "Chichewa; Chewa; Nyanja"), ("nym", "Nyamwezi"), ("nyn", "Nyankole"),
    ("nyo", "Nyoro"), ("nzi", "Nzima"), ("oc", "Occitan (post 1500)"), ("oj", "Ojibwa"), ("om", "Oromo"), ("or", "Odia"), ("os", "Ossetic"),
    ("osa", "Osage"), ("ota", "Turkish, Ottoman (1500-1928)"), ("oto", "Otomian languages"), ("pa", "Punjabi"), ("paa", "Papuan languages"),
    ("pag", "Pangasinan"), ("pal", "Pahlavi"), ("pam", "Pampanga; Kapampangan"), ("pap", "Papiamento"), ("pau", "Palauan"),
    ("pcm", "Nigerian Pidgin"), ("peo", "Persian, Old (ca.600-400 B.C.)"), ("phi", "Philippine languages"), ("phn", "Phoenician"), ("pi", "Pali"),
    ("pl", "Polish"), ("pon", "Pohnpeian"), ("pra", "Prakrit languages"), ("pro", "Provençal, Old (to 1500); Occitan, Old (to 1500)"),
    ("ps", "Pashto"), ("pt", "Portuguese"), ("qu", "Quechua"), ("raj", "Rajasthani"), ("rap", "Rapanui"), ("rar", "Rarotongan; Cook Islands Maori"),
    ("rm", "Romansh"), ("rn", "Rundi"), ("ro", "Romanian"), ("roa", "Romance languages"), ("rom", "Romany"), ("ru", "Russian"),
    ("rup", "Aromanian; Arumanian; Macedo-Romanian"), ("rw", "Kinyarwanda"), ("sa", "Sanskrit"), ("sad", "Sandawe"), ("sah", "Yakut"),
    ("sai", "South American Indian languages"), ("sal", "Salishan languages"), ("sam", "Samaritan Aramaic"), ("sas", "Sasak"), ("sat", "Santali"),
    ("sc", "Sardinian"), ("scn", "Sicilian"), ("sco", "Scots"), ("sd", "Sindhi"), ("se", "Northern Sami"), ("sel", "Selkup"),
    ("sem", "Semitic languages"), ("sg", "Sango"), ("sga", "Irish, Old (to 900)"), ("sgn", "Sign Languages"), ("shn", "Shan"), ("si", "Sinhala"),
    ("sid", "Sidamo"), ("sio", "Siouan languages"), ("sit", "Sino-Tibetan languages"), ("sk", "Slovak"), ("sl", "Slovenian"),
    ("sla", "Slavic languages"), ("sm", "Samoan"), ("sma", "Southern Sami"), ("smi", "Sami languages"), ("smj", "Lule Sami"), ("smn", "Inari Sami"),
    ("sms", "Skolt Sami"), ("sn", "Shona"), ("snk", "Soninke"), ("so", "Somali"), ("sog", "Sogdian"), ("son", "Songhai languages"),
    ("sq", "Albanian"), ("sr", "Serbian"), ("srn", "Sranan Tongo"), ("srr", "Serer"), ("ss", "Swati"), ("ssa", "Nilo-Saharan languages"),
    ("st", "Sotho, Southern"), ("su", "Sundanese"), ("suk", "Sukuma"), ("sus", "Susu"), ("sux", "Sumerian"), ("sv", "Swedish"), ("sw", "Swahili"),
    ("syc", "Classical Syriac"), ("syr", "Syriac"), ("ta", "Tamil"), ("tai", "Tai languages"), ("te", "Telugu"), ("tem", "Timne"), ("ter", "Tereno"),
    ("tet", "Tetum"), ("tg", "Tajik"), ("th", "Thai"), ("ti", "Tigrinya"), ("tig", "Tigre"), ("tiv", "Tiv"), ("tk", "Turkmen"), ("tkl", "Tokelau"),
    ("tl", "Tagalog"), ("tlh", "Klingon; tlhIngan-Hol"), ("tli", "Tlingit"), ("tmh", "Tamashek"), ("tn", "Tswana"), ("to", "Tongan"),
    ("tog", "Tonga (Nyasa)"), ("tpi", "Tok Pisin"), ("tr", "Turkish"), ("ts", "Tsonga"), ("tsi", "Tsimshian"), ("tt", "Tatar"), ("tum", "Tumbuka"),
    ("tup", "Tupi languages"), ("tut", "Altaic languages"), ("tvl", "Tuvalu"), ("tw", "Twi"), ("ty", "Tahitian"), ("tyv", "Tuvinian"),
    ("udm", "Udmurt"), ("ug", "Uyghur"), ("uga", "Ugaritic"), ("uk", "Ukrainian"), ("umb", "Umbundu"), ("und", "Undetermined"), ("ur", "Urdu"),
    ("uz", "Uzbek"), ("vai", "Vai"), ("ve", "Venda"), ("vi", "Vietnamese"), ("vo", "Volapük"), ("vot", "Votic"), ("wa", "Walloon"),
    ("wak", "Wakashan languages"), ("wal", "Wolaitta; Wolaytta"), ("war", "Waray"), ("was", "Washo"), ("wen", "Sorbian languages"), ("wo", "Wolof"),
    ("xal", "Kalmyk; Oirat"), ("xh", "Xhosa"), ("yao", "Yao"), ("yap", "Yapese"), ("yo", "Yoruba"), ("ypk", "Yupik languages"), ("yrl", "Nheengatu"),
    ("za", "Zhuang; Chuang"), ("zap", "Zapotec"), ("zbl", "Blissymbols; Blissymbolics; Bliss"), ("zen", "Zenaga"),
    ("zgh", "Standard Moroccan Tamazight"), ("zh", "Chinese"), ("znd", "Zande languages"), ("zu", "Zulu"), ("zun", "Zuni"),
    ("zza", "Zaza; Dimili; Dimli; Kirdki; Kirmanjki; Zazaki"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// What lint's own `FolderConfiguration` says of these names (sdk-common 32.6.0): whether the
    /// name is a configuration, whether the detector takes it for a default folder, and the
    /// language of its locale.
    #[test]
    fn folders() {
        let cases: &[(&str, bool, bool, Option<&str>)] = &[
            ("values", true, true, None),
            ("values-fr", true, false, Some("fr")),
            ("values-fr-rCA", true, false, Some("fr")),
            ("values-fr-r419", true, false, Some("fr")),
            ("values-EN", true, false, Some("en")),
            ("values-fil", true, false, Some("fil")),
            ("values-car", true, false, None),
            ("values-b+sr+Latn", true, false, Some("sr")),
            ("values-b+zh+Hans+CN", true, false, Some("zh")),
            ("values-b+e", false, false, None),
            ("values-b+12", true, false, Some("12")),
            ("values-mcc310-mnc004-en", true, false, Some("en")),
            ("values-mnc004-mcc310", false, false, None),
            ("values-en-land", true, false, Some("en")),
            ("values-land-en", false, false, None),
            ("values-land", true, false, None),
            ("values-night", true, false, None),
            ("values-v21", true, true, None),
            ("values-v36.1", true, true, None),
            ("values-hdpi", true, true, None),
            ("values-hdpi-v21", true, true, None),
            ("values-v21-hdpi", false, false, None),
            ("values-240dpi", true, true, None),
            ("values-sw600dp", true, false, None),
            ("values-sw600dp-v21", true, false, None),
            ("values-widecg-highdr", true, false, None),
            ("values-highdr-widecg", false, false, None),
            ("values-highdr-lowdr", false, false, None),
            ("values-en--land", false, false, None),
            ("values-", false, false, None),
            ("values-foo", true, false, Some("foo")),
            ("values-__", false, false, None),
            ("values-v99999999999", false, false, None),
            ("values-1024x768", true, false, None),
            ("values-en-feminine", true, false, Some("en")),
            ("values-feminine-en", false, false, None),
            ("values-en-rUS-rUS", false, false, None),
            ("values-rUS", true, false, Some("rus")),
            ("values-b+en-rUS", true, false, Some("en")),
            ("values-en-b+sr+Latn", false, false, None),
        ];
        for &(folder, valid, default, lang) in cases {
            let cfg = folder_config(folder);
            assert_eq!(cfg.is_some(), valid, "{folder}");
            let info = Folder::of(folder);
            assert_eq!(info.default, default, "{folder}");
            assert_eq!(info.lang.as_ref().map(|l| l.as_str()), lang, "{folder}");
        }
        // A `tools:locale` is read as a qualifier string.
        assert_eq!(qualifiers_language("en").map(|l| l.as_str().to_string()).as_deref(), Some("en"));
        assert_eq!(qualifiers_language("en-rUS").map(|l| l.as_str().to_string()).as_deref(), Some("en"));
        assert_eq!(qualifiers_language("b+en+US").map(|l| l.as_str().to_string()).as_deref(), Some("en"));
        assert!(qualifiers_language("en-US").is_none());
        // `getLocaleAndRegion`.
        assert!(has_locale_and_region("values-fr"));
        assert!(has_locale_and_region("values-b+sr+Latn"));
        assert!(has_locale_and_region("values-en-land"));
        assert!(!has_locale_and_region("values-fil"));
        assert!(!has_locale_and_region("values-land"));
        assert!(!has_locale_and_region("values"));
    }

    #[test]
    fn names() {
        assert!(LANGUAGES.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(describe("fr"), "\"fr\" (French)");
        assert_eq!(describe("fil"), "\"fil\" (Filipino; Pilipino)");
        assert_eq!(describe("xx"), "\"xx\"");
        assert_eq!(resource_name("icon.png"), "icon");
        assert_eq!(resource_name("frame.9.png"), "frame");
        assert_eq!(resource_name("a.b.xml"), "a.b");
        assert_eq!(resource_name("noext"), "noext");
        assert_eq!(resource_name(".hidden"), ".hidden");
        assert_eq!(resource_name(".9.png"), ".9.png");
        assert_eq!(resource_name("a.9.png"), "a");
        // Kotlin's `isBlank`: U+0085 is not white space to Java, U+2007 is a space character.
        assert!(!is_blank("\u{85}".as_bytes()));
        assert!(is_blank("\u{2007}\u{a0} ".as_bytes()));
        // `"de".hashCode()` is 3201, `"fr".hashCode()` 3276.
        assert_eq!(Lang::new("de").unwrap().java_hash(), 3201);
        assert_eq!(Lang::new("fr").unwrap().java_hash(), 3276);
    }
}
