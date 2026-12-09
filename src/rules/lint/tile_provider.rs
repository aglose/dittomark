//! lint's `TileProviderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TileProviderDetector.kt`.
//! Issues:
//! - TileProviderPermissions: TileProvider does not set permission (xml-local)
//! - TilePreviews: TileProvider does not have a preview (xml-local)
//! - TilePreviewImageFormat: Tile preview is not compliant with standards (binary)
//!
//! A `<service>` with an `<intent-filter>` holding an `<action
//! android:name="androidx.wear.tiles.action.BIND_TILE_PROVIDER">` is checked once per such
//! action (two matching actions report twice, as lint does): its `android:permission` must be the
//! tile provider permission, and it needs a `<meta-data android:name="androidx.wear.tiles.PREVIEW">`
//! unless it is also a Wear widget service. Sub-elements are found as `XmlUtils.getFirstSubTagByName`
//! finds them: by DOM local name (the tag after any prefix).
//!
//! `TilePreviewImageFormat`: each preview `<meta-data>` whose `android:resource` is
//! `@drawable/name` names an icon (a later one of the same name replaces it). In a Wear OS project
//! (`WearDetector.isWearProject`, decided as `WearMaterialTheme` decides it: the module's manifests
//! and those of the modules it depends on), every file of a `drawable*` folder that is not XML and
//! whose name without its extension is the icon's is measured as lint measures it: by the
//! `ImageIO` readers of the file's extension (`getImageReadersBySuffix`), the first whose
//! `getWidth` does not throw, else 0 by 0. An icon some file of which is not square, or under 384
//! pixels either way, is reported at the `android:resource` value: once for the ratio and once for
//! the size. A reader that greenlight does not follow (GIF, BMP and TIFF readers given another
//! format, whose headers they do not check first) leaves the icon undecided.

use crate::image::{self, Format, Known};
use crate::rules::prelude::*;

use super::foreground_service_permission::depends_on;

/// A preview `<meta-data>`: `a` is the icon's name, at the `android:resource` value.
const PREVIEW: u16 = 1;
/// A manifest's `<uses-feature android:name="android.hardware.type.watch">`; `n` is 1 when it has
/// a `tools:node` (the merger could drop it).
const WATCH: u16 = 2;

pub const IMPLEMENTED: bool = true;

