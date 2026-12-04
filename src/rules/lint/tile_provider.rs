//! lint's `TileProviderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TileProviderDetector.kt`.
//! Issues:
//! - TileProviderPermissions: TileProvider does not set permission (xml-local)
//! - TilePreviews: TileProvider does not have a preview (xml-local)
//! - TilePreviewImageFormat: Tile preview is not compliant with standards (bytecode-or-binary)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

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
    aliases: &[],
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

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
