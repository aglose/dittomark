//! lint's `IconDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IconDetector.java`.
//! Issues:
//! - IconDuplicatesConfig: Identical bitmaps across various configurations (not ported)
//! - IconDuplicates: Duplicated icons under different names (not ported)
//! - GifUsage: Using .gif format for bitmaps is discouraged
//! - IconColors: Icon colors do not follow the recommended visual style (not ported)
//! - IconDensities: Icon densities validation
//! - IconDipSize: Icon density-independent size validation (not ported)
//! - IconExpectedSize: Icon has incorrect size (not ported, off by default)
//! - IconExtension: Icon format does not match the file extension (not ported)
//! - IconLauncherShape: The launcher icon shape should use a distinct silhouette (not ported)
//! - IconLocation: Image defined in density-independent drawable folder
//! - IconMissingDensityFolder: Missing density folder
//! - IconMixedNinePatch: Clashing PNG and 9-PNG files
//! - IconNoDpi: Icon appears in both -nodpi and dpi folders
//! - IconXmlAndPng: Icon is specified both as .xml file and as a bitmap
//! - NotificationIconCompatibility: Notification Icon Compatibility (the naming-convention half)
//! - ConvertToWebp: Convert to WebP (not ported, off by default)
//! - WebpUnsupported: WebP Unsupported (not ported)
//!
//! The detector works after each project (`afterCheckEachProject`): for each of the project's
//! `res` directories it lists the folders whose name starts with `drawable` or `mipmap` and the
//! files in them, and decides by the names alone what the ported issues report. Here the
//! listing is `p.files` (folders as `FileKind::Dir` entries, empty ones included; every file of
//! a resource folder, dot-files included), grouped by `res` directory; test source sets are left
//! out, as lint's resource folders are the variant's.
//!
//! What lint does that looks like a slip, and is reproduced:
//! - Only folders named exactly `drawable-{nodpi,xxxhdpi,xxhdpi,xhdpi,hdpi,mdpi}` count as
//!   density folders (`mipmap-hdpi` and `drawable-hdpi-v21` do not), and the density checks run
//!   only when there is one.
//! - `IconNoDpi` lists, and locates, a name of the `-nodpi` folder in the density folder too
//!   (`new File(folder, name)` for every name of the intersection, which holds both sides).
//! - Locations chained over several files (`chainLocations`) are reported at the last one in
//!   path order.
//! - `IconLocation` skips `.xml` case-sensitively but matches the bitmap extensions ignoring case
//!   (`Lint.endsWith`), as Java's `regionMatches(ignoreCase)` does: `ı` and `İ` match `i`.
//! - `NotificationIconCompatibility` keeps one map per project and makes it anew for each `res`
//!   directory, so only the last directory's icons are reported.
//!
//! What dittomark does not know: a Gradle build's density splits (`getApplicableDensities`; taken
//! to be none) and which source sets lint's variant has (every `res` directory of a module
//! that is not a test source set counts). A Watch Face Format project (no `IconLocation`) is
//! recognised by the module's own manifests and `res/raw*` files; lint reads the merged
//! manifest, which also holds the libraries'. `NotificationIconCompatibility` knows notification
//! icons by their `ic_stat_` name only: lint also takes the drawables passed to `setSmallIcon`
//! in a method that constructs an `android.app.Notification.Builder`, which needs `R` resolved.
//! Of several non-bitmap files of one notification icon, lint reports the last in the order the
//! file system lists the folders (`File.listFiles`, unsorted: on APFS `drawable-v24` came before
//! `drawable-anydpi`); dittomark takes the last by name.
//! `IconMissingDensityFolder` reports at the `res` directory, which project checks can report at
//! only if discovery lists it as a `FileKind::Dir` entry.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static GIF_USAGE: RuleMeta = RuleMeta {
    id: "GifUsage",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_DENSITIES: RuleMeta = RuleMeta {
    id: "IconDensities",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_LOCATION: RuleMeta = RuleMeta {
    id: "IconLocation",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_MISSING_DENSITY_FOLDER: RuleMeta = RuleMeta {
    id: "IconMissingDensityFolder",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_MIXED_NINE_PATCH: RuleMeta = RuleMeta {
    id: "IconMixedNinePatch",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_NO_DPI: RuleMeta = RuleMeta {
    id: "IconNoDpi",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_XML_AND_PNG: RuleMeta = RuleMeta {
    id: "IconXmlAndPng",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NOTIFICATION_ICON_COMPATIBILITY: RuleMeta = RuleMeta {
    id: "NotificationIconCompatibility",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &GIF_USAGE,
    &ICON_DENSITIES,
    &ICON_LOCATION,
    &ICON_MISSING_DENSITY_FOLDER,
    &ICON_MIXED_NINE_PATCH,
    &ICON_NO_DPI,
    &ICON_XML_AND_PNG,
    &NOTIFICATION_ICON_COMPATIBILITY,
];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("IconDuplicatesConfig", "needs the bytes of the bitmaps (file sizes, then whole contents compared): project checks are given no way to locate a binary resource's bytes"),
    ("IconDuplicates", "needs the bytes of the bitmaps (file sizes, then whole contents compared): project checks are given no way to locate a binary resource's bytes"),
    ("IconColors", "needs the images' pixels"),
    ("IconDipSize", "needs the images' pixel dimensions (image headers): project checks are given no way to locate a binary resource's bytes"),
    ("IconExpectedSize", "needs the images' pixel dimensions, and which icons are launcher, action bar and notification icons from resolved calls (`setSmallIcon` on a `Notification.Builder`, `R.menu` references in `onCreateOptionsMenu`)"),
    ("IconExtension", "needs the images' format, read from their bytes by every `ImageIO` reader: project checks are given no way to locate a binary resource's bytes"),
    ("IconLauncherShape", "needs the images' pixels"),
    ("ConvertToWebp", "needs the bitmaps' file sizes (the finding is at the largest)"),
    ("WebpUnsupported", "needs the WebP header of each `.webp` (VP8 against VP8L/VP8X): project checks are given no way to locate a binary resource's bytes"),
];

/// A Watch Face Format project: its manifest's `<application>` has the WFF version `<property>`,
/// or a `res/raw*` XML file has a `<WatchFace>` root.
const WFF: u16 = 1;

/// One entry of a `res` directory that the detector lists: a `drawable*` or `mipmap*` folder, or a
/// file in one.
struct Entry<'a> {
    res: &'a str,
    folder: &'a str,
    /// `None` for the folder itself.
    name: Option<&'a str>,
    idx: u32,
}

/// A `drawable*` / `mipmap*` folder: its `FileKind::Dir` entry, and its files.
struct Folder<'a> {
    name: &'a str,
    dir: Option<u32>,
    files: Vec<(&'a str, u32)>,
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Raw, XmlKind::Other]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Manifest {
            // `hasWatchFaceFormatVersionProperty`: the first `<application>`'s `<property>`s.
            let Some(app) = subtags(f, root, b"application").next() else { return };
            for prop in subtags(f, app, b"property") {
                if f.attr_uri(prop, ANDROID_URI, b"name").is_some_and(|a| *f.value(a) == *b"com.google.wear.watchface.format.version") {
                    out.fact(WFF, prop, f.elem(prop).start, b"", b"", b"", 0);
                    return;
                }
            }
        } else if f.folder().starts_with("raw") && f.path.ends_with(".xml") && f.name(root) == b"WatchFace" {
            // `hasDeclarativeWatchFaceFile`: the document element's tag name, as written.
            out.fact(WFF, root, f.elem(root).start, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let check_folders = out.is_enabled(&ICON_DENSITIES)
            || out.is_enabled(&ICON_MISSING_DENSITY_FOLDER)
            || out.is_enabled(&ICON_NO_DPI)
            || out.is_enabled(&ICON_MIXED_NINE_PATCH)
            || out.is_enabled(&ICON_XML_AND_PNG);
        let check_location = out.is_enabled(&ICON_LOCATION);
        let check_gif = out.is_enabled(&GIF_USAGE);
        let check_notifications = out.is_enabled(&NOTIFICATION_ICON_COMPATIBILITY);
        if !(check_folders || check_location || check_gif || check_notifications) {
            return;
        }
        let mut entries: Vec<Entry> = Vec::new();
        for (i, file) in p.files.iter().enumerate() {
            let Some(e) = entry(&file.rel, file.kind == FileKind::Dir, i as u32) else { continue };
            if !p.in_test_sources(e.idx) {
                entries.push(e);
            }
        }
        if entries.is_empty() {
            return;
        }
        entries.sort_by(|a, b| (a.res, a.folder, a.name).cmp(&(b.res, b.folder, b.name)));
        let wff: Vec<u32> = p.own(WFF).iter().map(|f| p.module(f.file)).collect();
        // lint 9.6 reads `ANDROID_LINT_INCLUDE_LDPI` from its environment once; so does this.
        let ldpi = std::env::var("ANDROID_LINT_INCLUDE_LDPI").is_ok_and(|v| v.eq_ignore_ascii_case("true"));

        // The `res` directories, each with its folders, in lint's order per module.
        let mut dirs: Vec<(u32, u32, &str, u32, Vec<Folder>)> = Vec::new();
        let mut i = 0;
        while i < entries.len() {
            let res = entries[i].res;
            let mut folders: Vec<Folder> = Vec::new();
            let mut rank = u32::MAX;
            while i < entries.len() && entries[i].res == res {
                let e = &entries[i];
                rank = rank.min(p.lint_rank(e.idx));
                if folders.last().is_none_or(|f| f.name != e.folder) {
                    folders.push(Folder { name: e.folder, dir: None, files: Vec::new() });
                }
                let folder = folders.last_mut().unwrap();
                match e.name {
                    None => folder.dir = Some(e.idx),
                    Some(name) => folder.files.push((name, e.idx)),
                }
                i += 1;
            }
            let any = entries[i - 1].idx;
            dirs.push((p.module(any), rank, res, any, folders));
        }
        dirs.sort_by_key(|d| (d.0, d.1));

        let mut d = 0;
        while d < dirs.len() {
            let module = dirs[d].0;
            // `project.getMinSdk()`: the module's build, else the run's level.
            let min_sdk = p.module_info(dirs[d].3).and_then(|m| m.min_sdk).unwrap_or(p.min_sdk);
            let wff_project = wff.contains(&module);
            // `notificationIconFiles`: made anew for each `res` directory; the last one's is
            // reported.
            let mut notification_icons: Option<Vec<(&str, &str, u32)>> = None;
            while d < dirs.len() && dirs[d].0 == module {
                let (_, _, res, _, folders) = &dirs[d];
                let mut icons = (check_notifications && min_sdk < 21).then(Vec::new);
                let mut density: Vec<(&Folder, Vec<&str>)> = Vec::new();
                let mut other: Vec<(&Folder, Vec<&str>)> = Vec::new();
                for folder in folders {
                    check_drawable_dir(out, folder, check_location && !wff_project, check_gif, icons.as_mut());
                    if check_folders {
                        let mut names: Vec<&str> = folder.files.iter().map(|f| f.0).filter(|n| is_drawable_file(n)).collect();
                        names.sort_unstable();
                        names.dedup();
                        if is_density_folder(folder.name, ldpi) {
                            density.push((folder, names));
                        } else {
                            other.push((folder, names));
                        }
                    }
                }
                if check_folders && !density.is_empty() {
                    check_densities(p, out, res, &density, &other, ldpi);
                }
                if icons.is_some() {
                    notification_icons = icons;
                }
                d += 1;
            }
            for (base, path, idx) in notification_icons.unwrap_or_default() {
                if !is_bitmap_file(path) {
                    out.report_file(
                        &NOTIFICATION_ICON_COMPATIBILITY,
                        idx,
                        format!("Notification icon {base} has to have a raster image to support Android versions below 5.0 (API 21)"),
                    );
                }
            }
        }
    }
}

/// The entry a path of the project is, if it is a `drawable*` / `mipmap*` folder of a `res`
/// directory or a file in one.
fn entry(rel: &str, is_dir: bool, idx: u32) -> Option<Entry<'_>> {
    let (parent, last) = rel.rsplit_once('/')?;
    let (folder_path, name) = if is_dir { (rel, None) } else { (parent, Some(last)) };
    let (res, folder) = folder_path.rsplit_once('/')?;
    if !(res == "res" || res.ends_with("/res")) || !(folder.starts_with("drawable") || folder.starts_with("mipmap")) {
        return None;
    }
    Some(Entry { res, folder, name, idx })
}

/// `checkDrawableDir`, the parts that look at names only.
fn check_drawable_dir<'a>(out: &mut ProjectSink, folder: &Folder<'a>, location: bool, gif: bool, icons: Option<&mut Vec<(&'a str, &'a str, u32)>>) {
    // Watch Face Format projects keep bitmaps in `res/drawable` on purpose.
    if location && folder.name == "drawable" {
        for &(name, idx) in &folder.files {
            // `name.endsWith(DOT_XML)` is case-sensitive; the others are not.
            if name.ends_with(".xml") {
                continue;
            }
            if [".png", ".jpg", ".jpeg", ".webp", ".gif"].iter().any(|ext| ends_with_ic(name, ext)) {
                out.report_file(&ICON_LOCATION, idx, format!("Found bitmap drawable `res/drawable/{name}` in densityless folder"));
            }
        }
    }
    if gif {
        for &(name, idx) in &folder.files {
            if ends_with_ic(name, ".gif") {
                out.report_file(&GIF_USAGE, idx, "Using the `.gif` format for bitmaps is discouraged");
            }
        }
    }
    // `checkNotificationIconsCompatibility`: per base name, the first bitmap, else the last file.
    if let Some(icons) = icons {
        for &(name, idx) in &folder.files {
            let base = icon_base_name(name);
            // `isNotificationIcon`: by the naming convention (icons passed to `setSmallIcon` in
            // code are not known here).
            if !base.starts_with("ic_stat_") {
                continue;
            }
            match icons.iter_mut().find(|e| e.0 == base) {
                Some(e) if !is_bitmap_file(e.1) => *e = (base, name, idx),
                Some(_) => {}
                None => icons.push((base, name, idx)),
            }
        }
    }
}

/// `DENSITY_PATTERN`: `^drawable-(nodpi|xxxhdpi|xxhdpi|xhdpi|hdpi|mdpi)$` (and `ldpi` with
/// `ANDROID_LINT_INCLUDE_LDPI=true`).
fn is_density_folder(name: &str, ldpi: bool) -> bool {
    match name.strip_prefix("drawable-") {
        Some(q) => matches!(q, "nodpi" | "xxxhdpi" | "xxhdpi" | "xhdpi" | "hdpi" | "mdpi") || (ldpi && q == "ldpi"),
        None => false,
    }
}

/// `getRequiredDensityFolders` (no density splits known).
fn required_densities(ldpi: bool) -> &'static [&'static str] {
    const WITH_LDPI: [&str; 5] = ["drawable-ldpi", "drawable-mdpi", "drawable-hdpi", "drawable-xhdpi", "drawable-xxhdpi"];
    if ldpi {
        &WITH_LDPI
    } else {
        &WITH_LDPI[1..]
    }
}

/// `isNoDpiFolder`.
fn is_no_dpi(name: &str) -> bool {
    name.contains("-nodpi")
}

/// `checkDensities`.
fn check_densities(p: &Project, out: &mut ProjectSink, res: &str, density: &[(&Folder, Vec<&str>)], other: &[(&Folder, Vec<&str>)], ldpi: bool) {
    let required = required_densities(ldpi);
    if out.is_enabled(&ICON_MISSING_DENSITY_FOLDER) {
        let mut missing: Vec<&str> = required.iter().copied().filter(|r| !density.iter().any(|(f, _)| f.name == *r)).collect();
        let found_some = missing.len() < required.len();
        if !missing.is_empty() && found_some {
            // `Location.create(res)`: the `res` directory itself.
            if let Some(dir) = find_dir(p, res) {
                sort_java(&mut missing);
                let display = display_path(p, dir, res);
                out.report_dir(&ICON_MISSING_DENSITY_FOLDER, dir, format!("Missing density variation folders in `{display}`: {}", format_list(&missing, 0)));
            }
        }
    }

    if out.is_enabled(&ICON_NO_DPI) {
        let mut no_dpi: Vec<&str> = density.iter().filter(|(f, _)| is_no_dpi(f.name)).flat_map(|(_, n)| n.iter().copied()).collect();
        no_dpi.sort_unstable();
        no_dpi.dedup();
        if !no_dpi.is_empty() {
            let mut in_both: Vec<&str> = Vec::new();
            // `new File(folder, name)`: the folder's path and a name, which may be the `-nodpi`
            // folder's.
            let mut files: Vec<(String, u32)> = Vec::new();
            for (folder, names) in density {
                if is_no_dpi(folder.name) {
                    continue;
                }
                for name in name_intersection(&no_dpi, names) {
                    in_both.push(name);
                    let idx = folder.files.iter().find(|f| f.0 == name).map_or(u32::MAX, |f| f.1);
                    files.push((format!("{res}/{}/{name}", folder.name), idx));
                }
            }
            if !in_both.is_empty() {
                sort_java(&mut in_both);
                in_both.dedup();
                // The last file in path order is where it is reported. A `-nodpi` name that the
                // density folder does not have (`foo.png` against its `foo.jpg`) is a file that
                // does not exist, which dittomark cannot report at.
                files.sort();
                let (_, idx) = files.last().unwrap();
                if *idx != u32::MAX {
                    out.report_file(&ICON_NO_DPI, *idx, format!("The following images appear in both `-nodpi` and in a density folder: {}", format_list(&in_both, 10)));
                }
            }
        }
    }

    if out.is_enabled(&ICON_MIXED_NINE_PATCH) {
        check_mixed_nine_patches(out, res, density);
    }

    if out.is_enabled(&ICON_XML_AND_PNG) {
        check_xml_and_png(p, out, res, density, other);
    }

    if out.is_enabled(&ICON_DENSITIES) {
        let mut all: Vec<&str> = density.iter().filter(|(f, _)| !is_no_dpi(f.name)).flat_map(|(_, n)| n.iter().copied()).collect();
        all.sort_unstable();
        all.dedup();
        for (folder, names) in density {
            if is_no_dpi(folder.name) || names.len() == all.len() {
                continue;
            }
            let mut delta = name_differences(&all, names);
            if delta.is_empty() {
                continue;
            }
            sort_java(&mut delta);
            let mut found_in = String::new();
            if delta.len() == 1 {
                let mut defined: Vec<&str> = density.iter().filter(|(_, n)| n.contains(&delta[0])).map(|(f, _)| f.name).collect();
                if !defined.is_empty() {
                    sort_java(&mut defined);
                    found_in = format!(" (found in {})", format_list(&defined, 5));
                }
            }
            if !required.contains(&folder.name) {
                continue;
            }
            // `Location.create(file)` for the density folder.
            let Some(dir) = folder.dir else { continue };
            out.report_dir(&ICON_DENSITIES, dir, format!("Missing the following drawables in `{}`: {}{found_in}", folder.name, format_list(&delta, 5)));
        }
    }
}

/// `checkMixedNinePatches`: `foo.png` and `foo.9.png` in one density folder.
fn check_mixed_nine_patches(out: &mut ProjectSink, res: &str, density: &[(&Folder, Vec<&str>)]) {
    let mut conflicts: Vec<&str> = Vec::new();
    for (_, names) in density {
        for name in names {
            let base = icon_base_name(name);
            // A second name with this base, and both `.png` and `.9.png` present.
            if names.iter().filter(|n| icon_base_name(n) == base).count() > 1
                && names.iter().any(|n| n.len() == base.len() + 6 && n.starts_with(base) && n.ends_with(".9.png"))
                && names.iter().any(|n| n.len() == base.len() + 4 && n.starts_with(base) && n.ends_with(".png"))
            {
                conflicts.push(base);
            }
        }
    }
    if conflicts.is_empty() {
        return;
    }
    sort_java(&mut conflicts);
    conflicts.dedup();
    for base in conflicts {
        // Every file of a density folder with that base name; reported at the last by path.
        let mut files: Vec<(String, u32)> = Vec::new();
        for (folder, names) in density {
            for name in names {
                if icon_base_name(name) == base {
                    let idx = folder.files.iter().find(|f| f.0 == *name).map_or(u32::MAX, |f| f.1);
                    files.push((format!("{res}/{}/{name}", folder.name), idx));
                }
            }
        }
        files.sort();
        let (_, idx) = files.last().unwrap();
        out.report_file(&ICON_MIXED_NINE_PATCH, *idx, format!("The files `{base}.png` and `{base}.9.png` clash; both will map to `@drawable/{base}`"));
    }
}

/// The `ICON_XML_AND_PNG` part of `checkDensities`, over the density folders and the others.
fn check_xml_and_png(p: &Project, out: &mut ProjectSink, res: &str, density: &[(&Folder, Vec<&str>)], other: &[(&Folder, Vec<&str>)]) {
    let all = || density.iter().chain(other.iter());
    let mut xml: Vec<&str> = Vec::new();
    let mut bitmaps: Vec<&str> = Vec::new();
    for (folder, names) in all() {
        for &name in names {
            if ends_with_ic(name, ".xml") {
                // `.xml` files in version qualifier folders are left out.
                if !folder.name.contains("-v") {
                    xml.push(name);
                }
            } else if is_drawable_file(name) {
                bitmaps.push(name);
            }
        }
    }
    if xml.is_empty() || bitmaps.is_empty() {
        return;
    }
    xml.sort_unstable();
    xml.dedup();
    bitmaps.sort_unstable();
    bitmaps.dedup();
    let overlap = name_intersection(&xml, &bitmaps);
    let mut bases: Vec<&str> = overlap.iter().map(|n| lint_base_name(n)).collect();
    sort_java(&mut bases);
    bases.dedup();
    for base in bases {
        let mut files: Vec<(String, u32)> = Vec::new();
        for (folder, names) in all() {
            for &name in names {
                if lint_base_name(name) == base {
                    let idx = folder.files.iter().find(|f| f.0 == name).map_or(u32::MAX, |f| f.1);
                    files.push((format!("{res}/{}/{name}", folder.name), idx));
                }
            }
        }
        // `chainLocations` sorts the list in place; the names are then the first `.xml` and the
        // first other file in that order, as project-relative paths.
        files.sort();
        let mut names: Vec<String> = Vec::new();
        let (mut seen_xml, mut seen_other) = (false, false);
        for (path, idx) in &files {
            let is_xml = ends_with_ic(path, ".xml");
            if (is_xml && !seen_xml) || (!is_xml && !seen_other) {
                names.push(display_path(p, *idx, path).to_string());
                if is_xml {
                    seen_xml = true;
                } else {
                    seen_other = true;
                }
            }
        }
        let mut names: Vec<&str> = names.iter().map(String::as_str).collect();
        sort_java(&mut names);
        let (_, idx) = files.last().unwrap();
        out.report_file(&ICON_XML_AND_PNG, *idx, format!("The following images appear both as density independent `.xml` files and as bitmap files: {}", format_list(&names, 10)));
    }
}

/// `nameDifferences(a, b)`: the names of `a` and `b` whose base name is in `a` and not in `b`.
fn name_differences<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<&'a str> {
    let in_b = |base: &str| b.iter().any(|n| lint_base_name(n) == base);
    // A name of `b` has its base name in `b`: only `a`'s can qualify.
    a.iter().copied().filter(|n| !in_b(lint_base_name(n))).collect()
}

