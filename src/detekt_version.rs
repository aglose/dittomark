//! The detekt 2.0 releases whose defaults dittomark can follow (`[detekt] version` in
//! `dittomark.toml`). dittomark's rules follow 2.0.0-alpha.7; for an earlier release, these
//! tables hold how its default configuration differs from alpha.7's: which rules exist, which are
//! on by default, and the default values of options.
//!
//! The tables come from detekt's own `detekt-core/src/main/resources/default-detekt-config.yml` at
//! each release's tag (`v2.0.0-alpha.N`), compared with alpha.7's over every rule, ported or not.
//! alpha.4 and alpha.5 have the same file; alpha.6 adds only options of rules dittomark does not
//! port (`AbstractClassCanBeInterface`'s `ignoreSealedClasses`, `UnnecessaryFullyQualifiedName`'s
//! `ignoredFullyQualifiedNames`), so the three share every difference listed here. Every
//! difference goes one way: no rule is on by default in an earlier release and off in alpha.7, so
//! an earlier release only lacks rules or has them off. Releases before alpha.4 renamed rules and
//! options as well, so they are not supported.
//!
//! What a rule reports is not versioned: a rule whose code changed between releases reports as in
//! alpha.7 (docs/KNOWN-GAPS.md lists the known changes). The rule sets are alpha.7's too: about 40
//! rules moved to `standard-library` in alpha.7.

use std::fmt;

/// A detekt release, oldest first, so releases compare by age.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum DetektVersion {
    Alpha4,
    Alpha5,
    Alpha6,
    /// The release dittomark's rules follow, and the default.
    #[default]
    Alpha7,
}

use DetektVersion::*;

/// Every supported release, oldest first.
pub const SUPPORTED: &[DetektVersion] = &[Alpha4, Alpha5, Alpha6, Alpha7];

/// Rules that are not in detekt before the release named (detekt's `@since` / the default
/// configuration). All of them are off by default in the release that adds them.
const ADDED_IN: &[(&str, DetektVersion)] = &[
    ("AvoidDollarLiteralInterpolation", Alpha7),
    ("CollapseAnnotationUseSiteTargets", Alpha7),
    ("EqualsWithHashCodeUseSameFields", Alpha7),
    ("ForbiddenSuperclass", Alpha7),
    ("IgnoredJavaDefaultMethod", Alpha7),
    ("MissingStackTraceRecoverable", Alpha7),
    ("OneTopLevelClassOrObjectPerFile", Alpha7),
    ("UnnecessaryChainedSafeCall", Alpha7),
    ("UnnecessaryCompanionObjectAccess", Alpha7),
    ("UnnecessarySubjectlessWhen", Alpha7),
];

/// Rules on by default from the release named, and off by default before it.
const ACTIVE_BY_DEFAULT_SINCE: &[(&str, DetektVersion)] = &[
    ("CharArrayToStringCall", Alpha7),
    ("ErrorUsageWithThrowable", Alpha7),
    ("ExplicitCollectionElementAccessMethod", Alpha7),
    ("MissingSuperCall", Alpha7),
    ("ObjectExtendsThrowable", Alpha7),
    ("RedundantConstructorKeyword", Alpha7),
    ("StringShouldBeRawString", Alpha7),
    ("UnnecessaryBracesAroundTrailingLambda", Alpha7),
    ("UnusedImport", Alpha7),
    ("UseEmptyCounterpart", Alpha7),
];

/// Options whose default value changed: (rule, option, the default before the release, the
/// release that changed it).
const OPTION_DEFAULT_BEFORE: &[(&str, &str, &str, DetektVersion)] =
    &[("DestructuringDeclarationWithTooManyEntries", "maxDestructuringEntries", "3", Alpha7)];