pub static TILE_PROVIDER_PERMISSIONS: RuleMeta = RuleMeta {
    id: "TileProviderPermissions",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TILE_PREVIEWS: RuleMeta = RuleMeta {
    id: "TilePreviews",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &["SquareAndRoundTilePreviews"],
};

pub static TILE_PREVIEW_IMAGE_FORMAT: RuleMeta = RuleMeta {
    id: "TilePreviewImageFormat",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TILE_PROVIDER_PERMISSIONS, &TILE_PREVIEWS, &TILE_PREVIEW_IMAGE_FORMAT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const BIND_TILE_PROVIDER_ACTION: &[u8] = b"androidx.wear.tiles.action.BIND_TILE_PROVIDER";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["service"]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        for e in f.children(root) {
            if f.name(e) == b"uses-feature" && android_is(f, e, b"name", b"android.hardware.type.watch") {
                let node = f.tools_attr(e, b"node").is_some() as u64;
                out.fact(WATCH, e, f.elem(e).start, b"", b"", b"", node);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&TILE_PREVIEW_IMAGE_FORMAT) {
            return;
        }
        let previews = p.own_lint_order(PREVIEW);
        if previews.is_empty() {
            return;
        }
        let watches = p.own(WATCH);
        // Per module (lint's project): the last preview of each name, if the project is Wear OS's.
        let mut modules: Vec<u32> = previews.iter().map(|f| p.module(f.file)).collect();
        modules.sort_unstable();
        modules.dedup();
        for module in modules {
            let any = previews.iter().find(|f| p.module(f.file) == module).unwrap();
            let wear = if p.module_info(any.file).is_none() {
                watches.iter().any(|w| p.path(w.file) == "AndroidManifest.xml")
            } else {
                let mine: Vec<&Fact> = watches.iter().filter(|w| p.module(w.file) == module || depends_on(p, module, p.module(w.file))).collect();
                if mine.iter().any(|w| w.n != 0) {
                    continue;
                }
                !mine.is_empty()
            };
            if !wear {
                continue;
            }
            let mut icons: Vec<&Fact> = Vec::new();
            for &f in previews.iter().filter(|f| p.module(f.file) == module && !p.in_test_sources(f.file)) {
                icons.retain(|g| p.s(g.a) != p.s(f.a));
                icons.push(f);
            }
            // The module's `drawable*` files that are not XML.
            let mut files: Vec<(u32, &str)> = Vec::new();
            for (i, sf) in p.files.iter().enumerate() {
                let i = i as u32;
                if sf.kind == FileKind::Dir || p.module(i) != module || p.in_test_sources(i) {
                    continue;
                }
                let Some((dir, name)) = sf.rel.rsplit_once('/') else { continue };
                let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
                if !(res == "res" || res.ends_with("/res")) || !(folder == "drawable" || folder.starts_with("drawable-")) || name.ends_with(".xml") {
                    continue;
                }
                files.push((i, name));
            }
            for icon in icons {
                // `File.nameWithoutExtension`: up to the last dot.
                let want = p.str(icon.a);
                let matching: Vec<u32> = files.iter().filter(|(_, n)| n.rsplit_once('.').map_or(*n, |(stem, _)| stem) == want).map(|f| f.0).collect();
                if matching.is_empty() {
                    continue;
                }
                let sizes = p.read_files(&matching, |file, bytes| suffix_size(p.path(file), bytes));
                if sizes.iter().any(|s| *s == Known::Unknown) {
                    continue;
                }
                let (mut ratio, mut small) = (false, false);
                for s in sizes {
                    let Known::Is((w, h)) = s else { continue };
                    ratio |= w != h;
                    small |= w < 384 || h < 384;
                }
                if ratio {
                    out.report(&TILE_PREVIEW_IMAGE_FORMAT, icon, "Tile previews should have 1:1 aspect ratio");
                }
                if small {
                    out.report(&TILE_PREVIEW_IMAGE_FORMAT, icon, "Tile previews should be at least 384px by 384px");
                }
            }
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        for filter in subtags(f, e, b"intent-filter") {
            for action in subtags(f, filter, b"action") {
                if android_is(f, action, b"name", BIND_TILE_PROVIDER_ACTION) {
                    check_tile_provider(f, e, out);
                    check_previews(f, e, out);
                    preview_facts(f, e, out);
                }
            }
        }
    }
}

/// `checkResourcesWithIcons`, the part that waits for the images: each preview `<meta-data>` with
/// an `android:resource` of `@drawable/name`, noted at the value.
fn preview_facts(f: &XmlFile, service: u32, out: &mut Sink) {
    for m in subtags(f, service, b"meta-data") {
        if !android_is(f, m, b"name", b"androidx.wear.tiles.PREVIEW") {
            continue;
        }
        let Some(a) = f.attr_uri(m, ANDROID_URI, b"resource") else { continue };
        if let Some(name) = f.value(a).strip_prefix(b"@drawable/") {
            out.fact(PREVIEW, m, a.value_start, name, b"", b"", 0);
        }
    }
}

/// `getImageDimensions`: the readers for the file's extension (`File.extension`, after the last
/// dot), the first that reads a size; else 0 by 0.
fn suffix_size(path: &str, bytes: Option<&[u8]>) -> Known<(u32, u32)> {
    let Some(bytes) = bytes else { return Known::Unknown };
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let Some(format) = Format::by_suffix(ext) else { return Known::Is((0, 0)) };
    match image::reader(bytes) {
        Known::Is(Some(f)) if f == format => match image::reader_size(bytes, f) {
            Known::Is(Some(s)) => Known::Is(s),
            Known::Is(None) => Known::Is((0, 0)),
            Known::Unknown => Known::Unknown,
        },
        // The PNG reader checks the signature, libjpeg the start of image: they throw.
        _ if matches!(format, Format::Png | Format::Jpeg) => Known::Is((0, 0)),
        _ => Known::Unknown,
    }
}

/// `checkTileProvider`: at the service's tag name.
fn check_tile_provider(f: &XmlFile, service: u32, out: &mut Sink) {
    if !android_is(f, service, b"permission", b"com.google.android.wearable.permission.BIND_TILE_PROVIDER") {
        out.report(&TILE_PROVIDER_PERMISSIONS, service, f.elem(service).name_start, "TileProvider does not specify BIND_TILE_PROVIDER permission");
    }
}

/// `checkResourcesWithIcons`, as far as it reports by itself: no preview `<meta-data>`.
fn check_previews(f: &XmlFile, service: u32, out: &mut Sink) {
    let has_preview = subtags(f, service, b"meta-data").any(|m| android_is(f, m, b"name", b"androidx.wear.tiles.PREVIEW"));
    if !has_preview && !is_wear_widget_service(f, service) {
        out.report_elem(&TILE_PREVIEWS, f, service, "Tiles need preview assets");
    }
}

/// `isWearWidgetService`.
fn is_wear_widget_service(f: &XmlFile, service: u32) -> bool {
    for filter in subtags(f, service, b"intent-filter") {
        for action in subtags(f, filter, b"action") {
            if android_is(f, action, b"name", b"androidx.glance.wear.action.BIND_WIDGET_PROVIDER") || android_is(f, action, b"name", b"androidx.glance.wear.action.BIND_GLANCE_WIDGET_PROVIDER") {
                return true;
            }
        }
    }
    subtags(f, service, b"meta-data").any(|m| android_is(f, m, b"name", b"androidx.glance.wear.widget.provider"))
}

/// `getAttributeNS(ANDROID_URI, name) == want`: the DOM value (empty when absent; `want` never is).
fn android_is(f: &XmlFile, e: u32, name: &[u8], want: &[u8]) -> bool {
    f.attr_uri(e, ANDROID_URI, name).is_some_and(|a| *f.value(a) == *want)
}

/// `XmlUtils.getFirstSubTagByName` / `getNextTagByName`: the child elements whose DOM local name
/// (the tag after its prefix) is `tag`.
fn subtags<'a>(f: &'a XmlFile, e: u32, tag: &'a [u8]) -> impl Iterator<Item = u32> + 'a {
    f.children(e).filter(move |&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
}
