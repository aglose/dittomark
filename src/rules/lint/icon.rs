//! lint's `IconDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IconDetector.java`.
//! Issues:
//! - IconDuplicatesConfig: Identical bitmaps across various configurations (bytecode-or-binary)
//! - IconDuplicates: Duplicated icons under different names (bytecode-or-binary)
//! - GifUsage: Using .gif format for bitmaps is discouraged (xml-cross)
//! - IconColors: Icon colors do not follow the recommended visual style (bytecode-or-binary)
//! - IconDensities: Icon densities validation (xml-cross)
//! - IconDipSize: Icon density-independent size validation (bytecode-or-binary)
//! - IconExpectedSize: Icon has incorrect size (bytecode-or-binary, off by default)
//! - IconExtension: Icon format does not match the file extension (bytecode-or-binary)
//! - IconLauncherShape: The launcher icon shape should use a distinct silhouette (bytecode-or-binary)
//! - IconLocation: Image defined in density-independent drawable folder (xml-cross)
//! - IconMissingDensityFolder: Missing density folder (xml-cross)
//! - IconMixedNinePatch: Clashing PNG and 9-PNG files (xml-cross)
//! - IconNoDpi: Icon appears in both -nodpi and dpi folders (xml-cross)
//! - IconXmlAndPng: Icon is specified both as .xml file and as a bitmap (xml-cross)
//! - NotificationIconCompatibility: Notification Icon Compatibility (xml-cross)
//! - ConvertToWebp: Convert to WebP (bytecode-or-binary, off by default)
//! - WebpUnsupported: WebP Unsupported (bytecode-or-binary)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ICON_DUPLICATES_CONFIG: RuleMeta = RuleMeta {
    id: "IconDuplicatesConfig",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_DUPLICATES: RuleMeta = RuleMeta {
    id: "IconDuplicates",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GIF_USAGE: RuleMeta = RuleMeta {
    id: "GifUsage",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_COLORS: RuleMeta = RuleMeta {
    id: "IconColors",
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

pub static ICON_DIP_SIZE: RuleMeta = RuleMeta {
    id: "IconDipSize",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_EXPECTED_SIZE: RuleMeta = RuleMeta {
    id: "IconExpectedSize",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_EXTENSION: RuleMeta = RuleMeta {
    id: "IconExtension",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ICON_LAUNCHER_SHAPE: RuleMeta = RuleMeta {
    id: "IconLauncherShape",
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

pub static CONVERT_TO_WEBP: RuleMeta = RuleMeta {
    id: "ConvertToWebp",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WEBP_UNSUPPORTED: RuleMeta = RuleMeta {
    id: "WebpUnsupported",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ICON_DUPLICATES_CONFIG, &ICON_DUPLICATES, &GIF_USAGE, &ICON_COLORS, &ICON_DENSITIES, &ICON_DIP_SIZE, &ICON_EXPECTED_SIZE, &ICON_EXTENSION, &ICON_LAUNCHER_SHAPE, &ICON_LOCATION, &ICON_MISSING_DENSITY_FOLDER, &ICON_MIXED_NINE_PATCH, &ICON_NO_DPI, &ICON_XML_AND_PNG, &NOTIFICATION_ICON_COMPATIBILITY, &CONVERT_TO_WEBP, &WEBP_UNSUPPORTED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
