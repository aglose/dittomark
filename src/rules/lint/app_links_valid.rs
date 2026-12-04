//! lint's `AppLinksValidDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppLinksValidDetector.kt`.
//! Issues:
//! - AppLinkWarning: App Link warning (xml-local)
//! - AppLinkSplitToWebAndCustom: Android App links should only use http(s) schemes (xml-local)
//! - IntentFilterUniqueDataAttributes: Data tags should only declare unique attributes (xml-local)
//! - TestAppLink: Unmatched URLs (xml-local)
//! - AppLinkUriRelativeFilterGroupError: URI relative filter group invalid (xml-local)
//! - AppLinkUrlError: URI invalid (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_LINK_WARNING: RuleMeta = RuleMeta {
    id: "AppLinkWarning",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static APP_LINK_SPLIT_TO_WEB_AND_CUSTOM: RuleMeta = RuleMeta {
    id: "AppLinkSplitToWebAndCustom",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static INTENT_FILTER_UNIQUE_DATA_ATTRIBUTES: RuleMeta = RuleMeta {
    id: "IntentFilterUniqueDataAttributes",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TEST_APP_LINK: RuleMeta = RuleMeta {
    id: "TestAppLink",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static APP_LINK_URI_RELATIVE_FILTER_GROUP_ERROR: RuleMeta = RuleMeta {
    id: "AppLinkUriRelativeFilterGroupError",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static APP_LINK_URL_ERROR: RuleMeta = RuleMeta {
    id: "AppLinkUrlError",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_LINK_WARNING, &APP_LINK_SPLIT_TO_WEB_AND_CUSTOM, &INTENT_FILTER_UNIQUE_DATA_ATTRIBUTES, &TEST_APP_LINK, &APP_LINK_URI_RELATIVE_FILTER_GROUP_ERROR, &APP_LINK_URL_ERROR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
