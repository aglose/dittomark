//! lint's `TileProviderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TileProviderDetector.kt`.
//! Issues:
//! - TileProviderPermissions: TileProvider does not set permission (xml-local)
//! - TilePreviews: TileProvider does not have a preview (xml-local)
//! - TilePreviewImageFormat: Tile preview is not compliant with standards (bytecode-or-binary)
//!
//! Ported: the two manifest issues. A `<service>` with an `<intent-filter>` holding an `<action
//! android:name="androidx.wear.tiles.action.BIND_TILE_PROVIDER">` is checked once per such
//! action (two matching actions report twice, as lint does): its `android:permission` must be the
//! tile provider permission, and it needs a `<meta-data android:name="androidx.wear.tiles.PREVIEW">`
//! unless it is also a Wear widget service. Sub-elements are found as `XmlUtils.getFirstSubTagByName`
//! finds them: by DOM local name (the tag after any prefix).

use crate::rules::prelude::*;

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

pub static ISSUES: &[&RuleMeta] = &[&TILE_PROVIDER_PERMISSIONS, &TILE_PREVIEWS];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "TilePreviewImageFormat",
    "needs the pixel dimensions of the preview images (`ImageIO` over every image reader for the file's suffix), which project checks cannot read: they are given no way to locate a binary resource's bytes",
)];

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

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        for filter in subtags(f, e, b"intent-filter") {
            for action in subtags(f, filter, b"action") {
                if android_is(f, action, b"name", BIND_TILE_PROVIDER_ACTION) {
                    check_tile_provider(f, e, out);
                    check_previews(f, e, out);
                }
            }
        }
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