impl DetektVersion {
    /// The release's name, as detekt numbers it and as `[detekt] version` takes it.
    pub fn name(self) -> &'static str {
        match self {
            Alpha4 => "2.0.0-alpha.4",
            Alpha5 => "2.0.0-alpha.5",
            Alpha6 => "2.0.0-alpha.6",
            Alpha7 => "2.0.0-alpha.7",
        }
    }

    /// The release a `[detekt] version` value names; an unsupported one is an error that lists
    /// the supported values.
    pub fn parse(s: &str) -> Result<DetektVersion, String> {
        SUPPORTED.iter().copied().find(|v| v.name() == s).ok_or_else(|| {
            let names: Vec<&str> = SUPPORTED.iter().map(|v| v.name()).collect();
            format!("detekt version `{s}` is not supported; supported: {}", names.join(", "))
        })
    }

    /// Whether the release has this rule.
    pub fn has_rule(self, id: &str) -> bool {
        ADDED_IN.iter().all(|&(r, since)| r != id || self >= since)
    }

    /// Whether the rule is on in this release's default configuration, given alpha.7's answer.
    pub fn default_active(self, id: &str, alpha7: bool) -> bool {
        let off_before = ACTIVE_BY_DEFAULT_SINCE.iter().any(|&(r, since)| r == id && self < since);
        alpha7 && !off_before && self.has_rule(id)
    }

    /// The options of one rule whose default in this release is not alpha.7's: (option, value).
    pub fn option_defaults<'a>(self, id: &'a str) -> impl Iterator<Item = (&'static str, &'static str)> + 'a {
        OPTION_DEFAULT_BEFORE.iter().filter(move |&&(r, _, _, since)| r == id && self < since).map(|&(_, o, v, _)| (o, v))
    }
}

impl fmt::Display for DetektVersion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_unknown_ones_list_the_supported() {
        for &v in SUPPORTED {
            assert_eq!(DetektVersion::parse(v.name()), Ok(v));
        }
        let e = DetektVersion::parse("1.23.8").unwrap_err();
        assert!(e.contains("`1.23.8`") && e.contains("2.0.0-alpha.4, 2.0.0-alpha.5, 2.0.0-alpha.6, 2.0.0-alpha.7"), "{e}");
        assert!(DetektVersion::parse("2.0.0-alpha.3").is_err());
        assert_eq!(DetektVersion::default(), Alpha7);
    }

    #[test]
    fn alpha7_changes_nothing() {
        for id in ["RedundantConstructorKeyword", "OneTopLevelClassOrObjectPerFile", "MagicNumber"] {
            assert!(Alpha7.has_rule(id));
            assert!(Alpha7.default_active(id, true));
            assert!(!Alpha7.default_active(id, false));
        }
        assert_eq!(Alpha7.option_defaults("DestructuringDeclarationWithTooManyEntries").count(), 0);
    }

    #[test]
    fn earlier_releases_differ_as_their_default_configuration_does() {
        for v in [Alpha4, Alpha5, Alpha6] {
            assert!(!v.default_active("RedundantConstructorKeyword", true));
            assert!(!v.default_active("StringShouldBeRawString", true));
            assert!(v.default_active("MagicNumber", true));
            assert!(!v.default_active("OneTopLevelClassOrObjectPerFile", true));
            assert!(!v.has_rule("OneTopLevelClassOrObjectPerFile"));
            assert!(!v.has_rule("EqualsWithHashCodeUseSameFields"));
            assert!(v.has_rule("RedundantConstructorKeyword"));
            assert_eq!(
                v.option_defaults("DestructuringDeclarationWithTooManyEntries").collect::<Vec<_>>(),
                [("maxDestructuringEntries", "3")]
            );
            assert_eq!(v.option_defaults("MagicNumber").count(), 0);
        }
    }

    /// Every rule the tables name is a detekt rule dittomark knows (ported or not), so a typo
    /// cannot leave a difference unapplied.
    #[test]
    fn tables_name_known_rules() {
        let known: Vec<&str> = crate::rules::detekt::known()
            .iter()
            .map(|(m, _)| m.id)
            .chain(crate::rules::inventory::NOT_PORTED.iter().map(|&(_, _, id, _, _)| id))
            .collect();
        let named = ADDED_IN.iter().map(|&(r, _)| r).chain(ACTIVE_BY_DEFAULT_SINCE.iter().map(|&(r, _)| r)).chain(OPTION_DEFAULT_BEFORE.iter().map(|&(r, ..)| r));
        for id in named {
            assert!(known.contains(&id), "{id} is not a known detekt rule");
        }
    }
}
