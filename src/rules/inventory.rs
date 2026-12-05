//! Every rule of the original tools that dittomark has no port for at all (not even a stub), with
//! the reason: generated from the tools' own inventories (detekt 2.0.0-alpha.7, lint 9.6). These
//! are the deep tier: run the original tool for them and import its report (`[import]`).

use crate::rules::Origin;

/// (origin, rule set or category, id, on by default, why dittomark does not run it).
pub static NOT_PORTED: &[(Origin, &str, &str, bool, &str)] = &[
    (Origin::Detekt, "coroutines", "CoroutineLaunchedInTestWithoutRunTest", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "MissingStackTraceRecoverable", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunInFinallySection", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunSwallowedCancellation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "coroutines", "SuspendFunWithCoroutineScopeReceiver", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "performance", "UnnecessarySubjectlessWhen", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "CastNullableToNonNullableType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "CastToNullableType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "Deprecation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "ElseCaseInsteadOfExhaustiveWhen", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "ExitOutsideMain", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "IgnoredJavaDefaultMethod", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "NullCheckOnMutableProperty", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "NullableToStringCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "PropertyUsedBeforeDeclaration", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "UnnecessaryNotNullCheck", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "potential-bugs", "UnsafeCast", true, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "CouldBeSequence", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "DontDowncastCollectionTypes", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "NestedScopeFunctions", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "ReplaceSafeCallChainWithRun", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryAny", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryLet", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UnnecessaryReversed", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UseIfEmptyOrIfBlank", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "standard-library", "UseSumOfInsteadOfFlatMapSize", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "AvoidDollarLiteralInterpolation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "CanBeNonNullable", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "CollapseAnnotationUseSiteTargets", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "DoubleNegativeExpression", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenAnnotation", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenMethodCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenNamedParam", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenOptIn", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "ForbiddenSuperclass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "MaxChainedCallsOnSameLine", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "NullableBooleanCheck", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "OptionalUnit", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "RedundantExplicitType", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryChainedSafeCall", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryCompanionObjectAccess", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryFullyQualifiedName", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UnnecessaryInnerClass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Detekt, "style", "UseDataClass", false, "needs type resolution (detekt runs it only with a classpath)"),
    (Origin::Lint, "Accessibility", "AccessibilityScrollActions", true, "needs resolved types or calls"),
    (Origin::Lint, "Accessibility", "ClickableViewAccessibility", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Aligned16KB", true, "needs bytecode or binary files"),
    (Origin::Lint, "Correctness", "AnnotateVersionCheck", true, "not ported yet"),
    (Origin::Lint, "Correctness", "AppCompatCustomView", true, "not ported yet"),
    (Origin::Lint, "Correctness", "AppCompatMethod", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ApplySharedPref", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "BlockedPrivateApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "BrokenIterator", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "CommitPrefEdits", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "CommitTransaction", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DefaultEncoding", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DeprecatedSinceApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DiffUtilEquals", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DiscouragedApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "DiscouragedPrivateApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "EmptySuperCall", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "FileEndsWithExt", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "GetLocales", true, "needs bytecode or binary files"),
    (Origin::Lint, "Correctness", "GuardedBy", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "HalfFloat", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Immutable", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ImplicitSamInstance", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "InnerclassSeparator", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Instantiatable", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "InvalidPackage", false, "needs bytecode or binary files"),
    (Origin::Lint, "Correctness", "JobSchedulerService", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MemberExtensionConflict", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MissingExplicitUriGrant", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MissingPermission", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "MissingSuperCall", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "NoOp", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ObjectAnimatorBinding", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "OnClick", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "OpenForTesting", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "PendingBindings", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "PrivateApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "PrivateResource", true, "not ported yet"),
    (Origin::Lint, "Correctness", "PublicKeyCredential", true, "not ported yet"),
    (Origin::Lint, "Correctness", "ReflectionAnnotation", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Registered", false, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "RequiresFeature", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "RequiresWindowSdk", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ReturnThis", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "Slices", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "SoonBlockedPrivateApi", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "StaticInitializerThreadConstraint", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "SwitchIntDef", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "SynchronizeOnValueBasedClass", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ThreadConstraint", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ValidFragment", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "ViewBindingType", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "WebViewApiAvailability", true, "needs resolved types or calls"),
    (Origin::Lint, "Correctness", "WrongThreadInterprocedural", false, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "KotlincFE10", false, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "UElementAsPsi", true, "needs resolved types or calls"),
    (Origin::Lint, "Lint Implementation Issues", "UastImplementation", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "AnimatorKeep", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "LaunchActivityFromNotification", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "NotificationTrampoline", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "Recycle", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "StaticFieldLeak", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "StringFormatTrivial", false, "not ported yet"),
    (Origin::Lint, "Performance", "SyntheticAccessor", false, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "Wakelock", true, "needs resolved types or calls"),
    (Origin::Lint, "Performance", "WakelockTimeout", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "AddJavascriptInterface", true, "not ported yet"),
    (Origin::Lint, "Security", "CompileTimeConstant", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "ExportedPreferenceActivity", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "IntentWithNullActionLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "JavascriptInterface", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "MutableImplicitPendingIntent", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "TrulyRandom", true, "needs bytecode or binary files"),
    (Origin::Lint, "Security", "UnsafeImplicitIntentLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "UnsafeIntentLaunch", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "UnsanitizedFilenameFromContentProvider", true, "needs resolved types or calls"),
    (Origin::Lint, "Security", "VulnerableCordovaVersion", false, "needs bytecode or binary files"),
    (Origin::Lint, "Usability", "WearRecents", true, "needs resolved types or calls"),
    (Origin::Lint, "Usability:Icons", "ActivityIconColor", true, "needs resolved calls: the icon passed to OngoingActivity.Builder.setAnimatedIcon/setStaticIcon"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A rule that dittomark runs is not also listed as not ported: `rules --unported` would list
    /// it and count it twice. Ported rules are removed from this table (and from a check's
    /// `UNPORTED` list) when they land.
    #[test]
    fn no_entry_names_an_implemented_rule() {
        let mut implemented: Vec<(Origin, &str)> = Vec::new();
        for (m, imp) in crate::rules::detekt::known().into_iter().chain(crate::rules::lint::known()).chain(crate::rules::ktlint::known()) {
            if imp {
                implemented.push((m.origin, m.id));
            }
        }
        let mut stale: Vec<String> = Vec::new();
        for (o, _, id, _, _) in NOT_PORTED {
            if implemented.contains(&(*o, *id)) {
                stale.push(format!("inventory: {id}"));
            }
        }
        for (id, _) in crate::rules::lint::unported() {
            if implemented.contains(&(Origin::Lint, id)) {
                stale.push(format!("lint UNPORTED: {id}"));
            }
        }
        assert!(stale.is_empty(), "implemented, but still listed as not ported: {stale:?}");
    }
}
