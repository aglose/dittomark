//! lint's `GradleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GradleDetector.kt`.
//! Issues:
//! - AccidentalOctal: Accidental Octal (gradle)
//! - AndroidGradlePluginVersion: Obsolete Android Gradle Plugin Version (gradle)
//! - AnnotationProcessorOnCompilePath: Annotation Processor on Compile Classpath (gradle)
//! - BomWithoutPlatform: Using a BOM without platform call (gradle)
//! - UseOfBundledGooglePlayServices: Use of bundled version of Google Play services (gradle)
//! - ChromeOsAbiSupport: Missing ABI Support for ChromeOS (gradle)
//! - GradleCompatible: Incompatible Gradle Versions (gradle)
//! - CoreLibDesugaringV1: Android 15 requires desugar_jdk_libs 2.+ (gradle)
//! - DataBindingWithoutKapt: Data Binding without Annotation Processing (gradle)
//! - GradleDependency: Obsolete Gradle Dependency (gradle)
//! - GradleDeprecated: Deprecated Gradle Construct (gradle)
//! - GradleDeprecatedConfiguration: Deprecated Gradle Configuration (gradle)
//! - OutdatedLibrary: Outdated Library (gradle)
//! - DevModeObsolete: Dev Mode Obsolete (gradle)
//! - DuplicatePlatformClasses: Duplicate Platform Classes (gradle)
//! - EditedTargetSdkVersion: Manually Edited TargetSdkVersion (gradle)
//! - ExpiredTargetSdkVersion: TargetSdkVersion No Longer Supported (gradle)
//! - ExpiringTargetSdkVersion: TargetSdkVersion Soon Expiring (gradle)
//! - GradleGetter: Gradle Implicit Getter Call (gradle)
//! - GradlePluginVersion: Incompatible Android Gradle Plugin (gradle)
//! - HighAppVersionCode: VersionCode too high (gradle)
//! - GradleIdeError: Gradle IDE Support Issues (gradle)
//! - InstantAppDeprecation: Instant App Deprecation (gradle)
//! - JavaPluginLanguageLevel: No Explicit Java Language Level Given (gradle)
//! - JcenterRepositoryObsolete: JCenter Maven repository is read-only (gradle)
//! - KaptUsageInsteadOfKsp: Kapt usage should be replaced with KSP (gradle)
//! - KtxExtensionAvailable: KTX Extension Available (gradle)
//! - LifecycleAnnotationProcessorWithJava8: Lifecycle Annotation Processor with Java 8 Compile Option (gradle)
//! - MinSdkTooLow: API Version Too Low (gradle, off by default)
//! - SimilarGradleDependency: Multiple Versions Gradle Dependency (gradle)
//! - NotInterpolated: Incorrect Interpolation (gradle)
//! - GradlePath: Gradle Path Issues (gradle)
//! - PlaySdkIndexDeprecated: Library is marked as deprecated in SDK Index (gradle)
//! - PlaySdkIndexGenericIssues: Library has issues in SDK Index (gradle)
//! - PlaySdkIndexNonCompliant: Library has policy issues in SDK Index (gradle)
//! - PlaySdkIndexVulnerability: Library has vulnerability issues in SDK Index (gradle)
//! - GradleDynamicVersion: Gradle Dynamic Version (gradle)
//! - NewerVersionAvailable: Newer Library Versions Available (gradle)
//! - R8GradualApi: R8 Gradual API can be used only with experimental flag (gradle)
//! - RiskyLibrary: Libraries with Privacy or Security Risks (gradle)
//! - StringShouldBeInt: String should be int (gradle)
//! - UseTomlInstead: Use TOML Version Catalog Instead (gradle)
//! - OldTargetApi: Target SDK attribute is not targeting latest version (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ACCIDENTAL_OCTAL: RuleMeta = RuleMeta {
    id: "AccidentalOctal",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ANDROID_GRADLE_PLUGIN_VERSION: RuleMeta = RuleMeta {
    id: "AndroidGradlePluginVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ANNOTATION_PROCESSOR_ON_COMPILE_PATH: RuleMeta = RuleMeta {
    id: "AnnotationProcessorOnCompilePath",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static BOM_WITHOUT_PLATFORM: RuleMeta = RuleMeta {
    id: "BomWithoutPlatform",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_OF_BUNDLED_GOOGLE_PLAY_SERVICES: RuleMeta = RuleMeta {
    id: "UseOfBundledGooglePlayServices",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static CHROME_OS_ABI_SUPPORT: RuleMeta = RuleMeta {
    id: "ChromeOsAbiSupport",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_COMPATIBLE: RuleMeta = RuleMeta {
    id: "GradleCompatible",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static CORE_LIB_DESUGARING_V1: RuleMeta = RuleMeta {
    id: "CoreLibDesugaringV1",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static DATA_BINDING_WITHOUT_KAPT: RuleMeta = RuleMeta {
    id: "DataBindingWithoutKapt",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_DEPENDENCY: RuleMeta = RuleMeta {
    id: "GradleDependency",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_DEPRECATED: RuleMeta = RuleMeta {
    id: "GradleDeprecated",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_DEPRECATED_CONFIGURATION: RuleMeta = RuleMeta {
    id: "GradleDeprecatedConfiguration",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static OUTDATED_LIBRARY: RuleMeta = RuleMeta {
    id: "OutdatedLibrary",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DEV_MODE_OBSOLETE: RuleMeta = RuleMeta {
    id: "DevModeObsolete",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DUPLICATE_PLATFORM_CLASSES: RuleMeta = RuleMeta {
    id: "DuplicatePlatformClasses",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static EDITED_TARGET_SDK_VERSION: RuleMeta = RuleMeta {
    id: "EditedTargetSdkVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPIRED_TARGET_SDK_VERSION: RuleMeta = RuleMeta {
    id: "ExpiredTargetSdkVersion",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPIRING_TARGET_SDK_VERSION: RuleMeta = RuleMeta {
    id: "ExpiringTargetSdkVersion",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_GETTER: RuleMeta = RuleMeta {
    id: "GradleGetter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_PLUGIN_VERSION: RuleMeta = RuleMeta {
    id: "GradlePluginVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static HIGH_APP_VERSION_CODE: RuleMeta = RuleMeta {
    id: "HighAppVersionCode",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_IDE_ERROR: RuleMeta = RuleMeta {
    id: "GradleIdeError",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static INSTANT_APP_DEPRECATION: RuleMeta = RuleMeta {
    id: "InstantAppDeprecation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static JAVA_PLUGIN_LANGUAGE_LEVEL: RuleMeta = RuleMeta {
    id: "JavaPluginLanguageLevel",
    origin: Origin::Lint,
    set: "Interoperability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static JCENTER_REPOSITORY_OBSOLETE: RuleMeta = RuleMeta {
    id: "JcenterRepositoryObsolete",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static KAPT_USAGE_INSTEAD_OF_KSP: RuleMeta = RuleMeta {
    id: "KaptUsageInsteadOfKsp",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static KTX_EXTENSION_AVAILABLE: RuleMeta = RuleMeta {
    id: "KtxExtensionAvailable",
    origin: Origin::Lint,
    set: "Productivity",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static LIFECYCLE_ANNOTATION_PROCESSOR_WITH_JAVA8: RuleMeta = RuleMeta {
    id: "LifecycleAnnotationProcessorWithJava8",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MIN_SDK_TOO_LOW: RuleMeta = RuleMeta {
    id: "MinSdkTooLow",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SIMILAR_GRADLE_DEPENDENCY: RuleMeta = RuleMeta {
    id: "SimilarGradleDependency",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static NOT_INTERPOLATED: RuleMeta = RuleMeta {
    id: "NotInterpolated",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_PATH: RuleMeta = RuleMeta {
    id: "GradlePath",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PLAY_SDK_INDEX_DEPRECATED: RuleMeta = RuleMeta {
    id: "PlaySdkIndexDeprecated",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PLAY_SDK_INDEX_GENERIC_ISSUES: RuleMeta = RuleMeta {
    id: "PlaySdkIndexGenericIssues",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PLAY_SDK_INDEX_NON_COMPLIANT: RuleMeta = RuleMeta {
    id: "PlaySdkIndexNonCompliant",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PLAY_SDK_INDEX_VULNERABILITY: RuleMeta = RuleMeta {
    id: "PlaySdkIndexVulnerability",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_DYNAMIC_VERSION: RuleMeta = RuleMeta {
    id: "GradleDynamicVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NEWER_VERSION_AVAILABLE: RuleMeta = RuleMeta {
    id: "NewerVersionAvailable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static R8_GRADUAL_API: RuleMeta = RuleMeta {
    id: "R8GradualApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RISKY_LIBRARY: RuleMeta = RuleMeta {
    id: "RiskyLibrary",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static STRING_SHOULD_BE_INT: RuleMeta = RuleMeta {
    id: "StringShouldBeInt",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USE_TOML_INSTEAD: RuleMeta = RuleMeta {
    id: "UseTomlInstead",
    origin: Origin::Lint,
    set: "Productivity",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static OLD_TARGET_API: RuleMeta = RuleMeta {
    id: "OldTargetApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACCIDENTAL_OCTAL, &ANDROID_GRADLE_PLUGIN_VERSION, &ANNOTATION_PROCESSOR_ON_COMPILE_PATH, &BOM_WITHOUT_PLATFORM, &USE_OF_BUNDLED_GOOGLE_PLAY_SERVICES, &CHROME_OS_ABI_SUPPORT, &GRADLE_COMPATIBLE, &CORE_LIB_DESUGARING_V1, &DATA_BINDING_WITHOUT_KAPT, &GRADLE_DEPENDENCY, &GRADLE_DEPRECATED, &GRADLE_DEPRECATED_CONFIGURATION, &OUTDATED_LIBRARY, &DEV_MODE_OBSOLETE, &DUPLICATE_PLATFORM_CLASSES, &EDITED_TARGET_SDK_VERSION, &EXPIRED_TARGET_SDK_VERSION, &EXPIRING_TARGET_SDK_VERSION, &GRADLE_GETTER, &GRADLE_PLUGIN_VERSION, &HIGH_APP_VERSION_CODE, &GRADLE_IDE_ERROR, &INSTANT_APP_DEPRECATION, &JAVA_PLUGIN_LANGUAGE_LEVEL, &JCENTER_REPOSITORY_OBSOLETE, &KAPT_USAGE_INSTEAD_OF_KSP, &KTX_EXTENSION_AVAILABLE, &LIFECYCLE_ANNOTATION_PROCESSOR_WITH_JAVA8, &MIN_SDK_TOO_LOW, &SIMILAR_GRADLE_DEPENDENCY, &NOT_INTERPOLATED, &GRADLE_PATH, &PLAY_SDK_INDEX_DEPRECATED, &PLAY_SDK_INDEX_GENERIC_ISSUES, &PLAY_SDK_INDEX_NON_COMPLIANT, &PLAY_SDK_INDEX_VULNERABILITY, &GRADLE_DYNAMIC_VERSION, &NEWER_VERSION_AVAILABLE, &R8_GRADUAL_API, &RISKY_LIBRARY, &STRING_SHOULD_BE_INT, &USE_TOML_INSTEAD, &OLD_TARGET_API];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
