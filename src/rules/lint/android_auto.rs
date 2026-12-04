//! lint's `AndroidAutoDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AndroidAutoDetector.java`.
//! Issues:
//! - InvalidUsesTagAttribute: Invalid name attribute for uses element (xml-local)
//! - MissingIntentFilterForMediaSearch: Missing MEDIA_PLAY_FROM_SEARCH intent-filter (xml-cross)
//! - MissingMediaBrowserServiceIntentFilter: Missing MediaBrowserService intent-filter (xml-cross)
//! - MissingOnPlayFromSearch: Missing onPlayFromSearch (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_USES_TAG_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidUsesTagAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH: RuleMeta = RuleMeta {
    id: "MissingIntentFilterForMediaSearch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER: RuleMeta = RuleMeta {
    id: "MissingMediaBrowserServiceIntentFilter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_ON_PLAY_FROM_SEARCH: RuleMeta = RuleMeta {
    id: "MissingOnPlayFromSearch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_USES_TAG_ATTRIBUTE, &MISSING_INTENT_FILTER_FOR_MEDIA_SEARCH, &MISSING_MEDIA_BROWSER_SERVICE_INTENT_FILTER, &MISSING_ON_PLAY_FROM_SEARCH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