/// `nameIntersection(a, b)`: the names of `a` and `b` whose base name is in both.
fn name_intersection<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<&'a str> {
    let in_a = |base: &str| a.iter().any(|n| lint_base_name(n) == base);
    let in_b = |base: &str| b.iter().any(|n| lint_base_name(n) == base);
    let mut out: Vec<&str> = a.iter().chain(b.iter()).copied().filter(|n| in_a(lint_base_name(n)) && in_b(lint_base_name(n))).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `Lint.getBaseName`: up to the first dot, unless that is the first character.
fn lint_base_name(name: &str) -> &str {
    match name.find('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// `IconDetector.getBaseName`: up to the first dot (`.svn` is `""`).
fn icon_base_name(name: &str) -> &str {
    name.find('.').map_or(name, |i| &name[..i])
}

/// `isDrawableFile`: a bitmap or XML extension, ignoring case.
fn is_drawable_file(name: &str) -> bool {
    [".png", ".jpg", ".gif", ".xml", ".jpeg", ".webp"].iter().any(|ext| ends_with_ic(name, ext))
}

/// `SdkUtils.isBitmapFile`, over a path.
fn is_bitmap_file(path: &str) -> bool {
    [".png", ".9.png", ".gif", ".jpeg", ".jpg", ".bmp", ".webp", ".avif"].iter().any(|ext| ends_with_ic(path, ext))
}

/// `String.regionMatches(true, …)` at the end, for an ASCII suffix: Java compares the upper-case
/// forms, then their lower-case forms, so `ı` and `İ` match `i`, `ſ` matches `s` and the Kelvin
/// sign `k`.
fn ends_with_ic(s: &str, suffix: &str) -> bool {
    let mut chars = s.chars().rev();
    for want in suffix.bytes().rev() {
        let Some(c) = chars.next() else { return false };
        let folded = match c {
            'ı' | 'İ' => 'i',
            'ſ' => 's',
            '\u{212A}' => 'k',
            c => c.to_ascii_lowercase(),
        };
        if folded != want.to_ascii_lowercase() as char {
            return false;
        }
    }
    true
}

/// `Lint.formatList(strings, max)`: `", "`-joined, cut after `max` items (lint's driver
/// abbreviates) with `... (N more)`; `max` 0 is no limit. The list is sorted already.
fn format_list(items: &[&str], max: usize) -> String {
    let mut s = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        s.push_str(item);
        if max > 0 && i == max - 1 && items.len() > max {
            s.push_str(&format!("... ({} more)", items.len() - i - 1));
            break;
        }
    }
    s
}

/// Java's `String.compareTo` order (UTF-16 units).
fn sort_java(v: &mut [&str]) {
    v.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
}

/// The `FileKind::Dir` entry of a directory, if discovery lists it.
fn find_dir(p: &Project, path: &str) -> Option<u32> {
    p.files.iter().position(|f| f.kind == FileKind::Dir && f.rel == path).map(|i| i as u32)
}

/// `Project.getDisplayPath(file)`: the path relative to the lint project's directory (the Gradle
/// module, or the root in lint's command-line layout).
fn display_path<'a>(p: &Project, idx: u32, path: &'a str) -> &'a str {
    let module = if idx == u32::MAX { u32::MAX } else { p.module(idx) };
    match p.modules.get(module as usize) {
        Some(m) if !m.is_empty() => path.strip_prefix(m.as_str()).and_then(|r| r.strip_prefix('/')).unwrap_or(path),
        _ => path,
    }
}

/// `XmlUtils.getFirstSubTagByName` / `getNextTagByName`: the child elements whose DOM local name
/// (the tag after its prefix) is `tag`.
fn subtags<'a>(f: &'a XmlFile, e: u32, tag: &'a [u8]) -> impl Iterator<Item = u32> + 'a {
    f.children(e).filter(move |&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(ends_with_ic("a.PNG", ".png"));
        assert!(ends_with_ic("a.gıf", ".gif"));
        assert!(ends_with_ic("a.GİF", ".gif"));
        assert!(!ends_with_ic("png", ".png"));
        assert!(!ends_with_ic("a.pn", ".png"));
        assert_eq!(lint_base_name(".svn"), ".svn");
        assert_eq!(icon_base_name(".svn"), "");
        assert_eq!(lint_base_name("a.9.png"), "a");
        assert_eq!(format_list(&["a", "b", "c"], 2), "a, b... (1 more)");
        assert_eq!(format_list(&["a", "b"], 2), "a, b");
        assert_eq!(name_intersection(&["a.png", "b.png"], &["a.xml"]), vec!["a.png", "a.xml"]);
        assert_eq!(name_differences(&["a.png", "b.png"], &["a.xml"]), vec!["b.png"]);
        assert!(is_density_folder("drawable-hdpi", false));
        assert!(!is_density_folder("drawable-hdpi-v21", false));
        assert!(!is_density_folder("mipmap-hdpi", false));
        assert!(!is_density_folder("drawable-ldpi", false));
        assert!(is_density_folder("drawable-ldpi", true));
    }
}
